"""The shared durable experimental state must preserve authoritative bytes and boundaries."""
from pathlib import Path

import pytest

from scripts.control_ai_compound import RepositoryContext, TrialLedger, available_actions, digest, render

ROOT = Path(__file__).resolve().parents[1]
FILE = "scripts/control_ai_android_requirements.py"
CASE = {"target": FILE, "objective": "Respect the unchanged original source.",
        "constraints": ["Keep the schema and an existing output."],
        "sources": {"target": [FILE, 1, 32],
                    "dependency": ["scripts/control_ai_requirements_snapshot.py", 1, 20]}}


def test_original_source_and_scope():
    context = RepositoryContext(ROOT, None, CASE)
    raw = context.read("target", 1, 5)
    assert raw["sha256"] == digest(raw["text"].encode("utf-8"))
    with pytest.raises(ValueError, match="not_in_reviewed_scope"):
        context.read("private")
    with pytest.raises(ValueError, match="outside_reviewed_scope"):
        context.read("dependency", 24, 24)
    edit = {"operation": "edit", "source": "target", "first_line": 2, "last_line": 2,
            "replacement": "from pathlib import Path\n"}
    with pytest.raises(ValueError, match="before_editing"):
        context.candidate(edit, [raw], "requirements_asset_staging")
    proposal = context.candidate(edit, [raw, context.read("dependency")], "requirements_asset_staging")
    assert context.catalog()["target"]["blob_sha256"] in proposal
    assert CASE["constraints"][0] in render(CASE, context, [])


def test_already_read_sources_are_not_offered_and_edit_is_scoped():
    context = RepositoryContext(ROOT, None, CASE)
    schema, remaining = available_actions(context, [])
    assert all(choice["properties"]["operation"]["const"] == "read" for choice in schema["oneOf"])
    assert remaining == ["target", "dependency"]
    observed = [{"phase": "observed", "item": context.read("target")}]
    schema, remaining = available_actions(context, observed)
    assert schema["properties"]["source"]["const"] == "dependency"
    assert schema["properties"]["first_line"]["maximum"] == 20
    observed.append({"phase": "observed", "item": context.read("dependency")})
    schema, remaining = available_actions(context, observed)
    assert schema["properties"]["operation"]["const"] == "edit"
    assert schema["properties"]["source"]["const"] == "target"
    assert not remaining


def test_new_expert_recovers_prior_bytes_from_existing_cycle_storage(tmp_path, monkeypatch):
    monkeypatch.setenv("ASTERION_OVERNIGHT_ROOT", str(tmp_path))
    baseline = "a" * 40
    spec = {"task": CASE, "baseline": baseline}
    first = TrialLedger("reviewed-cycle", spec)
    events = first.events()
    first.append(events, "observed", actor="first", item={"text": "original\n値", "sha256": "digest"})
    replacement = TrialLedger("reviewed-cycle", spec)
    assert replacement.events() == events
    with pytest.raises(ValueError, match="reviewed_task_or_baseline_changed"):
        TrialLedger("reviewed-cycle", {**spec, "baseline": "b" * 40})
    with pytest.raises(RuntimeError, match="advanced_concurrently"):
        replacement.append([], "observed", actor="stale", item={})
    assert first.events() == events
