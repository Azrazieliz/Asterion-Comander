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
                !root.equals(goal.optString("originalGoalSource",goal.optString("sourceRoot")))||!project.equals(request.opt("project"))||
                !conversation.equals(request.opt("conversation_id"))||row.optBoolean("deletionPending",false))continue;
            ControlReviewedLocalWork.Capability capability=ControlReviewedLocalWork.capability(goal.optJSONObject("plan"));
            if(capability==null)continue;
            String id=row.getString("id"),label=request.optString("repositoryId","Reviewed repository")+" @ "+request.optString("repositoryRevision");
            JSONObject summary=new JSONObject().put("taskId",id).put("name",label).put("capability",capability.id())
                .put("status",row.optString("status")).put("snapshotDigest",request.optString("retainedIndexDigest")).put("reviewable",false);
            if(goal.has("snapshotDigest")){
                JSONArray selected=new JSONArray(),pins=request.optJSONArray("reviewedPlannedRepositoryPins");
                for(int j=0;pins!=null&&j<pins.length();j++){
                    JSONObject pin=pins.getJSONObject(j);
                    if(pin.optBoolean("selectedReference"))selected.put(new JSONObject().put("taskId",pin.getString("taskId"))
                        .put("snapshotDigest",pin.getString("snapshotDigest")).put("name",pin.getString("name")));
                }
                // Compatibility for a previously retained first-step receipt
                // without the new full-selection pin collection: only an
                // unambiguous original selected target can be restored.
                if(selected.length()==0&&pins==null&&goal.optJSONArray("originalGoalAtoms")!=null&&goal.getJSONArray("originalGoalAtoms").length()==1)
                    selected.put(new JSONObject().put("taskId",request.getString("indexedFromTaskId"))
                        .put("snapshotDigest",request.getString("retainedIndexDigest")).put("name",label));
                summary.put("plannedOperation",true).put("originalSelectedRepositories",selected);
                if(request.optJSONArray("reviewedGoalWorkPins")!=null)summary.put("originalReviewedWorkPins",request.getJSONArray("reviewedGoalWorkPins"));
                if(goal.optJSONObject("reviewedModelPin")!=null)summary.put("originalReviewedModelPin",goal.getJSONObject("reviewedModelPin"));
            }
            if(row.has("reviewedWorkflowLearningChild")){
                String child=row.getString("reviewedWorkflowLearningChild");
                JSONObject learning=new JSONObject().put("taskId",child).put("status","unavailable").put("reviewable",false);
                try{
                    JSONObject candidate=tasks.task(child),spec=candidate.getJSONObject("request");
                    if(ControlReviewedWorkflowLearning.retained(spec)&&root.equals(spec.opt("originalWorkGoalSource"))&&
                        project.equals(spec.opt("project"))&&conversation.equals(spec.opt("conversation_id"))){
                        learning.put("status",candidate.optString("status")).put("name","Learned engineering workflow");
                        JSONObject receipt=ControlWorkEvidence.selection(candidate,project,conversation);
                        if(receipt!=null&&"generalized-and-validated-on-supplied-evidence".equals(receipt.opt("state")))
                            learning.put("reviewable",true).put("resultDigest",receipt.getString("resultDigest"));
                    }
                }catch(IllegalArgumentException absent){/* Durable claim remains; no repeated learning. */}
                summary.put("workflowLearning",learning);
            }
            JSONObject selection=ControlWorkEvidence.selection(row,project,conversation);
            if(selection!=null&&tasks.reviewedResultCurrent(id,selection.getString("resultDigest"),project,conversation))
                summary.put("reviewable",true).put("resultDigest",selection.getString("resultDigest")).put("reportedState",selection.optString("state"));
            out.put(summary);
        }
        return out;
    }
}
