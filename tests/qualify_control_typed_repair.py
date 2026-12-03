"""Score the frozen typed-repair holdout through native inference and the isolated executor."""
from __future__ import annotations

import argparse
import json
from pathlib import Path
import subprocess
import textwrap

from asterion_remote.candidate_edit_session import CandidateEditSession
from asterion_remote.independent_dev_executor import CandidateExecutor, CandidateRejected, source_context, verified_commit
from asterion_remote.isolated_test_runner import IsolatedContainerTests
from asterion_remote.local_model_provider import LocalModelConfig, LocalModelProvider, RejectedNativeOutput
from scripts.control_ai_adaptation import file_hash
from scripts.control_ai_typed_repair_curriculum import HOLDOUT, _row


def _git(repository, *arguments):
    return subprocess.check_output(["git", "-C", str(repository), *arguments], stderr=subprocess.PIPE,
                                   timeout=60, text=True).strip()


def run_case(root, case, provider, image):
    family, goal, source, replacement, checks = case
    repository = root / family / "source"
    repository.mkdir(parents=True, exist_ok=False)
    task_path = f"scripts/{family}.py"
    test_path = f"tests/test_{family}.py"
    (repository / "scripts").mkdir()
    (repository / "tests").mkdir()
    (repository / task_path).write_text(source, encoding="utf-8", newline="\n")
    test = f"from scripts.{family} import *\n\ndef test_reviewed_behavior():\n" + textwrap.indent(checks, "    ") + "\n"
    (repository / test_path).write_text(test, encoding="utf-8", newline="\n")
    _git(repository, "init", "-q")
    _git(repository, "add", ".")
    _git(repository, "-c", "user.name=Control Qualification", "-c", "user.email=control-qualification@localhost.invalid",
         "commit", "-qm", "Seal reviewed holdout fixture")
    base = verified_commit(repository)
    tested = IsolatedContainerTests(image, {family: [test_path]})
    task = {"task_id": family, "target_paths": [task_path], "goal": goal}
    executor = CandidateExecutor(repository, repository.parent / "candidates", sandbox_test=tested)
    grounding = source_context(repository, task, baseline=base)
    original = tested(repository, family)
    if original["exit_code"] != 1:
        raise RuntimeError(f"holdout_baseline_does_not_fail:{family}")
    expected_hash = json.loads(grounding)["files"][0]["sha256"]
    reference = executor.run(json.dumps({"task_id": family, "next_work": "Independent positive reference.",
        "files": [{"path": task_path, "expected_sha256": expected_hash, "replacement": replacement}]}),
        "typed-repair-eval", "reference-verified", task, baseline=base)
    executor.verify_receipt(reference["proof"], reference["evidence_sha256"], task)
    result = {"family": family, "original": original, "reference": reference, "passed": False}
    prompt = _row(case)["messages"][-2]["content"]
    try:
        response = provider(prompt, f"typed-repair-{family}")
    except RejectedNativeOutput as error:
        result.update(rejection=str(error), provider_receipt=error.receipt, native_response_sha256=error.response_sha256)
    except (OSError, ValueError) as error:
        result.update(unassessed=type(error).__name__)
    else:
        result["native_response"] = response
        try:
            proposal = CandidateEditSession(task, grounding).prepare(response["content"])
            proof = executor.run(proposal, "typed-repair-eval", "native-proposal", task, baseline=base)
            executor.verify_receipt(proof["proof"], proof["evidence_sha256"], task)
            result.update(passed=True, isolated_proof=proof)
        except CandidateRejected as error:
            result.update(rejection=str(error), test=error.test, diagnostic=error.diagnostic)
        except ValueError as error:
            result.update(rejection=str(error))
    if verified_commit(repository) != base or _git(repository, "status", "--porcelain"):
        raise RuntimeError("held_out_input_changed")
    return result


def run(args):
    rows = [json.loads(line) for line in args.holdout.read_text(encoding="utf-8").splitlines()]
    if rows != [_row(case) for case in HOLDOUT]:
        raise ValueError("frozen_holdout_does_not_match_source")
    args.out.mkdir(parents=True, exist_ok=False)
    model = LocalModelProvider(LocalModelConfig(endpoint=args.endpoint, model=args.model,
        max_tokens=1024, timeout_s=150, temperature=0, native_edit_tools=True))
    results = []
    for case in HOLDOUT:
        result = run_case(args.scratch, case, model, args.image)
        results.append(result)
        path = args.out / (case[0] + ".json")
        path.write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    summary = {"holdout_sha256": file_hash(args.holdout), "fixtures": len(results),
               "isolated_repairs_passed": sum(row["passed"] for row in results),
               "unassessed": sum("unassessed" in row for row in results), "production_promoted": False}
    (args.out / "summary.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(summary), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--endpoint", required=True)
    parser.add_argument("--model", default="retained-olmo-3-7b-instruct")
    parser.add_argument("--holdout", type=Path, required=True)
    parser.add_argument("--image", required=True)
    parser.add_argument("--scratch", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    run(parser.parse_args())
