"""Lifecycle regression with disposable trusted fixture repository.
The fixture runner stands in for the existing pinned host runner; it is not
proof that Docker, Android, or a real Nexus source repair has executed.
"""
import json
from pathlib import Path
import subprocess
import sys

import pytest

from asterion_remote.nexus_improvement_gate import (
    NexusImprovementGate, identity, observe, pin,
)
from asterion_remote.independent_dev_executor import CandidateRejected, _sha


def git(root, *args):
    return subprocess.check_output(["git", "-C", str(root), *args], text=True).strip()


@pytest.fixture
def repair(tmp_path):
    root = tmp_path / "source"
    root.mkdir()
    git(root, "init")
    git(root, "config", "user.name", "Fixture")
    git(root, "config", "user.email", "fixture@example.invalid")
    (root / "src").mkdir()
    (root / "src" / "logic.py").write_text("def add(a,b):\n    return a-b\n")
    git(root, "add", ".")
    git(root, "commit", "-m", "original")
    baseline = git(root, "rev-parse", "HEAD")
    git(root, "branch", "reviewed/nexus", baseline)
    old = (root / "src" / "logic.py").read_bytes()
    replacement = "def add(a,b):\n    return a+b\n"
    artifact = {"schema": "asterion.control.editable-repository-source-candidate/1",
        "originalSourceManifest": {"src/logic.py": _sha(old)},
        "sourceEdits": [{"path":"src/logic.py", "beforeSha256":_sha(old),
                         "afterSha256":_sha(replacement.encode()),"replacementSource":replacement}],
        "candidateDigest":"d"*64,"reviewedTaskId":"work-1","reviewedResultDigest":"c"*64,
        "hostExecutionAuthorized":False,"externalHostExecutionAuthorized":False,
        "publicationAuthorized":False,"originalSnapshotModified":False}
    pkg = {"schema":"asterion.control.nexus-repair-package/1","profile":"E08","reportId":"a"*64,
        "authorizationId":"123e4567-e89b-12d3-a456-426614174000","jobId":"work-1","resultDigest":"c"*64,
        "candidateDigest":"d"*64,"repositoryId":"fixture","repositoryRevision":baseline,"project":"Nexus",
        "sourceSnapshotDigest":"b"*64,"artifact":artifact,"executionAuthorized":False,"publicationAuthorized":False}
    approved = {"schema":"asterion.control.owner-reviewed-nexus-repair/1","packageSha256":pin(pkg),
        "repositoryId":"fixture","baselineCommit":baseline,"branch":"refs/heads/reviewed/nexus",
        "reviewedPaths":["src/logic.py"],"target":{"kind":"fixture-target","passingWitness":"fixture target passed",
                                                "failingExitCode":1,"failingWitness":"fixture target failed"},
        "regression":{"kind":"fixture-regression","passingWitness":"fixture regression passed"}}
    def runner(spec, _):
        def run(worktree, _):
            # Execute only a disposable trusted fixture from exact Git staged
            # bytes. Production uses the existing real isolated runners.
            source = git(worktree, "show", ":src/logic.py")
            target = spec["kind"] == "fixture-target"
            check = "assert add(2, 1) == 3" if target else "assert add(5, 0) == 5"
            proc = subprocess.run([sys.executable, "-I", "-c", source+"\n"+check], capture_output=True)
            label = "fixture target" if target else "fixture regression"
            result = {"exit_code": proc.returncode, "tree_sha":git(worktree,"write-tree"),
                      "runner_kind":"isolated_container","output_tail":label+(" failed" if proc.returncode else " passed")}
            result["receipt_sha256"] = pin(result)
            return result
        return run
    ledger=tmp_path/"repair.sqlite3"
    gate=NexusImprovementGate(root,tmp_path/"isolated",db_path=ledger,runner_factory=runner)
    return gate,pkg,approved,baseline,ledger


def qualify(gate,pkg,approved):
    return gate.qualify(pkg,approved,package_sha=pin(pkg),approval_sha=pin(approved))


