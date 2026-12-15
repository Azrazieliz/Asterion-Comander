#!/usr/bin/env python3
"""Check Control's pinned Tor AAR compile-SDK contract without Gradle or an SDK.

Use the original Maven AAR, not its extracted classes.jar or another version.
This only qualifies the app's static compile SDK and AGP declaration against
the publisher's minimum. It does not resolve dependencies, inspect installed
SDKs or Gradle distributions, build APKs, or change targetSdk.
"""
import argparse
from hashlib import sha256
import json
from pathlib import Path
import re
from zipfile import BadZipFile, ZipFile

ROOT = Path(__file__).resolve().parents[1]
TOR = "info.guardianproject:tor-android:0.4.9.17"
# From the publisher's matching API and runtime variants in the Central .module:
# https://repo.maven.apache.org/maven2/info/guardianproject/tor-android/0.4.9.17/tor-android-0.4.9.17.module
TOR_SHA256 = "9ffd3a8dab490733e1b29c7966922a9078989cd4ee386201a57d6c39d1403ddc"
METADATA_FILE = "META-INF/com/android/build/gradle/aar-metadata.properties"
# https://developer.android.com/build/releases/about-agp#api-level-support
# https://developer.android.com/build/releases/agp-9-4-0-release-notes#compatibility
MINIMUM_SDK = (37, 2)
MINIMUM_AGP = (9, 4, 0)
MINIMUM_GRADLE = "9.6.0"
NUM = r"(?:0|[1-9][0-9]{0,2})"


def declaration(root):
    app = (root / "android/app/build.gradle").read_text(encoding="utf-8")
    dependencies = re.findall(
        r"(?m)^[ \t]*implementation[ \t]+['\"](info\.guardianproject:tor-android:[^'\"\r\n]+)['\"][ \t]*$",
        app,
    )
    if dependencies != [TOR]:
        raise ValueError("Tor coordinate is no longer uniquely pinned; reconcile the publisher's AAR metadata")
    declarations = list(re.finditer(r"(?m)^[ \t]*compileSdk\b", app))
    if len(declarations) != 1:
        raise ValueError("expected one static Android compileSdk declaration")
    sdk_source = app[declarations[0].end():].lstrip(" \t")
    simple = re.match(rf"({NUM})[ \t]*(?=\r?\n|\Z)", sdk_source)
    expanded = re.match(
        rf"\{{\s*version\s*=\s*release\(\s*({NUM})\s*\)"
        rf"\s*\{{\s*minorApiLevel\s*=\s*({NUM})\s*\}}\s*\}}",
        sdk_source,
    )
    if simple:
        sdk = (int(simple[1]), 0)
    elif expanded:
        sdk = (int(expanded[1]), int(expanded[2]))
    else:
        raise ValueError("unrecognized Control compileSdk declaration; verify it without assuming a minor level")
    project = (root / "android/build.gradle").read_text(encoding="utf-8")
    agp = re.findall(
        r"(?m)^[ \t]*id[ \t]+['\"]com\.android\.application['\"][ \t]+version[ \t]+['\"]([^'\"\r\n]+)['\"]",
        project,
    )
    if len(agp) != 1 or not re.fullmatch(rf"{NUM}\.{NUM}\.{NUM}", agp[0]):
        raise ValueError("expected one exact stable AGP version in android/build.gradle")
    return sdk, tuple(int(part) for part in agp[0].split("."))


def metadata(aar):
    with aar.open("rb") as source:
        digest = sha256()
        for block in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(block)
        if digest.hexdigest() != TOR_SHA256:
            raise ValueError("Tor AAR SHA-256 does not match the exact publisher artifact")
        source.seek(0)
        with ZipFile(source) as archive:
            entries = [item for item in archive.infolist() if item.filename == METADATA_FILE]
            if len(entries) != 1 or not 0 < entries[0].file_size < 4096:
                raise ValueError("expected one bounded AAR metadata entry")
            fields = {}
            for line in archive.read(entries[0]).decode("ascii").splitlines():
                line = line.strip()
                if not line or line.startswith("#"):
                    continue
                key, sep, value = line.partition("=")
                if not sep or not key or not value:
                    raise ValueError("invalid pinned AAR metadata property")
                if key in fields:
                    raise ValueError("duplicate AAR metadata property")
                fields[key] = value
    levels = (fields.get("minCompileSdk", ""), fields.get("minCompileMinorSdk", ""))
    if fields.get("aarFormatVersion") != "1.0" or not all(re.fullmatch(NUM, n) for n in levels):
        raise ValueError("missing or malformed publisher compile SDK contract")
    return tuple(map(int, levels))


def dotted(parts):
    return ".".join(map(str, parts))


def check(root, aar):
    sdk, agp = declaration(root)
    minimum = metadata(aar)
    if minimum != MINIMUM_SDK:
        raise ValueError("publisher SDK requirement changed; reconcile the supported toolchain before qualifying")
    mismatch = []
    if sdk < minimum:
        mismatch.append("compile-sdk-below-aar-minimum")
    if agp < MINIMUM_AGP:
        mismatch.append("agp-below-supported-minimum")
    return {
        "schema": "control-android-direct-artifact-sdk-v1",
        "coordinate": TOR,
        "aarSha256": TOR_SHA256,
        "compileSdk": dotted(sdk),
        "agp": dotted(agp),
        "publisherMinCompileSdk": dotted(minimum),
        "supportedToolchainForPublisherMinimum": {
            "platformPackage": f"platforms;android-{dotted(minimum)}",
            "minimumAgp": dotted(MINIMUM_AGP),
            "minimumGradle": MINIMUM_GRADLE,
        },
        "checksFailed": mismatch,
        "sourceContractCompatible": not mismatch,
        "sdkAvailabilityChecked": False,
        "gradleDistributionChecked": False,
        "androidBuildRan": False,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tor-aar", type=Path, required=True, help="Local exact original from Maven Central")
    args = parser.parse_args()
    try:
        report = check(ROOT, args.tor_aar)
    except (ValueError, OSError, BadZipFile) as exc:
        parser.exit(2, f"Tor AAR preflight refused: {exc}\n")
    print(json.dumps(report, indent=2))
    return 0 if report["sourceContractCompatible"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
