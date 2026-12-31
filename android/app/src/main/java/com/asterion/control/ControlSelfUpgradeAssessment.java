package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;

/** Read only an actually retained authenticated worker assessment for one
 * immutable Control self-source upgrade. Never starts or installs a build. */
final class ControlSelfUpgradeAssessment {
    static final String OP="cognition.integration.self_upgrade_assessment.work",NATIVE="cognition.engineering.self.source_upgrade.assess_worker",AUTH="asterion.control.owner-reviewed-self-upgrade-assessment/1";
    private static String pin(JSONObject v)throws Exception{return ControlCognitiveTasks.requestSha256(v);}
    private static JSONObject origin(Context app,ControlCognitiveTasks tasks,String id,String resultPin)throws Exception{
        JSONObject task=tasks.task(id),request=task.getJSONObject("request"),result=task.getJSONObject("result"),body=result.getJSONObject("selfSourceEvolutionTransaction").getJSONObject("body");
        if(!ControlSelfSourceWork.OP.equals(request.opt("operation"))||!java.util.Set.of("completed","blocked").contains(task.optString("status"))||task.optBoolean("workerActive")||task.optBoolean("deletionPending")||!task.optString("requestedControl").isEmpty()||!ElysiumInitiative.visible(task)||!resultPin.equals(pin(result))||!pin(body).equals(result.getJSONObject("selfSourceEvolutionTransaction").opt("digest"))||!ControlSelfSource.scope(app).getString("archiveIdentity").equals(body.opt("actualBaseBuiltSourceIdentity"))||body.has("actualBaseBuiltAssetInventorySha256")&&!ControlSelfSource.scope(app).optString("actualBuiltAssetInventorySha256").equals(body.optString("actualBaseBuiltAssetInventorySha256"))||!Boolean.FALSE.equals(body.opt("productionActivationAuthorized")))throw new SecurityException("Exact original built-source candidate changed.");
        return new JSONObject().put("body",body).put("request",request).put("objective",result.getString("originalControlSourceObjective"));
    }
    private static JSONObject fields(JSONObject origin)throws Exception{JSONObject b=origin.getJSONObject("body");return new JSONObject().put("transport",b.getString("transportBindingSha256")).put("built_source",b.getString("actualBaseBuiltSourceIdentity"));}
    static JSONObject choices(Context app,ControlCognitiveTasks tasks,String id,String resultPin)throws Exception{
        JSONObject original=origin(app,tasks,id,resultPin);String pair=ControlIntegrationServices.pairedScope(app);JSONObject observed=ControlIntegrationServices.priorBuildRead(app,pair,"projects.self_upgrade_choices",fields(original));origin(app,tasks,id,resultPin);
        JSONObject payload=observed.getJSONObject("payload");if(!pair.equals(ControlIntegrationServices.pairedScope(app))||!"asterion.control.self-upgrade-observation-choices/1".equals(payload.opt("schema"))||!Boolean.FALSE.equals(payload.opt("newBuildAuthorized")))throw new SecurityException("Unexpected paired worker self-upgrade receipt choices.");
        return new JSONObject().put("pairedScope",pair).put("choices",payload.getJSONArray("choices")).put("taskId",id).put("resultDigest",resultPin);
    }
    static JSONObject review(Context app,ControlCognitiveTasks tasks,String id,String resultPin,String pair,String receipt)throws Exception{
        JSONObject original=origin(app,tasks,id,resultPin);if(!pair.equals(ControlIntegrationServices.pairedScope(app))||!NexusLibraryProtocol.sha(receipt))throw new SecurityException("Exact current paired worker and selected receipt required.");JSONObject req=original.getJSONObject("request");JSONObject scope=new JSONObject().put("schema",AUTH).put("taskId",id).put("resultDigest",resultPin).put("pair",pair).put("receiptSha256",receipt).put("exactFields",fields(original))
            .put("originalObjective",original.getString("objective")).put("sourceDependencies",req.optJSONArray("sourceDependencies")==null?new JSONArray():req.getJSONArray("sourceDependencies")).put("newBuildAuthorized",false).put("externalEffectsAuthorized",false);
        return scope.put("reviewDigest",pin(scope));
    }
    static JSONObject admit(Context app,ControlCognitiveTasks tasks,JSONObject scope)throws Exception{
        JSONObject current=review(app,tasks,scope.getString("taskId"),scope.getString("resultDigest"),scope.getString("pair"),scope.getString("receiptSha256"));if(!pin(current).equals(pin(scope)))throw new SecurityException("Exact self-upgrade receipt scope changed.");
        return new JSONObject().put("operation",OP).put("project","Control").put("hostSelfUpgradeAssessmentAuthority",AUTH).put("reviewedSelfUpgradeAssessment",current).put("sourceDependencies",current.getJSONArray("sourceDependencies")).put("hostEvidenceTaskDependencies",new JSONArray().put(current.getString("taskId")));
    }
    static JSONObject quantum(Context app,ControlCognitiveTasks tasks,JSONObject request,ControlNativeCognition.Kernel call)throws Exception{
        if(!OP.equals(request.opt("operation"))||!AUTH.equals(request.opt("hostSelfUpgradeAssessmentAuthority")))throw new SecurityException("Exact owner-reviewed earlier self-upgrade receipt required.");
        JSONObject scope=request.getJSONObject("reviewedSelfUpgradeAssessment");admit(app,tasks,scope);JSONObject original=origin(app,tasks,scope.getString("taskId"),scope.getString("resultDigest")),input=fields(original);input.put("receipt_sha",scope.getString("receiptSha256"));
        JSONObject observed=ControlIntegrationServices.priorBuildRead(app,scope.getString("pair"),"projects.self_upgrade_receipt",input);admit(app,tasks,scope);
        JSONObject edits=new JSONObject();java.util.TreeSet<String> additions=new java.util.TreeSet<>();JSONArray changes=original.getJSONObject("body").getJSONArray("exactChangedFileTransaction");for(int i=0;i<changes.length();i++){JSONObject row=changes.getJSONObject(i);edits.put(row.getString("path"),row.getString("afterSha256"));if(row.has("beforeSha256")&&row.isNull("beforeSha256"))additions.add(row.getString("path"));}
        JSONObject query=new JSONObject().put("operation",NATIVE).put("workerObservation",observed).put("selectedReceiptSha256",scope.getString("receiptSha256")).put("actualChangedSourcePins",edits)
            .put("actualAddedSourcePaths",new JSONArray(additions)).put("approvedTransportSha256",input.getString("transport")).put("actualBuiltSourceIdentity",input.getString("built_source")).put("originalObjective",scope.getString("originalObjective"));
        JSONObject sourceScope=original.getJSONObject("request").getJSONObject("reviewedSelfSourceObjective"),failure=sourceScope.optJSONObject("failureBasis");
        if(failure!=null&&failure.has("actualUnifiedExperienceDeficiencyReview"))query.put("actualUnifiedExperienceConstructionScope",new JSONObject()
            .put("deficiencyDigest",failure.getJSONObject("actualUnifiedExperienceDeficiencyReview").getString("gapDigest"))
            .put("originalConstructionContentPins",failure.getJSONArray("originalUnifiedExperienceConstructionSourcePins"))
            .put("sourceDependencies",failure.getJSONArray("originalUnifiedExperienceSourceDependencies"))
            .put("originalOwnerReviewedFailureBasisDigest",failure.getString("basisDigest")).put("externalEffectsAuthorized",false));
        JSONObject actualGrant=request.optJSONObject("grant");if(actualGrant!=null&&actualGrant.optLong("memoryBytes")>0)query.put("grant",new JSONObject().put("memoryBytes",actualGrant.getLong("memoryBytes")));
        JSONObject result=call.call(query);
        admit(app,tasks,scope);if(!"asterion.control.self-upgrade-worker-assessment/1".equals(result.opt("schema"))||!Boolean.FALSE.equals(result.opt("productionKernelActivated"))||!Boolean.FALSE.equals(result.opt("actualWholeIntelligenceBehaviorEstablished")))throw new SecurityException("Unexpected independent self-upgrade observation.");
        return result.put("exactPairedWorkerReceiptRevalidated",true).put("actualOriginalSourceUpgradeTaskId",scope.getString("taskId")).put("complete",true).put("objectiveComplete",false);
    }
}
