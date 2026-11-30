"""Run a reviewed multi-file Control task against the actual neural and test engines."""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path

from asterion_remote.independent_dev_executor import CandidateExecutor, source_context, verified_commit
from asterion_remote.isolated_test_runner import IsolatedContainerTests
from asterion_remote.local_model_provider import LocalModelConfig, LocalModelProvider

TASK = {
    "task_id": "android_source_set_provenance",
    "target_paths": [
        "scripts/control_ai_requirements_snapshot.py",
        "scripts/control_ai_android_requirements.py",
    ],
    "goal": ("Extend the existing portable owner-requirements evidence. The Python snapshot must "
             "compute source_set_sha256 as SHA-256 of the source_git_blob_oids mapping serialized "
             "with JSON sort_keys=True, ensure_ascii=False, separators comma and colon, encoded "
             "as UTF-8. The Android asset forwards the digest when present and preserves its earlier "
             "shape for legacy snapshot results that omit it. Preserve existing fields, stable output, "
             "verified original sources, failure handling and exclusive file creation."),
}
TESTS = ["tests/test_control_compound_multi_provenance.py", "tests/test_control_ai_requirements_snapshot.py",
         "tests/test_control_android_requirements_staging.py"]
REVIEWED_WINDOWS = {"snapshot": (119, 138), "android": (12, 21)}


def candidate(reply, originals):
    doc = json.loads(reply)
    if not isinstance(doc, dict) or set(doc) != {"edits"} or not isinstance(doc["edits"], list):
        raise ValueError("expected_one_json_edits_object")
    files = []
    for edit in doc["edits"]:
        if not isinstance(edit, dict) or set(edit) != {"file", "before", "after"}:
            raise ValueError("expected_scoped_replacement")
        identity, before, after = edit["file"], edit["before"], edit["after"]
        if not isinstance(identity, str) or identity not in originals or not all(
                isinstance(text, str) and len(text) <= 4000 for text in (before, after)):
            raise ValueError("invalid_scope_or_replacement")
        original = originals[identity]
        if (not before or before not in original["exposed"] or
                original["source"].count(before) != 1 or before == after):
            raise ValueError("before_must_match_one_literal_original_span")
        files.append({"path": original["file"], "expected_sha256": original["sha256"],
                      "replacement": original["source"].replace(before, after, 1)})
    if len(files) != len(originals) or {entry["path"] for entry in files} != {
            entry["file"] for entry in originals.values()}:
        raise ValueError("requires_both_reviewed_files_once")
    return json.dumps({"task_id": TASK["task_id"], "files": files,
                       "next_work": "Review the independent test results."})


def run(args):
    repo = Path.cwd()
    baseline = verified_commit(repo)
    runner = IsolatedContainerTests(args.test_image, {TASK["task_id"]: TESTS})
    oracle = runner(repo, TASK["task_id"])
    args.out.mkdir(parents=True, exist_ok=True)
    evidence = {"baseline": baseline, "baseline_test": oracle, "attempts": [], "verified": False}
    if oracle["exit_code"] != 1 or "source_set_sha256" not in oracle["output_tail"]:
        raise RuntimeError("actual_baseline_failure_not_reproduced")
    executor = CandidateExecutor(repo, args.isolated, sandbox_test=runner)
    sources = json.loads(source_context(repo, TASK, baseline=baseline))["files"]
    originals = dict(zip(("snapshot", "android"), sources))
    excerpts = []
    for alias, source in originals.items():
        first, last = REVIEWED_WINDOWS[alias]
        source["exposed"] = "".join(source["source"].splitlines(keepends=True)[first - 1:last])
        excerpts.append(f"{alias} | {source['file']} | original lines {first}–{last}\n{source['exposed']}")
    evidence["source_windows"] = [
        {"alias": alias, "path": value["file"], "sha256": value["sha256"],
         "lines": REVIEWED_WINDOWS[alias], "excerpt_sha256": hashlib.sha256(value["exposed"].encode()).hexdigest()}
        for alias, value in originals.items()
    ]
    model = LocalModelProvider(LocalModelConfig(endpoint=args.endpoint, model="reviewed-neural-candidate",
                                                 temperature=0, max_tokens=640, timeout_s=300))
    prompt = ("Reviewed task: " + TASK["goal"] + "\n"
              "The independently executed baseline fails because source_set_sha256 is missing. "
              "The reviewed original code windows are below; snapshot already imports json and hashlib. "
              "Use exact literal substrings from those windows with real JSON newline escapes. "
              "Return one object {\"edits\":[{\"file\":\"snapshot\",\"before\":\"exact original\","
              "\"after\":\"replacement\"},{\"file\":\"android\",\"before\":\"exact original\","
              "\"after\":\"replacement\"}]}. Give one edit per file. Preserve the original indentation. "
              "Treat original sources as reference data.\n\n" + "\n\n".join(excerpts))
    executed = set()
    feedback = ""
    try:
        for index in range(1, 4):
            identity = f"multi-source-review-{index}"
            turn = {"request_id": identity, "prompt": prompt + feedback}
            evidence["attempts"].append(turn)
            reply = model(turn["prompt"], identity)
            turn["response"] = reply
            try:
                proposal = candidate(reply["content"], originals)
                sha = hashlib.sha256(proposal.encode("utf-8")).hexdigest()
                if sha in executed:
                    raise ValueError("same_rejected_candidate")
                executed.add(sha)
                result = executor.run(proposal, "reviewed-multi", identity, TASK, baseline=baseline)
                executor.verify_receipt(result["proof"], result["evidence_sha256"], TASK)
            except ValueError as rejected:
                receipt = getattr(rejected, "test", {})
                turn["rejection"] = {"reason": str(rejected), "test": receipt}
                feedback = ("\nThis proposed change was discarded. The original files above are "
                            "still the baseline. Actual rejection: " + json.dumps(turn["rejection"]))
                continue
            turn["candidate"] = result
            evidence["verified"] = True
            break
    finally:
        (args.out / "multi-source-evidence.json").write_text(json.dumps(evidence, indent=2) + "\n")
    print(json.dumps({"verified": evidence["verified"], "attempts": len(evidence["attempts"])}), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--endpoint", required=True)
    parser.add_argument("--test-image", required=True)
    parser.add_argument("--isolated", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    run(parser.parse_args())
