"""Offline compiler-evidence regressions over a synthetic source and jars."""
import importlib.util
import json
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts/check_control_java.py"
SPEC = importlib.util.spec_from_file_location("control_java_evidence", SCRIPT)
CHECK = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(CHECK)


def fixture(tmp_path, monkeypatch, changed=None):
    source_dir = tmp_path / "android/app/src/main/java"
    source_dir.mkdir(parents=True)
    (source_dir / "Fixture.java").write_text("class Fixture {}")
    android = tmp_path / "android.jar"
    android.write_bytes(b"synthetic Android API")
    declared = tmp_path / "dependency.jar"
    declared.write_bytes(b"declared dependency")
    report = tmp_path / "evidence.json"
    monkeypatch.setattr(CHECK, "ROOT", tmp_path)

    def fake_compile(args, **kwargs):
        assert str(android) in args[args.index("-cp") + 1]
        assert str(declared) in args[args.index("-cp") + 1]
        if changed == "source-add":
            (source_dir / "Added.java").write_text("class Added {}")
        elif changed == "source-delete":
            (source_dir / "Fixture.java").unlink()
        elif changed == "API":
            android.write_bytes(b"new Android API")
        elif changed == "dependency":
            declared.write_bytes(b"different dependency")
        return subprocess.CompletedProcess(args, 0, stdout="", stderr="")

    monkeypatch.setattr(CHECK.subprocess, "run", fake_compile)
    monkeypatch.setattr(CHECK.subprocess, "check_output", lambda *a, **k: "javac fixture\n")
    return android, declared, report


def test_compiler_evidence_rejects_replaced_input_jars(tmp_path, monkeypatch):
    # A compiler can report success after a dependency was replaced during the
    # run. The report must not bind success to either unproven dependency image.
    import pytest
    for changed in ("API", "dependency"):
        android, dep, report = fixture(tmp_path / changed, monkeypatch, changed)
        with pytest.raises(RuntimeError, match="dependency"):
            CHECK.check(Path("fixture-javac"), android, [dep], report)
        assert not report.exists()


def test_stable_input_hashes_are_reported(tmp_path, monkeypatch):
    android, dep, report = fixture(tmp_path, monkeypatch)
    assert CHECK.check(Path("fixture-javac"), android, [dep], report) == 0
    evidence = json.loads(report.read_text())
    assert evidence["sourceCompiled"] is True
    assert evidence["dependencies"] == [
        {"filename": jar.name, "sha256": CHECK.sha(jar)} for jar in (android, dep)
    ]
    assert evidence["apkBuilt"] is False


def test_compiler_evidence_rejects_source_set_changes(tmp_path, monkeypatch):
    import pytest
    for changed in ("source-add", "source-delete"):
        android, dep, report = fixture(tmp_path / changed, monkeypatch, changed)
        with pytest.raises(RuntimeError, match="Source changed"):
            CHECK.check(Path("fixture-javac"), android, [dep], report)
        assert not report.exists()
