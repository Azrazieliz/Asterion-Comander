"""Fail-closed isolated source candidate executor for existing overnight cycles.

An independent local model may propose replacements within a reviewed file scope,
each bound to its original SHA. It cannot choose commands, credentials, branches, tests or
production promotion. All work happens in an isolated git worktree. Tests that
execute candidate code require an external configured sandbox; without one,
only static checks run and the candidate is explicitly NOT source-tested.
"""
from __future__ import annotations

import ast
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
from typing import Callable

from .isolated_test_runner import _isolated_git_env, _snapshot

_HASH = re.compile(r"^[0-9a-f]{64}$")
_COMMIT = re.compile(r"^[0-9a-f]{40}$")
_SAFE_ID = re.compile(r"^[a-zA-Z0-9_.-]{8,100}$")
_ALLOWED_EXT = {".py", ".java", ".cpp", ".h", ".json", ".md"}


def _sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def _git(root: Path, *args: str, timeout: int = 60) -> str:
    result = subprocess.run(["git", "-C", str(root), *args],
        stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
        errors="replace", timeout=timeout, check=False,
        env=_isolated_git_env())
    if result.returncode:
        raise RuntimeError("git_" + args[0] + "_failed: " + result.stderr[-400:])
    return result.stdout.strip()


def _candidate_git(root: Path, isolated: Path, *args: str, timeout: int) -> str:
    """Candidate worktrees share canonical Git config; never run its hooks."""
    with tempfile.TemporaryDirectory(prefix=".candidate-hooks-",dir=isolated) as empty_hooks:
        return _git(root,"-c","core.hooksPath="+Path(empty_hooks).as_posix(),*args,timeout=timeout)


def verified_commit(root, commit=None):
    commit=commit or _git(root,"rev-parse","HEAD")
    if not _COMMIT.fullmatch(commit) or _git(root,"cat-file","-t",commit)!="commit":
        raise RuntimeError("unverified_baseline_commit")
    return commit


def _committed_entry(root,commit,relative):
    value=_git(root,"ls-tree","-z",commit,"--",f":(literal){relative}")
    if value.count("\0")!=1 or not value.endswith("\0"):
        raise ValueError("source_not_safely_readable")
    metadata,separator,path=value[:-1].partition("\t")
    fields=metadata.split()
    if (not separator or path!=relative or len(fields)!=3 or fields[0] not in {"100644","100755"} or
        fields[1]!="blob" or not _COMMIT.fullmatch(fields[2])):
        raise ValueError("source_not_safely_readable")
    return fields[0],fields[2]


def _committed_source(root, commit, relative):
    _,blob=_committed_entry(root,commit,relative)
    if int(_git(root,"cat-file","-s",blob))>200000:
        raise ValueError("source_exceeds_model_context_budget")
    return subprocess.run(["git","-C",str(root),"cat-file","blob",blob],
        check=True,capture_output=True,timeout=30,env=_isolated_git_env()).stdout


def _stage_exact_source(root,relative,mode,data):
    # Worktree-specific attributes and autocrlf must not substitute a
    # transformed candidate for the exact bytes admitted before testing.
    staged=subprocess.run(["git","-C",str(root),"hash-object","-w","--no-filters","--stdin"],
        input=data,capture_output=True,check=True,timeout=30,env=_isolated_git_env()).stdout.decode("ascii").strip()
    if not _COMMIT.fullmatch(staged):raise RuntimeError("candidate_source_blob_unverified")
    _git(root,"update-index","--cacheinfo",mode,staged,relative)


class CandidateRejected(ValueError):
    def __init__(self,reason,test=None,diagnostic=None):
        super().__init__(reason)
        self.test=test or {}
        self.diagnostic=diagnostic


def _reviewed_paths(task):
    if "target_paths" not in task:
        return (task["target_path"],)
    paths = task["target_paths"]
    if ("target_path" in task or not isinstance(paths, (list, tuple)) or not 1 <= len(paths) <= 8
            or not all(isinstance(p, str) for p in paths) or len(set(paths)) != len(paths)):
        raise ValueError("invalid_reviewed_source_scope")
    return tuple(paths)


