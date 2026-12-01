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

    def correction_focus(self, observation):
        """Prefer exact traceback source paths, otherwise the sole unedited file.

        This selects active context, not write permission or a claim that the
        selected file is the cause. Every other original remains retrievable.
        """
        if self.retained is None or "target_paths" not in self.task:
            return None
        found = [path for path in self.current
                 if re.search(r"(?<![\w/.-])" + re.escape(path) + r":\d+", observation)]
        if len(found) == 1:
            return found
        untouched = [path for path, (_, original) in self.original.items()
                     if self.current[path] == original]
        return untouched if not found and len(untouched) == 1 else None

    def current_pages(self, paths):
        if (not isinstance(paths, list) or not 1 <= len(paths) <= 4 or
                not all(isinstance(path, str) and path in self.current for path in paths) or
                len(set(paths)) != len(paths)):
            raise ValueError("unapproved_candidate_source_read")
        return [{"file": path, "source": self.current[path],
                 "current_sha256": _sha(self.current[path].encode("utf-8"))} for path in paths]

    def context(self, focus=None):
        if focus is not None and (not focus or not set(focus) <= set(self.current)):
            raise ValueError("invalid_candidate_context_focus")
        rows = []
        for path, (digest, original) in self.original.items():
            current = self.current[path]
            rows.append({"file": path, "sha256": digest,
                         **({"source": current} if focus is None or path in focus else
                            {"source_omitted": True, "readable_by": "read_candidate_sources"}),
                         "current_sha256": _sha(current.encode("utf-8")),
                         "changed_from_reviewed_parent": current != original})
        return json.dumps({"task_id": self.task["task_id"], "goal": self.task["goal"],
                           "source_state": "failed_isolated_candidate" if self.retained else "reviewed_parent",
                           "failed_candidate_receipt": self.retained,
                           **({"files": rows} if "target_paths" in self.task else rows[0])},
                          ensure_ascii=False, separators=(",", ":"))

    def prepare(self, response, *, visible=None):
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
            if visible is not None:
                raise CandidateRejected("focused_edit_requires_exact_anchor")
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
            if visible is not None and path not in visible:
                raise CandidateRejected("candidate_source_not_visible", diagnostic=path)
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
        self.current = source
        self.retained = {"workspace": attempt, "tested_tree": tree, "test_receipt": digest,
                         "source_sha256": {path: _sha(text.encode("utf-8"))
                                           for path, text in source.items() if path in changed},
                         "functional_tests_passed": False, "production_promoted": False}
        return True
