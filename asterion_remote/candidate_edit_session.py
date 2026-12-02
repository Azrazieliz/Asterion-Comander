"""Stateful scoped edits for the existing verified Cycle executor.

A failed candidate is an observation, never a successful task or a new trusted
Git baseline. Retain its exact tested staged bytes as temporary reasoning
context, then reconstruct every subsequent candidate against the immutable
reviewed parent. Only CandidateExecutor may certify the complete result.
"""
from __future__ import annotations

import json
import re
import subprocess

from .independent_dev_executor import CandidateRejected, _reviewed_paths, _git, _sha


def _unique_json(text):
    def pairs(items):
        result = {}
        for key, value in items:
            if key in result:
                raise CandidateRejected("duplicate_edit_json_key")
            result[key] = value
        return result
    try:
        return json.loads(text, object_pairs_hook=pairs)
    except json.JSONDecodeError as error:
        raise CandidateRejected("model_must_return_machine_readable_json",
                                diagnostic=f"JSON:{error.lineno}:{error.colno}: {error.msg}") from error


def _diagnostic_progress(value):
    """Validate a runner's optional, non-authoritative comparison hint."""
    if (not isinstance(value, dict) or set(value) != {"suite_sha256", "passed", "failed"} or
            not isinstance(value["suite_sha256"], str) or
            not re.fullmatch(r"[a-f0-9]{64}", value["suite_sha256"]) or
            type(value["passed"]) is not int or type(value["failed"]) is not int or
            value["passed"] < 0 or value["failed"] < 1 or
            value["passed"] + value["failed"] > 100000):
        return None
    return dict(value)


def _worse_comparable_progress(previous, current):
    return (previous is not None and current is not None and
            previous["suite_sha256"] == current["suite_sha256"] and
            previous["passed"] + previous["failed"] == current["passed"] + current["failed"] and
            current["passed"] < previous["passed"])


