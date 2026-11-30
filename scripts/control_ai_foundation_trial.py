"""Compare native coding foundations on reviewed Git changes and isolated regression tests."""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tempfile
import time

from asterion_remote.independent_dev_executor import CandidateExecutor, source_context, verified_commit
from asterion_remote.isolated_test_runner import IsolatedContainerTests
from asterion_remote.local_model_provider import LocalModelConfig, LocalModelProvider
from scripts.control_ai_multi_source_study import TASK as PROVENANCE, TESTS as PROVENANCE_TESTS


SYMBOLS = {
    "task_id": "repository_symbol_navigation",
    "target_paths": ["asterion_remote/repository_context.py", "scripts/control_ai_repository_catalog.py"],
    "goal": ("Implement exact repository-wide symbol lookup across the reviewed source files. Add "
             "RepositoryContext.find_symbol(name, limit=20). Accept a Python-style identifier, including "
             "Unicode, and integer limits 1 through 100. Return a list of {name,path,line,blob,commit} "
             "ordered by path and declaration line, using only catalog entries in the source category. "
             "Reuse the existing symbol extractor and preserve path, revision and blob identity. "
             "Add a mutually exclusive --find-symbol NAME option to the existing catalog CLI that prints "
             "an object with project, commit, and matches. Keep existing CLI/read behavior."),
}

CASES = {
    PROVENANCE["task_id"]: (PROVENANCE, PROVENANCE_TESTS, ((119, 138), (12, 21))),
    SYMBOLS["task_id"]: (SYMBOLS, ["tests/test_control_foundation_symbol.py",
                                  "tests/test_control_ai_repository_context.py"], ((27, 102), (1, 34))),
}


def line_schema(files):
    fields = {
        "file": {"type": "integer", "enum": list(range(len(files)))},
        "first_line": {"type": "integer", "minimum": 1},
        "last_line": {"type": "integer", "minimum": 1},
        "new_lines": {"type": "array", "maxItems": 90, "items": {"type": "string"}},
    }
    edit = {"type": "object", "additionalProperties": False, "required": list(fields), "properties": fields}
    edits = {"type": "array", "minItems": 1, "maxItems": 12, "items": edit}
    return {"type": "json_schema", "schema": {
        "type": "object", "additionalProperties": False, "required": ["edits"],
        "properties": {"edits": edits},
    }}


def line_proposal(reply, task, files, windows):
    fenced = re.fullmatch(r"\s*```(?:json)?\s+([\s\S]+?)\s*```\s*", reply)
    if fenced:
        reply = fenced[1]
    value = json.loads(reply)
    if (not isinstance(value, dict) or set(value) != {"edits"} or
            not isinstance(value["edits"], list) or not 1 <= len(value["edits"]) <= 12):
        raise ValueError("expected_bounded_line_edit_object")
    revisions = {}
    for edit in value["edits"]:
        if not isinstance(edit, dict) or set(edit) != {"file", "first_line", "last_line", "new_lines"}:
            raise ValueError("invalid_line_edit_record")
        file, first, last, new = (edit[key] for key in ("file", "first_line", "last_line", "new_lines"))
        if type(file) is not int or not 0 <= file < len(files):
            raise ValueError("line_edit_file_outside_reviewed_scope")
        exposed_first, exposed_last = windows[file]
        if type(first) is not int or type(last) is not int or not exposed_first <= first <= last <= exposed_last:
            raise ValueError("line_edit_outside_original_excerpt")
        if (not isinstance(new, list) or len(new) > 90 or
                any(not isinstance(line, str) or "\r" in line or "\n" in line or "\x00" in line for line in new)):
            raise ValueError("invalid_source_lines")
        revisions.setdefault(file, []).append((first, last, new))
    replacements = []
    for file, edits in sorted(revisions.items()):
        original = files[file]
        lines = original["source"].splitlines(keepends=True)
        next_line = len(lines) + 1
        for first, last, new in sorted(edits, key=lambda row: row[0], reverse=True):
            if last >= next_line:
                raise ValueError("line_edits_overlap_or_extend_past_end")
            next_line = first
            original_ending = lines[last - 1]
            separator = "\r\n" if lines[first - 1].endswith("\r\n") else "\n"
            replacement = [line + separator for line in new]
            if replacement and not original_ending.endswith("\n"):
                replacement[-1] = new[-1]
            lines[first-1:last] = replacement
        updated = "".join(lines)
        if updated != original["source"]:
            replacements.append({"path": original["file"], "expected_sha256": original["sha256"],
                                 "replacement": updated})
    if not replacements:
        raise ValueError("empty_replacement")
    return json.dumps({"task_id": task["task_id"], "files": replacements,
                       "next_work": "Review the independent test receipt."})


