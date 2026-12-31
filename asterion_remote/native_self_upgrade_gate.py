"""Exact built-intelligence source evolution verification on the trusted worker.

This is the actual worker-side continuation of an exported Control self-source
transaction. A trusted existing owner workflow supplies the pinned baseline,
transport approval, and preconfigured independent verification profiles. No
model-generated command, checkout in the original repository, signing,
installation, or publication is admitted here. The worker runs each selected
complete original verification profile once on the same baseline and successor.
"""
from __future__ import annotations

from hashlib import sha256
from pathlib import Path, PurePosixPath
import json
import re
import tempfile
from .native_product_build_gate import _git, _source_path
from .isolated_test_runner import IsolatedGradleBuilds, IsolatedRustBuilds
from .native_intelligence_behavior_gate import NativeIntelligenceBehaviorGate

_SHA = re.compile(r"[a-f0-9]{64}")
_COMMIT = re.compile(r"[a-f0-9]{40}|[a-f0-9]{64}")


def _hash(data: bytes) -> str:
    return sha256(data).hexdigest()


def _valid_pin(s):
    return isinstance(s,str) and _SHA.fullmatch(s) is not None


def _transport(identity, original, changes):
    # The Android host constructs the same ASCII binding. Source bytes are
    # separately verified; cross-runtime JSON escaping cannot change the pin.
    rows=["control-self-upgrade-transport/1\n",identity+"\n"]
    for path in sorted(original):
        rows.append(f"o {_hash(path.encode('utf-8'))} {original[path]}\n")
    for path in sorted(changes):
        rows.append(f"c {_hash(path.encode('utf-8'))} {original.get(path,'absent')} {changes[path]}\n")
    return _hash(''.join(rows).encode('ascii'))


def _profile(gate, name, pins, expected):
    if not isinstance(gate,(IsolatedRustBuilds,IsolatedGradleBuilds)) or name not in gate.tasks:
        raise ValueError("owner_configured_independent_evolution_gate_required")
    profile=gate.tasks[name]
    for path,digest in profile["source_sha256"].items():
        # Original acceptance sources and build authority cannot be revised by
        # the same candidate they are being used to assess.
        if path in expected or pins.get(path)!=digest:
            raise ValueError("independent_evolution_assessment_or_build_authority_changed")
    if any(expected.get(path)!=digest for path,digest in profile["candidate_sha256"].items()):
        raise ValueError("evolution_gate_candidate_pin_changed")
    return profile


def _receipt(gate,root,name,tree):
    receipt=gate(root,name)
    expected=("reviewed-locked-offline-rust-integration-v1" if isinstance(gate,IsolatedRustBuilds) else "reviewed-offline-gradle-v1")
    if (not isinstance(receipt,dict) or receipt.get("tree_sha")!=tree or receipt.get("runner_kind")!="isolated_container"
        or receipt.get("verification_profile")!=expected or type(receipt.get("exit_code")) is not int
        or not _valid_pin(receipt.get("receipt_sha256")) or receipt.get("installation_executed") is not False
        or receipt.get("publication_executed") is not False):
        raise RuntimeError("actual_evolution_verification_receipt_invalid")
    return receipt