class CandidateEditSession:
    """One in-flight task; no model-supplied paths outside its reviewed scope."""

    def __init__(self, task, grounding):
        self.task = dict(task)
        doc = json.loads(grounding)
        rows = doc["files"] if "target_paths" in task else [doc]
        self.original = {row["file"]: (row["sha256"], row["source"]) for row in rows}
        if (set(self.original) != set(_reviewed_paths(task)) or
                len(rows) != len(self.original) or
                any(_sha(source.encode("utf-8")) != digest for digest, source in self.original.values())):
            raise ValueError("invalid_candidate_session_preimage")
        self.current = {path: source for path, (_, source) in self.original.items()}
        self.retained = None
        self.retained_failed_nodes = []
        self.last_retention_decision = None

    def context(self):
        rows = []
        for path, (digest, original) in self.original.items():
            current = self.current[path]
            rows.append({"file": path, "sha256": digest, "source": current,
                         "current_sha256": _sha(current.encode("utf-8")),
                         "changed_from_reviewed_parent": current != original})
        return json.dumps({"task_id": self.task["task_id"], "goal": self.task["goal"],
                           "source_state": "failed_isolated_candidate" if self.retained else "reviewed_parent",
                           "failed_candidate_receipt": self.retained,
                           **({"files": rows} if "target_paths" in self.task else rows[0])},
                          ensure_ascii=False, separators=(",", ":"))

    def prepare(self, response):
        """Translate exact anchors to the existing full-replacement contract.

        All anchors refer to the current source, not a mutable live checkout.
        The existing full-file protocol remains supported for legacy callers;
        a legacy full-file response is still a complete candidate against the
        reviewed parent, not an implicit incremental edit.
        """
        if not isinstance(response, str) or not 1 <= len(response) <= 500000:
            raise CandidateRejected("invalid_local_model_edit")
        match = re.fullmatch(r"\s*\x60\x60\x60(?:json)?\s+([\s\S]+?)\s*\x60\x60\x60\s*", response)
        value = _unique_json(match[1] if match else response)
        if not isinstance(value, dict):
            raise CandidateRejected("model_candidate_schema_mismatch")
        if "edits" not in value:
            # Do not weaken existing full-replacement scope or SHA validation.
            return json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(",", ":"))
        if set(value) != {"task_id", "edits", "next_work"}:
            raise CandidateRejected("invalid_scoped_edit_schema")
        if value["task_id"] != self.task["task_id"]:
            raise ValueError("model_attempted_out_of_scope_edit")
        edits = value["edits"]
        if not isinstance(edits, list) or not 1 <= len(edits) <= 16:
            raise CandidateRejected("invalid_scoped_edit_count")
        changes = {}
        for edit in edits:
            if not isinstance(edit, dict) or set(edit) != {"path", "before", "after"}:
                raise CandidateRejected("invalid_scoped_edit_fields")
            path, before, after = edit["path"], edit["before"], edit["after"]
            if not isinstance(path, str) or path not in self.current:
                raise ValueError("model_attempted_out_of_scope_edit")
            if (not isinstance(before, str) or not isinstance(after, str) or not before or
                    before == after or len(before) > 40000 or len(after) > 40000 or
                    "\0" in before or "\0" in after):
                raise CandidateRejected("invalid_scoped_edit_text")
            source = self.current[path]
            start = source.find(before)
            if start < 0:
                raise CandidateRejected("original_anchor_not_found", diagnostic=path)
            if source.find(before, start + 1) != -1:
                raise CandidateRejected("original_anchor_ambiguous", diagnostic=path)
            changes.setdefault(path, []).append((start, start + len(before), after))
        updated = dict(self.current)
        for path, spans in changes.items():
            source = updated[path]
            boundary = len(source)
            for start, end, after in sorted(spans, key=lambda span: span[0], reverse=True):
                if end > boundary:
                    raise CandidateRejected("overlapping_source_anchors", diagnostic=path)
                source = source[:start] + after + source[end:]
                boundary = start
            updated[path] = source
        if updated == self.current:
            raise CandidateRejected("candidate_has_no_changes")
        files = [{"path": path, "expected_sha256": digest, "replacement": updated[path]}
                 for path, (digest, original) in sorted(self.original.items())
                 if updated[path] != original]
        if not files:
            raise CandidateRejected("candidate_reverts_all_changes")
        result = {"task_id": self.task["task_id"], "next_work": value["next_work"]}
        if "target_paths" in self.task:
            result["files"] = files
        else:
            result.update(files[0])
            result["target_path"] = result.pop("path")
        return json.dumps(result, sort_keys=True, ensure_ascii=False, separators=(",", ":"))

    def retain_failed(self, executor, attempt, baseline, test):
        """Use only the exact independently tested, still-staged tree.

        Older runners lacking a staged tree identity cannot supply continuation
        state. No commit, acceptance, new permission or receipt is synthesized.
        """
        self.last_retention_decision = None
        digest, tree = test.get("receipt_sha256"), test.get("tree_sha")
        if (test.get("exit_code") != 1 or
                test.get("runner_kind") not in {"isolated_container", "isolated_vm"} or
                not isinstance(digest, str) or not re.fullmatch(r"[a-f0-9]{64}", digest) or
                not isinstance(tree, str) or not re.fullmatch(r"[a-f0-9]{40}", tree)):
            return False
        if not re.fullmatch(r"[a-zA-Z0-9_.-]{8,100}", attempt):
            raise RuntimeError("invalid_candidate_continuation_workspace")
        worktree = executor.isolated / attempt
        if worktree.is_symlink() or worktree.resolve(strict=True).parent != executor.isolated:
            raise RuntimeError("unsafe_candidate_continuation_workspace")
        if (_git(worktree, "rev-parse", "HEAD") != baseline or
                _git(worktree, "write-tree") != tree):
            raise RuntimeError("failed_candidate_no_longer_matches_tested_tree")
        changed = _git(worktree, "diff", "--cached", "--name-only", "-z").removesuffix("\0").split("\0")
        if not changed or not set(changed) <= set(self.original):
            raise RuntimeError("failed_candidate_outside_reviewed_scope")
        source = {path: original for path, (_, original) in self.original.items()}
        for path in changed:
            data = subprocess.run(["git", "-C", str(worktree), "show", ":" + path],
                                  check=True, capture_output=True, timeout=30).stdout
            if len(data) > 200000:
                raise RuntimeError("failed_candidate_context_size_exceeded")
            source[path] = data.decode("utf-8")
        progress = _diagnostic_progress(test.get("diagnostic_progress"))
        prior = _diagnostic_progress(self.retained.get("diagnostic_progress")) if self.retained else None
        if _worse_comparable_progress(prior, progress):
            # The newly rejected tree is still recorded and verified; it
            # just cannot displace the stronger temporary reasoning state.
            self.last_retention_decision = "earlier_candidate_higher_diagnostic_pass_count"
            return False
        self.current = source
        self.retained = {"workspace": attempt, "tested_tree": tree, "test_receipt": digest,
                         "source_sha256": {path: _sha(text.encode("utf-8"))
                                           for path, text in source.items() if path in changed},
                         "functional_tests_passed": False, "production_promoted": False}
        if progress is not None:
            self.retained["diagnostic_progress"] = progress
            self.retained["test_output_tail"] = str(test.get("output_tail", ""))[-1000:]
        nodes = test.get("failed_test_nodes")
        self.retained_failed_nodes = nodes[:8] if isinstance(nodes, list) else []
        self.last_retention_decision = "latest_tested_candidate_retained"
        return True
