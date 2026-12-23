package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Read the original durable engineering objective by exact owner-root and
 * conversation. Queue acknowledgement is never confused with a settled
 * computation. Only current reviewable Work receipts can be attached. */
final class ControlReviewedWorkProgress {
    private ControlReviewedWorkProgress(){}
    /** Follow only the single parent-bound candidate chain the owner
     * approved. A settled index is selectable, not a published revision. */
    static JSONObject isolatedDraft(ControlCognitiveTasks tasks,ControlCognitiveStore store,String project,String conversation,String maintenanceId)throws Exception{
        JSONObject parent=tasks.task(maintenanceId),request=parent.getJSONObject("request"),result=parent.optJSONObject("result");
        if(!ControlRepositoryAcquisition.MAINTENANCE_OPERATION.equals(request.opt("operation"))||
            !Boolean.TRUE.equals(request.opt("reviewedDraftContinuationAuthorized"))||!project.equals(request.opt("project"))||
            !request.optString("conversation_id","").isEmpty()&&!conversation.equals(request.opt("conversation_id")))return null;
        JSONObject progress=new JSONObject().put("schema","asterion.control.reviewed-draft-progress/1")
            .put("maintenanceTaskId",maintenanceId).put("status","awaiting assessment").put("reviewable",false).put("publicationAuthorized",false);
        JSONObject goal=request.optJSONObject("reviewedLocalWorkObjective");
        if(goal!=null)progress.put("originalGoalRoot",goal.optString("originalGoalSource",goal.optString("sourceRoot")));
        if(result==null)return progress;
        String parentDigest=ControlCognitiveTasks.requestSha256(result);
        if(!tasks.reviewedResultCurrent(maintenanceId,parentDigest,project,conversation))return progress.put("status","source unavailable");
        progress.put("status","awaiting assembly");
        if(parent.has("reviewedDraftContinuationStopped"))return progress.put("status",parent.optString("reviewedDraftContinuationStopped"));
        String assemblyId=parent.optString("reviewedDraftContinuationChild");
        if(assemblyId.isBlank())return progress;
        JSONObject assembly=tasks.task(assemblyId),assemblyRequest=assembly.getJSONObject("request");
        if(!ControlRepositoryAcquisition.ASSEMBLY_OPERATION.equals(assemblyRequest.opt("operation"))||
            !project.equals(assemblyRequest.opt("project"))||!maintenanceId.equals(assemblyRequest.opt("maintenanceTaskId"))||
            !parentDigest.equals(assemblyRequest.opt("maintenanceResultDigest"))||!maintenanceId.equals(assemblyRequest.opt("reviewedDraftParentTaskId"))||
            !parentDigest.equals(assemblyRequest.opt("reviewedDraftParentResultDigest")))return progress.put("status","source unavailable");
        progress.put("assemblyTaskId",assemblyId).put("status","assembly "+assembly.optString("status"));
        JSONObject assessed=assembly.optJSONObject("result");
        if(assessed==null)return progress;
        String assessmentDigest=ControlCognitiveTasks.requestSha256(assessed);
        if(!tasks.reviewedResultCurrent(assemblyId,assessmentDigest,project,conversation))return progress.put("status","source unavailable");
        if(!"draft-contracts-assessed".equals(assessed.opt("state"))||!Boolean.TRUE.equals(assessed.opt("compatibilityChecksPassed"))||
            !Boolean.FALSE.equals(assessed.opt("publicationAuthorized")))return progress.put("status","assembly not qualified");
        progress.put("status","awaiting isolated candidate index");
        if(assembly.has("reviewedDraftContinuationStopped"))return progress.put("status",assembly.optString("reviewedDraftContinuationStopped"));
        String candidateId=assembly.optString("reviewedDraftContinuationChild");
        if(candidateId.isBlank())return progress;
        JSONObject candidate=tasks.task(candidateId),candidateRequest=candidate.getJSONObject("request");
        if(!ControlRepositoryAcquisition.OPERATION.equals(candidateRequest.opt("operation"))||!project.equals(candidateRequest.opt("project"))||
            !assemblyId.equals(candidateRequest.opt("draftAssemblyTaskId"))||!assessmentDigest.equals(candidateRequest.opt("draftAssemblyResultDigest"))||
            !assemblyId.equals(candidateRequest.opt("reviewedDraftParentTaskId"))||!assessmentDigest.equals(candidateRequest.opt("reviewedDraftParentResultDigest")))
            return progress.put("status","source unavailable");
        progress.put("status","candidate "+candidate.optString("status"));
        JSONObject selection=ControlRepositoryEvidence.selection(candidate,project);
        if(selection==null)return progress;
        try{
            ControlRepositoryAcquisition.validateDraftIndexLineage(tasks,store,candidateRequest);
            if(!new ControlRepositoryEvidence.Lease(tasks,store,candidateId,selection.getString("snapshotDigest"),project,candidateRequest).current())
                throw new SecurityException("candidate_revoked");
            String baseId=request.getString("indexedFromTaskId"),baseDigest=request.getString("retainedIndexDigest");
            JSONObject base=tasks.task(baseId),baseSelection=ControlRepositoryEvidence.selection(base,project);
            if(baseSelection==null||!baseDigest.equals(baseSelection.opt("snapshotDigest"))||
                !new ControlRepositoryEvidence.Lease(tasks,store,baseId,baseDigest,project,base.getJSONObject("request")).current())
                throw new SecurityException("base_revoked");
            return progress.put("status","isolated candidate indexed").put("reviewable",true).put("base",baseSelection)
                .put("candidate",selection).put("assembly",new JSONObject().put("taskId",assemblyId).put("resultDigest",assessmentDigest)
                    .put("name","Assessed isolated source revision"));
        }catch(Exception revoked){return progress.put("status","source unavailable");}
    }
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
            JSONObject focus=request.optJSONObject("repositoryObjectiveFocus");
            if(focus!=null&&ControlCognitiveTasks.requestSha256(focus).equals(request.opt("repositoryFocusDigest"))){
                summary.put("objectiveFocus",new JSONObject().put("objective",focus.getString("objective")).put("directEntryCount",focus.getInt("directEntryCount")).put("affectedEntryCount",focus.getInt("affectedEntryCount")));
            }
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
