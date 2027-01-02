package com.asterion.control;
import org.json.*;
/** Read-side Work continuity projection with independent source receipts.
 * Does not execute a task, test the native language parser or modify artifacts. */
public final class ControlSemanticTaskImpactTest{
    static final String ORIGINAL="utterance:"+"a".repeat(64),CORRECTION="utterance:"+"b".repeat(64);
    static JSONObject work(String id,String project,JSONArray roots,JSONArray deps)throws Exception{
        return new JSONObject().put("id",id).put("status","completed").put("createdAt",123L).put("operation","cognition.engineering.project").put("objective","Original retained task")
            .put("request",new JSONObject().put("operation","cognition.engineering.project").put("project",project)
                .put("sourceDependencies",roots).put("hostEvidenceTaskDependencies",deps))
            .put("result",new JSONObject().put("frozen",true));
    }
    static void require(boolean value,String detail){if(!value)throw new AssertionError(detail);}
    static JSONObject statement(String id,String text)throws Exception{return new JSONObject().put("id",id).put("kind","conversation").put("project","Project A").put("conversation_id","conversation-a").put("text",text).put("sha256",ControlReviewedEvidence.sha(text));}
    static boolean rejected(JSONObject state,String task,String marker){try{ControlSemanticTaskImpact.review(state,task,marker);return false;}catch(Exception expected){return true;}}
    public static void main(String[] args)throws Exception{
        JSONObject update=new JSONObject().put("schema","asterion.control.source-semantic-task-continuity/1")
            .put("taskSource",ORIGINAL).put("newEvidenceSource",CORRECTION).put("taskIdentity","original-purpose")
            .put("actualPendingConditionCount",1).put("directConditionChanges",new JSONArray()).put("actualComposedConditionChanges",new JSONArray())
            .put("reassessmentRequired",true).put("originalObjectiveModified",false).put("artifactModified",false)
            .put("actualExecutionPerformed",false).put("externalEffectsAuthorized",false);
        JSONObject entry=new JSONObject().put("taskSource",ORIGINAL).put("taskIdentity","original-purpose").put("lastReassessment",update);
        JSONObject context=new JSONObject().put("sourceDependencies",new JSONArray().put(ORIGINAL).put(CORRECTION))
            .put("discourse",new JSONObject().put("sourceSemanticTaskContinuity",new JSONArray().put(entry)));
        JSONObject record=new JSONObject().put("id","native-context-pinned").put("native_origin",ControlNativeCognition.SCHEMA)
            .put("predicate","native_semantic_context").put("active",true).put("project","Project A")
            .put("subject","conversation-a").put("scope","conversation:conversation-a").put("value",context);
        JSONObject sources=new JSONObject()
            .put(ORIGINAL,statement(ORIGINAL,"Décision: use three sensors."))
            .put(CORRECTION,statement(CORRECTION,"Non, quatre capteurs."));
        JSONObject state=new JSONObject().put("records",new JSONObject().put("native-context-pinned",record)).put("sources",sources);
        JSONObject target=work("work-target","Project A",new JSONArray().put(ORIGINAL),new JSONArray());
        JSONObject dependent=work("work-dependent","Project A",new JSONArray(),new JSONArray().put("work-target"));
        JSONObject unrelated=work("work-other","Project A",new JSONArray(),new JSONArray());
        JSONObject outside=work("work-outside","Project B",new JSONArray().put(ORIGINAL),new JSONArray().put("work-target"));
        JSONArray rows=new JSONArray().put(target).put(dependent).put(unrelated).put(outside);
        state.put("tasks",rows);JSONObject projection=ControlSemanticTaskImpact.project(state,rows);
        require(projection.getInt("affectedWorkCount")==2,"Exact task and dependency were not projected");
        require(target.has("semanticReassessment")&&dependent.has("semanticReassessment"),"Shared evidence not attached");
        require(!unrelated.has("semanticReassessment")&&!outside.has("semanticReassessment"),"Unrelated or cross-project Work was labeled");
        require(target.getJSONObject("result").getBoolean("frozen"),"Historic result was changed");
        String marker=ControlCognitiveTasks.requestSha256(target.getJSONObject("semanticReassessment"));
        JSONObject review=ControlSemanticTaskImpact.review(state,"work-target",marker);
        require(review.getJSONObject("originalStatement").getString("text").equals("Décision: use three sensors.")&&review.getJSONObject("correctiveStatement").getString("text").equals("Non, quatre capteurs."),"Original owner statements lost");
        require(review.getString("originalRecordedStatus").equals("completed")&&review.getBoolean("originalResultRecorded")&&!review.getBoolean("newExecutionAuthorized")&&!review.getBoolean("originalResultModified"),"Review changed the original Work or implied execution");
        require(ControlSemanticTaskImpact.review(state,"work-dependent",marker).getString("taskId").equals("work-dependent"),"Derived dependency review unavailable");
        require(rejected(state,"work-other",marker)&&rejected(state,"work-outside",marker),"Unrelated or cross-project source exposed");
        unrelated.put("semanticReassessment",target.getJSONObject("semanticReassessment"));require(rejected(state,"work-other",marker),"Forged projection without source dependency was admitted");unrelated.remove("semanticReassessment");
        String pin=review.getString("reviewDigest");target.put("status","running");require(!pin.equals(ControlSemanticTaskImpact.review(state,"work-target",marker).getString("reviewDigest")),"Original Work state change did not invalidate the review");target.put("status","completed");
        JSONObject quote=new JSONObject().put("actualOriginalConditionScope",new JSONObject().put("source",ORIGINAL).put("originalText","Décision").put("sourceSpan",new JSONArray().put(0).put(9)));
        require(ControlSemanticTaskImpact.exactConditionExcerpt(quote,review.getJSONObject("originalStatement")).equals("Décision"),"Actual UTF-8 quote lost");
        quote.getJSONObject("actualOriginalConditionScope").put("sourceSpan",new JSONArray().put(0).put(8));require(ControlSemanticTaskImpact.exactConditionExcerpt(quote,review.getJSONObject("originalStatement")).isEmpty(),"False original quotation admitted");
        sources.getJSONObject(CORRECTION).put("text","Tampered");require(rejected(state,"work-target",marker),"Tampered source content admitted");sources.put(CORRECTION,statement(CORRECTION,"Non, quatre capteurs."));
        update.put("actualPendingConditionCount",2);require(rejected(state,"work-target",marker),"Stale native reassessment admitted");update.put("actualPendingConditionCount",1);
        target.put("withheld",true);require(rejected(state,"work-target",marker),"Withheld Work admitted");target.remove("withheld");
        sources.remove(CORRECTION);
        require(rejected(state,"work-target",marker)&&ControlSemanticTaskImpact.project(state,rows).getInt("affectedWorkCount")==0&&!target.has("semanticReassessment"),"Revoked correction remained visible");
        System.out.println("semantic_task_impact: exact Work and dependency projection, unrelated/cross-project exclusion, withdrawn source removed");
    }
}