class CandidateExecutor:
    def __init__(self, canonical_root, isolated_root, *, sandbox_test=None):
        self.canonical = Path(canonical_root).resolve(strict=True)
        self.isolated = Path(isolated_root).resolve()
        if self.isolated == self.canonical or self.canonical in self.isolated.parents:
            raise ValueError("sandbox_must_be_outside_canonical_source")
        if not (self.canonical / ".git").exists():
            raise ValueError("canonical_repository_required")
        self.isolated.mkdir(parents=True, exist_ok=True)
        # sandbox_test(worktree, expected_test_id) -> {exit_code, receipt_sha256,
        # runner_kind}. This callback MUST execute untrusted candidate tests
        # in a real, separately authenticated/isolation-verified sandbox.
        # No sandbox: syntax/diff checks only; no functional certification.
        self.sandbox_test = sandbox_test

    def _check_candidate(self, content: str, task: dict):
        if not isinstance(content, str) or len(content) > 500000:
            raise ValueError("invalid_local_model_edit")
        try:
            edit = json.loads(content)
        except json.JSONDecodeError as exc:
            raise CandidateRejected("model_must_return_machine_readable_json") from exc
        multi = "target_paths" in task
        required = {"task_id", "next_work"} | ({"files"} if multi else {
            "target_path", "expected_sha256", "replacement"})
        if not isinstance(edit, dict) or set(edit) != required:
            raise CandidateRejected("model_candidate_schema_mismatch")
        if edit["task_id"] != task["task_id"]:
            raise ValueError("model_attempted_out_of_scope_edit")
        if not isinstance(edit["next_work"], str) or not 3 <= len(edit["next_work"]) <= 2000:
            raise ValueError("invalid_next_work")
        approved = _reviewed_paths(task)
        files = edit["files"] if multi else [
            {"path": edit["target_path"], "expected_sha256": edit["expected_sha256"],
             "replacement": edit["replacement"]}]
        if not isinstance(files, list) or not 1 <= len(files) <= len(approved):
            raise CandidateRejected("invalid_candidate_file_count")
        changes = {}
        for proposal in files:
            if not isinstance(proposal, dict) or set(proposal) != {"path", "expected_sha256", "replacement"}:
                raise CandidateRejected("model_candidate_file_schema_mismatch")
            name = proposal["path"]
            if not isinstance(name, str) or name not in approved:
                raise ValueError("model_attempted_out_of_scope_edit")
            path, data, expected = self._check_file(proposal, forbid_tests=multi)
            if path in changes:
                raise CandidateRejected("duplicate_candidate_path")
            changes[path] = (data, expected)
        return changes, edit["next_work"]

    def _check_file(self, edit, *, forbid_tests):
        name = edit["path"]
        path = Path(name)
        if path.is_absolute() or ".." in path.parts or path.suffix not in _ALLOWED_EXT:
            raise ValueError("target_not_in_verified_source_allowlist")
        if not (path.parts[0] in {"asterion_remote","android","scripts"}):
            raise ValueError("unapproved_source_root")
        # The candidate model must never rewrite the tests used to judge its
        # own edits, or production signing, deployment and runtime supervisors.
        protected=("scripts/control_ai_independent_dev.py",
                   "scripts/control_ai_candidate_acquisition.py",
                   "asterion_remote/independent_dev_executor.py",
                   "asterion_remote/candidate_edit_session.py",
                   "asterion_remote/specialist_portfolio.py",
                   "asterion_remote/isolated_test_runner.py")
        if path.as_posix() in protected or (forbid_tests and any(
                part in {"tests", "test", "androidTest"} for part in path.parts)):
            raise ValueError("privileged_development_infrastructure_locked")
        if path.as_posix() != name:
            raise ValueError("noncanonical_target_path")
        if not isinstance(edit["expected_sha256"], str) or not _HASH.fullmatch(edit["expected_sha256"]):
            raise ValueError("expected_sha256_required")
        if not isinstance(edit["replacement"], str) or not 1 <= len(edit["replacement"]) <= 200000:
            raise ValueError("invalid_replacement_size")
        replacement = edit["replacement"].encode("utf-8")
        try:
            if path.suffix==".py":
                ast.parse(edit["replacement"],filename=str(path))
            elif path.suffix==".json":
                json.loads(edit["replacement"])
        except (SyntaxError,json.JSONDecodeError) as invalid:
            # Give the next reasoning turn the real parser location and reason.
            # Do not echo candidate source or mark a static rejection as a test.
            line = invalid.lineno
            column = invalid.offset if isinstance(invalid, SyntaxError) else invalid.colno
            message = " ".join(str(invalid.msg).split())[:400]
            diagnostic = f"{path.as_posix()}:{line or 0}:{column or 0}: {message}"
            raise CandidateRejected("candidate_source_syntax_failed", diagnostic=diagnostic) from invalid
        return path, replacement, edit["expected_sha256"]

    def run(self, content: str, cycle_id: str, request_id: str, task: dict, *, baseline=None) -> dict:
        if not _SAFE_ID.fullmatch(request_id):
            raise ValueError("invalid_unique_turn_id")
        changes, next_work = self._check_candidate(content, task)
        candidate_dir = self.isolated / request_id
        if candidate_dir.exists() or candidate_dir.is_symlink():
            raise RuntimeError("candidate_worktree_exists_outcome_uncertain")
        baseline=verified_commit(self.canonical,baseline)
        modes={}
        for rel,(replacement,expected) in changes.items():
            name=rel.as_posix()
            modes[rel]=_committed_entry(self.canonical,baseline,name)[0]
            prior=_committed_source(self.canonical,baseline,name)
            if _sha(prior)!=expected:raise ValueError("candidate_outdated_source_sha")
            if prior==replacement:raise CandidateRejected("candidate_has_no_changes")
        # Checkout filters belong to the canonical Git configuration and
        # are not part of reviewed source or sandbox authorization. Populate
        # the detached index only, then use the same verified blob
        # materializer as the actual independent test runner.
        _candidate_git(self.canonical,self.isolated,"worktree","add","--detach","--no-checkout",
                       str(candidate_dir),baseline,timeout=90)
        _candidate_git(candidate_dir,self.isolated,"-c","core.sparseCheckout=false",
                       "-c","core.sparseCheckoutCone=false","read-tree","--reset",baseline,timeout=60)
        baseline_tree=_git(self.canonical,"rev-parse",baseline+"^{tree}")
        if _snapshot(candidate_dir,candidate_dir)!=baseline_tree:
            raise RuntimeError("candidate_baseline_tree_not_bound")
        for rel in changes:
            target=candidate_dir/rel
            if target.is_symlink() or not target.is_file() or candidate_dir not in target.resolve().parents:
                raise ValueError("candidate_target_missing_or_unsafe")
        for rel,(replacement,_) in changes.items():
            (candidate_dir/rel).write_bytes(replacement)
            _stage_exact_source(candidate_dir,rel.as_posix(),modes[rel],replacement)
        changed_paths=sorted(rel.as_posix() for rel in changes)
        formatting = subprocess.run(
            ["git","-C",str(candidate_dir),"diff","--cached","--no-ext-diff","--no-textconv","--check"],
            capture_output=True,text=True,errors="replace",timeout=60,check=False,
            env=_isolated_git_env())
        if formatting.returncode == 2 and formatting.stdout.strip():
            raise CandidateRejected("candidate_formatting_failed",diagnostic=formatting.stdout[-1000:])
        if formatting.returncode:
            raise RuntimeError("candidate_git_diff_check_failed:"+formatting.stderr[-400:])
        if self.sandbox_test is None:
            raise RuntimeError("independent_test_sandbox_not_verified")
        queued_tree=_git(candidate_dir,"write-tree")
        test = self.sandbox_test(candidate_dir,task["task_id"])
        if (not isinstance(test,dict) or type(test.get("exit_code")) is not int or
            not _HASH.fullmatch(str(test.get("receipt_sha256",""))) or
            test.get("runner_kind") not in {"isolated_container","isolated_vm"}):
            raise RuntimeError("candidate_functional_tests_not_verified")
        if (_git(candidate_dir,"write-tree")!=queued_tree or
                test.get("tree_sha")!=queued_tree):
            raise RuntimeError("candidate_test_tree_not_bound_to_staged_source")
        if test.get("exit_code")==1:
            raise CandidateRejected("candidate_functional_tests_failed",test)
        if test.get("exit_code")!=0:
            raise RuntimeError("candidate_test_runner_did_not_complete")
        # Seal precisely the tested tree without the worktree refresh or
        # host signing side effects of porcelain commit. Updating only the
        # already-detached HEAD never promotes the canonical branch.
        if _git(candidate_dir,"rev-parse","HEAD")!=baseline:
            raise RuntimeError("candidate_head_changed_during_test")
        commit=_candidate_git(candidate_dir,self.isolated,"-c","user.name=Asterion Control Candidate",
                       "-c","user.email=control-candidate@localhost.invalid","-c","commit.gpgSign=false",
                       "commit-tree",queued_tree,"-p",baseline,"-m","AI candidate: "+task["task_id"],timeout=70)
        verified_commit(candidate_dir,commit)
        tree=_git(candidate_dir,"rev-parse",commit+"^{tree}")
        if tree!=queued_tree:
            raise RuntimeError("candidate_commit_differs_from_tested_tree")
        _candidate_git(candidate_dir,self.isolated,"update-ref","--no-deref","HEAD",commit,baseline,timeout=30)
        if _git(candidate_dir,"rev-parse","HEAD")!=commit:
            raise RuntimeError("candidate_commit_not_preserved")
        sources = [{"path": name, "file_sha256": _sha(_committed_source(candidate_dir, commit, name))}
                   for name in changed_paths]
        proof={
            "baseline":baseline,"candidate_commit":commit,
            "tested_tree":tree,"workspace":request_id,
            "test_receipt":test["receipt_sha256"],"runner_kind":test["runner_kind"],
            "production_promoted":False,
            **({"files": sources} if "target_paths" in task else sources[0])}
        receipt=_sha(json.dumps(proof,sort_keys=True).encode("utf-8"))
        return {"candidate_commit":commit,"evidence_sha256":receipt,"proof":proof,
                "work_summary":"Isolated candidate "+commit[:12]+
                    " changed "+", ".join(changed_paths)+"; verified isolated tests; NOT installed",
                "next_work":next_work,"done":False,"acceptance_verified":False,
                "verification_level":"source_tested"}


    def verify_receipt(self, proof, evidence, task):
        approved = _reviewed_paths(task)
        files = proof.get("files") if "target_paths" in task else [
            {"path": proof.get("path"), "file_sha256": proof.get("file_sha256")}]
        if (not isinstance(files, list) or not 1 <= len(files) <= len(approved) or
                any(not isinstance(entry, dict) or set(entry) != {"path", "file_sha256"} or
                    entry["path"] not in approved or not _HASH.fullmatch(str(entry["file_sha256"]))
                    for entry in files)):
            raise ValueError("invalid_candidate_evidence_files")
        paths = [entry["path"] for entry in files]
        if paths != sorted(set(paths)):
            raise ValueError("invalid_candidate_evidence_files")
        if (_sha(json.dumps(proof,sort_keys=True).encode("utf-8"))!=evidence or
                not _SAFE_ID.fullmatch(proof["workspace"]) or
                not _HASH.fullmatch(proof["test_receipt"]) or
                proof["runner_kind"] not in {"isolated_container","isolated_vm"} or
                proof.get("production_promoted") is not False):
            raise ValueError("invalid_candidate_evidence")
        path=(self.isolated/proof["workspace"]).resolve(strict=True)
        if path.parent!=self.isolated:
            raise ValueError("candidate_worktree_outside_evidence_scope")
        commit=verified_commit(path,proof["candidate_commit"])
        if (_git(path,"rev-parse","HEAD")!=commit or
            _git(path,"rev-parse",commit+"^1")!=proof["baseline"] or
            _git(path,"rev-parse",commit+"^{tree}")!=proof["tested_tree"] or
                _git(path,"diff-tree","--no-commit-id","--name-only","-r","-z",commit).removesuffix("\0").split("\0")!=paths or
                any(_sha(_committed_source(path,commit,entry["path"]))!=entry["file_sha256"]
                    for entry in files)):
            raise ValueError("candidate_evidence_no_longer_matches_commit")


def source_context(canonical_root, task, *, max_chars=20000, baseline=None) -> str:
    """Ground model work in the exact reviewed sources."""
    root = Path(canonical_root).resolve(strict=True)
    baseline=verified_commit(root,baseline)
    sources=[]
    for relative in _reviewed_paths(task):
        data=_committed_source(root,baseline,relative)
        sources.append({"file":relative,"sha256":_sha(data),"source":data.decode("utf-8")})
    if sum(len(item["source"]) for item in sources) > max_chars:
        raise ValueError("source_exceeds_model_context_budget")
    return json.dumps({"task_id": task["task_id"], "goal": task["goal"],"baseline":baseline,
        **({"files": sources} if "target_paths" in task else sources[0])}, ensure_ascii=False)
