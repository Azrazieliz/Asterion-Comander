from hashlib import sha256
from zipfile import ZipFile

import pytest

from scripts import check_control_android_aar_sdk as gate


def setup_paths(tmp_path, *, sdk=(37,0), agp="9.1.1", coordinate=None, duplicate=False):
    app = tmp_path / "android/app"
    app.mkdir(parents=True)
    package = coordinate if coordinate else gate.TOR
    compile_sdk = (
        "compileSdk 37" if sdk == (37, 0)
        else f"compileSdk {{ version = release({sdk[0]}) {{ minorApiLevel = {sdk[1]} }} }}"
    )
    (app / "build.gradle").write_text(
        f"android {{\n  {compile_sdk}\n  defaultConfig {{ targetSdk 35 }}\n}}\n"
        f"dependencies {{\n  implementation '{package}'\n}}\n", encoding="utf-8"
    )
    (app.parent / "build.gradle").write_text(
        f"plugins {{\n    id 'com.android.application' version '{agp}' apply false\n}}\n",
        encoding="utf-8",
    )
    aar = tmp_path / "tor.aar"
    text = "aarFormatVersion=1.0\nminCompileSdk=37\nminCompileMinorSdk=2\n"
    if duplicate:
        text += "minCompileMinorSdk=0\n"
    with ZipFile(aar, "w") as archive:
        archive.writestr(gate.METADATA_FILE, text)
    return aar


@pytest.mark.parametrize(("sdk", "agp", "mismatches"), [
    ((37, 0), "9.1.1", ["compile-sdk-below-aar-minimum", "agp-below-supported-minimum"]),
    ((37, 1), "9.3.1", ["compile-sdk-below-aar-minimum", "agp-below-supported-minimum"]),
    ((37, 2), "9.1.1", ["agp-below-supported-minimum"]),
    ((37, 2), "9.4.0", []),
])
def test_aars_require_both_declared_minor_support_and_supported_plugin(tmp_path, monkeypatch, sdk, agp, mismatches):
    aar = setup_paths(tmp_path, sdk=sdk, agp=agp)
    monkeypatch.setattr(gate, "TOR_SHA256", sha256(aar.read_bytes()).hexdigest())
    result = gate.check(tmp_path, aar)
    assert result["checksFailed"] == mismatches
    assert result["sourceContractCompatible"] is (not mismatches)
    assert result["publisherMinCompileSdk"] == "37.2"
    assert result["supportedToolchainForPublisherMinimum"] == {
        "platformPackage": "platforms;android-37.2", "minimumAgp": "9.4.0", "minimumGradle": "9.6.0",
    }
    assert result["compileSdk"] == ".".join(map(str, sdk))
    assert result["androidBuildRan"] is False
    assert result["sdkAvailabilityChecked"] is False


def test_rejects_artifact_bytes_not_matching_exact_publisher_pin(tmp_path):
    aar = setup_paths(tmp_path)
    with pytest.raises(ValueError, match="SHA-256"):
        gate.check(tmp_path, aar)


def test_refuses_stale_dependency_pin_after_project_version_changes(tmp_path):
    aar = setup_paths(tmp_path, coordinate="info.guardianproject:tor-android:0.4.9.18")
    with pytest.raises(ValueError, match="Tor coordinate is no longer uniquely pinned"):
        gate.check(tmp_path, aar)


def test_refuses_duplicate_compile_minor_in_metadata(tmp_path, monkeypatch):
    aar = setup_paths(tmp_path, duplicate=True)
    monkeypatch.setattr(gate, "TOR_SHA256", sha256(aar.read_bytes()).hexdigest())
    with pytest.raises(ValueError, match="duplicate AAR metadata"):
        gate.check(tmp_path, aar)

# Only current source gates: these jobs compile the app, without packaging,
# linking an external engine or touching the private release route.
@pytest.mark.parametrize("workflow", [
    "control-browser-atomic-filter", "control-vpn-evidence-source-gates",
    "control-native-partner-source-gates", "control-native-voice-source-gates",
    "control-nonai-full-regression",
])
def test_control_source_workflows_provision_the_declared_android_toolchain(workflow):
    text = (gate.ROOT / ".github/workflows" / f"{workflow}.yml").read_text(encoding="utf-8")
    (major, minor), agp = gate.declaration(gate.ROOT)
    assert agp >= gate.MINIMUM_AGP
    assert (major, minor) >= gate.MINIMUM_SDK
    platform = f"android-{major}.{minor}"
    assert f"gradle-version: '{gate.MINIMUM_GRADLE}'" in text
    assert f"'platforms;{platform}'" in text
    assert f'test -s "$SDK/platforms/{platform}/android.jar"' in text
