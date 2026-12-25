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

from .isolated_test_runner import _isolated_git_env, _snapshot, SNAPSHOT_MAX_BYTES, SNAPSHOT_MAX_FILES

_HASH = re.compile(r"^[0-9a-f]{64}$")
_COMMIT = re.compile(r"^[0-9a-f]{40}$")
_SAFE_ID = re.compile(r"^[a-zA-Z0-9_.-]{8,100}$")
_ALLOWED_EXT = {".py", ".java", ".cpp", ".h", ".json", ".md"}
_NATIVE_SOURCE_EXT = _ALLOWED_EXT | {".rs", ".kt", ".kts", ".c", ".hpp", ".cc", ".js", ".ts", ".tsx", ".go", ".swift", ".cs", ".toml", ".xml", ".gradle", ".yaml", ".yml", ".html", ".css", ".sql", ".proto", ".sh", ".ps1", ".bat", ".txt"}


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


def _committed_source(root, commit, relative, *, max_bytes=200000):
    _,blob=_committed_entry(root,commit,relative)
    if int(_git(root,"cat-file","-s",blob))>max_bytes:
        raise ValueError("source_exceeds_model_context_budget" if max_bytes==200000 else "source_exceeds_reviewed_read_extent")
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


def _reviewed_paths(task, *, native_source=False):
    if "target_paths" not in task:
        return (task["target_path"],)
    paths = task["target_paths"]
    if ("target_path" in task or not isinstance(paths, (list, tuple)) or not 1 <= len(paths) <= (SNAPSHOT_MAX_FILES if native_source else 8)
            or not all(isinstance(p, str) for p in paths) or len(set(paths)) != len(paths)):
        raise ValueError("invalid_reviewed_source_scope")
    return tuple(paths)