def _diff(text, allowed):
    """Accept one literal diff and let Git check its hunks against the reviewed preimages."""
    text = text.strip("\r\n")
    fenced = re.fullmatch(r"```(?:diff|patch)?\r?\n([\s\S]+?)\r?\n```", text)
    if fenced:
        text = fenced.group(1)
    if not text.startswith("diff --git ") or len(text.encode("utf-8")) > 30000 or "\x00" in text:
        raise ValueError("expected_single_bounded_unified_diff")
    changed = set()
    for block in re.split(r"(?m)^diff --git ", text)[1:]:
        lines = block.split("\n")
        match = re.fullmatch(r"a/([A-Za-z0-9_./-]+) b/([A-Za-z0-9_./-]+)", lines[0])
        if not match or match[1] != match[2] or match[1] not in allowed or match[1] in changed:
            raise ValueError("diff_path_outside_reviewed_scope")
        path = match[1]
        changed.add(path)
        body = lines[1:]
        if body and re.fullmatch(r"index [0-9a-f]+\.\.[0-9a-f]+(?: 100644)?", body[0]):
            body = body[1:]
        if body[:2] != ["--- a/" + path, "+++ b/" + path] or not any(s.startswith("@@ ") for s in body[2:]):
            raise ValueError("diff_must_edit_existing_reviewed_source")
        if any(not s.startswith(("@@ ", " ", "+", "-", "\\")) for s in body[2:] if s):
            raise ValueError("unexpected_diff_metadata")
    if not changed:
        raise ValueError("empty_patch")
    return text + "\n"


def proposal(reply, task, files):
    originals = {row["file"]: row for row in files}
    diff = _diff(reply, originals)
    with tempfile.TemporaryDirectory(prefix="control-reviewed-diff-") as scratch:
        root = Path(scratch)
        for path, original in originals.items():
            destination = root / path
            destination.parent.mkdir(parents=True, exist_ok=True)
            destination.write_bytes(original["source"].encode("utf-8"))
        data = diff.encode("utf-8")
        report = subprocess.run(
            ["git", "apply", "--numstat", "-z", "--recount", "-"],
            cwd=root, input=data, capture_output=True, timeout=20,
        )
        if report.returncode:
            raise ValueError("malformed_diff: " + report.stderr.decode("utf-8", errors="replace")[-600:])
        paths = [field.split(b"\t", 2)[-1].decode("utf-8")
                 for field in report.stdout.rstrip(b"\0").split(b"\0")]
        if not paths or len(set(paths)) != len(paths) or any(path not in originals for path in paths):
            raise ValueError("parsed_diff_outside_reviewed_scope")
        result = subprocess.run(
            ["git", "apply", "--recount", "--whitespace=error-all", "-"],
            cwd=root, input=data, capture_output=True, timeout=20,
        )
        if result.returncode:
            raise ValueError("patch_rejected: " + result.stderr.decode("utf-8", errors="replace")[-600:])
        replacements = []
        for path, original in originals.items():
            updated = (root / path).read_bytes().decode("utf-8")
            if updated != original["source"]:
                replacements.append({"path": path, "expected_sha256": original["sha256"], "replacement": updated})
    if not replacements:
        raise ValueError("empty_replacement")
    return json.dumps({"task_id": task["task_id"], "files": replacements,
                       "next_work": "Review the independent test receipt."})


