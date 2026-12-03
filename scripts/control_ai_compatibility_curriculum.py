"""Prepare short edit traces separate from a real historical Control repair."""
from __future__ import annotations

import argparse
from copy import deepcopy
import hashlib
import json
from pathlib import Path
import subprocess
from textwrap import dedent

from scripts.control_ai_adaptation import validate

BASE = "351034efdc0d13562c82e0066d6f42da1b542b8a"
REFERENCE = "192bbe782e6cb6c6fb43f2f94d1cc75f13cc877e"
ASSET = "scripts/control_ai_android_requirements.py"
SNAPSHOT = "scripts/control_ai_requirements_snapshot.py"


def trace(family, instruction, old, updated, provenance):
    old, updated = dedent(old).strip(), dedent(updated).strip()
    return {
        "domain": "coding", "workflow_family": family, "source": provenance, "rights_verified": True,
        "messages": [
            {"role": "user", "content": (
                f"{instruction}\nReturn the revised Python code only. Preserve unrelated behavior."
                f"\n\n```python\n{old}\n```")},
            {"role": "assistant", "content": updated},
        ],
    }


def authored_traces():
    fixtures = [
        ("measurement-unset", "Forward measured_ms only when the sensor supplied that key. Zero and null are both meaningful.",
         '''def sample(sensor):
             return {"device": sensor["device"], "ok": sensor["ok"]}''',
         '''def sample(sensor):
             answer = {"device": sensor["device"], "ok": sensor["ok"]}
             if "measured_ms" in sensor:
                 answer["measured_ms"] = sensor["measured_ms"]
             return answer'''),
        ("interruption-option", "Add an explicit false cancellation marker when cancel_allowed is supplied. Preserve old output when the key is absent.",
         '''def queued(job):
             return {"id": job["id"], "state": "queued"}''',
         '''def queued(job):
             answer = {"id": job["id"], "state": "queued"}
             if "cancel_allowed" in job:
                 answer["cancel_allowed"] = job["cancel_allowed"]
             return answer'''),
        ("read-timeout-retry", "Retry a timeout once for GET. A timed-out POST may have executed already. Preserve the successful result and propagate all other exceptions.",
         '''def invoke(send, method, url):
             return send(method, url)''',
         '''def invoke(send, method, url):
             try:
                 return send(method, url)
             except TimeoutError:
                 if method != "GET":
                     raise
                 return send(method, url)'''),
        ("paths-partial-inventory", "Treat an explicit empty enabled list as zero selected files. When the enabled key is missing, keep the old default file list.",
         '''def selected(settings, defaults):
             return settings.get("enabled") or defaults''',
         '''def selected(settings, defaults):
             return settings["enabled"] if "enabled" in settings else defaults'''),
        ("error-envelope-retry-after", "Include retry_after only on HTTP 429 and only if a retry delay was supplied. Keep legacy bodies for all other responses.",
         '''def failure(code, message, retry_delay=None):
             return {"status": code, "error": message}''',
         '''def failure(code, message, retry_delay=None):
             answer = {"status": code, "error": message}
             if code == 429 and retry_delay is not None:
                 answer["retry_after"] = retry_delay
             return answer'''),
        ("locale-encryption-migration", "Reuse the old owner's saved locale when a new request omits locale. An explicit empty string is invalid and should still raise.",
         '''def request_locale(request, saved):
             locale = request.get("locale")
             if not locale:
                 raise ValueError("locale required")
             return locale''',
         '''def request_locale(request, saved):
             locale = request.get("locale", saved)
             if not locale:
                 raise ValueError("locale required")
             return locale'''),
        ("staged-session-write", "Add a completion timestamp only for confirmed completed sessions. Do not mutate the caller's receipt or mark pending sessions complete.",
         '''def display(receipt, timestamp):
             return receipt''',
         '''def display(receipt, timestamp):
             answer = dict(receipt)
             if answer.get("state") == "completed":
                 answer["completed_at"] = timestamp
             return answer'''),
        ("notification-upgrade", "Add next_check_ms only when it was supplied to this function. Preserve zero. Existing calls that pass only state must return the old shape.",
         '''def notification(state):
             return {"state": state}''',
         '''def notification(state, next_check_ms=None):
             answer = {"state": state}
             if next_check_ms is not None:
                 answer["next_check_ms"] = next_check_ms
             return answer'''),
    ]
    return [trace(*entry, "original-authored-control-compatibility-december-2026") for entry in fixtures]


