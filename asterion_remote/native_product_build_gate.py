"""Owner-reviewed native product draft -> exact isolated Gradle verification.

Invoke only after the existing trusted owner/worker approval boundary has
approved this exact snapshot and configured Gradle tasks. This module does
not accept an owner approval claim from generated source or expose a remote
command endpoint. It never writes to the original repository, installs,
signs, or publishes a candidate.
"""
from __future__ import annotations
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import subprocess
import tempfile
from .isolated_test_runner import IsolatedGradleBuilds, _isolated_git_env

_SHA = re.compile(r"[a-f0-9]{64}")
_COMMIT = re.compile(r"[a-f0-9]{40}|[a-f0-9]{64}")


def _git(root, *args, data=None):
    result = subprocess.run(["git", "-C", str(root), *args], input=data,
                            capture_output=True, env=_isolated_git_env(),
                            timeout=120, check=False)
    if result.returncode:
        raise RuntimeError("isolated_native_product_git_operation_failed")
    return result.stdout


def _source_path(value, *, generated=True):
    if not isinstance(value, str):
        raise ValueError("invalid_native_product_path")
    path = PurePosixPath(value)
    if (path.is_absolute() or path.as_posix() != value or not path.parts or
        generated and path.suffix not in {".kt", ".java", ".xml"} or any(
        p in {".", ".."} or p.casefold() == ".git" or
        not p or ":" in p or "\\" in p or p.endswith((" ",".")) or
        any(ord(ch)<32 or ord(ch)==127 for ch in p) or
        re.fullmatch(r"(?i)(?:con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\..*)?",p) for p in path.parts)):
        raise ValueError("invalid_native_product_path")
    return value


