"""Owner-reviewed Nexus repair lifecycle on the existing trusted Control worker.

A Nexus report and an Android-exported source candidate grant no execution or
publication authority. A local operator approves exact package/profile bytes,
then uses the existing pinned offline test runners. A separately reviewed
CAS updates only a named local development branch, never a checkout, installed
app, remote, signer, or production deployment. Durable intent allows a crash
between the ref transaction and receipt retention to be reconciled.
"""
from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import sqlite3

from .independent_dev_executor import (
    CandidateExecutor, CandidateRejected, _candidate_git, _committed_source,
    _git, _sha, verified_commit,
)
from .isolated_test_runner import (
    IsolatedContainerTests, IsolatedGradleBuilds, IsolatedRustBuilds,
    SNAPSHOT_MAX_BYTES,
)

_SHA = re.compile(r"[0-9a-f]{64}")
_COMMIT = re.compile(r"[0-9a-f]{40}")
_SCHEMA = "asterion.control.nexus-repair-package/1"
_OBSERVATION = "asterion.control.nexus-repair-observation/1"
_ID_KEYS = ("profile", "reportId", "authorizationId", "jobId", "resultDigest", "candidateDigest")
_PHASES = {"qualification-failed": 1, "qualified": 1, "activated": 2, "rolled-back": 3}


