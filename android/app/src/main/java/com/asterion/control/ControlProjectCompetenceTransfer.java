package com.asterion.control;

import android.content.Context;
import org.json.*;

/** Fresh original task transfer of retained project methods. The retained
 * method record is revalidated at entry and completion; no historical
 * connector result, research value, or old invocation approval is reused. */
final class ControlProjectCompetenceTransfer {
    private ControlProjectCompetenceTransfer(){}
    static JSONObject research(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,ControlNativeCognition cognition,
                               String project,String conversation,String alias,String recordId,String freshObjective,JSONArray freshSources,
                               JSONArray freshResearch,JSONObject selectedStudy,String scopeDigest,JSONArray selectedHypothesisSkills,
                               JSONObject assessmentCheckpoint,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject method=ControlProjectCompetence.recipe(tasks,store,project,alias,recordId,call);
        if(!"conditional-research-method".equals(method.optString("artifactKind")))
            throw new SecurityException("Select actual retained explanatory research method.");
        JSONObject artifact=method.getJSONObject("artifact");
        JSONObject result=ControlGoalWorkflowSynthesis.explanatoryResearch(app,tasks,store,cognition,project,conversation,freshObjective,
            freshSources,freshResearch,selectedStudy,scopeDigest,null,artifact,selectedHypothesisSkills,assessmentCheckpoint,true,call);
        JSONObject current=ControlProjectCompetence.recipe(tasks,store,project,alias,recordId,call);
        if(!ControlCognitiveTasks.requestSha256(method).equals(ControlCognitiveTasks.requestSha256(current)))
            throw new SecurityException("Original reusable project research method changed.");
        return result.put("actualRetainedProjectMethodRecord",recordId).put("freshOriginalResearchObjective",freshObjective)
            .put("historicalSourceValuesReused",false).put("externalEffectsAuthorized",false);
    }
    static JSONArray sourceWorkChoices(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,
                                       String alias,String recordId,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject method=ControlProjectCompetence.recipe(tasks,store,project,alias,recordId,call);
        if(!"source-work-method".equals(method.optString("artifactKind")))throw new SecurityException("Select retained original source-work method.");
        return ControlContractEvidenceWork.freshChoices(app,tasks,store,project,method.getString("originTaskId"),method.getString("originResultPin"),call);
    }
    static JSONObject sourceWork(Context app,ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,
                                 String alias,String recordId,JSONArray freshResults,ControlNativeCognition.Kernel call)throws Exception{
        JSONObject method=ControlProjectCompetence.recipe(tasks,store,project,alias,recordId,call);
        if(!"source-work-method".equals(method.optString("artifactKind")))throw new SecurityException("Select retained original source-work method.");
        JSONObject plan=ControlContractEvidenceWork.prepareTransfer(app,tasks,store,project,method.getString("originTaskId"),
            method.getString("originResultPin"),freshResults,call);
        if(!ControlCognitiveTasks.requestSha256(method).equals(ControlCognitiveTasks.requestSha256(ControlProjectCompetence.recipe(tasks,store,project,alias,recordId,call))))
            throw new SecurityException("Original retained source-work method changed.");
        return plan;
    }
}
