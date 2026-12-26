package com.asterion.control;
import org.json.*;
/** Read-side Work continuity projection with independent source receipts.
 * Does not execute a task, test the native language parser or modify artifacts. */
public final class ControlSemanticTaskImpactTest{
    static final String ORIGINAL="utterance:"+"a".repeat(64),CORRECTION="utterance:"+"b".repeat(64);
    static JSONObject work(String id,String project,JSONArray roots,JSONArray deps)throws Exception{
        return new JSONObject().put("id",id).put("status","completed")
            .put("request",new JSONObject().put("operation","cognition.engineering.project").put("project",project)
                .put("sourceDependencies",roots).put("hostEvidenceTaskDependencies",deps))
            .put("result",new JSONObject().put("frozen",true));
    }
    static void require(boolean value,String detail){if(!value)throw new AssertionError(detail);}
    public static void main(String[] args)throws Exception{
        JSONObject update=new JSONObject().put("schema","asterion.control.source-semantic-task-continuity/1")
            .put("taskSource",ORIGINAL).put("newEvidenceSource",CORRECTION).put("taskIdentity","original-purpose")
            .put("reassessmentRequired",true).put("originalObjectiveModified",false).put("artifactModified",false)
            .put("actualExecutionPerformed",false).put("externalEffectsAuthorized",false);
        JSONObject entry=new JSONObject().put("taskSource",ORIGINAL).put("taskIdentity","original-purpose").put("lastReassessment",update);
        JSONObject context=new JSONObject().put("sourceDependencies",new JSONArray().put(ORIGINAL).put(CORRECTION))
            .put("discourse",new JSONObject().put("sourceSemanticTaskContinuity",new JSONArray().put(entry)));
        JSONObject record=new JSONObject().put("id","native-context-pinned").put("native_origin",ControlNativeCognition.SCHEMA)
            .put("predicate","native_semantic_context").put("active",true).put("project","Project A")
            .put("subject","conversation-a").put("scope","conversation:conversation-a").put("value",context);
        JSONObject sources=new JSONObject()
            .put(ORIGINAL,new JSONObject().put("project","Project A"))
            .put(CORRECTION,new JSONObject().put("project","Project A"));
        JSONObject state=new JSONObject().put("records",new JSONObject().put("native-context-pinned",record)).put("sources",sources);
        JSONObject target=work("work-target","Project A",new JSONArray().put(ORIGINAL),new JSONArray());
        JSONObject dependent=work("work-dependent","Project A",new JSONArray(),new JSONArray().put("work-target"));
        JSONObject unrelated=work("work-other","Project A",new JSONArray(),new JSONArray());
        JSONObject outside=work("work-outside","Project B",new JSONArray().put(ORIGINAL),new JSONArray().put("work-target"));
        JSONArray rows=new JSONArray().put(target).put(dependent).put(unrelated).put(outside);
        JSONObject projection=ControlSemanticTaskImpact.project(state,rows);
        require(projection.getInt("affectedWorkCount")==2,"Exact task and dependency were not projected");
        require(target.has("semanticReassessment")&&dependent.has("semanticReassessment"),"Shared evidence not attached");
        require(!unrelated.has("semanticReassessment")&&!outside.has("semanticReassessment"),"Unrelated or cross-project Work was labeled");
        require(target.getJSONObject("result").getBoolean("frozen"),"Historic result was changed");
        sources.remove(CORRECTION);
        require(ControlSemanticTaskImpact.project(state,rows).getInt("affectedWorkCount")==0&&!target.has("semanticReassessment"),"Revoked correction remained visible");
        System.out.println("semantic_task_impact: exact Work and dependency projection, unrelated/cross-project exclusion, withdrawn source removed");
    }
}
