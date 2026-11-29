"""Fail-closed isolated source candidate executor for existing overnight cycles.

An independent local model may propose a replacement within exactly one reviewed
file. It cannot choose paths, commands, credentials, branches, tests or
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
from typing import Callable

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
        env={**os.environ, "GIT_TERMINAL_PROMPT": "0"})
    if result.returncode:
        raise RuntimeError("git_" + args[0] + "_failed: " + result.stderr[-400:])
    return result.stdout.strip()


def verified_commit(root, commit=None):
    commit=commit or _git(root,"rev-parse","HEAD")
    if not _COMMIT.fullmatch(commit) or _git(root,"cat-file","-t",commit)!="commit":
        raise RuntimeError("unverified_baseline_commit")
    return commit


def _committed_source(root, commit, relative):
    entry=_git(root,"ls-tree",commit,"--",relative)
    if not entry.startswith(("100644 blob ","100755 blob ")) or "\n" in entry:
        raise ValueError("source_not_safely_readable")
    reference=commit+":"+relative
    if int(_git(root,"cat-file","-s",reference))>200000:
        raise ValueError("source_exceeds_model_context_budget")
    return subprocess.run(["git","-C",str(root),"cat-file","blob",reference],
        check=True,capture_output=True,timeout=30).stdout


class CandidateRejected(ValueError):
    def __init__(self,reason,test=None,diagnostic=None):
        super().__init__(reason)
        self.test=test or {}
        self.diagnostic=diagnostic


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

    def _check_candidate(self, content: str, task: dict, *, region_baseline=None) -> tuple[Path, bytes, str, str]:
        if not isinstance(content, str) or len(content) > 500000:
            raise ValueError("invalid_local_model_edit")
        try:
            edit = json.loads(content)
        except json.JSONDecodeError as exc:
            raise CandidateRejected("model_must_return_machine_readable_json") from exc
        fields=({"task_id","target_path","expected_sha256","replacement","next_work"}
                if region_baseline is None else {"before","after","next_work"})
        if not isinstance(edit, dict) or set(edit) != fields:
            raise CandidateRejected("model_candidate_schema_mismatch")
        if region_baseline is None and (
                edit["task_id"] != task["task_id"] or edit["target_path"] != task["target_path"]):
            raise ValueError("model_attempted_out_of_scope_edit")
        if not isinstance(edit["next_work"], str) or not 3 <= len(edit["next_work"]) <= 2000:
            raise CandidateRejected("invalid_next_work")
        path = Path(task["target_path"])
        if path.is_absolute() or ".." in path.parts or path.suffix not in _ALLOWED_EXT:
            raise ValueError("target_not_in_verified_source_allowlist")
        if not (path.parts[0] in {"asterion_remote","android","scripts"}):
            raise ValueError("unapproved_source_root")
        # The candidate model must never rewrite the tests used to judge its
        # own edits, or production signing, deployment and runtime supervisors.
        protected=("scripts/control_ai_independent_dev.py",
                   "scripts/control_ai_candidate_acquisition.py",
                   "asterion_remote/independent_dev_executor.py",
                   "asterion_remote/isolated_test_runner.py")
        if path.as_posix() in protected:
            raise ValueError("privileged_development_infrastructure_locked")
        if path.as_posix() != task["target_path"]:
            raise ValueError("noncanonical_target_path")
        if region_baseline is None:
            expected_sha=edit["expected_sha256"]
            source=edit["replacement"]
            if not isinstance(expected_sha,str) or not _HASH.fullmatch(expected_sha):
                raise ValueError("expected_sha256_required")
        else:
            before,after=edit["before"],edit["after"]
            if (not isinstance(before,str) or not 1<=len(before)<=20000 or
                    not isinstance(after,str) or len(after)>20000):
                raise CandidateRejected("candidate_source_region_size_invalid")
            prior=_committed_source(self.canonical,region_baseline,path.as_posix())
            exact=prior.decode("utf-8")
            start=exact.find(before)
            if start<0:
                raise CandidateRejected("candidate_source_region_not_found")
            if exact.find(before,start+1)>=0:
                raise CandidateRejected("candidate_source_region_ambiguous")
            source=exact[:start]+after+exact[start+len(before):]
            expected_sha=_sha(prior)
        if not isinstance(source,str) or not 1<=len(source)<=200000:
            raise ValueError("invalid_replacement_size")
        try:
            replacement=source.encode("utf-8")
            if path.suffix==".py":
                ast.parse(source,filename=str(path))
            elif path.suffix==".json":
                json.loads(source)
        except (SyntaxError,json.JSONDecodeError) as invalid:
            raise CandidateRejected("candidate_source_syntax_failed",
                diagnostic={"line":invalid.lineno,
                            "column":getattr(invalid,"offset",getattr(invalid,"colno",None))}) from invalid
        except UnicodeEncodeError as invalid:
            raise CandidateRejected("candidate_source_not_valid_utf8") from invalid
        if len(replacement)>200000:
            raise CandidateRejected("candidate_source_exceeds_byte_budget")
        return path,replacement,expected_sha,edit["next_work"]

    def run(self, content: str, cycle_id: str, request_id: str, task: dict, *, baseline=None,
            source_region=False) -> dict:
        if not _SAFE_ID.fullmatch(request_id):
            raise ValueError("invalid_unique_turn_id")
        exact_baseline=baseline is not None or source_region
        baseline=verified_commit(self.canonical,baseline)
        rel,replacement,expected_sha,next_work=self._check_candidate(
            content,task,region_baseline=baseline if source_region else None)
        candidate_dir = self.isolated / request_id
        if candidate_dir.exists():
            raise RuntimeError("candidate_worktree_exists_outcome_uncertain")
        _git(self.canonical,"worktree","add","--detach",
             str(candidate_dir),baseline,timeout=90)
        target=candidate_dir / rel
        if target.is_symlink() or not target.is_file() or candidate_dir not in target.resolve().parents:
            raise ValueError("candidate_target_missing_or_unsafe")
        prior=_committed_source(self.canonical,baseline,rel.as_posix()) if exact_baseline else target.read_bytes()
        if _sha(prior)!=expected_sha:
            raise ValueError("candidate_outdated_source_sha")
        if prior==replacement:
            raise CandidateRejected("candidate_has_no_changes")
        target.write_bytes(replacement)
        _git(candidate_dir,"add","--",rel.as_posix())
        _git(candidate_dir,"diff","--cached","--check")
        if self.sandbox_test is None:
            raise RuntimeError("independent_test_sandbox_not_verified")
        test = self.sandbox_test(candidate_dir,task["task_id"])
        if (not isinstance(test,dict) or
            not _HASH.fullmatch(str(test.get("receipt_sha256",""))) or
            test.get("runner_kind") not in {"isolated_container","isolated_vm"}):
            raise RuntimeError("candidate_functional_tests_not_verified")
        if test.get("exit_code")==1:
            raise CandidateRejected("candidate_functional_tests_failed",test)
        if test.get("exit_code")!=0:
            raise RuntimeError("candidate_test_runner_did_not_complete")
        _git(candidate_dir,"-c","user.name=Asterion Control Candidate",
             "-c","user.email=control-candidate@localhost.invalid",
             "commit","-m","AI candidate: "+task["task_id"],timeout=70)
        commit=_git(candidate_dir,"rev-parse","HEAD")
        verified_commit(candidate_dir,commit)
        tree=_git(candidate_dir,"rev-parse",commit+"^{tree}")
        if test.get("tree_sha",tree)!=tree:
            raise RuntimeError("candidate_commit_differs_from_tested_tree")
        proof={
            "baseline":baseline,"candidate_commit":commit,
            "path":rel.as_posix(),"file_sha256":_sha(_committed_source(candidate_dir,commit,rel.as_posix())),
            "tested_tree":tree,"workspace":request_id,
            "test_receipt":test["receipt_sha256"],"runner_kind":test["runner_kind"],
            "production_promoted":False}
        receipt=_sha(json.dumps(proof,sort_keys=True).encode("utf-8"))
        return {"candidate_commit":commit,"evidence_sha256":receipt,"proof":proof,
                "work_summary":"Isolated candidate "+commit[:12]+
                    " changed "+rel.as_posix()+"; verified isolated tests; NOT installed",
                "next_work":next_work,"done":False,"acceptance_verified":False,
                "verification_level":"source_tested"}


    def verify_receipt(self, proof, evidence, task):
        if (_sha(json.dumps(proof,sort_keys=True).encode("utf-8"))!=evidence or
                proof.get("path")!=task["target_path"] or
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
            _git(path,"diff-tree","--no-commit-id","--name-only","-r",commit)!=proof["path"] or
            _sha(_committed_source(path,commit,proof["path"]))!=proof["file_sha256"]):
            raise ValueError("candidate_evidence_no_longer_matches_commit")


def source_context(canonical_root, task, *, max_chars=20000,baseline=None) -> str:
    """Ground model work in exactly the task-owned source; no broad credential reads."""
    root=Path(canonical_root).resolve(strict=True)
    if baseline is not None:
        data=_committed_source(root,verified_commit(root,baseline),task["target_path"])
    else:
        path=root / task["target_path"]
        if (path.is_symlink() or not path.is_file() or root not in path.resolve().parents
                or path.stat().st_size>200000):
            raise ValueError("source_not_safely_readable")
        data=path.read_bytes()
    source=data.decode("utf-8")
    if len(source)>max_chars:
        raise ValueError("source_exceeds_model_context_budget")
    return json.dumps({"task_id":task["task_id"],
        "goal":task["goal"],"file":task["target_path"],
        "sha256":_sha(data),"source":source},ensure_ascii=False)