def authored_needs_evidence_qualification(result):
    """The native candidate may still need independent host testing when the
    exact original authored assertions all passed native replay. Require the
    original source evidence rows and final mandatory replay, not a summary
    alone. Untested behavior may differ; no production qualification."""
    if not isinstance(result,dict) or result.get("state")!="objective-derived-isolated-repair-needs-evidence" or result.get("repairFromOriginalAuthoredEvidence") is not True:
        return False
    detail=result.get("detail");summary=result.get("originalAuthoredRepairEvidence");original=result.get("originalObjectiveEvidence")
    if not all(isinstance(v,dict) for v in (detail,summary,original)):return False
    count=summary.get("qualifiedOriginalAuthoredAssertions");unknown=detail.get("unresolvedDownstreamBehaviorChanges")
    if type(count) is not int or count<1 or type(unknown) is not int or unknown<1 or detail.get("explicitOrPreservationFailures")!=0 or detail.get("unexploredOriginalEntries")!=0 or detail.get("candidateFrozenBeforeFinalReplay") is not True or summary.get("candidateOriginalAuthoredAssertionsReplayed")!=count or summary.get("candidateOriginalAuthoredFailures")!=0 or summary.get("originalAuthoredEvidenceUsedForCandidateSelection") is not True or summary.get("independentHeldOutTestQualificationEstablished") is not False:return False
    source_rows=original.get("sourceEntries");replay=detail.get("prospectiveCases")
    if not isinstance(source_rows,list) or not isinstance(replay,list):return False
    original_assertions={};contradictions=0
    for entry in source_rows:
        if not isinstance(entry,dict) or not isinstance(entry.get("cases"),list):return False
        for row in entry["cases"]:
            if not isinstance(row,dict):return False
            evidence=row.get("repositoryAuthoredEvidence");assessment=row.get("repositoryAuthoredAssessment")
            if not isinstance(evidence,dict) or not isinstance(assessment,dict) or not isinstance(assessment.get("matched"),bool):continue
            expected=evidence.get("expected")
            if row.get("state")!="observed-completion" or not isinstance(expected,dict) or expected.get("kind")!="return-literal":continue
            if evidence.get("originalRepositoryAuthoredEvidence") is not True or evidence.get("independentOfCurrentNativeObjectiveGeneration") is not True or evidence.get("actualOriginalHostTestExecutedByNativeInference") is not False or "value" not in expected or not isinstance(row.get("id"),str) or row["id"] in original_assertions:return False
            original_assertions[row["id"]]=expected["value"];contradictions+=int(assessment["matched"] is False)
    if len(original_assertions)!=count or contradictions<1 or summary.get("originalAuthoredContradictions")!=contradictions:return False
    final={};observed_unknown=0
    for row in replay:
        if not isinstance(row,dict):return False
        if row.get("phase")!="final":continue
        if row.get("matched") is False and row.get("required") is False:observed_unknown+=1
        if row.get("originalRepositoryAuthoredExpectation") is not True:continue
        key=row.get("originalProbeId")
        if not isinstance(key,str) or key in final or key not in original_assertions or row.get("matched") is not True or row.get("required") is not True or "expected" not in row:return False
        if json.dumps(row["expected"],sort_keys=True)!=json.dumps(original_assertions[key],sort_keys=True):return False
        final[key]=True
    return len(final)==count and observed_unknown==unknown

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

    def _check_file(self, edit, *, forbid_tests, native_source=False):
        name = edit["path"]
        path = Path(name)
        if path.is_absolute() or ".." in path.parts or path.suffix not in (_NATIVE_SOURCE_EXT if native_source else _ALLOWED_EXT):
            raise ValueError("target_not_in_verified_source_allowlist")
        if not native_source and not (path.parts[0] in {"asterion_remote","android","scripts"}):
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
        if path.as_posix() != name or any(part in {"", ".", "..", ".git"} or ":" in part or "\\" in part or any(ord(c)<32 for c in part) for part in path.parts):
            raise ValueError("noncanonical_target_path")
        if not isinstance(edit["expected_sha256"], str) or not _HASH.fullmatch(edit["expected_sha256"]):
            raise ValueError("expected_sha256_required")
        if not isinstance(edit["replacement"], str) or not 1 <= len(edit["replacement"]) <= (SNAPSHOT_MAX_BYTES if native_source else 200000):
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
        if len(replacement)> (SNAPSHOT_MAX_BYTES if native_source else 800000):raise ValueError("replacement_source_extent_exceeded")
        return path, replacement, edit["expected_sha256"]

    def run(self, content: str, cycle_id: str, request_id: str, task: dict, *, baseline=None) -> dict:
        if not _SAFE_ID.fullmatch(request_id):
            raise ValueError("invalid_unique_turn_id")
        changes, next_work = self._check_candidate(content, task)
        return self._run_changes(changes,next_work,request_id,task,baseline=baseline)

    def run_native_source_candidate(self, result: dict | str | bytes, request_id: str, task: dict, *, baseline: str) -> dict:
        """Consume an exact native source proposal, not a model edit response.

        The trusted worker's separately reviewed task supplies the original
        repository revision, retained source manifest, allowed paths and
        independently configured sandbox. Native inference supplies none of
        those execution authorities. No production branch is promoted.
        """
        if not _SAFE_ID.fullmatch(request_id) or task.get("native_source_authorized") is not True:
            raise ValueError("reviewed_native_source_execution_required")
        if not isinstance(baseline,str) or not _COMMIT.fullmatch(baseline) or task.get("reviewed_snapshot_revision")!=baseline:
            raise ValueError("reviewed_native_source_revision_required")
        baseline=verified_commit(self.canonical,baseline)
        if isinstance(result,bytes):raw=result
        elif isinstance(result,str):raw=result.encode("utf-8")
        elif isinstance(result,dict):raw=json.dumps(result,sort_keys=True,ensure_ascii=False,separators=(",",":")).encode("utf-8")
        else:raise CandidateRejected("native_candidate_exact_result_bytes_required")
        result_digest=_sha(raw)
        if task.get("native_candidate_result_sha256")!=result_digest:
            raise CandidateRejected("native_candidate_result_not_bound_to_reviewed_host_task")
        if not isinstance(result,dict):
            try:result=json.loads(raw)
            except (UnicodeDecodeError,json.JSONDecodeError) as invalid:raise CandidateRejected("native_candidate_result_json_invalid") from invalid
        authored_needs_qualification=authored_needs_evidence_qualification(result)
        if not isinstance(result,dict) or result.get("schema")!="asterion.control.objective-source-repair/1" or (result.get("state")!="objective-derived-isolated-repair-proposed" and not authored_needs_qualification) or result.get("complete") is not True or result.get("publicationAuthorized") is not False or result.get("originalSnapshotModified") is not False or result.get("externalEffectsAuthorized") is not False:
            raise CandidateRejected("native_isolated_source_candidate_not_established")
        discovery=result.get("entryDiscovery")
        index_digest=task.get("native_source_index_digest")
        if not isinstance(discovery,dict) or discovery.get("ownerSuppliedEntryPoints") is not False or not isinstance(index_digest,str) or not _HASH.fullmatch(index_digest) or discovery.get("sourceIndexDigest")!=index_digest:
            raise CandidateRejected("native_original_source_index_mismatch")
        detail=result.get("detail")
        if not isinstance(detail,dict) or detail.get("explicitOrPreservationFailures")!=0 or (detail.get("unresolvedDownstreamBehaviorChanges")!=0 and not authored_needs_qualification):
            raise CandidateRejected("native_candidate_prospective_evidence_incomplete")
        if authored_needs_qualification and task.get("native_source_unknown_behavior_changes")!=detail["unresolvedDownstreamBehaviorChanges"]:
            raise CandidateRejected("native_authored_unknown_behavior_not_exactly_reviewed")
        candidate=result.get("candidate")
        if not isinstance(candidate,dict) or candidate.get("nativeAuthoredSource") is not True or candidate.get("publicationAuthorized") is not False or candidate.get("originalSnapshotModified") is not False or not (candidate.get("actualCallerRelinkExactProgramDigest") is True or candidate.get("actualCallerRelinkAlphaEquivalent") is True) or not _HASH.fullmatch(str(candidate.get("actualCallerRelinkedProgramDigest",""))):
            raise CandidateRejected("native_source_relink_not_established")
        manifest=task.get("source_manifest")
        if not isinstance(manifest,dict) or not manifest or len(manifest)>SNAPSHOT_MAX_FILES:
            raise ValueError("reviewed_native_source_manifest_required")
        if "target_paths" not in task:raise ValueError("reviewed_native_source_paths_required")
        approved=_reviewed_paths(task,native_source=True)
        total_original=0
        for name,digest in manifest.items():
            if not isinstance(name,str) or not isinstance(digest,str) or not _HASH.fullmatch(digest):
                raise ValueError("invalid_reviewed_native_source_manifest")
            path=Path(name)
            if path.is_absolute() or path.as_posix()!=name or not path.parts or any(part in {"",".","..",".git"} or ":" in part or "\\" in part for part in path.parts):
                raise ValueError("invalid_reviewed_native_source_path")
            actual=_committed_source(self.canonical,baseline,name,max_bytes=SNAPSHOT_MAX_BYTES)
            total_original+=len(actual)
            if total_original>SNAPSHOT_MAX_BYTES:raise ValueError("reviewed_native_source_extent_exceeded")
            if _sha(actual)!=digest:raise ValueError("reviewed_native_repository_source_changed")
        edits=candidate.get("sourceEdits")
        if edits is None:
            edits=[{"path":candidate.get("sourcePath"),"beforeSha256":candidate.get("beforeSha256"),"afterSha256":candidate.get("afterSha256"),"replacementSource":candidate.get("replacementSource")}]
        if not isinstance(edits,list) or not 1<=len(edits)<=len(approved):
            raise CandidateRejected("invalid_native_source_edit_count")
        changes={};total=0
        for edit in edits:
            if not isinstance(edit,dict) or not isinstance(edit.get("path"),str) or edit["path"] not in approved or manifest.get(edit["path"])!=edit.get("beforeSha256"):
                raise CandidateRejected("native_source_edit_outside_reviewed_manifest")
            path,data,expected=self._check_file({"path":edit["path"],"expected_sha256":edit.get("beforeSha256"),"replacement":edit.get("replacementSource")},forbid_tests=True,native_source=True)
            total+=len(data)
            if total>SNAPSHOT_MAX_BYTES or path in changes or not isinstance(edit.get("afterSha256"),str) or _sha(data)!=edit["afterSha256"]:
                raise CandidateRejected("native_source_replacement_digest_or_extent_mismatch")
            changes[path]=(data,expected)
        if {path.as_posix() for path in changes}!=set(approved):
            raise CandidateRejected("native_source_edit_scope_not_exactly_reviewed")
        proof={"native_source_result_sha256":result_digest,
               "native_source_index_digest":index_digest,
               "native_source_semantic_digest":candidate["actualCallerRelinkedProgramDigest"],
               "reviewed_native_source_manifest_sha256":_sha(json.dumps(manifest,sort_keys=True).encode("utf-8"))}
        if authored_needs_qualification:
            proof.update(native_source_authored_only_qualification=True,native_source_unknown_behavior_changes=detail["unresolvedDownstreamBehaviorChanges"])
        if self.sandbox_test is None:raise RuntimeError("independent_test_sandbox_not_verified")
        return self._run_changes(changes,"Evaluate the independent exact source candidate receipts before any further progression.",request_id,task,baseline=baseline,native_proof=proof)

    def _run_changes(self, changes, next_work, request_id, task, *, baseline=None, native_proof=None):
        candidate_dir = self.isolated / request_id
        if candidate_dir.exists() or candidate_dir.is_symlink():
            raise RuntimeError("candidate_worktree_exists_outcome_uncertain")
        baseline=verified_commit(self.canonical,baseline)
        modes={}
        for rel,(replacement,expected) in changes.items():
            name=rel.as_posix()
            modes[rel]=_committed_entry(self.canonical,baseline,name)[0]
            prior=_committed_source(self.canonical,baseline,name,max_bytes=SNAPSHOT_MAX_BYTES if native_proof is not None else 200000)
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
        if test.get("exit_code")==1 or test.get("qualificationFailed") is True:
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
        sources = [{"path": name, "file_sha256": _sha(_committed_source(candidate_dir, commit, name,max_bytes=SNAPSHOT_MAX_BYTES if native_proof is not None else 200000))}
                   for name in changed_paths]
        proof={
            "baseline":baseline,"candidate_commit":commit,
            "tested_tree":tree,"workspace":request_id,
            "test_receipt":test["receipt_sha256"],"runner_kind":test["runner_kind"],
            "production_promoted":False,
            **({"files": sources} if "target_paths" in task else sources[0])}
        if native_proof is not None:proof.update(native_proof)
        receipt=_sha(json.dumps(proof,sort_keys=True).encode("utf-8"))
        return {"candidate_commit":commit,"evidence_sha256":receipt,"proof":proof,
                "work_summary":"Isolated candidate "+commit[:12]+
                    " changed "+", ".join(changed_paths)+"; verified isolated tests; NOT installed",
                "next_work":next_work,"done":False,"acceptance_verified":False,
                "verification_level":"source_tested"}


    def verify_receipt(self, proof, evidence, task):
        native="native_source_result_sha256" in proof
        if native and (task.get("native_source_authorized") is not True or proof.get("native_source_index_digest")!=task.get("native_source_index_digest") or proof.get("baseline")!=task.get("reviewed_snapshot_revision") or proof.get("reviewed_native_source_manifest_sha256")!=_sha(json.dumps(task.get("source_manifest"),sort_keys=True).encode("utf-8")) or proof.get("native_source_result_sha256")!=task.get("native_candidate_result_sha256") or not _HASH.fullmatch(str(proof.get("native_source_result_sha256",""))) or not _HASH.fullmatch(str(proof.get("native_source_semantic_digest","")))):
            raise ValueError("native_candidate_receipt_scope_changed")
        if native and proof.get("native_source_authored_only_qualification") is True and (type(proof.get("native_source_unknown_behavior_changes")) is not int or proof["native_source_unknown_behavior_changes"]<1 or proof["native_source_unknown_behavior_changes"]!=task.get("native_source_unknown_behavior_changes")):
            raise ValueError("native_authored_unknown_behavior_receipt_scope_changed")
        approved = _reviewed_paths(task,native_source=native)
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
                any(_sha(_committed_source(path,commit,entry["path"],max_bytes=SNAPSHOT_MAX_BYTES if native else 200000))!=entry["file_sha256"]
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