class NativeProductDraftGate:
    def __init__(self, canonical_root, isolated_root, gate: IsolatedGradleBuilds):
        self.canonical = Path(canonical_root).resolve(strict=True)
        self.isolated = Path(isolated_root).resolve(strict=True)
        if self.isolated == self.canonical or self.canonical in self.isolated.parents:
            raise ValueError("native_product_gate_requires_separate_workspace")
        if not isinstance(gate, IsolatedGradleBuilds):
            raise ValueError("owner_configured_gradle_gate_required")
        self.gate = gate

    def verify(self, *, plan, approved_snapshot_digest, approved_plan_sha256, trusted_repository_id,
               baseline_commit, generated_sources, task_id):
        # The approved digest and canonical repository identity are supplied
        # by the trusted host after its ordinary owner-approval workflow, not
        # by the AI-produced plan. The exact plan is validated again here.
        if (not isinstance(plan, dict) or plan.get("schema") != "asterion.control.reviewed-product-build-plan/1"
            or not isinstance(approved_snapshot_digest, str) or not _SHA.fullmatch(approved_snapshot_digest)
            or plan.get("isolatedSnapshotDigest") != approved_snapshot_digest
            or plan.get("reviewedRepositoryId") != trusted_repository_id
            or plan.get("reviewedRepositoryRevision") != baseline_commit
            or not isinstance(baseline_commit, str) or not _COMMIT.fullmatch(baseline_commit)
            or plan.get("requiredGate") != "reviewed-offline-gradle-v1"
            or plan.get("ownerApprovalRequired") is not True
            or any(plan.get(k) is not False for k in ("buildExecutionObserved","installationAuthorized","publicationAuthorized","externalEffectsAuthorized"))):
            raise ValueError("native_product_build_review_mismatch")
        canonical=dict(plan);declared=canonical.pop("planSha256",None)
        actual=hashlib.sha256(json.dumps(canonical,ensure_ascii=False,sort_keys=True,separators=(",",":")).encode("utf-8")).hexdigest()
        if not isinstance(approved_plan_sha256,str) or not _SHA.fullmatch(approved_plan_sha256) or declared!=approved_plan_sha256 or actual!=approved_plan_sha256:
            raise ValueError("native_product_exact_plan_approval_changed")
        if not isinstance(generated_sources, dict) or not generated_sources:
            raise ValueError("native_product_candidate_sources_required")
        if plan.get("allComponentsMapped") is not True or plan.get("unplacedComponents") != []:
            raise ValueError("native_product_contains_unplaced_components")
        files = plan.get("generatedFiles")
        if not isinstance(files, list) or not files:
            raise ValueError("native_product_file_manifest_required")
        expected = {}
        for row in files:
            if not isinstance(row, dict):
                raise ValueError("invalid_native_product_file")
            path = _source_path(row.get("path"));pin = row.get("sha256")
            if path in expected or not isinstance(pin,str) or not _SHA.fullmatch(pin):
                raise ValueError("invalid_native_product_file")
            expected[path] = pin
        if set(generated_sources) != set(expected):
            raise ValueError("native_product_generated_source_scope_changed")
        for path, data in generated_sources.items():
            if not isinstance(data, bytes) or len(data)>2*1024*1024 or hashlib.sha256(data).hexdigest()!=expected[path]:
                raise ValueError("native_product_generated_source_bytes_changed")
        profile = self.gate.tasks.get(task_id)
        if profile is None or profile.get("candidate_sha256") != expected:
            raise ValueError("native_product_gradle_gate_candidate_not_reviewed")
        modules=plan.get("modules")
        if not isinstance(modules,list) or not modules:
            raise ValueError("native_product_reviewed_module_missing")
        for module in modules:
            if not isinstance(module,dict):
                raise ValueError("native_product_reviewed_module_invalid")
            pins=profile["source_sha256"]
            for field in ("buildSource","settingsSource"):
                if not isinstance(module.get(field),str) or not isinstance(module.get(field+"Sha256"),str) or pins.get(module[field])!=module[field+"Sha256"]:
                    raise ValueError("native_product_gradle_build_authority_changed")
        original=plan.get("originalSourcePins")
        if not isinstance(original,list) or not original:
            raise ValueError("native_product_reviewed_source_pins_missing")
        original_pins={}
        for row in original:
            if not isinstance(row,dict):raise ValueError("native_product_original_source_pin_invalid")
            path=_source_path(row.get("path"),generated=False);pin=row.get("sha256")
            if path in original_pins or not isinstance(pin,str) or not _SHA.fullmatch(pin):
                raise ValueError("native_product_original_source_pin_invalid")
            original_pins[path]=pin
        for path in expected:
            if path in original_pins or not any(isinstance(m.get("sourceSet"),str) and path.startswith(m["sourceSet"]+"/") for m in modules):
                raise ValueError("native_product_candidate_outside_reviewed_source_set")
        # No checkout, filters or hooks. A shared local clone references
        # original immutable objects read-only and writes new blobs/index
        # only to its temporary object database. Snapshot verification hashes
        # the materialized tree before starting the pinned container.
        if _git(self.canonical,"cat-file","-t",baseline_commit).strip()!=b"commit":
            raise ValueError("native_product_baseline_unavailable")
        with tempfile.TemporaryDirectory(prefix="native-product-build-",dir=self.isolated) as directory:
            root=Path(directory);clone=root/"candidate";hooks=root/"empty-hooks";hooks.mkdir()
            _git(root,"-c","core.hooksPath="+str(hooks),"clone","--shared","--no-checkout","--local","--",str(self.canonical),str(clone))
            _git(clone,"read-tree",baseline_commit)
            entries={}
            for raw in _git(clone,"ls-tree","-r","-z",baseline_commit).split(b"\0"):
                if not raw:continue
                meta,path=raw.split(b"\t",1);mode,kind,blob=meta.decode("ascii").split()
                name=path.decode("utf-8")
                if name in original_pins:
                    if kind!="blob" or mode not in ("100644","100755") or not _COMMIT.fullmatch(blob):
                        raise RuntimeError("native_product_original_source_not_regular")
                    entries[name]=blob
            if set(entries)!=set(original_pins):
                raise RuntimeError("native_product_original_source_scope_changed")
            for path,blob in entries.items():
                if hashlib.sha256(_git(clone,"cat-file","blob",blob)).hexdigest()!=original_pins[path]:
                    raise RuntimeError("native_product_original_source_bytes_changed")
            for path,data in generated_sources.items():
                if _git(clone,"ls-tree","-z",baseline_commit,"--",":(literal)"+path):
                    raise ValueError("native_product_source_not_original_absent")
                blob=_git(clone,"hash-object","-w","--no-filters","--stdin",data=data).decode("ascii").strip()
                if not _COMMIT.fullmatch(blob):
                    raise RuntimeError("native_product_git_blob_invalid")
                _git(clone,"update-index","--add","--cacheinfo","100644,"+blob+","+path)
            tree=_git(clone,"write-tree").decode("ascii").strip()
            receipt=self.gate(clone,task_id)
            if (not isinstance(receipt,dict) or receipt.get("tree_sha")!=tree
                or receipt.get("runner_kind")!="isolated_container"
                or receipt.get("verification_profile")!="reviewed-offline-gradle-v1"
                or not isinstance(receipt.get("receipt_sha256"),str) or not _SHA.fullmatch(receipt["receipt_sha256"])
                or type(receipt.get("exit_code")) is not int):
                raise RuntimeError("native_product_build_receipt_not_verified")
            if _git(clone,"write-tree").decode("ascii").strip()!=tree:
                raise RuntimeError("native_product_candidate_changed_during_verification")
            completed={**receipt,"approved_snapshot_digest":approved_snapshot_digest,"approved_plan_sha256":approved_plan_sha256,"baseline_commit":baseline_commit,
                    "compiled_candidate_verified":receipt["exit_code"]==0,"original_repository_modified":False,
                    "release_authorized":False,"publication_authorized":False}
            from . import project_verification_observations
            try:
                completed["retained_build_observation"]=project_verification_observations.record_if_enabled(plan=plan,receipt=completed,generated=expected,original=original_pins,excluded=(self.canonical,self.isolated))
            except (OSError,ValueError,project_verification_observations.sqlite3.Error):
                completed["retained_build_observation"]=False
            return completed