def run_case(args, baseline, model, task, tests, windows):
    repo = Path.cwd()
    task_id = task["task_id"]
    runner = IsolatedContainerTests(args.test_image, {task_id: tests})
    baseline_result = runner(repo, task_id)
    record = {"baseline": baseline, "task": task_id, "baseline_test": baseline_result,
              "transport": args.edit_format, "output_tokens": args.output_tokens,
              "attempts": [], "verified": False}
    destination = args.out / (task_id + ".json")
    try:
        baseline_error = {"android_source_set_provenance": "source_set_sha256",
                          "repository_symbol_navigation": "find_symbol"}[task_id]
        if baseline_result["exit_code"] != 1 or baseline_error not in baseline_result["output_tail"]:
            raise RuntimeError("reviewed_defect_not_reproduced")
        executor = CandidateExecutor(repo, args.isolated, sandbox_test=runner)
        files = json.loads(source_context(repo, task, baseline=baseline))["files"]
        records = []
        for index, (source, (first, last)) in enumerate(zip(files, windows)):
            original = source["source"].splitlines(keepends=True)
            excerpt = "".join(original[first - 1:last])
            if args.edit_format != "diff":
                numbered = "".join(f"{line:04d} | {original[line-1]}" for line in range(first, min(last, len(original)) + 1))
                records.append(f"File {index} is {source['file']}\n{numbered}")
            else:
                records.append(f"{source['file']} starting at original line {first}\n{excerpt}")
        if args.edit_format == "diff":
            instructions = ("Return a unified diff starting with 'diff --git a/... b/...'. "
                            "Use the exact paths, include correct context lines and leave unlisted files untouched.")
        else:
            instructions = ("Return one JSON object with an edits array. Each edit has file (the numbered file), "
                            "first_line and last_line (inclusive original line numbers), and new_lines (an array "
                            "of exact new source lines, with indentation and without line numbers or line endings). "
                            "To insert new code by an existing line, include that existing source line in new_lines. "
                            "Leave every line outside those intervals unchanged. Do not overlap edits.")
        prompt = (
            task["goal"] + "\n\n" + instructions + " "
            "The user authorizes edits to the two named files only. Preserve existing behavior. "
            "Changes must use existing imports where suitable. The snapshot module already imports "
            "json and hashlib. "
            "Use the original trusted source to make the actual change.\n\n"
            + "\n\n".join(records)
        )
        tried = set()
        feedback = ""
        schema = line_schema(files) if args.edit_format == "constrained-lines" else None
        if args.prior_case is not None and task_id == PROVENANCE["task_id"]:
            prior = json.loads(args.prior_case.read_text(encoding="utf-8"))
            proposal_text = proposal(prior["verified_patch"], task, files)
            replay_request = "foundation-provenance-legacy-replay"
            record["replayed_prior_candidate"] = {"request_id": replay_request,
                "first_gate_candidate": prior["attempts"][-1]["candidate"]["proof"],
                "raw_patch": prior["verified_patch"]}
            try:
                executor.run(proposal_text, "foundation-evaluation", replay_request, task, baseline=baseline)
            except ValueError as failure:
                test = getattr(failure, "test", {})
                if test.get("exit_code") != 1 or "test_legacy_asset_does_not_add_an_absent_digest" not in test["output_tail"]:
                    raise RuntimeError("expected_legacy_regression_not_reproduced") from failure
                record["replayed_prior_candidate"]["legacy_test"] = test
                feedback = ("\n\nThe prior candidate was discarded. Its original-case evidence passed, "
                            "but the additional independent check failed. The Android asset includes a null "
                            "source_set_sha256 key when the legacy snapshot omits it. Preserve its previous "
                            "shape for legacy snapshots. Actual isolated test receipt: "
                            + json.dumps(test, ensure_ascii=False))
                tried.add(hashlib.sha256(proposal_text.encode()).hexdigest())
            else:
                raise RuntimeError("reviewed_legacy_failure_not_detected")
        for attempt in range(1, args.attempts + 1):
            request = "foundation-" + task_id.replace("_", "-") + f"-{attempt}"
            row = {"request_id": request, "prompt": prompt + feedback}
            record["attempts"].append(row)
            started = time.monotonic()
            try:
                raw = model(row["prompt"], request, response_format=schema)
            except (TimeoutError, OSError, ValueError) as error:
                row["inference_error"] = str(error)
                row["elapsed_s"] = round(time.monotonic() - started, 3)
                break
            row["elapsed_s"] = round(time.monotonic() - started, 3)
            row["response"] = raw
            try:
                answer = (proposal(raw["content"], task, files) if args.edit_format == "diff" else
                          line_proposal(raw["content"], task, files, windows))
                sha = hashlib.sha256(answer.encode()).hexdigest()
                if sha in tried:
                    raise ValueError("duplicate_rejected_proposal")
                tried.add(sha)
                candidate = executor.run(answer, "foundation-evaluation", request, task, baseline=baseline)
                executor.verify_receipt(candidate["proof"], candidate["evidence_sha256"], task)
            except ValueError as error:
                row["rejection"] = {"reason": str(error), "test": getattr(error, "test", {})}
                feedback = ("\n\nThe previous edit was discarded. Start from the original files above. "
                            "Actual prior rejection: " + json.dumps(row["rejection"], ensure_ascii=False))
            else:
                row["candidate"] = candidate
                record["verified"] = True
                record["verified_patch"] = raw["content"]
                break
    finally:
        temporary = destination.with_suffix(".pending")
        temporary.write_text(json.dumps(record, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        temporary.replace(destination)
    print(task_id, record["verified"], flush=True)


def run(args):
    args.out.mkdir(parents=True, exist_ok=True)
    baseline = verified_commit(Path.cwd())
    model = LocalModelProvider(LocalModelConfig(endpoint=args.endpoint, model="reviewed-foundation",
                                                 temperature=0.1, max_tokens=args.output_tokens, timeout_s=480))
    for case in args.case or tuple(CASES):
        run_case(args, baseline, model, *CASES[case])


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--endpoint", required=True)
    parser.add_argument("--test-image", required=True)
    parser.add_argument("--isolated", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--case", action="append", choices=CASES)
    parser.add_argument("--attempts", type=int, choices=(1, 2, 3), default=2)
    parser.add_argument("--output-tokens", type=int, default=832)
    parser.add_argument("--prior-case", type=Path)
    parser.add_argument("--edit-format", choices=("diff", "lines", "constrained-lines"), default="diff")
    run(parser.parse_args())
