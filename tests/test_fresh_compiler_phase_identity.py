"""Trusted profile identity only: no compiler/container/process operation."""
from tempfile import TemporaryDirectory
from asterion_remote.whole_project_verification_gate import WholeProjectVerificationGate


def denied(fn):
    try:fn()
    except ValueError:return
    raise AssertionError("changed worker profile improperly admitted")


def test_fresh_independent_phase_preserves_exact_toolchain_without_reusing_evaluator():
    with TemporaryDirectory() as root:
        profile={"kind":"offline-java","image":"sha256:"+"a"*64,"compiler":"javac","compileArgv":["javac","Main.java"],"timeoutSeconds":60,"memoryMiB":512}
        diagnostic=WholeProjectVerificationGate(root,profile)
        fresh=WholeProjectVerificationGate(root,{**profile,"acceptanceArgv":["java","Main"],"independentAcceptanceSourcePins":{"independent.java":"b"*64}})
        assert diagnostic.profile_sha!=fresh.profile_sha
        assert diagnostic.compiler_profile_sha==fresh.compiler_profile_sha
        phase={"body":{"schema":"asterion.control.actual-prior-source-assessment-phase/1","actualPriorWorkerProfileSha256":diagnostic.profile_sha,"actualPriorWorkerCompilerProfileSha256":diagnostic.compiler_profile_sha}}
        body={"generation":0,"previousWorkerCompilerProfileSha256":diagnostic.compiler_profile_sha,"actualPriorAssessmentPhase":phase}
        fresh._verify_phase_profile(body)
        for altered in ({"image":"sha256:"+"f"*64},{"compileArgv":["javac","Other.java"]},{"timeoutSeconds":61},{"memoryMiB":768}):
            changed=WholeProjectVerificationGate(root,{**profile,**altered,"acceptanceArgv":["java","Main"],"independentAcceptanceSourcePins":{"independent.java":"b"*64}})
            denied(lambda:changed._verify_phase_profile(body))
        same_phase={**body,"generation":1,"previousWorkerProfileSha256":fresh.profile_sha}
        fresh._verify_phase_profile(same_phase)
        other_evaluator=WholeProjectVerificationGate(root,{**profile,"acceptanceArgv":["java","Main"],"independentAcceptanceSourcePins":{"independent.java":"c"*64}})
        denied(lambda:other_evaluator._verify_phase_profile(same_phase))
        denied(lambda:fresh._verify_phase_profile({**body,"generation":1}))
        denied(lambda:fresh._verify_phase_profile({**body,"actualPriorAssessmentPhase":None}))
        legacy={"generation":0,"previousWorkerProfileSha256":diagnostic.profile_sha,"actualPriorAssessmentPhase":{"body":{"schema":"asterion.control.actual-prior-source-assessment-phase/1","actualPriorWorkerProfileSha256":diagnostic.profile_sha}}}
        diagnostic._verify_phase_profile(legacy)
        denied(lambda:fresh._verify_phase_profile(legacy))