def canonical(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"), allow_nan=False).encode("utf-8")


def pin(value):
    return _sha(canonical(value))


def identity(package):
    return {k: package[k] for k in _ID_KEYS}


def ledger_path():
    return Path(os.environ.get("ASTERION_NEXUS_IMPROVEMENT_OBSERVATIONS_PATH",
        str(Path(os.getenv("LOCALAPPDATA", str(Path.home()))) / "AsterionControl" /
            "observations" / "nexus-improvement.sqlite3"))).expanduser().resolve()


def _read_known_json(path, expected):
    if not isinstance(expected, str) or not _SHA.fullmatch(expected):
        raise ValueError("reviewed_file_sha256_required")
    raw = Path(path).read_bytes()
    if _sha(raw) != expected:
        raise ValueError("reviewed_file_bytes_changed")
    def unique(rows):
        value = {}
        for key, item in rows:
            if key in value:
                raise ValueError("duplicate_approval_or_package_field")
            value[key] = item
        return value
    return json.loads(raw, object_pairs_hook=unique)


def _path(name):
    if not isinstance(name, str):
        raise ValueError("invalid_candidate_path")
    p = PurePosixPath(name)
    if p.as_posix() != name or p.is_absolute() or not p.parts or any(
        part in {".", ".."} or part.casefold() == ".git" or ":" in part or "\\" in part or
        any(ord(c) < 32 for c in part) for part in p.parts
    ):
        raise ValueError("invalid_candidate_path")
    return p


def _check_package(package):
    if package.get("schema") != _SCHEMA or package.get("executionAuthorized") is not False or package.get("publicationAuthorized") is not False:
        raise ValueError("unapproved_nexus_candidate_package")
    for key in ("reportId", "resultDigest", "candidateDigest", "sourceSnapshotDigest"):
        if not isinstance(package.get(key), str) or not _SHA.fullmatch(package[key]):
            raise ValueError("invalid_exact_candidate_identity")
    if not _COMMIT.fullmatch(str(package.get("repositoryRevision", ""))):
        raise ValueError("exact_git_baseline_required")
    for key in ("profile", "authorizationId", "jobId", "repositoryId", "project"):
        if not isinstance(package.get(key), str) or not package[key].strip():
            raise ValueError("missing_exact_candidate_scope")
    a = package.get("artifact")
    if not isinstance(a, dict) or a.get("schema") != "asterion.control.editable-repository-source-candidate/1" or a.get("candidateDigest") != package["candidateDigest"] or a.get("reviewedTaskId") != package["jobId"] or a.get("reviewedResultDigest") != package["resultDigest"]:
        raise ValueError("wrong_reviewed_source_candidate")
    for key in ("hostExecutionAuthorized", "externalHostExecutionAuthorized", "publicationAuthorized", "originalSnapshotModified"):
        if a.get(key) is not False:
            raise ValueError("candidate_cannot_grant_authority")
    if not isinstance(a.get("originalSourceManifest"), dict) or not a["originalSourceManifest"] or not isinstance(a.get("sourceEdits"), list) or not a["sourceEdits"]:
        raise ValueError("complete_source_candidate_required")
    return a


def _safe_branch(ref):
    # Explicit, local branch only; a candidate cannot name its own target.
    if not isinstance(ref, str) or not ref.startswith("refs/heads/") or ref.count("/") < 2:
        raise ValueError("owner_reviewed_local_branch_required")
    if any(c in ref for c in "\\ ~^:?*[\x00") or ".." in ref or "@{" in ref:
        raise ValueError("invalid_branch")
    return ref


def _checked_out(root, branch):
    # Ref-level integration must never silently change a checked-out worktree.
    return ("branch " + branch) in _git(root, "worktree", "list", "--porcelain").splitlines()


def _branch_tip(root, branch):
    return verified_commit(root, _git(root, "rev-parse", "--verify", branch))


def _test_result(value, root, *, expected, witness):
    if not isinstance(value, dict) or value.get("runner_kind") not in {"isolated_container", "isolated_vm"} or not _SHA.fullmatch(str(value.get("receipt_sha256", ""))) or value.get("tree_sha") != _git(root, "write-tree"):
        raise ValueError("test_receipt_not_bound_to_exact_tree")
    code = value.get("exit_code")
    if type(code) is not int:
        raise ValueError("unverified_test_exit_code")
    found = witness in str(value.get("output_tail", "")) or witness in str(value.get("test_output_tail", ""))
    evidence = {"tree": value["tree_sha"], "exitCode": code, "testReceipt": value["receipt_sha256"],
                "runner": value["runner_kind"], "witness": witness}
    if code != expected or not found:
        raise CandidateRejected("reviewed_behavior_expectation_not_met", {**evidence, "expectedExitCode": expected,
                                                                            "witnessObserved": found})
    return evidence


def _runner(spec, task_id):
    # Configuration originates only from the locally reviewed approval file.
    # No shell string, test name or image is read from model-generated source.
    kind = spec["kind"]
    args = spec.get("resources", {})
    image = spec["image"]
    if kind == "python":
        return IsolatedContainerTests(image, {task_id: spec["tests"]}, **args)
    config = spec["config"]
    if config.get("candidate_sha256"):
        raise ValueError("baseline_and_candidate_must_use_same_reviewed_suite")
    if kind == "gradle":
        if not any(t.endswith("UnitTest") or t.endswith(":test") for t in config["tasks"]):
            raise ValueError("actual_behavior_test_tasks_required")
        return IsolatedGradleBuilds(image, {task_id: config}, **args)
    if kind == "rust":
        return IsolatedRustBuilds(image, {task_id: config}, **args)
    raise ValueError("unsupported_independent_runner")


class NexusImprovementGate:
    def __init__(self, repository, isolated, *, db_path=None, runner_factory=_runner):
        self.executor = CandidateExecutor(repository, isolated)
        self.repository = self.executor.canonical
        self.isolated = self.executor.isolated
        self.path = Path(db_path or ledger_path()).resolve()
        for root in (self.repository, self.isolated):
            if self.path == root or root in self.path.parents:
                raise ValueError("repair_ledger_must_be_private_and_outside_source")
        self.path.parent.mkdir(parents=True, exist_ok=True)
        self.runner_factory = runner_factory
        with self.connect() as db:
            db.execute("CREATE TABLE IF NOT EXISTS repair (id TEXT PRIMARY KEY, phase TEXT NOT NULL, body BLOB NOT NULL)")
            db.execute("CREATE TABLE IF NOT EXISTS observed (id TEXT PRIMARY KEY, sequence INTEGER NOT NULL, receipt TEXT NOT NULL, body BLOB NOT NULL)")
            db.execute("""CREATE TABLE IF NOT EXISTS observation_history(id TEXT NOT NULL, sequence INTEGER NOT NULL,
                receipt TEXT NOT NULL, body BLOB NOT NULL, PRIMARY KEY(id, sequence)) WITHOUT ROWID""")
            # Old deployments retained only the newest phase. Preserve that
            # actual evidence without inventing phases already overwritten.
            db.execute("INSERT OR IGNORE INTO observation_history SELECT id,sequence,receipt,body FROM observed")

    def connect(self):
        db = sqlite3.connect(self.path, timeout=30)
        db.execute("PRAGMA synchronous=FULL")
        return db

    @staticmethod
    def _row(db, key):
        row = db.execute("SELECT phase,body FROM repair WHERE id=?", (key,)).fetchone()
        return (row[0], json.loads(row[1])) if row else (None, None)

    @staticmethod
    def _save(db, key, phase, data):
        db.execute("INSERT INTO repair VALUES(?,?,?) ON CONFLICT(id) DO UPDATE SET phase=excluded.phase,body=excluded.body",
                   (key, phase, canonical(data)))

    @staticmethod
    def _observe(db, key, phase, data):
        common = {
            "schema": _OBSERVATION, **data["identity"], "phase": phase,
            "sequence": _PHASES[phase], "approvalDigest": data["approvalDigest"],
            "packageDigest": data["packageDigest"], "sourceSnapshotDigest": data["sourceSnapshotDigest"],
            "repositoryId": data["repositoryId"], "baselineCommit": data["baseline"], "branch": data["branch"],
            "sourceModified": phase == "activated", "behaviorQualified": phase != "qualification-failed",
            "publicationAuthorized": False, "installed": False,
        }
        if phase == "qualification-failed":
            observation = {**common, "schema":"asterion.control.nexus-repair-failure/1",
                            "failedStage":data["failedStage"],"failedTest":data["failedTest"]}
        else:
            observation = {**common,"candidateCommit": data["candidate"], "candidateTree": data["tree"],
                "targetBaseline": data["targetBaseline"], "regressionBaseline": data["regressionBaseline"],
                "targetCandidate": data["targetCandidate"], "regressionCandidate": data["regressionCandidate"]}
        receipt = pin(observation)
        sequence = _PHASES[phase]
        raw = canonical(observation)
        previous = db.execute("SELECT receipt,body FROM observation_history WHERE id=? AND sequence=?", (key, sequence)).fetchone()
        if previous is not None and previous != (receipt, raw):
            raise ValueError("conflicting_exact_repair_phase")
        db.execute("INSERT OR IGNORE INTO observation_history VALUES(?,?,?,?)", (key, sequence, receipt, raw))
        db.execute("INSERT INTO observed VALUES(?,?,?,?) ON CONFLICT(id) DO UPDATE SET sequence=excluded.sequence,receipt=excluded.receipt,body=excluded.body WHERE excluded.sequence > observed.sequence",
                   (key, sequence, receipt, raw))
        return {"observation": observation, "receiptSha256": receipt}

    def qualify(self, package, approval, *, package_sha, approval_sha):
        a = _check_package(package)
        if approval.get("schema") != "asterion.control.owner-reviewed-nexus-repair/1" or approval.get("packageSha256") != package_sha:
            raise ValueError("exact_local_approval_for_package_required")
        # Host approval binds repository identity and exact baseline, not just
        # an editable path string from a native source proposal.
        baseline = verified_commit(self.repository, package["repositoryRevision"])
        if approval.get("repositoryId") != package["repositoryId"] or approval.get("baselineCommit") != baseline:
            raise ValueError("approved_repository_identity_changed")
        branch = _safe_branch(approval.get("branch"))
        if _branch_tip(self.repository, branch) != baseline:
            raise ValueError("reviewed_local_branch_advanced")
        data = {"identity": identity(package), "approvalDigest": approval_sha,
                "packageDigest": package_sha, "sourceSnapshotDigest": package["sourceSnapshotDigest"],
                "repositoryId": package["repositoryId"], "baseline": baseline, "branch": branch}
        key = pin(data["identity"])
        task_id = "nexus-repair"
        manifest = a["originalSourceManifest"]
        for name, digest in manifest.items():
            _path(name)
            if not isinstance(digest, str) or not _SHA.fullmatch(digest) or _sha(_committed_source(self.repository, baseline, name, max_bytes=SNAPSHOT_MAX_BYTES)) != digest:
                raise ValueError("reviewed_original_repository_bytes_changed")
        changes = {}
        for edit in a["sourceEdits"]:
            name = edit.get("path")
            p = _path(name)
            # Do not let the source proposal replace the evaluation suite,
            # build scripts, CI, supervisor, wrapper, or trusted worker code.
            if p.suffix not in {".kt", ".java", ".rs", ".py", ".cpp", ".h", ".c"} or not any(x == "src" for x in p.parts) or any(x in {"tests", "test", "androidTest", "buildSrc"} for x in p.parts) or p.name == "build.rs":
                raise ValueError("candidate_not_ordinary_implementation_source")
            old = edit.get("beforeSha256")
            path, raw, expected = self.executor._check_file({"path": name, "replacement": edit.get("replacementSource"), "expected_sha256": old}, forbid_tests=True, native_source=True)
            if path in changes or manifest.get(name) != expected or _sha(raw) != edit.get("afterSha256"):
                raise ValueError("candidate_exact_replacement_changed")
            changes[path] = (raw, expected)
        if set(approval.get("reviewedPaths", [])) != {p.as_posix() for p in changes}:
            raise ValueError("approved_exact_replacement_scope_changed")
        target, regression = approval["target"], approval["regression"]
        def suite(scope):
            kind=scope["kind"]
            config=scope.get("config",{})
            if kind=="python":return kind,sorted(scope["tests"])
            if kind=="gradle":return kind,sorted(config["tasks"])
            if kind=="rust":return kind,config["manifest"],sorted(config["test_targets"])
            # Injectable fixture gate only; default real runner rejects this.
            return kind
        if suite(target) == suite(regression):
            raise ValueError("target_and_regression_require_distinct_reviewed_suites")
        for spec in (target, regression):
            for witness in ("passingWitness",):
                if not isinstance(spec.get(witness), str) or not spec[witness].strip() or len(spec[witness].encode("utf-8"))>1024:
                    raise ValueError("specific_reviewed_behavior_witness_required")
        fail_code = target.get("failingExitCode")
        if type(fail_code) is not int or fail_code not in {1, 101} or not isinstance(target.get("failingWitness"), str) or not target["failingWitness"].strip() or len(target["failingWitness"].encode("utf-8"))>1024:
            raise ValueError("actual_target_failure_witness_required")
        runner_target = self.runner_factory(target, task_id)
        runner_regression = self.runner_factory(regression, task_id)
        # New runs are exact-ID journalled. An interrupted qualification has
        # no observed success; safe disposable test work resumes via a fresh
        # explicit local run in its own tree, never moving any branch.
        with self.connect() as db:
            phase, prior = self._row(db, key)
            if phase in _PHASES:
                if any(prior.get(k) != v for k, v in data.items()):
                    raise ValueError("different_local_approval_for_existing_repair")
                return self._observe(db, key, phase, prior)
            if phase is not None and (phase != "qualifying" or any(prior.get(k) != v for k, v in data.items())):
                raise ValueError("reviewed_repair_transition_in_progress")
            self._save(db, key, "qualifying", data)
        def failed(stage, rejection):
            if not isinstance(rejection.test,dict) or not _SHA.fullmatch(str(rejection.test.get("testReceipt",""))):
                raise rejection
            data["failedStage"]=stage;data["failedTest"]=rejection.test
            with self.connect() as db:
                db.execute("BEGIN IMMEDIATE")
                phase, _ = self._row(db,key)
                if phase != "qualifying":
                    raise ValueError("qualification_already_reconciled")
                self._save(db,key,"qualification-failed",data)
                return self._observe(db,key,"qualification-failed",data)
        # Isolation runner snapshots the original committed index bytes,
        # not whatever may have been modified in the live checkout.
        original_dir = self.isolated / ("nexus-baseline-" + os.urandom(8).hex())
        _candidate_git(self.repository, self.isolated, "worktree", "add", "--detach", "--no-checkout", str(original_dir), baseline, timeout=90)
        try:
            _candidate_git(original_dir, self.isolated, "read-tree", "--reset", baseline, timeout=90)
            stage="targetBaseline"
            data[stage] = _test_result(runner_target(original_dir, task_id), original_dir, expected=fail_code, witness=target["failingWitness"])
            stage="regressionBaseline"
            data[stage] = _test_result(runner_regression(original_dir, task_id), original_dir, expected=0, witness=regression["passingWitness"])
        except CandidateRejected as rejection:
            return failed(stage,rejection)
        finally:
            _candidate_git(self.repository, self.isolated, "worktree", "remove", "--force", str(original_dir), timeout=90)

        def test_candidate(root, tid):
            nonlocal stage
            stage="targetCandidate"
            data[stage] = _test_result(runner_target(root, tid), root, expected=0, witness=target["passingWitness"])
            stage="regressionCandidate"
            data[stage] = _test_result(runner_regression(root, tid), root, expected=0, witness=regression["passingWitness"])
            return {"exit_code": 0, "tree_sha": data["targetCandidate"]["tree"],
                    "receipt_sha256": pin([data["targetCandidate"], data["regressionCandidate"]]), "runner_kind": "isolated_container"}

        executor = CandidateExecutor(self.repository, self.isolated, sandbox_test=test_candidate)
        # Exact byte validation above mirrors the native artifact validator;
        # use its ordinary isolated staging/test/commit primitive.
        try:
            proof = executor._run_changes(changes, "Review the independently tested correction.",
                "nexus-candidate-" + os.urandom(8).hex(), {"task_id": task_id, "target_paths": sorted(p.as_posix() for p in changes)},
                baseline=baseline, native_proof={"native_source_result_sha256": data["identity"]["resultDigest"]})
        except CandidateRejected as rejection:
            return failed(stage,rejection)
        data.update(candidate=proof["candidate_commit"], tree=proof["proof"]["tested_tree"],
                    candidateWorkspace=proof["proof"]["workspace"])
        if data["targetCandidate"]["tree"] != data["tree"] or data["regressionCandidate"]["tree"] != data["tree"]:
            raise ValueError("candidate_test_tree_changed")
        with self.connect() as db:
            db.execute("BEGIN IMMEDIATE")
            phase, existing = self._row(db, key)
            if phase != "qualifying":
                raise ValueError("qualification_already_reconciled")
            self._save(db, key, "qualified", data)
            return self._observe(db, key, "qualified", data)

    def transition(self, exact_identity, reviewed_receipt, action):
        # The original candidate export cannot authorize this additional
        # local source activation. The owner selects the current independent
        # receipt digest and the action, in a separate worker invocation.
        key = pin(exact_identity)
        if action not in {"activate", "rollback"} or not _SHA.fullmatch(str(reviewed_receipt)):
            raise ValueError("exact_transition_review_required")
        previous, after = ("qualified", "activated") if action == "activate" else ("activated", "rolled-back")
        intent = "activating" if action == "activate" else "rolling-back"
        with self.connect() as db:
            db.execute("BEGIN IMMEDIATE")
            phase, data = self._row(db, key)
            if data is None or data["identity"] != exact_identity:
                raise ValueError("retained_repair_unavailable")
            row = db.execute("SELECT receipt FROM observed WHERE id=?", (key,)).fetchone()
            if phase == after:
                # The exact prior approval covers recovery, not a second ref change.
                if data.get("lastTransitionReview") != reviewed_receipt:
                    raise ValueError("transition_approval_changed")
                return self._observe(db, key, after, data)
            if phase not in {previous, intent} or row is None or row[0] != reviewed_receipt:
                raise ValueError("current_qualified_receipt_changed")
            branch = data["branch"]
            if _checked_out(self.repository, branch):
                raise ValueError("approved_branch_is_checked_out")
            candidate = verified_commit(self.repository, data["candidate"])
            baseline = verified_commit(self.repository, data["baseline"])
            if _git(self.repository, "rev-parse", candidate+"^{tree}") != data["tree"] or _git(self.repository, "rev-parse", candidate+"^1") != baseline:
                raise ValueError("tested_candidate_commit_changed")
            old, new = (baseline, candidate) if action == "activate" else (candidate, baseline)
            actual = _branch_tip(self.repository, branch)
            if phase == previous and actual != old or phase == intent and actual not in {old, new}:
                raise ValueError("reviewed_branch_advanced")
            data["lastTransitionReview"] = reviewed_receipt
            self._save(db, key, intent, data)
        # Durable intention precedes CAS; on restart exact new/old are
        # distinguishable. Further branch changes are never overwritten.
        with self.connect() as db:
            db.execute("BEGIN IMMEDIATE")
            phase, data = self._row(db, key)
            if phase != intent:
                raise ValueError("repair_transition_state_changed")
            if _checked_out(self.repository, branch):
                raise ValueError("approved_branch_is_checked_out")
            actual = _branch_tip(self.repository, branch)
            if actual == old:
                _candidate_git(self.repository, self.isolated, "update-ref", branch, new, old, timeout=60)
                actual = _branch_tip(self.repository, branch)
            if actual != new:
                raise ValueError("branch_update_not_confirmed")
            self._save(db, key, after, data)
            return self._observe(db, key, after, data)


def observe(*, profile, report_id, authorization_id, job_id, result_digest, candidate_digest, after_sequence=None):
    """Authenticated worker read projection; no operation may run here."""
    path = ledger_path()
    if not path.is_file():
        raise KeyError("No previous owner-reviewed repair")
    exact = {"profile": profile, "reportId": report_id, "authorizationId": authorization_id,
             "jobId": job_id, "resultDigest": result_digest, "candidateDigest": candidate_digest}
    with sqlite3.connect(path.as_uri() + "?mode=ro", uri=True) as db:
        db.execute("PRAGMA query_only=ON")
        key = pin(exact)
        if after_sequence is None:
            # Backward-compatible read of the latest phase.
            row = db.execute("SELECT receipt,body FROM observed WHERE id=?", (key,)).fetchone()
        else:
            if type(after_sequence) is not int or not 0 <= after_sequence <= 3:
                raise ValueError("invalid_repair_resume_sequence")
            table = db.execute("SELECT 1 FROM sqlite_master WHERE type='table' AND name='observation_history'").fetchone()
            row = db.execute("SELECT receipt,body FROM observation_history WHERE id=? AND sequence>? ORDER BY sequence LIMIT 1", (key, after_sequence)).fetchone() if table else None
            if row is None:
                # No newer phase: return latest so the peer can distinguish
                # verified inactivity from a disconnected worker. A migrated
                # ledger may lack old phases; never synthesize them.
                row = db.execute("SELECT receipt,body FROM observed WHERE id=?", (key,)).fetchone()
    if row is None:
        raise KeyError("No previous owner-reviewed repair")
    receipt, raw = row
    if _sha(raw) != receipt:
        raise ValueError("retained_repair_receipt_changed")
    value = json.loads(raw)
    if any(value.get(key) != expected for key, expected in exact.items()):
        raise ValueError("retained_repair_scope_changed")
    return {"observation": value, "exactObservationJson": raw.decode("utf-8"), "receiptSha256": receipt, "newExecutionAuthorized": False}
