"""Exact owner-reviewed ordinary source project compiler/acceptance worker.

This is a local trusted-host gate, not a remote command endpoint. The caller
must supply approval from the existing owner/worker review boundary for the
exact plan bytes and a separately configured offline compiler/acceptance
profile. Generated source and diagnostic text cannot choose a shell command,
container image, mounts, network permission, installation or deployment.
"""
from __future__ import annotations
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import tempfile
import uuid

from .isolated_test_runner import _run_bounded_gate, _retire_gate_container, _isolated_git_env

_SHA = re.compile(r"[a-f0-9]{64}")
_IMAGE = re.compile(r"sha256:[a-f0-9]{64}")
_PROFILES = {
    "offline-rust": {"cargo", "rustc"},
    "offline-python": {"python", "python3"},
    "offline-node": {"node"},
    "offline-typescript": {"tsc", "node"},
    "offline-java": {"javac", "mvn"},
    "offline-kotlin": {"kotlinc", "gradle"},
    "offline-c": {"cc", "gcc", "clang", "cmake"},
    "offline-cpp": {"c++", "g++", "clang++", "cmake"},
    "offline-gradle-android": {"gradle"},
    "offline-direct-jvm-mixed": {"mvn"},
    "offline-direct-cabi-mixed": {"cmake"},
    "offline-direct-web-mixed": {"tsc"},
}
def sha(data):
    return hashlib.sha256(data).hexdigest()

def canonical(value):
    return json.dumps(value,ensure_ascii=False,sort_keys=True,separators=(",",":"),allow_nan=False).encode("utf-8")

def source_path(value):
    if not isinstance(value,str):
        raise ValueError("invalid_whole_project_source_path")
    p=PurePosixPath(value)
    if p.is_absolute() or p.as_posix()!=value or not p.parts or any(
        x in (".","..") or x.casefold()==".git" or ":" in x or "\\" in x
        or x.endswith((" ",".")) or any(ord(c)<32 or ord(c)==127 for c in x)
        or re.fullmatch(r"(?i)(?:con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\..*)?",x)
        for x in p.parts):
        raise ValueError("invalid_whole_project_source_path")
    return p

def immutable_plan(plan, approved_plan_sha256, approved_source_manifest):
    if not isinstance(plan,dict) or not isinstance(plan.get("planJson"),str) or not _SHA.fullmatch(approved_plan_sha256):
        raise ValueError("exact_owner_reviewed_project_plan_required")
    raw=plan["planJson"].encode("utf-8")
    if len(raw)>24*1024*1024 or sha(raw)!=approved_plan_sha256 or plan.get("planSha256")!=approved_plan_sha256:
        raise ValueError("original_approved_project_plan_digest_changed")
    body=json.loads(raw)
    if body!=plan.get("body") or body.get("schema")!="asterion.control.reviewed-project-verification-plan/1" or body.get("ownerApprovalRequired") is not True:
        raise ValueError("original_project_plan_body_changed")
    for flag in ("newBuildAuthorized","productionActivationAuthorized","externalEffectsAuthorized","publicationAuthorized"):
        if body.get(flag) is not False:
            raise ValueError("unexpected_source_generated_execution_authority")
    if body.get("candidateSourceManifest")!=approved_source_manifest or not isinstance(approved_source_manifest,dict) or body.get("candidateSourceManifestSha256")!=sha(canonical(approved_source_manifest)):
        raise ValueError("exact_owner_reviewed_source_manifest_required")
    if body.get("requiredWorkerProfileKind") not in _PROFILES:
        raise ValueError("unknown_owner_reviewed_compiler_profile")
    expected=body.get("candidateSourceFiles")
    if not isinstance(expected,list) or not 1<=len(expected)<=256:
        raise ValueError("bounded_candidate_source_inventory_required")
    rows={};total=0
    for row in expected:
        p=source_path(row.get("path")).as_posix()
        if p in rows or not isinstance(row.get("source"),str):
            raise ValueError("duplicate_or_invalid_candidate_source")
        data=row["source"].encode("utf-8");total+=len(data)
        if len(data)>2*1024*1024 or total>16*1024*1024 or sha(data)!=row.get("sha256") or sha(data)!=approved_source_manifest.get(p):
            raise ValueError("candidate_source_bytes_changed")
        rows[p]=data
    if set(rows)!=set(approved_source_manifest):
        raise ValueError("candidate_source_inventory_changed")
    probes=body.get("independentProbePlan")
    diagnostic=body.get("diagnosticMode")
    if diagnostic is not None:
        if (diagnostic!="original-source-compiler-diagnostics-only" or body.get("independentBehaviorQualificationPermitted") is not False or probes!=[] or body.get("candidateDerivedSelfAssessment") is not None or not isinstance(body.get("originalDiagnosticSourceManifest"),dict) or not isinstance(body.get("originalDiagnosticRepositoryIdentity"),dict) or body["originalDiagnosticRepositoryIdentity"].get("sourceManifest")!=body["originalDiagnosticSourceManifest"] or body.get("generation")==0 and body["originalDiagnosticSourceManifest"]!=approved_source_manifest):
            raise ValueError("exact_original_compiler_diagnostic_only_plan_required")
    elif not isinstance(probes,list) or not 2<=len(probes)<=128 or len({p.get("id") for p in probes})!=len(probes) or any(not isinstance(p.get("id"),str) or not _SHA.fullmatch(p["id"]) for p in probes):
        raise ValueError("original_independent_behavior_probe_plan_required")
    return body,rows

