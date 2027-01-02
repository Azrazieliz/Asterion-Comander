"""Receipt-only tests: no actual compiler, process, container or worker operation."""
from copy import deepcopy
from asterion_remote.whole_project_verification_gate import (
    canonical, compact_paired_diagnostic_receipt, receipt_output, sha,
)
from asterion_remote.whole_project_verification_observations import MAX_PAIRED_RECEIPT_BYTES


def records(stdout, stderr):
    return {name: (data[-50000:], len(data), sha(data)) for name,data in
            (("stdout",stdout),("stderr",stderr))}


def metadata(output):
    return {k:{n:v for n,v in row.items() if n!="retainedText"} for k,row in output.items()}


def fixture(compiler, acceptance, derived, probes):
    c=receipt_output(compiler);a=receipt_output(acceptance);d=receipt_output(derived)
    merged=(c["stdout"]["retainedText"]+"\n"+c["stderr"]["retainedText"])[-32000:]
    return {"diagnosticText":merged,"diagnosticSha256":sha(merged.encode("utf-8")),
            "diagnosticTranscriptComplete":False,"compilerOutput":metadata(c),
            "actualCompilerStepObservations":[{"actualExitCode":0,"actualOutputMetadata":metadata(c)},
                                               {"actualExitCode":0,"actualOutputMetadata":metadata(c)}],
            "independentAcceptanceExitCode":1,"independentAcceptanceOutput":metadata(a),
            "runtimeDiagnosticStreams":a,"probeOutcomes":probes,
            "candidateDerivedAssessmentObservation":{"actualExitCode":1,"candidateOutputTail":d["stdout"]["retainedText"][-16000:],
                                                       "actualOutputMetadata":metadata(d)},
            "sourceManifest":{"src/example.py":"a"*64},"approvedPlanSha256":"b"*64,
            "workerProfileSha256":"c"*64,"workerImageDigest":"sha256:"+"d"*64}


def test_source_failure_receipt_compacts_only_actual_diagnostic_text():
    compiler=records(b"\xff"*70000,b"compiler out\n"*6000)
    acceptance=records("é🙂\n".encode()*20000,b"Traceback (most recent call last):\n"*3000)
    derived=records(b"actual generated value\n"*4000,b"derived stderr\n"*6000)
    probes=[{"probeId":str(i),"actual":{"exact":"candidate output\n"*1000}} for i in range(3)]
    original=fixture(compiler,acceptance,derived,probes);before=deepcopy(original)
    assert len(canonical(original))>MAX_PAIRED_RECEIPT_BYTES
    result=compact_paired_diagnostic_receipt(original,compiler,acceptance,derived)
    assert len(canonical(result))<=MAX_PAIRED_RECEIPT_BYTES
    assert original==before and result["actualDiagnosticTailCompactedForPairedTransport"] is True
    for k in ("sourceManifest","approvedPlanSha256","workerProfileSha256","workerImageDigest","probeOutcomes","independentAcceptanceExitCode"):
        assert result[k]==original[k]
    assert result["actualCompilerStepObservations"][0]==original["actualCompilerStepObservations"][0]
    assert result["diagnosticTranscriptComplete"] is False
    assert result["diagnosticSha256"]==sha(result["diagnosticText"].encode("utf-8"))
    for key in ("stdout","stderr"):
        row=result["runtimeDiagnosticStreams"][key]
        assert row["complete"] is False
        assert row["totalBytes"]==acceptance[key][1] and row["actualFullOutputSha256"]==acceptance[key][2]
        assert row["retainedTextSha256"]==sha(row["retainedText"].encode("utf-8"))
        assert result["independentAcceptanceOutput"][key]==metadata(result["runtimeDiagnosticStreams"])[key]
        assert result["compilerOutput"][key]["actualFullOutputSha256"]==compiler[key][2]
    assert result["actualCompilerStepObservations"][-1]["actualOutputMetadata"]==result["compilerOutput"]
    assert result["candidateDerivedAssessmentObservation"]["actualCandidateOutputTailComplete"] is False


def test_small_and_non_diagnostic_oversized_receipts_are_not_rewritten():
    short=records(b"hello",b"");original=fixture(short,short,short,[])
    assert compact_paired_diagnostic_receipt(original,short,short,short) is original
    oversized=fixture(short,short,short,[{"probeId":"actual","actual":"x"*(MAX_PAIRED_RECEIPT_BYTES+100)}])
    assert compact_paired_diagnostic_receipt(oversized,short,short,short) is oversized
