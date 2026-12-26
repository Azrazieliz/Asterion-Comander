package com.asterion.control;

import android.content.Context;
import org.json.*;
import java.util.*;

/** Cross-project competence transfer is an explicit origin/destination
 * source review. No original project example body, credential, tool grant
 * or activation permission is persisted in the destination Work request. */
final class ControlCrossProjectLearningWork {
    static final String OP="cognition.integration.cross_project_learning.work",NATIVE="cognition.integration.hybrid_workflow.cross_project_learning_study";
    static final String AUTH="asterion.control.owner-reviewed-cross-project-learning/1";
    private ControlCrossProjectLearningWork(){}
    private static String pin(JSONObject x)throws Exception{return ControlCognitiveTasks.requestSha256(x);}
    private static final ThreadLocal<Integer> DEPTH=ThreadLocal.withInitial(()->0);
    static JSONObject currentOrigin(ControlCognitiveTasks tasks,ControlCognitiveStore store,JSONObject lease,ControlNativeCognition.Kernel call)throws Exception{
        int depth=DEPTH.get();if(depth>=8)throw new SecurityException("Cross-project competence lineage too deep.");
        DEPTH.set(depth+1);
        try{
            JSONObject exact=ControlProjectCompetence.portableOrigin(tasks,store,lease.getString("originProject"),lease.getString("originAlias"),lease.getString("originRecordId"),call);
            if(!pin(exact.getJSONObject("lease")).equals(pin(lease)))throw new SecurityException("Retained original project competence was withdrawn or revised.");
            return exact;
        }finally{DEPTH.set(depth);}
    }
    static JSONObject choices(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,ControlNativeCognition engine,
            String originProject,String alias,String recordId,String destinationProject,String conversation,String objective,JSONArray selectedSources,
            ControlNativeCognition.Kernel call)throws Exception{
        if(originProject.equals(destinationProject)||destinationProject.isBlank()||conversation.isBlank()||objective.isBlank())
            throw new SecurityException("Select distinct source and destination projects with exact new original objective.");
        JSONObject origin=ControlProjectCompetence.portableOrigin(tasks,store,originProject,alias,recordId,call);
        JSONArray refs=ControlCompetenceAcquisitionWork.sourceRefs(store,destinationProject,selectedSources);
        JSONObject basis=ControlGoalWorkflowSynthesis.crossProjectLearningBasis(app,tasks,store,destinationProject,conversation,refs,origin.getJSONObject("lease"),call,false);
        return basis.put("originLease",origin.getJSONObject("lease")).put("reviewedDestinationSourceRefs",refs).put("originalDestinationObjective",objective)
            .put("originArtifactDescription",origin.getJSONObject("description")).put("externalEffectsAuthorized",false);
    }
    static JSONObject review(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,ControlNativeCognition engine,
            String originProject,String alias,String recordId,String destinationProject,String conversation,String objective,JSONArray selectedSources,
            JSONArray fitSourceIds,JSONArray evaluationSourceIds,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject basis=choices(app,tasks,store,engine,originProject,alias,recordId,destinationProject,conversation,objective,selectedSources,call);
        if(!Set.of("native-computation","source-work-method","conditional-research-method","conditional-source-synthesis-method","conditional-relation-abstraction")
            .contains(basis.getJSONObject("originLease").getString("artifactKind")))
            throw new SecurityException("Select an actually retained portable computation or source-backed reusable method.");
        JSONObject partition=ControlGoalWorkflowSynthesis.crossProjectLearningPartitions(basis,fitSourceIds,evaluationSourceIds);
        JSONObject scope=new JSONObject().put("schema",AUTH).put("originLease",basis.getJSONObject("originLease"))
            .put("project",destinationProject).put("conversation",conversation).put("originalDestinationObjective",objective)
            .put("reviewedDestinationSourceRefs",basis.getJSONArray("reviewedDestinationSourceRefs")).put("destinationPartitions",partition)
            .put("destinationSourceBasisDigest",basis.getString("destinationSourceBasisDigest")).put("sourceDependencies",basis.getJSONArray("sourceDependencies"))
            .put("hostEvidenceTaskDependencies",basis.getJSONArray("hostEvidenceTaskDependencies")).put("pureDestinationStudyOnly",true)
            .put("historicalSourceExampleBodiesCopiedIntoRequest",false).put("externalEffectsAuthorized",false).put("activationAuthorized",false);
        return scope.put("reviewDigest",pin(scope));
    }
    private static JSONObject request(JSONObject scope)throws Exception{return new JSONObject().put("operation",OP).put("hostCrossProjectLearningAuthority",AUTH)
        .put("reviewedCrossProjectLearning",scope).put("project",scope.getString("project")).put("conversation_id",scope.getString("conversation"))
        .put("sourceDependencies",scope.getJSONArray("sourceDependencies")).put("hostEvidenceTaskDependencies",scope.getJSONArray("hostEvidenceTaskDependencies")).put("memory_bytes",512L<<20);}
    static void requireAdmitted(JSONObject req)throws Exception{
        JSONObject scope=req.getJSONObject("reviewedCrossProjectLearning"),unsigned=new JSONObject(scope.toString());String expected=unsigned.getString("reviewDigest");unsigned.remove("reviewDigest");
        if(!AUTH.equals(scope.optString("schema"))||!expected.equals(pin(unsigned))||!pin(request(scope)).equals(pin(req)))throw new SecurityException("Exact original cross-project learning review changed.");
    }
    static JSONObject admit(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,ControlNativeCognition engine,JSONObject scope,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject lease=scope.getJSONObject("originLease"),partition=scope.getJSONObject("destinationPartitions");
        JSONObject fresh=review(app,tasks,store,engine,lease.getString("originProject"),lease.getString("originAlias"),lease.getString("originRecordId"),
            scope.getString("project"),scope.getString("conversation"),scope.getString("originalDestinationObjective"),scope.getJSONArray("reviewedDestinationSourceRefs"),
            partition.getJSONArray("fitSourceIds"),partition.getJSONArray("evaluationSourceIds"),call);
        if(!pin(fresh).equals(pin(scope)))throw new SecurityException("Origin competence or selected destination original sources changed.");
        return request(fresh);
    }
    static JSONObject quantum(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,ControlNativeCognition engine,JSONObject req,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject stable=new JSONObject(req.toString());for(String k:new String[]{"requestId","grant","memoryBytes","checkpoint"})stable.remove(k);requireAdmitted(stable);
        JSONObject scope=req.getJSONObject("reviewedCrossProjectLearning"),origin=currentOrigin(tasks,store,scope.getJSONObject("originLease"),call);
        JSONObject result=ControlGoalWorkflowSynthesis.crossProjectLearningQuantum(app,tasks,store,scope,origin,req.optJSONObject("checkpoint"),req.optJSONObject("grant"),call);
        currentOrigin(tasks,store,scope.getJSONObject("originLease"),call);
        if(!scope.getString("destinationSourceBasisDigest").equals(result.optString("destinationSourceBasisDigest"))||
            !result.getJSONArray("sourceDependencies").toString().equals(scope.getJSONArray("sourceDependencies").toString())||
            !result.getJSONArray("hostEvidenceTaskDependencies").toString().equals(scope.getJSONArray("hostEvidenceTaskDependencies").toString())||
            !Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"))||!Boolean.FALSE.equals(result.opt("activationAuthorized")))throw new SecurityException("Destination original source study changed.");
        return result.put("crossProjectOriginLease",scope.getJSONObject("originLease")).put("hostOriginalCompetenceSourcesRevalidated",true)
            .put("hostSelectedOriginalSourcesRevalidated",true).put("hostCrossProjectOriginRevalidated",true).put("complete",!"suspended".equals(result.optString("state"))).put("objectiveComplete",false);
    }
}
