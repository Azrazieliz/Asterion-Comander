package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.util.HashSet;

/** A previously retained source-bound compiler/test receipt is evidence of
 * that invocation only. This projection does not compare the oracle or claim
 * behavior qualification, observed device execution, or a fresh run. */
final class ControlPriorWorkerTestReview {
    private ControlPriorWorkerTestReview(){}
    private static Integer exit(Object value)throws Exception{
        if(value==null||value==JSONObject.NULL)return null;
        if(!(value instanceof Integer||value instanceof Long))throw new SecurityException("Invalid exact worker exit code");
        long n=((Number)value).longValue();if(n<Integer.MIN_VALUE||n>Integer.MAX_VALUE)throw new SecurityException("Invalid worker exit code extent");return (int)n;
    }
    static JSONObject summarize(JSONObject worker,JSONObject plan,JSONObject choice)throws Exception{
        Integer compiler=exit(worker.opt("exitCode")),acceptance=exit(worker.opt("independentAcceptanceExitCode"));
        if(compiler==null||!compiler.equals(exit(choice.opt("compilerExitCode")))||!java.util.Objects.equals(acceptance,exit(choice.opt("independentAcceptanceExitCode")))||!worker.getString("workerProfileKind").equals(choice.opt("workerProfileKind")))throw new SecurityException("Selected prior worker receipt metadata changed");
        JSONArray wanted=plan.getJSONArray("independentProbePlan"),observed=worker.getJSONArray("probeOutcomes");HashSet<String> ids=new HashSet<>(),reported=new HashSet<>();
        for(int i=0;i<wanted.length();i++){String id=wanted.getJSONObject(i).getString("id");if(!id.matches("[a-f0-9]{64}")||!ids.add(id))throw new SecurityException("Original independent probe inventory changed");}
        for(int i=0;i<observed.length();i++){JSONObject row=observed.getJSONObject(i);String id=row.getString("probeId");if(!ids.contains(id)||!reported.add(id)||!row.has("actual"))throw new SecurityException("Unexpected duplicate or unbound reported probe");}
        if(acceptance==null&&!reported.isEmpty()||compiler!=0&&acceptance!=null||"original-source-compiler-diagnostics-only".equals(plan.opt("diagnosticMode"))&&(!ids.isEmpty()||acceptance!=null))throw new SecurityException("Worker reported inconsistent execution phases");
        JSONArray steps=worker.optJSONArray("actualCompilerStepObservations");
        boolean complete=Boolean.TRUE.equals(worker.opt("diagnosticTranscriptComplete"));
        return new JSONObject().put("compilerExitCode",compiler).put("independentAcceptanceExitCode",acceptance==null?JSONObject.NULL:acceptance)
            .put("originalPlannedProbeCount",ids.size()).put("actualReportedProbeCount",reported.size())
            .put("actualCompilerStepCount",steps==null?JSONObject.NULL:steps.length()).put("diagnosticTranscriptComplete",complete)
            .put("candidateDerivedAssessmentPresent",worker.optJSONObject("candidateDerivedAssessmentObservation")!=null)
            .put("runtimeDiagnosticStreamsPresent",worker.optJSONObject("runtimeDiagnosticStreams")!=null)
            .put("workerProfileKind",worker.getString("workerProfileKind")).put("workerProfileSha256",worker.getString("workerProfileSha256"))
            .put("workerImageDigest",worker.optString("workerImageDigest"))
            .put("independentOutcomeComparisonPerformedByReview",false).put("physicalDeviceExecutionEstablished",false).put("newExecutionAuthorized",false);
    }
}