def trusted_argv(kind, argv, *, acceptance=False):
    if not isinstance(argv,(list,tuple)) or not argv or len(argv)>64 or any(not isinstance(x,str) or not x or "\x00" in x or len(x)>8192 for x in argv):
        raise ValueError("invalid_trusted_worker_command")
    command=PurePosixPath(argv[0]).name
    permitted=set(_PROFILES[kind])
    if acceptance:
        permitted.update(("python","python3","node","java","cargo","gradle","ctest"))
    if command not in permitted or any(x in ("/bin/sh","/bin/bash","sh","bash","cmd.exe","powershell") for x in argv):
        raise ValueError("trusted_profile_requires_language_tool_not_shell")
    # These are host-configured argv, never generated source arguments.
    return list(argv)

def receipt_output(records, *, tail_bytes=None):
    out={}
    for key in ("stdout","stderr"):
        tail,count,digest=records[key]
        if tail_bytes is not None:
            tail=tail[-tail_bytes:] if tail_bytes else b""
        text=tail.decode("utf-8","replace")
        out[key]={"retainedText":text,"retainedRawSha256":sha(tail),"retainedTextSha256":sha(text.encode("utf-8")),"totalBytes":count,"actualFullOutputSha256":digest,"complete":len(tail)==count}
    return out

def _output_metadata(output):
    return {key:{n:v for n,v in row.items() if n!="retainedText"} for key,row in output.items()}


def _diagnostic_tail(output):
    combined=output["stdout"]["retainedText"]+"\n"+output["stderr"]["retainedText"]
    text=combined[-32000:]
    return text,len(text)==len(combined) and all(x["complete"] for x in output.values())


def compact_paired_diagnostic_receipt(receipt, compiler_records, acceptance_records=None, derived_records=None):
    """Keep the source-bound actual failure observable over the *existing*
    paired receipt transport. Never shorten independently observed values,
    source/plan/profile pins, full-stream hashes, counts or exit observations.
    Only actual diagnostic tails may become explicitly incomplete.
    """
    from .whole_project_verification_observations import MAX_PAIRED_RECEIPT_BYTES
    if len(canonical(receipt))<=MAX_PAIRED_RECEIPT_BYTES:
        return receipt
    # The source inventory and actual probe results are non-negotiable.
    # Renew the diagnostic working set only; if even a zero-length tail
    # cannot fit, keep the full original receipt for the trusted host.
    import copy
    for extent in (16384,8192,4096,2048,1024,0):
        candidate=copy.deepcopy(receipt)
        compiler=receipt_output(compiler_records,tail_bytes=extent)
        text,complete=_diagnostic_tail(compiler)
        candidate["diagnosticText"]=text
        candidate["diagnosticSha256"]=sha(text.encode("utf-8"))
        candidate["diagnosticTranscriptComplete"]=complete
        candidate["compilerOutput"]=_output_metadata(compiler)
        candidate["actualCompilerStepObservations"][-1]["actualOutputMetadata"]=candidate["compilerOutput"]
        if "runtimeDiagnosticStreams" in candidate and acceptance_records is not None:
            acceptance=receipt_output(acceptance_records,tail_bytes=extent)
            candidate["runtimeDiagnosticStreams"]=acceptance
            # The native runtime adapter binds the exact same retained and
            # full stream identities across these two receipt members.
            candidate["independentAcceptanceOutput"]=_output_metadata(acceptance)
        if candidate.get("candidateDerivedAssessmentObservation") is not None and derived_records is not None:
            derived=receipt_output(derived_records,tail_bytes=extent)
            row=candidate["candidateDerivedAssessmentObservation"]
            row["candidateOutputTail"]=derived["stdout"]["retainedText"][-16000:]
            row["actualOutputMetadata"]=_output_metadata(derived)
            row["actualCandidateOutputTailComplete"]=derived["stdout"]["complete"] and row["candidateOutputTail"]==derived["stdout"]["retainedText"]
        candidate["actualDiagnosticTailCompactedForPairedTransport"]=True
        if len(canonical(candidate))<=MAX_PAIRED_RECEIPT_BYTES:
            return candidate
    return receipt


