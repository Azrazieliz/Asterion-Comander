package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Read the original durable engineering objective by exact owner-root and
 * conversation. Queue acknowledgement is never confused with a settled
 * computation. Only current reviewable Work receipts can be attached. */
final class ControlReviewedWorkProgress {
    private ControlReviewedWorkProgress(){}
    static JSONArray read(ControlCognitiveTasks tasks,String project,String conversation,String root)throws Exception{
        if(root==null||!root.matches("transient:[0-9a-f]{64}")||project==null||conversation==null||conversation.isBlank())
            throw new SecurityException("reviewed_local_work_progress_scope");
        JSONArray out=new JSONArray(),rows=tasks.snapshot().optJSONArray("tasks");
        for(int i=0;rows!=null&&i<rows.length();i++){
            JSONObject row=rows.optJSONObject(i),request=row==null?null:row.optJSONObject("request");
            JSONObject goal=request==null?null:request.optJSONObject("reviewedLocalWorkObjective");
            if(goal==null||!"asterion.control.reviewed-local-work/1".equals(goal.opt("schema"))||
                !root.equals(goal.opt("sourceRoot"))||!project.equals(request.opt("project"))||
                !conversation.equals(request.opt("conversation_id"))||row.optBoolean("deletionPending",false))continue;
            ControlReviewedLocalWork.Capability capability=ControlReviewedLocalWork.capability(goal.optJSONObject("plan"));
            if(capability==null)continue;
            String id=row.getString("id"),label=request.optString("repositoryId","Reviewed repository")+" @ "+request.optString("repositoryRevision");
            JSONObject summary=new JSONObject().put("taskId",id).put("name",label).put("capability",capability.id())
                .put("status",row.optString("status")).put("snapshotDigest",request.optString("retainedIndexDigest")).put("reviewable",false);
            JSONObject selection=ControlWorkEvidence.selection(row,project,conversation);
            if(selection!=null&&tasks.reviewedResultCurrent(id,selection.getString("resultDigest"),project,conversation))
                summary.put("reviewable",true).put("resultDigest",selection.getString("resultDigest")).put("reportedState",selection.optString("state"));
            out.put(summary);
        }
        return out;
    }
}
