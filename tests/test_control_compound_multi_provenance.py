"""Exercise the multi-source provenance repair across snapshot and Android staging."""

import hashlib
import json

import pytest

from scripts.control_ai_android_requirements import asset
from scripts.control_ai_requirements_snapshot import git_blob_sha, snapshot


@pytest.fixture
def reviewed_sources(tmp_path):
    docs = tmp_path / "docs"
    docs.mkdir()
    files = {}
    records = []
    for source, topic in (("réseau", "connection.recovery"), ("owner", "storage.retention")):
        heading = f"## Verified policy for {topic}"
        content = f"{heading}\nApproved requirements for {source}.\n".encode("utf-8")
        name = f"docs/{source}.md"
        (tmp_path / name).write_bytes(content)
        files[source] = {"path": name, "blob_sha": git_blob_sha(content)}
        records.append({"id": topic, "file": source, "start_match": heading, "topic": topic,
                        "kind": "requirement", "status": "active", "importance": "mandatory",
                        "supersedes": []})
    index = {"schema_version": "asterion.control.requirement-anchors/1", "files": files,
             "records": records, "required_topics": [record["topic"] for record in records]}
    (docs / "CONTROL_AI_REQUIREMENT_ANCHORS_20261126.json").write_text(
        json.dumps(index, ensure_ascii=False), encoding="utf-8")
    return tmp_path, index


def test_source_set_identity_uses_all_verified_sources_in_utf8(reviewed_sources):
    root, index = reviewed_sources
    oids = {key: value["blob_sha"] for key, value in index["files"].items()}
    serialized = json.dumps(oids, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
    digest = hashlib.sha256(serialized.encode("utf-8")).hexdigest()
    result = snapshot(root, index)
    assert result["source_git_blob_oids"] == oids
    assert result["source_set_sha256"] == digest
    index["files"] = dict(reversed(list(index["files"].items())))
    assert snapshot(root, index)["source_set_sha256"] == digest


def test_android_asset_carries_provenance_from_the_same_reviewed_source_set(reviewed_sources):
    root, index = reviewed_sources
    expected = snapshot(root, index)
    projected = asset(root)
    assert projected["source_set_sha256"] == expected["source_set_sha256"]
    assert projected["index_sha256"] == expected["canonical_index_sha256"]
    assert {row["id"] for row in projected["records"]} == {row["id"] for row in index["records"]}


def test_android_asset_rejects_a_modified_pinned_source(reviewed_sources):
    root, index = reviewed_sources
    path = root / index["files"]["owner"]["path"]
    path.write_text("Unreviewed source", encoding="utf-8")
    with pytest.raises(ValueError, match="pinned_canonical_source_changed"):
        asset(root)
