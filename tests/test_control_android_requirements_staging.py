"""Readback requirements for the real Android requirements asset CLI."""
import json
from pathlib import Path
import runpy
import sys
import pytest

from scripts import control_ai_requirements_snapshot

ROOT = Path(__file__).resolve().parents[1]
CLI = ROOT / "scripts/control_ai_android_requirements.py"


def stage(monkeypatch, output, snapshot):
    monkeypatch.setattr(control_ai_requirements_snapshot, "snapshot", snapshot)
    monkeypatch.setattr(sys, "argv", [str(CLI), "--output", str(output)])
    runpy.run_path(str(CLI), run_name="__main__")


def sample(record):
    return {"canonical_index_sha256": "a" * 64, "unresolved_ids": [],
            "potential_conflicts": [], "partitions": [[record]]}


def test_snapshot_failure_does_not_leave_an_empty_asset(tmp_path, monkeypatch):
    output = tmp_path / "requirements.json"
    def failure(*args):
        raise RuntimeError("Invalid requirements source")
    with pytest.raises(RuntimeError, match="Invalid requirements source"):
        stage(monkeypatch, output, failure)
    assert not output.exists()


def test_serialization_failure_does_not_leave_a_partial_asset(tmp_path, monkeypatch):
    output = tmp_path / "requirements.json"
    with pytest.raises(TypeError):
        stage(monkeypatch, output, lambda *_: sample({"invalid": object()}))
    assert not output.exists()


def test_invalid_utf8_leaves_staging_destination_absent(tmp_path, monkeypatch):
    output = tmp_path / "requirements.json"
    with pytest.raises(UnicodeEncodeError):
        stage(monkeypatch, output, lambda *_: sample({"invalid": chr(0xD800)}))
    assert not output.exists()


def test_new_asset_reads_back_and_existing_destination_is_preserved(tmp_path, monkeypatch):
    output = tmp_path / "requirements.json"
    stage(monkeypatch, output, lambda *_: sample({"title":"Réception"}))
    data = output.read_bytes()
    assert b"R\xc3\xa9ception" in data and data.endswith(b"\n")
    assert json.loads(data)["records"] == [{"title":"Réception"}]
    assert json.loads(data)["schema"] == "asterion.control.android-requirements/1"
    assert "source_set_sha256" not in json.loads(data)
    with pytest.raises(FileExistsError):
        stage(monkeypatch, output, lambda *_: sample({"title":"Other"}))
    assert output.read_bytes() == data


def test_staged_asset_retains_the_verified_source_set_digest(tmp_path, monkeypatch):
    output = tmp_path / "requirements.json"
    stage(monkeypatch, output, lambda *_: {**sample({"id": "approved"}), "source_set_sha256": "b" * 64})
    assert json.loads(output.read_bytes())["source_set_sha256"] == "b" * 64