def test_reviewed_exact_correction_advances_and_rolls_back_local_branch(repair,monkeypatch):
    gate,pkg,approved,base,ledger=repair
    qualified = qualify(gate,pkg,approved)
    assert qualified["observation"]["phase"] == "qualified"
    assert qualified["observation"]["targetBaseline"]["exitCode"] == 1
    assert qualified["observation"]["targetCandidate"]["exitCode"] == 0
    assert git(gate.repository,"rev-parse",approved["branch"]) == base
    assert qualify(gate,pkg,approved) == qualified
    active = gate.transition(identity(pkg),qualified["receiptSha256"],"activate")
    assert active["observation"]["sourceModified"]
    assert git(gate.repository,"rev-parse",approved["branch"]) == active["observation"]["candidateCommit"]
    assert git(gate.repository,"show",approved["branch"]+":src/logic.py").endswith("return a+b")
    assert git(gate.repository,"rev-parse","HEAD") == base
    assert gate.transition(identity(pkg),qualified["receiptSha256"],"activate") == active
    with pytest.raises(ValueError):
        gate.transition(identity(pkg),qualified["receiptSha256"],"rollback")
    restored=gate.transition(identity(pkg),active["receiptSha256"],"rollback")
    assert restored["observation"]["phase"]=="rolled-back"
    assert not restored["observation"]["sourceModified"]
    assert git(gate.repository,"rev-parse",approved["branch"])==base
    monkeypatch.setenv("ASTERION_NEXUS_IMPROVEMENT_OBSERVATIONS_PATH",str(ledger))
    received=observe(profile=pkg["profile"],report_id=pkg["reportId"],authorization_id=pkg["authorizationId"],
        job_id=pkg["jobId"],result_digest=pkg["resultDigest"],candidate_digest=pkg["candidateDigest"])
    assert received["observation"]==restored["observation"]
    assert received["receiptSha256"]==restored["receiptSha256"]
    assert not received["newExecutionAuthorized"]

    # A phone may disconnect between qualification, activation, and rollback.
    # The worker must serve each actual phase in order, not silently lose the
    # intervening qualified/active observations when delivering the last one.
    scope=dict(profile=pkg["profile"],report_id=pkg["reportId"],authorization_id=pkg["authorizationId"],
        job_id=pkg["jobId"],result_digest=pkg["resultDigest"],candidate_digest=pkg["candidateDigest"])
    for cursor, exact in enumerate((qualified, active, restored)):
        item=observe(**scope,after_sequence=cursor)
        assert item["observation"] == exact["observation"]
        assert item["receiptSha256"] == exact["receiptSha256"]
    assert observe(**scope,after_sequence=3)==received

    # Real worker-side typed receipt operation; this test deliberately does
    # not stand in for live paired authentication and transport.
    from asterion_remote.intelligence_services import BY_ID, ReadRequest, read
    capability="projects.nexus_improvement_receipt"
    descriptor=BY_ID[capability].descriptor()
    request={"profile":pkg["profile"],"report_id":pkg["reportId"],"authorization_id":pkg["authorizationId"],
        "job_id":pkg["jobId"],"result_digest":pkg["resultDigest"],"candidate_digest":pkg["candidateDigest"]}
    published=read(ReadRequest(capability=capability,revision=descriptor["revision"],request_id="read-fixture-01",inputs=request))
    assert published["payload"]==received and published["observedOnly"]
    caught_up=read(ReadRequest(capability=capability,revision=descriptor["revision"],request_id="read-fixture-03",inputs={**request,"after_sequence":0}))
    assert caught_up["payload"]["receiptSha256"]==qualified["receiptSha256"]
    assert descriptor["ownerScopeReviewRequired"] and not published["externalEffectsAuthorized"]
    with pytest.raises(Exception) as rejected:
        read(ReadRequest(capability=capability,revision=descriptor["revision"],request_id="read-fixture-02",inputs={**request,"candidate_digest":"0"*64}))
    assert getattr(rejected.value,"status_code",None)==404


def test_rejects_unreviewed_or_regressed_candidate_and_checkout_mutation(repair):
    gate,pkg,approved,base,_=repair
    with pytest.raises(ValueError,match="approved_exact_replacement_scope_changed"):
        qualify(gate,pkg,{**approved,"reviewedPaths":[]})
    rejected=qualify(gate,pkg,{**approved,"target":{**approved["target"],"failingWitness":"invented observed failure"}})
    assert rejected["observation"]["phase"]=="qualification-failed"
    assert not rejected["observation"]["behaviorQualified"]
    assert not rejected["observation"]["failedTest"]["witnessObserved"]
    with pytest.raises(ValueError):
        gate.transition(identity(pkg),rejected["receiptSha256"],"activate")
    assert git(gate.repository,"rev-parse",approved["branch"])==base


def test_branch_cas_respects_concurrent_development_and_checkout(repair):
    gate,pkg,approved,base,_=repair
    receipt=qualify(gate,pkg,approved)
    git(gate.repository,"checkout","reviewed/nexus")
    with pytest.raises(ValueError,match="checked_out"):
        gate.transition(identity(pkg),receipt["receiptSha256"],"activate")
    git(gate.repository,"checkout","--detach",base)
    git(gate.repository,"update-ref",approved["branch"],receipt["observation"]["candidateCommit"],base)
    with pytest.raises(ValueError,match="advanced"):
        gate.transition(identity(pkg),receipt["receiptSha256"],"activate")
    assert git(gate.repository,"rev-parse",approved["branch"])==receipt["observation"]["candidateCommit"]


def test_recovers_exact_interrupted_ref_transition_without_replay(repair):
    gate,pkg,approved,base,_=repair
    receipt=qualify(gate,pkg,approved)
    key=pin(identity(pkg))
    with gate.connect() as db:
        phase,data=gate._row(db,key)
        assert phase=="qualified"
        data["lastTransitionReview"]=receipt["receiptSha256"]
        gate._save(db,key,"activating",data)
    git(gate.repository,"update-ref",approved["branch"],receipt["observation"]["candidateCommit"],base)
    recovered=gate.transition(identity(pkg),receipt["receiptSha256"],"activate")
    assert recovered["observation"]["phase"]=="activated"