class NativeSelfUpgradeGate:
    def __init__(self, canonical_root, isolated_root, verification_pairs, *, behavior_gate=None):
        self.canonical=Path(canonical_root).resolve(strict=True)
        self.isolated=Path(isolated_root).resolve(strict=True)
        if self.isolated==self.canonical or self.canonical in self.isolated.parents:
            raise ValueError("evolution_requires_separate_isolated_workspace")
        # Each pair is configured by the owning host, not request JSON:
        # (baseline gate, candidate gate, approved task/profile identity).
        self.pairs=tuple(verification_pairs)
        if behavior_gate is not None and not isinstance(behavior_gate,NativeIntelligenceBehaviorGate):raise ValueError("trusted_native_behavior_gate_required")
        if behavior_gate is not None and any(p.is_relative_to(self.canonical) or p.is_relative_to(self.isolated) for p in (behavior_gate.suite_file,behavior_gate.comparator)):
            raise ValueError("independent oracle and trusted comparator must remain outside source candidate trees")
        self.behavior_gate=behavior_gate
        if not self.pairs and behavior_gate is None:
            raise ValueError("independent_whole_evolution_verification_profiles_required")
        # Derive source transaction admission from the trusted isolated
        # runtime configuration, never a request-supplied count or grant.
        resources=[g for old,new,_ in self.pairs for g in (old,new)]
        if behavior_gate is not None:resources.append(behavior_gate)
        self.source_extent=min(min(g.memory_mb,g.work_mb) for g in resources)*1024*1024//4

    def verify(self, *, transaction, approved_transport_sha256, baseline_commit, trusted_built_source_identity):
        if not isinstance(transaction,dict) or not isinstance(transaction.get("body"),dict):
            raise ValueError("exact_self_evolution_source_transaction_required")
        body=transaction["body"]
        if (body.get("schema")!="asterion.control.reversible-built-intelligence-source-candidate/1"
            or body.get("actualBaseBuiltSourceIdentity")!=trusted_built_source_identity
            or not _valid_pin(trusted_built_source_identity) or not _valid_pin(approved_transport_sha256)
            or not isinstance(baseline_commit,str) or not _COMMIT.fullmatch(baseline_commit)
            or body.get("actualSourcePreimagesRevalidated") is not True
            or body.get("exactReversibleSourceImagesRetained") is not True
            or any(body.get(k) is not False for k in ("originalLocalSourceModified","candidateWholeBuildEstablished","productionActivationAuthorized","externalEffectsAuthorized"))):
            raise ValueError("owner_reviewed_self_evolution_scope_changed")
        original=body.get("originalBuiltSourcePins")
        if not isinstance(original,dict) or not original:
            raise ValueError("exact_original_built_source_manifest_required")
        extent=0
        for path,pin in original.items():
            _source_path(path,generated=False)
            if not _valid_pin(pin) or any(ord(c)>127 for c in path):
                raise ValueError("invalid_original_built_source_pin")
            extent+=len(path.encode("utf-8"))+128
            if extent>self.source_extent:raise ValueError("self_evolution_source_manifest_resource_grant_exhausted")
        edits=body.get("exactChangedFileTransaction")
        if not isinstance(edits,list) or not edits:
            raise ValueError("exact_self_evolution_source_edits_required")
        changed={}; replacements={};affected=set();additions=set()
        for row in edits:
            if not isinstance(row,dict):raise ValueError("invalid_evolution_source_edit")
            path=_source_path(row.get("path"),generated=False)
            if path in changed or not _valid_pin(row.get("afterSha256")) or any(ord(c)>127 for c in path):
                raise ValueError("self_evolution_source_preimage_changed")
            before=row.get("beforeSource");after=row.get("afterSource")
            if not isinstance(after,str):raise ValueError("self_evolution_exact_source_content_required")
            new=after.encode('utf-8');p=PurePosixPath(path)
            extent+=len(new)*2+len(path.encode("utf-8"))+256
            if extent>self.source_extent:raise ValueError("self_evolution_source_transaction_resource_grant_exhausted")
            if path in original:
                if not isinstance(before,str) or row.get("beforeSha256")!=original[path]:raise ValueError("self_evolution_source_preimage_changed")
                old=before.encode('utf-8')
                extent+=len(old)*2
                if extent>self.source_extent:raise ValueError("self_evolution_source_transaction_resource_grant_exhausted")
                if old==new or _hash(old)!=original[path]:raise ValueError("self_evolution_exact_source_content_changed")
            else:
                if "beforeSource" not in row or "beforeSha256" not in row or before is not None or row["beforeSha256"] is not None:
                    raise ValueError("explicit_original_source_absence_required")
                if not (path.startswith("native/control-") and "/src/" in path and p.suffix==".rs" or path.startswith("android/app/src/main/") and p.suffix in {".java",".kt",".xml"}):
                    raise ValueError("new_owned_implementation_source_required")
                additions.add(path)
            if _hash(new)!=row["afterSha256"]:raise ValueError("self_evolution_exact_source_content_changed")
            if "tests" in p.parts or "androidTest" in p.parts or "test" in p.parts or p.name in {"Cargo.toml","Cargo.lock","build.gradle","build.gradle.kts","settings.gradle","settings.gradle.kts","independent_intelligence_suite.rs"}:
                raise ValueError("independent_verification_or_build_authority_cannot_be_edited_by_same_candidate")
            if path.startswith("native/control-"):affected.add("rust")
            elif path.startswith("android/app/src/main/"):affected.add("android")
            else:raise ValueError("unapproved_compiled_self_evolution_source_scope")
            changed[path]=row["afterSha256"];replacements[path]=new
        exact=_transport(trusted_built_source_identity,original,changed)
        if exact!=approved_transport_sha256 or body.get("transportBindingSha256")!=exact:
            raise ValueError("owner_approved_self_evolution_transport_binding_changed")
        # Require a same-profile baseline/candidate comparison for every
        # changed runtime surface. The actual configured tests/targets, not
        # a source-generated checklist, establish the assessment extent.
        covered=set();profile_identities=[]
        for old,new,name in self.pairs:
            op=_profile(old,name,original,{});np=_profile(new,name,original,changed)
            if type(old) is not type(new) or any(getattr(old,k)!=getattr(new,k) for k in ("image","timeout_s","memory_mb","work_mb","cpus")):
                raise ValueError("evolution_comparison_toolchain_or_resources_changed")
            if any(op[k]!=np[k] for k in op if k!="candidate_sha256"):
                raise ValueError("evolution_comparison_independent_profile_changed")
            if op["candidate_sha256"]:
                raise ValueError("baseline_must_not_include_candidate_source")
            profile_identity={"name":name,"kind":type(old).__name__,"configuration":{k:v for k,v in op.items() if k!="candidate_sha256"},"toolchainAndResources":{k:getattr(old,k) for k in ("image","timeout_s","memory_mb","work_mb","cpus")}}
            identity=_hash(json.dumps(profile_identity,sort_keys=True,ensure_ascii=False,separators=(',',':')).encode('utf-8'))
            if identity in profile_identities:raise ValueError("duplicate_independent_evolution_verification_profile")
            profile_identities.append(identity)
            covered.add("rust" if isinstance(old,IsolatedRustBuilds) else "android")
        if self.behavior_gate is not None:
            if original.get(self.behavior_gate.manifest_path)!=self.behavior_gate.original_manifest_sha256:raise ValueError("independent_intelligence_suite_original_manifest_changed")
            covered.add("rust")
        if not affected.issubset(covered):raise ValueError("every_affected_runtime_requires_independent_verification_profile")
        if _git(self.canonical,"cat-file","-t",baseline_commit).strip()!=b"commit":raise ValueError("self_evolution_exact_baseline_unavailable")
        with tempfile.TemporaryDirectory(prefix="native-self-upgrade-",dir=self.isolated) as directory:
            root=Path(directory);clone=root/"candidate";hooks=root/"empty-hooks";hooks.mkdir()
            _git(root,"-c","core.hooksPath="+str(hooks),"clone","--shared","--no-checkout","--local","--",str(self.canonical),str(clone))
            _git(clone,"read-tree",baseline_commit)
            tree=_git(clone,"write-tree").decode('ascii').strip();entries={};all_original_names=set()
            for raw in _git(clone,"ls-tree","-r","-z",baseline_commit).split(b"\0"):
                if not raw:continue
                meta,path=raw.split(b"\t",1);mode,kind,blob=meta.decode('ascii').split();name=path.decode('utf-8');all_original_names.add(name.casefold())
                if name in original:
                    if kind!="blob" or mode not in ("100644","100755") or not _COMMIT.fullmatch(blob):raise RuntimeError("original_built_source_not_regular")
                    entries[name]=(mode,blob)
            if set(entries)!=set(original):raise RuntimeError("original_built_source_manifest_not_in_reviewed_baseline")
            for path in additions:
                name=path.casefold()
                if any(name==old or name.startswith(old+"/") or old.startswith(name+"/") for old in all_original_names):
                    raise RuntimeError("additional_source_path_collides_with_actual_original_tree")
                if any(name!=other.casefold() and (name.startswith(other.casefold()+"/") or other.casefold().startswith(name+"/")) or name==other.casefold() and path!=other for other in additions):
                    raise RuntimeError("additional_source_paths_collide")
            for path,(_,blob) in entries.items():
                if _hash(_git(clone,"cat-file","blob",blob))!=original[path]:raise RuntimeError("actual_original_built_source_differs_from_reviewed_baseline")
            baseline=[_receipt(old,clone,name,tree) for old,_,name in self.pairs]
            predecessor_contexts={}
            baseline_behavior=self.behavior_gate.run(clone,tree,collect_predecessor_contexts=predecessor_contexts) if self.behavior_gate is not None else None
            if _git(clone,"write-tree").decode('ascii').strip()!=tree:raise RuntimeError("baseline_gate_changed_source_tree")
            for path,data in replacements.items():
                blob=_git(clone,"hash-object","-w","--no-filters","--stdin",data=data).decode('ascii').strip()
                _git(clone,"update-index","--cacheinfo",(entries[path][0] if path in entries else "100644")+","+blob+","+path)
            successor=_git(clone,"write-tree").decode('ascii').strip()
            if successor==tree:raise RuntimeError("self_evolution_candidate_did_not_change_source")
            results=[_receipt(new,clone,name,successor) for _,new,name in self.pairs]
            native_additions=sorted(p for p in additions if p.startswith("native/"))
            candidate_behavior=self.behavior_gate.run(clone,successor,predecessor_contexts=predecessor_contexts,additional_owned_sources=native_additions) if self.behavior_gate is not None else None
            predecessor_contexts.clear()
            behavior=self.behavior_gate.compare(baseline_behavior,candidate_behavior) if self.behavior_gate is not None else None
            if _git(clone,"write-tree").decode('ascii').strip()!=successor:raise RuntimeError("candidate_gate_changed_source_tree")
            # Actually reconstruct the original tree after assessment; no
            # writes to the original repository or installed production app.
            _git(clone,"read-tree",baseline_commit)
            if _git(clone,"write-tree").decode('ascii').strip()!=tree:raise RuntimeError("exact_self_evolution_rollback_not_reconstructed")
            outcomes=[{"profile":old["verification_profile"],"exactIndependentProfileIdentity":profile_identity,"baselineExitCode":old["exit_code"],"candidateExitCode":new["exit_code"],"baselineReceipt":old["receipt_sha256"],"candidateReceipt":new["receipt_sha256"],"baselineTranscript":old["transcript"],"candidateTranscript":new["transcript"],"baselineObservedOutputTail":old.get("output_tail",""),"candidateObservedOutputTail":new.get("output_tail",""),"sameProfileFailureNowPasses":old["exit_code"]!=0 and new["exit_code"]==0,"sameProfileRegression":old["exit_code"]==0 and new["exit_code"]!=0} for old,new,profile_identity in zip(baseline,results,profile_identities)]
            suite_report=behavior["actualOriginalIndependentSuiteComparison"]["report"]["body"] if behavior is not None else None
            suite_all=suite_report is None or suite_report["actualCaseCount"]>0 and suite_report["candidatePassedCases"]==suite_report["actualCaseCount"] and suite_report["previouslyCorrectOriginalCaseRegressions"]==0
            continuity=behavior["actualCrossVersionConversationContinuity"] if behavior is not None else None
            continuity_all=continuity is None or not continuity["selectionOmissions"] and (continuity["originalCasesContinued"]==0 or continuity["independentOriginalConversationContinuityQualified"])
            native_coverage=behavior.get("actualAdditionalNativeCompiledSourceCoverage",[]) if behavior is not None else []
            native_additions_covered=all(r["actualCompiledDependencyReferenceObserved"] for r in native_coverage) and [r["path"] for r in native_coverage]==native_additions
            receipt={"schema":"asterion.control.actual-isolated-self-upgrade-verification/1","approvedTransportSha256":exact,"actualBuiltSourceIdentity":trusted_built_source_identity,"exactBaselineCommit":baseline_commit,"originalTree":tree,"candidateTree":successor,"originalBuiltSourceManifestMatched":True,"exactOriginalTreeRollbackReconstructed":True,"actualChangedSourcePins":changed,"actualAdditionalSourcePathsVerifiedAbsentFromOriginalTree":sorted(additions),"actualAdditionalNativeCompiledSourceCoverageEstablished":native_additions_covered,"actualSameIndependentProfileComparisons":outcomes,"actualIndependentWholeIntelligenceSuiteAssessment":behavior,"independentWholeSuiteImprovementQualified":bool(suite_report and suite_report["frozenOriginalBehaviorSuiteImprovementQualified"]),"allCandidateConfiguredGatesPassed":suite_all and continuity_all and native_additions_covered and all(x["candidateExitCode"]==0 for x in outcomes),"sameProfileOutcomeImprovementObserved":any(x["sameProfileFailureNowPasses"] for x in outcomes) and not any(x["sameProfileRegression"] for x in outcomes),"actualWholeIntelligenceBehaviorEstablished":False,"originalRepositoryModified":False,"productionKernelActivated":False,"releaseAuthorized":False,"publicationAuthorized":False,"externalEffectsAuthorized":False}
            sealed={"body":receipt,"receiptSha256":_hash(json.dumps(receipt,sort_keys=True,ensure_ascii=False,separators=(',',':')).encode('utf-8'))}
            from . import self_upgrade_observations
            try:sealed["retainedWorkerObservation"]=self_upgrade_observations.record_if_enabled(sealed,(self.canonical,self.isolated))
            except (OSError,ValueError,self_upgrade_observations.sqlite3.Error):sealed["retainedWorkerObservation"]=False
            return sealed