def reported_probe_outcomes(output,expected_ids):
    # This is actual output from the separately configured acceptance runner.
    # It does not by itself prove a candidate cannot tamper with its own code
    # or stdout. Native rechecks exact probe IDs and independently sourced
    # expectations; source scope and plan are already immutable.
    rows=[];seen=set()
    for line in output["stdout"]["retainedText"].splitlines():
        if not line.startswith("CONTROL_PROBE_RESULT "):
            continue
        v=json.loads(line[len("CONTROL_PROBE_RESULT "):])
        if not isinstance(v,dict) or set(v)!={"probeId","actual"} or v["probeId"] not in expected_ids or v["probeId"] in seen:
            raise ValueError("unknown_or_duplicate_original_acceptance_probe")
        seen.add(v["probeId"]);rows.append(v)
    return rows

class WholeProjectVerificationGate:
    def __init__(self, isolated_root, trusted_profile):
        self.root=Path(isolated_root).resolve(strict=True)
        if not self.root.is_dir():
            raise ValueError("exact_isolated_workspace_required")
        self.profile=dict(trusted_profile)
        kind=self.profile.get("kind")
        image=self.profile.get("image")
        if kind not in _PROFILES or not isinstance(image,str) or not _IMAGE.fullmatch(image):
            raise ValueError("owner_configured_pinned_offline_profile_required")
        self.kind=kind;self.image=image
        steps=self.profile.get("compileSteps")
        if steps is None:
            self.compile_steps=[trusted_argv(kind,self.profile.get("compileArgv"))]
        else:
            if kind!="offline-direct-cabi-mixed" or self.profile.get("compileArgv") is not None or not isinstance(steps,list) or len(steps)!=2:
                raise ValueError("exact_mixed_cabi_configure_and_build_profile_required")
            self.compile_steps=[trusted_argv(kind,step) for step in steps]
        if kind=="offline-direct-cabi-mixed":
            if len(self.compile_steps)!=2 or self.compile_steps[0][1:]!=["-S",".","-B","build"] or self.compile_steps[1][1:]!=["--build","build"]:
                raise ValueError("exact_mixed_cabi_configure_and_build_profile_required")
        if kind=="offline-direct-jvm-mixed" and self.compile_steps[0][1:]!=["-o","compile"]:
            raise ValueError("exact_mixed_jvm_offline_compile_profile_required")
        if kind=="offline-direct-web-mixed" and self.compile_steps[0][1:]!=["-p","tsconfig.json"]:
            raise ValueError("exact_mixed_web_typescript_compile_profile_required")
        self.compile_argv=self.compile_steps[0]
        self.acceptance_argv=trusted_argv(kind,self.profile["acceptanceArgv"],acceptance=True) if self.profile.get("acceptanceArgv") else None
        self.compiler=self.profile.get("compiler")
        if self.compiler not in {"cargo","rustc","python","javac","kotlinc","tsc","clang","clang++","gcc","g++","node","gradle","cmake","mvn"}:
            raise ValueError("exact_trusted_compiler_identity_required")
        self.timeout=int(self.profile.get("timeoutSeconds",120))
        if not 1<=self.timeout<=900:
            raise ValueError("trusted_offline_worker_deadline")
        self.memory=int(self.profile.get("memoryMiB",2048))
        if not 128<=self.memory<=8192:
            raise ValueError("trusted_offline_worker_memory")
        identity={"kind":self.kind,"image":self.image,"compiler":self.compiler,"compileArgv":self.compile_argv,"acceptanceArgv":self.acceptance_argv,"independentAcceptanceSourcePins":self.profile.get("independentAcceptanceSourcePins"),"timeoutSeconds":self.timeout,"memoryMiB":self.memory}
        if steps is not None:identity["compileSteps"]=self.compile_steps
        derived=self.profile.get("candidateDerivedAssessmentArgv")
        self.derived_assessment_argv=None
        if derived is not None:
            # This optional command is chosen by the trusted host profile,
            # never by candidate text or the native project artifact.
            if kind!="offline-python" or derived not in (["python","-m","control_app.self_assessment"],["python3","-m","control_app.self_assessment"]):raise ValueError("exact_owner_reviewed_candidate_derived_assessment_command_required")
            self.derived_assessment_argv=trusted_argv(kind,derived);identity["candidateDerivedAssessmentArgv"]=self.derived_assessment_argv
        self.profile_sha=sha(canonical(identity))
        # An independently reviewed acceptance phase may legitimately select
        # different evaluator source/argv. Keep the actual compiler, image,
        # ordered compiler steps and physical isolation/grants separately
        # pinned so changing the evaluator cannot change the compiler.
        self.compiler_profile={"schema":"asterion.control.immutable-compiler-toolchain/1","kind":self.kind,
                               "image":self.image,"compiler":self.compiler,"compileSteps":self.compile_steps,
                               "timeoutSeconds":self.timeout,"memoryMiB":self.memory,
                               "runnerPolicy":"asterion.control.whole-project-isolated-container-v1"}
        self.compiler_profile_json=canonical(self.compiler_profile).decode("utf-8")
        self.compiler_profile_sha=sha(self.compiler_profile_json.encode("utf-8"))
    def _run(self,workspace,argv,acceptance_root=None):
        name="asterion-test-"+uuid.uuid4().hex;env=_isolated_git_env()
        cmd=["docker","--context","default","run","--rm","--name",name,"--pull","never","--network","none","--read-only","--cap-drop","ALL","--security-opt","no-new-privileges","--pids-limit","256","--memory",f"{self.memory}m","--cpus","2","--user","1000:1000","--tmpfs","/tmp:rw,noexec,nosuid,size=256m","--workdir","/workspace","--mount",f"type=bind,src={workspace},dst=/workspace"]
        if acceptance_root is not None:
            cmd.extend(["--mount",f"type=bind,src={acceptance_root},dst=/original-acceptance,readonly"])
        cmd.extend(["--env","HOME=/tmp","--env","CARGO_NET_OFFLINE=true","--env","GIT_CONFIG_NOSYSTEM=1",self.image,*argv])
        try:return _run_bounded_gate(cmd,env,self.timeout)
        finally:_retire_gate_container(name,env)
    @staticmethod
    def _unchanged(workspace,rows):
        for p,data in rows.items():
            dest=workspace.joinpath(*source_path(p).parts)
            if dest.is_symlink() or not dest.is_file() or dest.read_bytes()!=data:
                raise RuntimeError("actual_compiler_modified_reviewed_source_bytes")
    def _verify_phase_profile(self,body):
        previous_full=body.get("previousWorkerProfileSha256")
        previous_compiler=body.get("previousWorkerCompilerProfileSha256")
        if previous_full is not None and previous_full!=self.profile_sha:
            raise ValueError("trusted_full_worker_profile_changed_within_source_phase")
        if previous_compiler is not None and previous_compiler!=self.compiler_profile_sha:
            raise ValueError("trusted_compiler_toolchain_changed_between_assessment_phases")
        phase=body.get("actualPriorAssessmentPhase")
        if phase is None and previous_compiler is not None and previous_full is None:
            raise ValueError("compiler_only_profile_requires_explicit_fresh_assessment")
        if phase is not None:
            phase_body=phase.get("body") if isinstance(phase,dict) else None
            if not isinstance(phase_body,dict) or phase_body.get("schema")!="asterion.control.actual-prior-source-assessment-phase/1":
                raise ValueError("exact_prior_source_assessment_phase_required")
            prior_compiler=phase_body.get("actualPriorWorkerCompilerProfileSha256")
            if prior_compiler is not None:
                if previous_compiler!=prior_compiler or body.get("generation")==0 and previous_full is not None or body.get("generation")!=0 and previous_full is None:
                    raise ValueError("exact_fresh_assessment_compiler_scope_changed")
            elif body.get("generation")==0 and previous_full!=phase_body.get("actualPriorWorkerProfileSha256"):
                raise ValueError("legacy_prior_worker_profile_requires_exact_full_identity")

    def verify(self, *, plan, approved_plan_sha256, approved_source_manifest, trusted_owner_approval, original_acceptance_files=None):
        # The approval object is supplied by the existing trusted host, not
        # a field accepted from generated source or an unverified caller.
        if trusted_owner_approval!={"approvedPlanSha256":approved_plan_sha256,"profileKind":self.kind,"image":self.image,"profileSha256":self.profile_sha,"permission":"isolated_offline_compile_and_original_acceptance"}:
            raise PermissionError("exact_original_owner_worker_approval_required")
        body,rows=immutable_plan(plan,approved_plan_sha256,approved_source_manifest)
        if body["requiredWorkerProfileKind"]!=self.kind:
            raise ValueError("trusted_project_worker_profile_changed")
        self._verify_phase_profile(body)
        diagnostic_only=body.get("diagnosticMode")=="original-source-compiler-diagnostics-only"
        if diagnostic_only and original_acceptance_files is not None:
            raise ValueError("compiler_diagnostic_only_plan_cannot_execute_original_behavior_assessment")
        if not diagnostic_only and self.derived_assessment_argv is not None:
            derived=body.get("candidateDerivedSelfAssessment")
            if (not isinstance(derived,dict) or derived.get("publicModule")!="control_app.self_assessment" or derived.get("scenarioPath")!="control_app/derived_scenarios.json" or derived.get("runnerPath")!="control_app/self_assessment.py" or derived.get("independentOriginalAcceptanceEvidence") is not False or derived.get("candidateCannotChooseVerificationCommand") is not True or any(path not in rows or sha(rows[path])!=derived.get(name) for path,name in (("control_app/derived_scenarios.json","scenarioSha256"),("control_app/self_assessment.py","runnerSha256")))):
                raise ValueError("exact_original_goal_candidate_self_assessment_source_required")
        if original_acceptance_files is not None:
            expected=self.profile.get("independentAcceptanceSourcePins")
            if not isinstance(expected,dict) or not expected or set(expected)!=set(original_acceptance_files):
                raise ValueError("exact_separately_reviewed_acceptance_sources_required")
            for p,data in original_acceptance_files.items():
                source_path(p)
                if p=="probe-plan.json":raise ValueError("reserved_independent_probe_transport_path")
                if not isinstance(data,bytes) or len(data)>2*1024*1024 or sha(data)!=expected[p]:
                    raise ValueError("original_acceptance_source_digest_changed")
        with tempfile.TemporaryDirectory(prefix="ordinary-project-verification-",dir=self.root) as directory:
            root=Path(directory);workspace=root/"candidate";workspace.mkdir(mode=0o777)
            for p,data in rows.items():
                dest=workspace.joinpath(*source_path(p).parts)
                dest.parent.mkdir(parents=True,exist_ok=True)
                with dest.open("xb") as out:out.write(data)
                dest.chmod(0o644)
            # Candidate writes are confined to this wholly isolated temporary
            # tree. Original source bytes are checked after each actual tool.
            if os.name!="nt":
                workspace.chmod(0o777)
                for d in workspace.rglob("*"):
                    if d.is_dir():d.chmod(0o777)
            acceptance_root=None
            if original_acceptance_files is not None:
                acceptance_root=root/"acceptance";acceptance_root.mkdir(mode=0o755)
                for p,data in original_acceptance_files.items():
                    dest=acceptance_root.joinpath(*source_path(p).parts);dest.parent.mkdir(parents=True,exist_ok=True)
                    with dest.open("xb") as out:out.write(data)
                    dest.chmod(0o444)
                # Expose original probe identities and inputs, not the held
                # expected behavior labels, to the candidate runtime.
                transport_plan=[{"id":r["id"],"entry":r["body"]["entry"],"kind":r["body"]["kind"],"input":r["body"]["input"]} for r in body["independentProbePlan"]]
                (acceptance_root/"probe-plan.json").write_bytes(canonical(transport_plan))
                (acceptance_root/"probe-plan.json").chmod(0o444)
                if os.name!="nt":
                    acceptance_root.chmod(0o755)
                    for d in acceptance_root.rglob("*"):
                        if d.is_dir():d.chmod(0o755)
            compile_observations=[]
            for argv in self.compile_steps:
                exit_code,raw=self._run(workspace,argv)
                compiler_output=receipt_output(raw)
                self._unchanged(workspace,rows)
                compile_observations.append({"actualExitCode":exit_code,"actualOutputMetadata":{k:{n:v for n,v in row.items() if n!="retainedText"} for k,row in compiler_output.items()}})
                if exit_code!=0:break
            derived_observation=None;derived_raw=None
            if not diagnostic_only and exit_code==0 and self.derived_assessment_argv is not None:
                derived_exit,derived_raw=self._run(workspace,self.derived_assessment_argv)
                derived_output=receipt_output(derived_raw);self._unchanged(workspace,rows)
                derived_observation={"actualExitCode":derived_exit,"originalScenarioSha256":derived["scenarioSha256"],"originalRunnerSha256":derived["runnerSha256"],"candidateOutputTail":derived_output["stdout"]["retainedText"][-16000:],"actualOutputMetadata":{k:{n:v for n,v in row.items() if n!="retainedText"} for k,row in derived_output.items()},"candidateOutputIsIndependentOracle":False,"independentOriginalAcceptanceEstablished":False}
            independent_exit=None;acceptance_output=None;accepted=None;probes=[]
            if not diagnostic_only and exit_code==0 and self.acceptance_argv is not None and acceptance_root is not None:
                independent_exit,accepted=self._run(workspace,self.acceptance_argv,acceptance_root)
                acceptance_output=receipt_output(accepted);self._unchanged(workspace,rows)
                probes=reported_probe_outcomes(acceptance_output,{p["id"] for p in body["independentProbePlan"]})
            combined=compiler_output["stdout"]["retainedText"]+"\n"+compiler_output["stderr"]["retainedText"]
            diagnostic_text=combined[-32000:]
            diagnostic_complete=len(diagnostic_text)==len(combined) and all(x["complete"] for x in compiler_output.values())
            compiler_metadata={k:{n:v for n,v in row.items() if n!="retainedText"} for k,row in compiler_output.items()}
            acceptance_metadata=None if acceptance_output is None else {k:{n:v for n,v in row.items() if n!="retainedText"} for k,row in acceptance_output.items()}
            receipt={"schema":"asterion.control.isolated-project-verification-observation/1","approvedPlanSha256":approved_plan_sha256,"sourceManifest":approved_source_manifest,"workerProfileKind":self.kind,"workerImageDigest":self.image,"workerProfileSha256":self.profile_sha,"workerCompilerProfile":self.compiler_profile,"workerCompilerProfileJson":self.compiler_profile_json,"workerCompilerProfileSha256":self.compiler_profile_sha,"compiler":self.compiler,"runnerKind":"isolated_container","exitCode":exit_code,"diagnosticText":diagnostic_text,"diagnosticSha256":sha(diagnostic_text.encode("utf-8")),"diagnosticTranscriptComplete":diagnostic_complete,"compilerOutput":compiler_metadata,"actualCompilerStepObservations":compile_observations,"candidateDerivedAssessmentObservation":derived_observation,"independentAcceptanceExitCode":independent_exit,"independentAcceptanceOutput":acceptance_metadata,"probeOutcomes":probes,"ownerReviewedIndependentAcceptanceSourcePins":self.profile.get("independentAcceptanceSourcePins") if acceptance_root else None,"originalRepositoryModified":False,"newBuildAuthorized":False,"externalEffectsAuthorized":False,"publicationAuthorized":False}
            if diagnostic_only:
                receipt["diagnosticOnly"]=True
                receipt["actualIndependentOriginalBehaviorEstablished"]=False
            elif acceptance_output is not None and (independent_exit!=0 or len(probes)!=len(body["independentProbePlan"])):
                # Preserve actual retained failure/incomplete runtime diagnostics from the already
                # authorized acceptance invocation. No new tool runs, original
                # oracle labels or candidate-chosen commands are introduced.
                receipt["runtimeDiagnosticStreams"]={key:dict(value) for key,value in acceptance_output.items()}
            receipt=compact_paired_diagnostic_receipt(receipt,raw,accepted,derived_raw)
            raw=canonical(receipt)
            envelope={"body":receipt,"receiptJson":raw.decode("utf-8"),"receiptSha256":sha(raw)}
            from .whole_project_verification_observations import record_if_enabled,MAX_PAIRED_RECEIPT_BYTES
            retained=record_if_enabled(receipt=envelope,excluded=(self.root,workspace))
            result={**envelope,"pairedObservationRetained":retained}
            if len(raw)>MAX_PAIRED_RECEIPT_BYTES:
                result["pairedObservationUnavailableReason"]="exact_non_diagnostic_observation_exceeds_existing_paired_transport"
            return result
