package com.asterion.control;

import android.content.Context;
import org.json.*;

/** Durable reviewed original-source synthesis. Review binds source metadata
 * and content identities only; each actual execution reloads originals and
 * runs the same native synthesis as ordinary conversation. */
final class ControlSourceSynthesisWork {
    static final String OP="cognition.integration.source_synthesis.work";
    static final String NATIVE="cognition.integration.hybrid_workflow.source_synthesis";
    static final String AUTH="asterion.control.owner-reviewed-source-synthesis/1";
    private ControlSourceSynthesisWork(){}
    private static String pin(JSONObject x)throws Exception{return ControlCognitiveTasks.requestSha256(x);}
    static JSONObject review(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,ControlNativeCognition cognition,
            String project,String conversation,String objective,JSONArray selectedSources,ControlNativeCognition.Kernel call)throws Exception{
        if(project.isBlank()||conversation.isBlank()||objective.isBlank()||objective.length()>4096)
            throw new SecurityException("Exact original source study objective and scope required.");
        JSONArray refs=ControlCompetenceAcquisitionWork.sourceRefs(store,project,selectedSources);
        JSONObject basis=ControlGoalWorkflowSynthesis.sourceSynthesisBasis(app,tasks,store,project,conversation,refs,call,true);
        JSONObject scope=new JSONObject().put("schema",AUTH).put("project",project).put("conversation",conversation).put("originalObjective",objective)
            .put("reviewedSourceRefs",refs).put("sourceBasisDigest",basis.getString("sourceBasisDigest"))
            .put("sourceDependencies",basis.getJSONArray("sourceDependencies")).put("hostEvidenceTaskDependencies",basis.getJSONArray("hostEvidenceTaskDependencies"))
            .put("sourceTruthIndependentlyEstablished",false).put("rawOriginalSourceBodiesCopiedIntoRequest",false).put("externalEffectsAuthorized",false);
        return scope.put("reviewDigest",pin(scope));
    }
    private static JSONObject request(JSONObject scope)throws Exception{
        return new JSONObject().put("operation",OP).put("hostSourceSynthesisAuthority",AUTH).put("reviewedSourceSynthesis",scope)
            .put("project",scope.getString("project")).put("conversation_id",scope.getString("conversation"))
            .put("sourceDependencies",scope.getJSONArray("sourceDependencies")).put("hostEvidenceTaskDependencies",scope.getJSONArray("hostEvidenceTaskDependencies"))
            .put("memory_bytes",512L<<20);
    }
    static void requireAdmitted(JSONObject req)throws Exception{
        JSONObject scope=req.getJSONObject("reviewedSourceSynthesis"),unsigned=new JSONObject(scope.toString());String expected=unsigned.getString("reviewDigest");unsigned.remove("reviewDigest");
        if(!AUTH.equals(scope.optString("schema"))||!expected.equals(pin(unsigned))||!pin(request(scope)).equals(pin(req)))
            throw new SecurityException("Exact reviewed original source synthesis scope changed.");
    }
    static JSONObject admit(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,ControlNativeCognition cognition,
            JSONObject scope,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject current=review(app,tasks,store,cognition,scope.getString("project"),scope.getString("conversation"),scope.getString("originalObjective"),
            scope.getJSONArray("reviewedSourceRefs"),call);
        if(!pin(current).equals(pin(scope)))throw new SecurityException("Exact original synthesis selection changed.");
        return request(current);
    }
    static JSONObject quantum(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,ControlNativeCognition cognition,
            JSONObject req,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject stable=new JSONObject(req.toString());for(String k:new String[]{"requestId","grant","memoryBytes","checkpoint"})stable.remove(k);
        requireAdmitted(stable);
        JSONObject scope=req.getJSONObject("reviewedSourceSynthesis");
        JSONObject result=ControlGoalWorkflowSynthesis.sourceSynthesis(app,tasks,store,cognition,scope,req.optJSONObject("checkpoint"),req.optJSONObject("grant"),call);
        if(!scope.getString("sourceBasisDigest").equals(result.optString("sourceBasisDigest"))||
            !result.getJSONArray("sourceDependencies").toString().equals(scope.getJSONArray("sourceDependencies").toString())||
            !result.getJSONArray("hostEvidenceTaskDependencies").toString().equals(scope.getJSONArray("hostEvidenceTaskDependencies").toString())||
            !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized")))
            throw new SecurityException("Original source synthesis scope changed during computation.");
        boolean pending="suspended".equals(result.optString("state"));if(pending&&result.optJSONObject("checkpoint")==null)throw new SecurityException("Original source concept continuation missing.");return result.put("hostSelectedOriginalSourcesRevalidated",true).put("reviewedSourceSynthesisScopeDigest",scope.getString("reviewDigest"))
            .put("complete",!pending).put("objectiveComplete",false);
    }
}