def execution_checked_preferences(out):
    fixtures = [
        ("completed-counts", "Expose the real processed_count when provided; planned_count is an independent number.",
         'def report(receipt):\n    return {"planned": receipt["planned_count"]}',
         'def report(receipt):\n    answer = {"planned": receipt["planned_count"]}\n    if "processed_count" in receipt:\n        answer["processed"] = receipt["processed_count"]\n    return answer',
         'def report(receipt):\n    return {"planned": receipt["planned_count"], "processed": receipt["planned_count"]}',
         [(({"planned_count": 11},), {"planned": 11}),
          (({"planned_count": 11, "processed_count": 4},), {"planned": 11, "processed": 4})]),
        ("flat-device-result", "The driver uses a flat dictionary. Forward the optional samples field from that dictionary without inventing a nested result object. Keep existing keys.",
         'def observation(raw):\n    return {"ok": raw["ok"]}',
         'def observation(raw):\n    answer = {"ok": raw["ok"]}\n    if "samples" in raw:\n        answer["samples"] = raw["samples"]\n    return answer',
         'def observation(raw):\n    answer = {"ok": raw["ok"]}\n    if "samples" in raw.get("metadata", {}):\n        answer["samples"] = raw["metadata"]["samples"]\n    return answer',
         [(({"ok": True},), {"ok": True}),
          (({"ok": True, "samples": 0},), {"ok": True, "samples": 0}),
          (({"ok": False, "samples": None},), {"ok": False, "samples": None})]),
        ("content-id-separate-from-label", "Return the BLAKE2s hex digest of the UTF-8 content. The label is for display and must not enter the content digest.",
         'def content_id(label, content):\n    return label',
         'def content_id(label, content):\n    return hashlib.blake2s(content.encode("utf-8")).hexdigest()',
         'def content_id(label, content):\n    return hashlib.blake2s(label).encode("utf-8").hexdigest()',
         [(('untitled', 'café'), hashlib.blake2s('café'.encode()).hexdigest()),
          (('different label', 'café'), hashlib.blake2s('café'.encode()).hexdigest()),
          (('untitled', '東京'), hashlib.blake2s('東京'.encode()).hexdigest())]),
        ("cache-absence-independent-of-zero", "Preserve the previous TTL if a probe omits ttl. A reported TTL of zero is a valid expiration and takes precedence over the previous value.",
         'def ttl(probe, previous):\n    return previous',
         'def ttl(probe, previous):\n    return probe["ttl"] if "ttl" in probe else previous',
         'def ttl(probe, previous):\n    return probe.get("ttl") or previous',
         [(({}, 60), 60), (({"ttl": 0}, 60), 0), (({"ttl": 15}, 60), 15)]),
    ]
    rows=[]
    for family, instruction, old, chosen, rejected, checks in fixtures:
        outcomes=[]
        # These sources are authored fixtures. Only the two explicitly supplied
        # functions run here. Native model output is tested in an isolated tree.
        for variant in (chosen,rejected):
            tree=compile(variant, "<authored preference>", "exec")
            names={"hashlib":hashlib}
            exec(tree,names)
            function=next(value for key,value in names.items() if key not in ("hashlib","__builtins__"))
            passed=0
            for arguments, expected in checks:
                try:
                    passed+=function(*deepcopy(arguments))==expected
                except (TypeError,KeyError,AttributeError):
                    pass
            outcomes.append(passed)
        if outcomes[0]!=len(checks) or outcomes[1]>=outcomes[0]:
            raise RuntimeError(f"Preference discrimination failed for {family}")
        sample=trace(family,instruction,old,chosen,"original execution-checked compatibility preference")
        rows.append({"prompt":sample["messages"][:-1],"chosen":chosen,"rejected":rejected,
                     "workflow_family":family,"source":sample["source"],"rights_verified":True,
                     "verification":{"total":len(checks),"chosen_passed":outcomes[0],"rejected_passed":outcomes[1]}})
    with out.open("x",encoding="utf-8") as file:
        for row in rows:
            file.write(json.dumps(row,ensure_ascii=False)+"\n")
    return rows


def git_source(root, commit, path):
    return subprocess.check_output(
        ["git", "-C", str(root), "show", f"{commit}:{path}"], text=True, timeout=15)


def reviewed_regions(root, commit):
    asset = git_source(root, commit, ASSET)
    asset = asset[asset.index("def asset("):asset.index('\n\nif __name__ == "__main__":')].strip()
    snapshot = git_source(root, commit, SNAPSHOT)
    start = snapshot.index("    index_digest=hashlib.sha256(")
    end = snapshot.index("    return result", start) + len("    return result")
    return asset, snapshot[start:end]


def prepare(out, source):
    out.mkdir(parents=True, exist_ok=False)
    before_asset, before_snapshot = reviewed_regions(source, BASE)
    after_asset, after_snapshot = reviewed_regions(source, REFERENCE)
    heldout = [
        trace("historic-android-source-set-provenance", "The requirements asset must forward source_set_sha256 when the snapshot supplies that key. Preserve the exact old asset shape for snapshot versions that omit it.",
              before_asset, after_asset, f"{BASE}:{ASSET}"),
        trace("historic-git-source-set-provenance", "Extend this snapshot result with source_set_sha256, a SHA-256 digest of UTF-8 JSON for source_git_blob_oids using sorted keys, ensure_ascii=False and compact comma and colon separators. Preserve all existing fields and logic. The code is inside the existing snapshot function.",
              before_snapshot, after_snapshot, f"{BASE}:{SNAPSHOT}"),
    ]
    for kind, rows in [("train", authored_traces()), ("holdout", heldout)]:
        (out/f"{kind}.jsonl").write_text(
            "".join(json.dumps(row, ensure_ascii=False)+"\n" for row in rows), encoding="utf-8")
    train, holdout, receipt = validate(out/"train.jsonl", out/"holdout.jsonl")
    assert {row[1]["workflow_family"] for row in train}.isdisjoint(
        row[1]["workflow_family"] for row in holdout)
    return receipt


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--source", type=Path, default=Path.cwd())
    args = parser.parse_args()
    print(json.dumps(prepare(args.out, args.source), indent=2))
