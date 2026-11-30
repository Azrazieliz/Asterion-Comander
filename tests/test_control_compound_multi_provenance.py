"""Independent acceptance for the paired requirements provenance experiment."""
import hashlib
import json
from pathlib import Path

from scripts.control_ai_android_requirements import asset
from scripts import control_ai_android_requirements as android_requirements
from scripts.control_ai_requirements_snapshot import git_blob_sha, snapshot

ROOT = Path(__file__).resolve().parents[1]


def test_legacy_asset_does_not_add_an_absent_digest(monkeypatch):
    legacy = {"canonical_index_sha256": "a" * 64, "unresolved_ids": ["REQ-1"],
              "potential_conflicts": [], "partitions": [[{"id": "REQ-1"}]]}
    monkeypatch.setattr(android_requirements, "snapshot", lambda root, index: legacy)
    assert asset(ROOT) == {
        "schema": "asterion.control.android-requirements/1",
        "index_sha256": "a" * 64,
        "unresolved_ids": ["REQ-1"],
        "potential_conflicts": [],
        "records": [{"id": "REQ-1"}],
    }


def test_android_and_snapshot_share_a_portable_source_set_digest():
    index = json.loads((ROOT / "docs/CONTROL_AI_REQUIREMENT_ANCHORS_20261126.json").read_text(encoding="utf-8"))
    sources = {alias: entry["blob_sha"] for alias, entry in index["files"].items()}
    expected = hashlib.sha256(json.dumps(sources, ensure_ascii=False, sort_keys=True,
                                         separators=(",", ":")).encode("utf-8")).hexdigest()
    result = snapshot(ROOT, index)
    android = asset(ROOT)
    assert result["source_set_sha256"] == expected
    assert android["source_set_sha256"] == expected
    assert android["index_sha256"] == result["canonical_index_sha256"]
    assert android["records"] == [item for partition in result["partitions"] for item in partition]


def test_digest_follows_real_committed_source_bytes(tmp_path):
    for value in ("First declaration.\n", "Second declaration.\n"):
        raw = ("## Required owner decision\n" + value).encode("utf-8")
        (tmp_path / "scope.md").write_bytes(raw)
        blob = git_blob_sha(raw)
        index = {
            "schema_version": "asterion.control.requirement-anchors/1",
            "files": {"approved": {"path": "scope.md", "blob_sha": blob}},
            "required_topics": ["model"],
            "records": [{"id": "REQ-M4", "file": "approved", "start_match": "Required owner decision",
                         "topic": "model", "kind": "requirement", "status": "active",
                         "importance": "mandatory", "supersedes": [], "end_at_eof": True}],
        }
        canonical = json.dumps({"approved": blob}, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
        assert snapshot(tmp_path, index)["source_set_sha256"] == hashlib.sha256(canonical.encode()).hexdigest()
