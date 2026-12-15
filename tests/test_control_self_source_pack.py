"""Verify the bundled local source package at the Gradle generator's entry point."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import zipfile

import pytest

SCRIPT = Path(__file__).resolve().parents[1] / "scripts/control_self_source.py"
REQUIRED = (
    "native/control-intelligence/src/lib.rs",
    "android/app/src/main/java/com/asterion/control/ControlCognitionActivity.java",
    "android/app/src/nativeFiles/java/com/asterion/control/ControlFilesActivity.java",
    "shared/asterion-files/native/src/lib.rs",
    "shared/asterion-files/asterion/__init__.py",
)
CONTROLLING = (
    "docs/control-native-intelligence/OWNER_REQUIREMENTS.md",
    "docs/control-native-intelligence/DESIGN_CLARIFICATIONS.md",
    "docs/control-native-intelligence/REQUIREMENTS.json",
    "native/control-intelligence/wp09-integration.json",
)


@pytest.fixture
def checkout(tmp_path):
    root = tmp_path / "source"
    script = root / "scripts" / SCRIPT.name
    script.parent.mkdir(parents=True)
    shutil.copyfile(SCRIPT, script)
    for name in (*REQUIRED, *CONTROLLING):
        source = root / name
        source.parent.mkdir(parents=True, exist_ok=True)
        source.write_text(f"fixture: {name}\n", encoding="utf-8")
    return root, script, tmp_path / "out"


def run(script, out):
    return subprocess.run([sys.executable, str(script), str(out)], capture_output=True,
                          text=True, timeout=15)


@pytest.mark.parametrize("missing", (*REQUIRED, *CONTROLLING))
def test_incomplete_checkout_does_not_replace_a_verified_package(checkout, missing):
    root, script, out = checkout
    assert run(script, out).returncode == 0
    destination = out / "control"
    before = {path.name: path.read_bytes() for path in destination.iterdir()}
    (root / missing).unlink()
    result = run(script, out)
    assert result.returncode != 0 and missing in result.stderr
    assert {path.name: path.read_bytes() for path in destination.iterdir()} == before


def test_manifest_matches_exact_reproducible_archive_bytes(checkout):
    root, script, out = checkout
    result = run(script, out)
    assert result.returncode == 0, result.stderr
    paths = out / "control"
    source_zip, source_index = paths / "self-source.zip", paths / "self-source-index.json"
    manifest = json.loads(source_index.read_bytes())
    rows = manifest["sources"]
    assert [r["path"] for r in rows] == sorted((*REQUIRED, *CONTROLLING))
    assert json.loads(result.stdout)["identity"] == manifest["identity"]
    assert hashlib.sha256(json.dumps(rows, sort_keys=True, separators=(",", ":")).encode()).hexdigest() == manifest["identity"]
    with zipfile.ZipFile(source_zip) as archive:
        assert archive.namelist() == [r["path"] for r in rows]
        for row in rows:
            data = archive.read(row["path"])
            assert data == (root / row["path"]).read_bytes()
            assert len(data) == row["bytes"] and hashlib.sha256(data).hexdigest() == row["sha256"]
    first = (source_zip.read_bytes(), source_index.read_bytes())
    assert run(script, out).returncode == 0
    assert (source_zip.read_bytes(), source_index.read_bytes()) == first


def test_late_source_read_failure_keeps_previous_outputs(checkout, monkeypatch):
    import runpy

    root, script, out = checkout
    assert run(script, out).returncode == 0
    destination = out / "control"
    before = {path.name: path.read_bytes() for path in destination.iterdir()}
    unreadable = root / REQUIRED[-1]
    read = Path.read_bytes

    def fail_one(path):
        if path == unreadable:
            raise OSError("source is no longer readable")
        return read(path)

    build = runpy.run_path(str(script))["build"]
    with monkeypatch.context() as patch:
        patch.setattr(Path, "read_bytes", fail_one)
        with pytest.raises(OSError, match="source is no longer readable"):
            build(out)
    assert {path.name: path.read_bytes() for path in destination.iterdir()} == before


def test_compiled_design_revision_changes_archive_identity(checkout):
    root, script, out = checkout
    document = "docs/control-native-intelligence/DESIGN_CLARIFICATIONS.md"
    first = run(script, out)
    assert first.returncode == 0, first.stderr
    revised = b"updated owner clarification\n"
    (root / document).write_bytes(revised)
    second = run(script, out)
    assert second.returncode == 0, second.stderr
    assert json.loads(first.stdout)["identity"] != json.loads(second.stdout)["identity"]
    with zipfile.ZipFile(out / "control/self-source.zip") as archive:
        assert archive.read(document) == revised


def test_gradle_tracks_the_source_generators_controlling_inputs():
    # A cached task must not retain an archive from a different owner revision.
    gradle = (SCRIPT.parents[1] / "android/app/build.gradle").read_text(encoding="utf-8")
    inputs = gradle.split("tasks.register('generateControlSelfSource'", 1)[1].split("outputs.dir", 1)[0]
    for document in CONTROLLING:
        assert f"new File(repo, '{document}')" in inputs
