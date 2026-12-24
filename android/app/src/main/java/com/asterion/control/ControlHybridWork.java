package com.asterion.control;
import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.Locale;
import java.util.Set;

/** Owner-admitted durable hybrid Work. Existing encrypted native scheduler
 * retains each exact cursor and actual completed paired read receipt before
 * the next native quantum. No independent scheduler or execution authority. */
final class ControlHybridWork {
    static final String OPERATION="cognition.integration.hybrid_workflow.work";
    private static final String PREFIX="cognition.integration.hybrid_workflow.";
    private static final String AUTHORITY="asterion.control.owner-admitted-hybrid-work/1";
    private static final String CURSOR="asterion.control.hybrid-work-host-cursor/1";
    private ControlHybridWork(){}
    static JSONObject prepare(Context app,JSONObject owner,JSONObject result)throws Exception{
        JSONObject plan=result.getJSONObject("plan"),context=result.getJSONObject("context"),meaning=result.getJSONObject("meaning");
        String name=plan.getString("name"),text=owner.optString("text","").toLowerCase(Locale.ROOT).trim(),source=plan.getString("originalSource");
        if(!"awaiting-action".equals(result.opt("state"))||!"hybrid-workflow-background".equals(plan.opt("kind"))||!"invoke".equals(meaning.opt("act"))||!"owner-source-hybrid-workflow/1".equals(meaning.opt("composition"))||
            !("run hybrid workflow "+name+" in work").equals(text)||!source.equals(meaning.opt("utteranceSource")))
            throw new SecurityException("explicit_owner_hybrid_work_required");
        JSONObject definition=plan.getJSONObject("definition"),retained=context.getJSONObject("discourse").getJSONObject("hybridWorkflowCatalog").getJSONObject(name).getJSONObject("body").getJSONObject("definition");
        if(!ControlCognitiveTasks.requestSha256(retained).equals(ControlCognitiveTasks.requestSha256(definition))||!Boolean.FALSE.equals(definition.getJSONObject("body").opt("externalEffectsAuthorized")))
            throw new SecurityException("exact_owner_hybrid_work_definition_required");
        String run=plan.getString("request_id"),pin=ControlIntegrationServices.pairedScope(app);
        return new JSONObject().put("operation",OPERATION).put("hostHybridWorkAuthority",AUTHORITY).put("workflowName",name)
            .put("workflowDefinition",definition).put("workflowDigest",definition.getString("digest")).put("workflowRequestId",run)
            .put("ownerSource",source).put("pairedScopePin",pin).put("project",owner.optString("project","General")).put("conversation_id",owner.getString("conversation_id"));
    }
    private static void validateRequest(Context app,JSONObject request)throws Exception{
        if(!OPERATION.equals(request.opt("operation"))||!AUTHORITY.equals(request.opt("hostHybridWorkAuthority"))||!request.optString("workflowDigest").matches("[0-9a-f]{64}")||!request.optString("workflowName").matches("[a-z0-9_:-]{1,72}")||
            request.optString("ownerSource").isBlank()||request.optString("workflowRequestId").isBlank()||request.optString("conversation_id").isBlank())
            throw new SecurityException("host_owner_hybrid_work_authority_required");
        JSONObject definition=request.getJSONObject("workflowDefinition");
        if(!request.getString("workflowDigest").equals(definition.opt("digest"))||!Boolean.FALSE.equals(definition.getJSONObject("body").opt("externalEffectsAuthorized")))
            throw new SecurityException("exact_hybrid_work_definition_changed");
        if(!request.getString("pairedScopePin").equals(ControlIntegrationServices.pairedScope(app)))throw new SecurityException("paired_hybrid_work_authority_changed");
    }
    private static JSONObject verifyNativeCursor(JSONObject request,JSONObject state)throws Exception{
        JSONObject cp=state.getJSONObject("checkpoint"),body=cp.getJSONObject("body"),definition=body.getJSONObject("definition");
        if(!request.getString("workflowDigest").equals(definition.opt("digest"))||!request.getString("workflowRequestId").equals(body.opt("run"))||!ControlCognitiveTasks.requestSha256(definition).equals(ControlCognitiveTasks.requestSha256(request.getJSONObject("workflowDefinition"))))
            throw new SecurityException("exact_hybrid_work_cursor_changed");
        return cp;
    }
    private static JSONObject envelope(JSONObject request,JSONObject nativeState,JSONObject admittedRead)throws Exception{
        verifyNativeCursor(request,nativeState);
        return new JSONObject().put("schema",CURSOR).put("workflowDigest",request.getString("workflowDigest")).put("workflowRequestId",request.getString("workflowRequestId"))
            .put("pairedScopePin",request.getString("pairedScopePin")).put("ownerSource",request.getString("ownerSource")).put("nativeState",nativeState).put("admittedRead",admittedRead==null?JSONObject.NULL:admittedRead);
    }
    private static JSONObject suspended(JSONObject cp,String blocker)throws Exception{
        JSONObject nativeState=cp.getJSONObject("nativeState"),body=nativeState.getJSONObject("checkpoint").getJSONObject("body");
        JSONObject result=new JSONObject().put("schema","asterion.control.hybrid-work-task/1").put("state","suspended").put("complete",false).put("objectiveComplete",false)
            .put("checkpoint",cp).put("progress",new JSONObject().put("completedNodes",body.optInt("next")).put("phase",nativeState.optString("state")).put("actualReadReceiptRetained",cp.optJSONObject("admittedRead")!=null))
            .put("externalEffectsAuthorized",false);
        if(blocker!=null)result.put("blocker",new JSONObject().put("kind","paired-read-unavailable").put("detail",blocker));
        else if(nativeState.optJSONObject("blocker")!=null)result.put("blocker",nativeState.getJSONObject("blocker"));
        return result;
    }
    static JSONObject quantum(Context app,JSONObject request,ControlNativeCognition.Kernel invoke)throws Exception{
        validateRequest(app,request);JSONObject grant=request.optJSONObject("grant");grant=grant==null?new JSONObject():new JSONObject(grant.toString());
        grant.put("steps",Math.max(1,Math.min(20000,grant.optLong("work",20000))));
        JSONObject saved=request.optJSONObject("checkpoint"),nativeState;
        if(saved==null){
            nativeState=invoke.call(new JSONObject().put("operation",PREFIX+"start").put("definition",request.getJSONObject("workflowDefinition")).put("requestId",request.getString("workflowRequestId")).put("grant",grant));
            return suspended(envelope(request,nativeState,null),null);
        }
        if(!CURSOR.equals(saved.opt("schema"))||!request.getString("workflowDigest").equals(saved.opt("workflowDigest"))||!request.getString("workflowRequestId").equals(saved.opt("workflowRequestId"))||!request.getString("pairedScopePin").equals(saved.opt("pairedScopePin"))||!request.getString("ownerSource").equals(saved.opt("ownerSource")))
            throw new SecurityException("exact_owner_work_host_cursor_required");
        nativeState=saved.getJSONObject("nativeState");JSONObject cp=verifyNativeCursor(request,nativeState),admitted=saved.optJSONObject("admittedRead");
        String status=nativeState.optString("state");JSONObject step=new JSONObject().put("operation",PREFIX+"advance").put("checkpoint",cp).put("grant",grant);
        if(Set.of("awaiting-read","awaiting-reads").contains(status)){
            boolean frontier="awaiting-reads".equals(status);JSONObject plan=frontier?nativeState.getJSONArray("requests").getJSONObject(0).getJSONObject("request"):nativeState.getJSONObject("request");
            // Revalidate the serialized native cursor and pending plan before
            // a live read, not after. A retained wrapper cannot redirect the
            // paired request away from the native graph's exact next action.
            JSONObject checked=invoke.call(step);JSONObject checkedPlan=frontier?checked.getJSONArray("requests").getJSONObject(0).getJSONObject("request"):checked.getJSONObject("request");
            if(!status.equals(checked.opt("state"))||!ControlCognitiveTasks.requestSha256(plan).equals(ControlCognitiveTasks.requestSha256(checkedPlan)))throw new SecurityException("native_pending_hybrid_read_changed");
            if(!Set.of("local-read","public-source-read").contains(plan.optString("access"))||!Boolean.FALSE.equals(plan.opt("externalEffectsAuthorized")))throw new SecurityException("hybrid_work_read_authority_required");
            if(admitted==null){
                // The next scheduler checkpoint commits the actual receipt
                // BEFORE feeding it to Cognition. Restart cannot replace an
                // already-recorded observation with a newer provider result.
                try{
                    JSONObject observed=ControlIntegrationServices.read(app,ControlIntegrationServices.catalog(app,true),plan);
                    JSONObject exact=new JSONObject().put("requestId",plan.getString("request_id")).put("sourceRoot","hybrid-observation:"+plan.getString("request_id")).put("observation",observed);
                    return suspended(envelope(request,nativeState,exact),null);
                }catch(InterruptedException stopped){throw stopped;}catch(SecurityException revoked){throw revoked;}catch(Exception unavailable){return suspended(saved,"The existing paired worker read is unavailable; the exact pending workflow cursor is retained.");}
            }
            JSONObject observation=admitted.getJSONObject("observation");
            if(!plan.getString("request_id").equals(admitted.opt("requestId"))||!plan.getString("request_id").equals(observation.opt("requestId"))||!plan.getString("revision").equals(observation.opt("revision"))||!plan.getString("capability").equals(observation.opt("capability")))
                throw new SecurityException("exact_persisted_hybrid_read_receipt_required");
            if(frontier)step.put("observations",new JSONArray().put(new JSONObject().put("receipt",observation).put("sourceRoot",admitted.getString("sourceRoot"))));
            else step.put("observation",observation).put("sourceRoot",admitted.getString("sourceRoot"));
        }else if(!"suspended".equals(status)||admitted!=null)throw new SecurityException("invalid_hybrid_work_continuation");
        JSONObject result=invoke.call(step);String state=result.optString("state");
        if(Set.of("suspended","awaiting-read","awaiting-reads").contains(state))return suspended(envelope(request,result,null),null);
        boolean complete="completed".equals(state)&&request.getString("workflowDigest").equals(result.opt("workflowDigest"))&&request.getString("workflowRequestId").equals(result.opt("requestId"))&&Boolean.FALSE.equals(result.opt("externalEffectsAuthorized"));
        JSONObject output=new JSONObject().put("schema","asterion.control.hybrid-work-task/1").put("state",complete?"completed":"blocked").put("complete",complete).put("objectiveComplete",complete)
            .put("workflowDigest",request.getString("workflowDigest")).put("workflowRequestId",request.getString("workflowRequestId")).put("ownerSource",request.getString("ownerSource")).put("execution",result).put("externalEffectsAuthorized",false);
        if(complete){
            JSONObject values=result.getJSONObject("outputs"),report=null;for(java.util.Iterator<String> it=values.keys();it.hasNext();){JSONObject v=values.optJSONObject(it.next());if(v!=null&&"asterion.control.source-evidence-document/1".equals(v.opt("schema"))&&"native-document-created".equals(v.opt("state"))&&Boolean.FALSE.equals(v.opt("publicationAuthorized"))){if(report!=null)throw new SecurityException("ambiguous_work_document_candidate");report=v;}}
            if(report!=null)output.put("candidate",new JSONObject(report.toString()).put("sourceRoot",request.getString("ownerSource"))).put("publicationAuthorized",false);
            JSONObject draft=ControlHybridDrafts.extracted(result);if(draft!=null)output.put("reviewDraft",draft).put("ownerPayloadApprovalRequired",true).put("providerInvoked",false).put("reviewPreview","Draft only; exact payload retained for owner inspection. No action has run. The Work task does not grant or transfer action authority.");
        }
        return output;
    }
}
