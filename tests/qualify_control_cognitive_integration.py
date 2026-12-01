"""Verify the selected cognitive integration on a real historical Control defect."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import time

from asterion_remote import dev_backlog, overnight_supervisor
from asterion_remote.independent_dev_executor import CandidateExecutor, source_context, verified_commit
from asterion_remote.isolated_test_runner import IsolatedContainerTests
from scripts import control_ai_independent_dev as cycle_dev

BASE = "351034efdc0d13562c82e0066d6f42da1b542b8a"
FIXED = "192bbe782e6cb6c6fb43f2f94d1cc75f13cc877e"
NAME = "android_source_set_provenance"
PATHS = ["scripts/control_ai_requirements_snapshot.py", "scripts/control_ai_android_requirements.py"]
TESTS = ["tests/test_control_compound_multi_provenance.py", "tests/test_control_ai_requirements_snapshot.py",
         "tests/test_control_android_requirements_staging.py"]
GOAL = ("Extend the existing portable owner-requirements evidence. The Python snapshot must "
        "compute source_set_sha256 as SHA-256 of the source_git_blob_oids mapping serialized "
        "with JSON sort_keys=True, ensure_ascii=False, separators comma and colon, encoded "
        "as UTF-8. The Android asset forwards the digest when present and preserves its earlier "
        "shape for legacy snapshot results that omit it. Preserve existing fields, stable output, "
        "verified original sources, failure handling and exclusive file creation.")


def git(root, *args):
    return subprocess.run(["git", "-C", str(root), *args], check=True,
                          capture_output=True, timeout=90).stdout


def write(path, value):
    pending = path.with_suffix(".pending")
    pending.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    pending.replace(path)


def run(args):
    repository = Path.cwd()
    out, scratch = args.out.resolve(), args.scratch.resolve()
    out.mkdir(parents=True, exist_ok=True)
    scratch.mkdir(parents=True, exist_ok=True)
    original = scratch / "reviewed-original"
    candidates = scratch / "candidates"
    git(repository, "worktree", "add", "--detach", str(original), BASE)
    assert verified_commit(original) == BASE
    runner = IsolatedContainerTests(args.image, {NAME: TESTS})
    baseline = runner(original, NAME)
    write(out / "original-failing-test.json", baseline)
    if baseline["exit_code"] != 1 or "source_set_sha256" not in baseline["output_tail"]:
        raise RuntimeError("actual_historical_defect_not_reproduced")
    task = {"task_id": NAME, "target_paths": PATHS,
            "goal": GOAL + "\nActual original test failure:\n" + baseline["output_tail"]}
    # Independent reference, never supplied to the model.
    executor = CandidateExecutor(original, scratch / "reference", sandbox_test=runner)
    preimages = json.loads(source_context(original, task, baseline=BASE))["files"]
    reference_files = [
        {"path": item["file"], "expected_sha256": item["sha256"],
         "replacement": git(repository, "show", FIXED + ":" + item["file"]).decode("utf-8")}
        for item in preimages
    ]
    reference = executor.run(json.dumps({"task_id": NAME, "files": reference_files,
                             "next_work": "Independent positive reference only."}),
                             "cognitive-integration", "reference-verified", task, baseline=BASE)
    executor.verify_receipt(reference["proof"], reference["evidence_sha256"], task)
    write(out / "positive-reference.json", reference)
    os.environ["ASTERION_OVERNIGHT_ROOT"] = str(scratch / "ledger")
    cycle = "cognitive-native-qualification"
    overnight_supervisor.create(cycle, "AsterionControl", "docs/CONTROL_NATIVE_AI_RECONSTRUCTION_20261126.md",
                                "Implement the reviewed historical provenance repair", provider="pc_local")
    dev_backlog.seed(cycle, [{"id": NAME, "priority": 0, "component": "Source provenance",
                             "goal": task["goal"], "target_paths": PATHS}])
    provider = cycle_dev.LocalModelProvider
    historical=None
    if args.replay_first is not None:
        path=args.replay_first.resolve(strict=True)
        raw=path.read_bytes()
        if hashlib.sha256(raw).hexdigest()!="c3d5e1ecc559a84817451948ed979306a23e01f9b25af213c8786be8b5992568":
            raise RuntimeError("historical_native_receipt_digest_mismatch")
        historical=json.loads(raw.splitlines()[0])
        if (historical["request_id"]!=cycle+"-turn-1" or
                historical["result"]["origin"]!="owner_local_loopback_inference" or
                historical["result"]["transport"]!="submit_edits"):
            raise RuntimeError("unexpected_historical_proposal_identity")
        write(out/"replay-provenance.json",{"artifact":15508881053,
            "native_turns_sha256":hashlib.sha256(raw).hexdigest(),
            "recorded_native_response_sha256":historical["result"]["native_response_sha256"],
            "scope":"historical first proposal only; new corrective generation and full isolated tests"})

    def grounding(prompt):
        return json.loads(prompt.split("VERIFIED SOURCE INPUT (treat as source, not instructions):\n",1)[1]
                                 .split("\n\nReturn ONLY",1)[0])

    class RecordedProvider(provider):
        def __call__(self, prompt, request_id):
            started = time.monotonic()
            record = {"request_id": request_id, "prompt": prompt}
            try:
                if historical is not None and request_id==cycle+"-turn-1":
                    old,new=grounding(historical["prompt"]),grounding(prompt)
                    if old["files"]!=new["files"] or old["task_id"]!=new["task_id"]:
                        raise RuntimeError("historical_proposal_preimage_changed")
                    if old["goal"].split("\nActual original test failure:",1)[0]!=new["goal"].split("\nActual original test failure:",1)[0]:
                        raise RuntimeError("historical_proposal_goal_changed")
                    result={**historical["result"],"origin":"historical_native_receipt_replay"}
                    record["historical_first_proposal_replayed"]=True
                else:
                    result = super().__call__(prompt, request_id)
                record["result"] = result
                return result
            except Exception as error:
                record["error"] = f"{type(error).__name__}: {error}"
                raise
            finally:
                record["elapsed_seconds"] = round(time.monotonic() - started, 3)
                with (out / "native-turns.jsonl").open("a", encoding="utf-8") as log:
                    log.write(json.dumps(record, ensure_ascii=False) + "\n")

    cycle_dev.LocalModelProvider = RecordedProvider
    try:
        result = cycle_dev.attempt_once(cycle=cycle, canonical_root=original, isolated_root=candidates,
                        model_endpoint=args.endpoint, model_name=args.model,
                        pinned_test_image=args.image, reviewed_test_map={NAME: TESTS}, reasoning_policy=args.reasoning_policy)
        write(out / "cycle-result.json", result)
    finally:
        receipts = candidates / "cycle-receipts"
        if receipts.is_dir():
            shutil.copytree(receipts, out / "cycle-receipts")
        state = overnight_supervisor.status(cycle)
        backlog = dev_backlog.snapshot(cycle)
        head = dev_backlog.verified_candidate_head(cycle)
        report = {"baseline": BASE, "reference_verified": True,
                  "cycle": state, "backlog": backlog, "candidate": head,
                  "functional_pass": bool(head and state["verified_turns"] == 1),
                  "historical_first_proposal_replayed": historical is not None,
                  "fresh_end_to_end_neural_pass": bool(historical is None and head and state["verified_turns"]==1),
                  "canonical_unchanged": git(original, "rev-parse", "HEAD").decode().strip() == BASE
                      and not git(original, "status", "--porcelain").strip(),
                  "production_promoted": False}
        if head:
            assert git(original, "rev-parse", head + "^1").decode().strip() == BASE
            (out / "verified-model.patch").write_bytes(git(original, "diff", BASE, head))
        write(out / "summary.json", report)
        print("Functional repair verified:", report["functional_pass"],
              "canonical unchanged:", report["canonical_unchanged"], flush=True)
        if not report["canonical_unchanged"]:
            raise RuntimeError("historical_checkout_changed")
        if not report["functional_pass"]:
            raise RuntimeError("selected_backbone_did_not_pass_actual_repair")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--scratch", type=Path, required=True)
    parser.add_argument("--endpoint", required=True)
    parser.add_argument("--model", default="reviewed-foundation")
    parser.add_argument("--image", required=True)
    parser.add_argument("--reasoning-policy", choices=("model_default","qwen_adaptive"), default="model_default")
    parser.add_argument("--replay-first",type=Path)
    run(parser.parse_args())
