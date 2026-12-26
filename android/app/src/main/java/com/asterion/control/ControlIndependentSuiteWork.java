package com.asterion.control;

import android.content.Context;
import org.json.*;
import java.util.LinkedHashSet;

/** Durable approved Work for acquiring a frozen independent original behavior
 * suite. The request keeps selected message/Work/source identities, mapping
 * pins, and the explicit evaluation objective only. Original conversation
 * bodies and oracle values are reloaded at execution, not copied into a
 * request. The input-only artifact remains separate from the trusted oracle. */
final class ControlIndependentSuiteWork {
    static final String OP="cognition.integration.self_evolution.independent_suite.work";
    static final String AUTH="asterion.control.owner-reviewed-independent-intelligence-suite-work/1";
    static final String NATIVE="cognition.integration.self_evolution.acquire_behavior_cases";
    private ControlIndependentSuiteWork(){}
    private static String pin(JSONObject x)throws Exception{return ControlCognitiveTasks.requestSha256(x);}
    private static boolean sha(String p){return p!=null&&p.matches("[0-9a-f]{64}");}
    private static JSONArray uniqueStrings(JSONArray a)throws Exception{
        LinkedHashSet<String> seen=new LinkedHashSet<>();
        for(int i=0;i<a.length();i++){String s=a.getString(i);if(s.isBlank())throw new SecurityException("Exact original source or mapping identity required.");seen.add(s);}
        return new JSONArray(seen);
    }
    private static JSONArray inputRefs(ControlCognitiveStore store,String project,JSONArray selected)throws Exception{
        if(selected.length()==0||selected.length()>32)throw new SecurityException("Select bounded actual original behavior inputs.");
        JSONArray out=new JSONArray();
        for(int i=0;i<selected.length();i++){
            JSONObject row=selected.getJSONObject(i);String kind=row.getString("kind");
            JSONObject x=new JSONObject().put("kind",kind);
            if(row.has("replayLanguageMode")){if(!"auto".equals(row.optString("replayLanguageMode")))throw new SecurityException("Original replay language mode changed.");x.put("replayLanguageMode","auto");}
            if("conversation".equals(kind)){
                // Only identities, not user/assistant/correction message text.
                x.put("originalRequestId",row.getString("originalRequestId")).put("actualReplyId",row.getString("actualReplyId"));
                if(!row.optString("selectedCorrectionId","").isEmpty())x.put("selectedCorrectionId",row.getString("selectedCorrectionId"));
                if(!row.optString("selectedReplayPrefixStartId","").isEmpty())x.put("selectedReplayPrefixStartId",row.getString("selectedReplayPrefixStartId"));
            }else if("work".equals(kind)){
                String p=row.getString("resultPin");if(!sha(p))throw new SecurityException("Exact original native Work result pin required.");
                x.put("taskId",row.getString("taskId")).put("resultPin",p);
            }else if("document".equals(kind)){
                x.put("source",ControlDocumentObjectiveWork.scope(store,row.getJSONObject("source"),project));
            }else throw new SecurityException("Select an actual original conversation, native Work, or objective document.");
            out.put(x);
        }
        return out;
    }
    private static JSONArray oracleRefs(ControlCognitiveStore store,String project,JSONArray selected)throws Exception{
        if(selected.length()>32)throw new SecurityException("Select bounded separately authored original oracle evidence.");
        JSONArray out=new JSONArray();
        for(int i=0;i<selected.length();i++){
            JSONObject row=selected.getJSONObject(i);String kind=row.getString("kind");
            JSONObject x=new JSONObject().put("kind",kind);
            if("document".equals(kind)){
                x.put("source",ControlDocumentObjectiveWork.scope(store,row.getJSONObject("source"),project));
            }else if("reference-work".equals(kind)){
                String p=row.getString("resultPin"),ptr=row.getString("originalPointer");
                if(!sha(p)||!ptr.startsWith("/")||ptr.length()>512)throw new SecurityException("Exact original independently observed reference Work field required.");
                x.put("taskId",row.getString("taskId")).put("resultPin",p).put("originalPointer",ptr);
            }else throw new SecurityException("Select independent original authored documents or actual measured reference observations.");
            if(!row.optString("boundOriginalCaseId","").isEmpty())x.put("boundOriginalCaseId",row.getString("boundOriginalCaseId"));
            out.put(x);
        }
        return out;
    }
    private static void frozen(JSONObject result)throws Exception{
        if(!"review-frozen-original-intelligence-behavior-suite".equals(result.optString("state"))||
            !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||
            !Boolean.TRUE.equals(result.opt("actualOriginalInputAndOracleSourcesRevalidated")))
            throw new SecurityException("Original independently authored suite did not establish exact frozen sources.");
        JSONObject suite=result.getJSONObject("suite"),input=result.getJSONObject("inputSuite"),body=suite.getJSONObject("body"),ib=input.getJSONObject("body");
        if(!sha(suite.optString("digest"))||!sha(input.optString("digest"))||
            !"asterion.control.independent-whole-intelligence-suite/1".equals(body.optString("schema"))||
            !"asterion.control.independent-whole-intelligence-input-suite/1".equals(ib.optString("schema"))||
            !suite.getString("digest").equals(ib.optString("fullSuiteDigest"))||
            !Boolean.FALSE.equals(ib.opt("independentOracleValuesDisclosed"))||
            !Boolean.FALSE.equals(body.opt("sourceOracleLabelsInventedByCandidate"))||
            !Boolean.TRUE.equals(body.opt("independentOracleAuthorshipReviewed")))
            throw new SecurityException("Original frozen suite/oracle separation changed.");
        JSONArray cases=body.getJSONArray("cases"),inputs=ib.getJSONArray("cases");
        if(cases.length()==0||cases.length()!=inputs.length())throw new SecurityException("Original frozen suite cases missing or changed.");
        for(int i=0;i<cases.length();i++){
            JSONObject c=cases.getJSONObject(i),x=inputs.getJSONObject(i);
            if(!c.getString("caseId").equals(x.optString("caseId"))||!c.getString("caseDigest").equals(x.optString("caseDigest"))||
                !pin(c.getJSONObject("request")).equals(pin(x.getJSONObject("request")))||
                x.has("independentAssertions")||x.has("independentOriginalOracleWitness")||!sha(x.optString("inputCaseDigest")))
                throw new SecurityException("Worker input case contains independent oracle values or changed original request.");
        }
    }
    private record Prepared(JSONObject scope,JSONObject result){}
    private static Prepared assemble(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,String objective,
            JSONArray selectedInputRefs,JSONArray selectedOracleRefs,String candidateTask,String candidateResultPin,
            boolean independentlyAuthoredOracleReviewed,String acquisitionScopeDigest,JSONArray reviewedBindings,ControlNativeCognition.Kernel call)throws Exception{
        if(project.isBlank()||conversation.isBlank()||objective.isBlank()||objective.length()>8192||
            !independentlyAuthoredOracleReviewed||!sha(acquisitionScopeDigest)||reviewedBindings==null||reviewedBindings.length()==0||reviewedBindings.length()>256)
            throw new SecurityException("Review exact independent original behavior mappings and an explicit suite evaluation objective.");
        JSONArray normalizedInput=inputRefs(store,project,selectedInputRefs),normalizedOracle=oracleRefs(store,project,selectedOracleRefs);
        JSONArray bindings=uniqueStrings(reviewedBindings);
        if(bindings.length()!=reviewedBindings.length())throw new SecurityException("Duplicate original behavior mapping.");
        for(int i=0;i<bindings.length();i++)if(!sha(bindings.getString(i)))throw new SecurityException("Exact original behavior mapping pin required.");
        String candidate=candidateTask==null?"":candidateTask,cp=candidateResultPin==null?"":candidateResultPin;
        if(!candidate.isEmpty()&&!sha(cp))throw new SecurityException("Exact original candidate construction Work result pin required.");
        if(candidate.isEmpty()&&!cp.isEmpty())throw new SecurityException("Candidate result pin supplied without original Work identity.");
        JSONObject result=ControlIndependentEvidenceSuiteAcquisition.acquire(app,tasks,store,project,conversation,objective,
            normalizedInput,normalizedOracle,candidate,cp,true,acquisitionScopeDigest,bindings,call);
        frozen(result);
        JSONObject suite=result.getJSONObject("suite"),input=result.getJSONObject("inputSuite");
        JSONObject scope=new JSONObject().put("schema",AUTH).put("project",project).put("conversation",conversation)
            .put("originalEvaluationObjective",objective).put("reviewedInputRefs",normalizedInput).put("reviewedOracleRefs",normalizedOracle)
            .put("candidateTaskId",candidate).put("candidateResultPin",cp).put("independentlyAuthoredOracleReviewed",true)
            .put("caseAcquisitionScopeDigest",acquisitionScopeDigest).put("selectedOriginalBindingDigests",bindings)
            .put("reviewedFullSuiteDigest",suite.getString("digest")).put("reviewedFullSuiteHostPin",pin(suite))
            .put("reviewedInputSuiteDigest",input.getString("digest")).put("reviewedInputSuiteHostPin",pin(input))
            .put("memoryReservationBytes",Math.max(192L<<20,Math.multiplyExact(Math.max(1L,result.getLong("originalEvidenceProjectionBytes")),12L)))
            .put("sourceDependencies",uniqueStrings(result.getJSONArray("sourceDependencies")))
            .put("hostEvidenceTaskDependencies",uniqueStrings(result.getJSONArray("hostEvidenceTaskDependencies")))
            .put("originalConversationBodiesCopiedIntoRequest",false).put("independentOracleValuesCopiedIntoRequest",false)
            .put("workerExecutionAuthorized",false).put("externalEffectsAuthorized",false).put("productionKernelActivationAuthorized",false);
        scope.put("reviewDigest",pin(scope));
        return new Prepared(scope,result);
    }
    static JSONObject review(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,String objective,
            JSONArray selectedInputRefs,JSONArray selectedOracleRefs,String candidateTask,String candidateResultPin,
            boolean independentlyAuthoredOracleReviewed,String acquisitionScopeDigest,JSONArray reviewedBindings,ControlNativeCognition.Kernel call)throws Exception{
        return assemble(app,tasks,store,project,conversation,objective,selectedInputRefs,selectedOracleRefs,candidateTask,candidateResultPin,
            independentlyAuthoredOracleReviewed,acquisitionScopeDigest,reviewedBindings,call).scope;
    }
    private static Prepared reload(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject scope,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject unsigned=new JSONObject(scope.toString());String expected=unsigned.getString("reviewDigest");unsigned.remove("reviewDigest");
        if(!AUTH.equals(scope.optString("schema"))||!sha(expected)||!expected.equals(pin(unsigned)))
            throw new SecurityException("Exact original independent behavior suite review required.");
        Prepared fresh=assemble(app,tasks,store,scope.getString("project"),scope.getString("conversation"),scope.getString("originalEvaluationObjective"),
            scope.getJSONArray("reviewedInputRefs"),scope.getJSONArray("reviewedOracleRefs"),scope.getString("candidateTaskId"),scope.getString("candidateResultPin"),
            scope.getBoolean("independentlyAuthoredOracleReviewed"),scope.getString("caseAcquisitionScopeDigest"),scope.getJSONArray("selectedOriginalBindingDigests"),call);
        if(!pin(fresh.scope).equals(pin(scope)))throw new SecurityException("Original behavior inputs, independent oracle evidence or reviewed exact mapping changed.");
        return fresh;
    }
    private static JSONObject request(JSONObject scope)throws Exception{
        return new JSONObject().put("operation",OP).put("hostIndependentSuiteWorkAuthority",AUTH).put("reviewedIndependentSuiteWork",scope)
            .put("project",scope.getString("project")).put("conversation_id",scope.getString("conversation"))
            .put("sourceDependencies",scope.getJSONArray("sourceDependencies")).put("hostEvidenceTaskDependencies",scope.getJSONArray("hostEvidenceTaskDependencies"))
            .put("memory_bytes",scope.getLong("memoryReservationBytes"));
    }
    static JSONObject admit(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject scope,ControlNativeCognition.Kernel call)throws Exception{
        return request(reload(app,tasks,store,scope,call).scope);
    }
    /** Runtime private authority route calls this only after full admit().
     * Recheck exact normalized request identity without repeating the native
     * source acquisition a second time before scheduling Work. */
    static void requireAdmittedRequest(JSONObject request)throws Exception{
        JSONObject scope=request.getJSONObject("reviewedIndependentSuiteWork"),unsigned=new JSONObject(scope.toString());
        String expected=unsigned.getString("reviewDigest");unsigned.remove("reviewDigest");
        if(!AUTH.equals(scope.optString("schema"))||!expected.equals(pin(unsigned))||!pin(request(scope)).equals(pin(request)))
            throw new SecurityException("Exact approved original independent suite Work request changed.");
    }
    static JSONObject quantum(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject request,ControlNativeCognition.Kernel call)throws Exception{
        if(!OP.equals(request.optString("operation"))||!AUTH.equals(request.optString("hostIndependentSuiteWorkAuthority"))||request.has("checkpoint"))
            throw new SecurityException("Exact approved original independent suite Work required.");
        JSONObject scope=request.getJSONObject("reviewedIndependentSuiteWork");
        Prepared current=reload(app,tasks,store,scope,call);
        JSONObject stable=new JSONObject(request.toString());
        for(String k:new String[]{"requestId","grant","memoryBytes"})stable.remove(k);
        if(!pin(request(current.scope)).equals(pin(stable)))throw new SecurityException("Exact approved independent suite Work request changed.");
        JSONObject result=current.result;
        // The output intentionally contains two distinct frozen artifacts;
        // export only inputSuite to the worker and keep suite in trusted
        // independent comparison. No runtime execution or publication here.
        return result.put("schema","asterion.control.durable-independent-intelligence-suite-work/1")
            .put("state","frozen-independent-intelligence-suite-retained").put("reviewedIndependentSuiteScopeDigest",scope.getString("reviewDigest"))
            .put("exactOriginalInputOnlySuiteSha256",scope.getString("reviewedInputSuiteDigest"))
            .put("exactOriginalTrustedOracleSuiteSha256",scope.getString("reviewedFullSuiteDigest"))
            .put("trustedOracleMustNotBeSentToEvaluatedWorker",true)
            .put("actualOriginalInputAndOracleSourcesRevalidated",true).put("workerExecutionEstablished",false)
            .put("wholeIntelligenceBehaviorEstablished",false).put("productionKernelActivationAuthorized",false)
            .put("publicationAuthorized",false).put("externalEffectsAuthorized",false).put("complete",true).put("objectiveComplete",false);
    }
    /** Reopen an exact settled durable suite before trusted export or oracle
     * comparison. A previously completed Work label is insufficient if an
     * original correction, source document or reference result was revoked. */
    static JSONObject current(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,
                              String taskId,String resultPin,ControlNativeCognition.Kernel call)throws Exception{
        if(!tasks.reviewedResultCurrent(taskId,resultPin,project,conversation))throw new SecurityException("Original independently acquired suite Work changed.");
        JSONObject task=tasks.task(taskId),req=task.getJSONObject("request"),result=task.getJSONObject("result");
        if(!OP.equals(req.optString("operation"))||!AUTH.equals(req.optString("hostIndependentSuiteWorkAuthority"))||
            !"asterion.control.durable-independent-intelligence-suite-work/1".equals(result.optString("schema"))||
            !"frozen-independent-intelligence-suite-retained".equals(result.optString("state"))||
            !resultPin.equals(pin(result)))throw new SecurityException("Select the exact retained original independent suite Work result.");
        JSONObject scope=req.getJSONObject("reviewedIndependentSuiteWork");
        Prepared fresh=reload(app,tasks,store,scope,call);
        if(!scope.getString("reviewDigest").equals(result.optString("reviewedIndependentSuiteScopeDigest"))||
            !pin(result.getJSONObject("suite")).equals(pin(fresh.result.getJSONObject("suite")))||
            !pin(result.getJSONObject("inputSuite")).equals(pin(fresh.result.getJSONObject("inputSuite")))||
            !tasks.reviewedResultCurrent(taskId,resultPin,project,conversation))
            throw new SecurityException("Original independent suite or its exact behavioral evidence changed.");
        return result;
    }
    static JSONObject workerInputOnly(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,
                                     String taskId,String resultPin,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject retained=current(app,tasks,store,project,conversation,taskId,resultPin,call);
        // Keep the entire trusted oracle out of the evaluated worker's input.
        return new JSONObject().put("schema","asterion.control.frozen-worker-input-only-suite-export/1")
            .put("taskId",taskId).put("resultPin",resultPin).put("inputSuite",retained.getJSONObject("inputSuite"))
            .put("fullSuiteDigest",retained.getString("exactOriginalTrustedOracleSuiteSha256"))
            .put("oracleValuesIncluded",false).put("workerExecutionAuthorized",false).put("externalEffectsAuthorized",false);
    }
}
