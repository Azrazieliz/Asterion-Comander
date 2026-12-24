package com.asterion.control;
import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.Locale;

final class ControlHybridWorkflow {
    private static final String PREFIX="cognition.integration.hybrid_workflow.";
    private ControlHybridWorkflow(){}
    static JSONObject run(Context app,JSONObject owner,JSONObject result,ControlNativeCognition.Kernel invoke)throws Exception{
        JSONObject plan=result.getJSONObject("plan");
        String text=owner.optString("text","").toLowerCase(Locale.ROOT).trim(),name=plan.getString("name");
        boolean resume=text.equals("resume hybrid workflow "+name);
        if(!"hybrid-workflow-run".equals(plan.opt("kind"))||!(resume||text.equals("run hybrid workflow "+name)))
            throw new SecurityException("explicit_owner_hybrid_workflow_invocation_required");
        JSONObject context=result.getJSONObject("context"),discourse=context.getJSONObject("discourse");
        JSONObject graph=discourse.getJSONObject("hybridWorkflowCatalog").getJSONObject(name).getJSONObject("body").getJSONObject("definition"),definition=plan.getJSONObject("definition");
        if(!ControlCognitiveTasks.requestSha256(graph).equals(ControlCognitiveTasks.requestSha256(definition))||!Boolean.FALSE.equals(definition.getJSONObject("body").opt("externalEffectsAuthorized")))
            throw new SecurityException("exact_retained_hybrid_workflow_required");
        String requestId=plan.getString("request_id"),digest=definition.getString("digest");
        JSONObject cursors=discourse.optJSONObject("hybridWorkflowContinuations");if(cursors==null)discourse.put("hybridWorkflowContinuations",cursors=new JSONObject());
        JSONObject grant=owner.optJSONObject("grant");grant=grant==null?new JSONObject():new JSONObject(grant.toString());grant.put("steps",Math.max(1,Math.min(2500,grant.optLong("work",20000)/8)));
        JSONObject state;String sourceRoot=plan.getString("originalSource");
        if(resume){
            JSONObject retained=cursors.getJSONObject(name);
            if(!ControlCognitiveTasks.requestSha256(retained).equals(ControlCognitiveTasks.requestSha256(plan.getJSONObject("retainedContinuation")))||!digest.equals(retained.opt("workflowDigest"))||!requestId.equals(retained.opt("requestId")))
                throw new SecurityException("exact_hybrid_continuation_required");
            sourceRoot=retained.getString("sourceRoot");state=new JSONObject().put("state","suspended").put("checkpoint",retained.getJSONObject("checkpoint"));
        }else state=invoke.call(new JSONObject().put("operation",PREFIX+"start").put("definition",definition).put("requestId",requestId).put("grant",grant));
        // A bounded quantum can issue exact nonmutating reads and pure native
        // steps. No arbitrary service URL, mutation, credential or device action.
        for(int quantum=0;quantum<8;quantum++){
            if(Thread.currentThread().isInterrupted())throw new InterruptedException("hybrid_workflow_cancelled");
            String status=state.optString("state");
            if("completed".equals(status)||"blocked".equals(status))break;
            JSONObject checkpoint=state.getJSONObject("checkpoint");
            // Retain the last exact native checkpoint before asking the host
            // for anything. A failed or offline read does not erase prior work.
            cursors.put(name,new JSONObject().put("workflowDigest",digest).put("requestId",requestId).put("sourceRoot",sourceRoot).put("checkpoint",checkpoint));
            JSONObject step=new JSONObject().put("operation",PREFIX+"advance").put("checkpoint",checkpoint).put("grant",grant);
            if("awaiting-read".equals(status)||"awaiting-reads".equals(status)){
                boolean branch="awaiting-reads".equals(status);
                JSONObject read=branch?state.getJSONArray("requests").getJSONObject(0).getJSONObject("request"):state.getJSONObject("request");
                if(!java.util.Set.of("local-read","public-source-read").contains(read.optString("access"))||!Boolean.FALSE.equals(read.opt("externalEffectsAuthorized")))
                    throw new SecurityException("hybrid_read_only_capability_required");
                JSONObject live=ControlIntegrationServices.catalog(app,true);
                JSONObject observed=ControlIntegrationServices.read(app,live,read);
                String observationRoot="hybrid-observation:"+read.getString("request_id");
                // Submit each actual independent receipt immediately. If a
                // later peer is unavailable, this completed one is retained.
                if(branch)step.put("observations",new JSONArray().put(new JSONObject().put("receipt",observed).put("sourceRoot",observationRoot)));
                else step.put("observation",observed).put("sourceRoot",observationRoot);
            }else if(!"suspended".equals(status))throw new SecurityException("unknown_hybrid_state");
            state=invoke.call(step);
        }
        boolean complete="completed".equals(state.opt("state"))&&digest.equals(state.opt("workflowDigest"))&&requestId.equals(state.opt("requestId"))&&Boolean.FALSE.equals(state.opt("externalEffectsAuthorized"));
        boolean suspended=java.util.Set.of("suspended","awaiting-read","awaiting-reads").contains(state.optString("state"));
        if(suspended)cursors.put(name,new JSONObject().put("workflowDigest",digest).put("requestId",requestId).put("sourceRoot",sourceRoot).put("checkpoint",state.getJSONObject("checkpoint")));else cursors.remove(name);
        JSONObject answers=new JSONObject().put("status",complete?"hybrid-workflow-executed":suspended?"hybrid-workflow-suspended":"hybrid-workflow-blocked").put("execution",state).put("workflowDigest",digest).put("externalEffectsAuthorized",false);
        if(complete){
            JSONArray receipts=state.getJSONArray("receipts");String display=state.getJSONObject("outputs").toString();
            if(display.length()>12000)display=display.substring(0,12000)+" … (complete receipt retained)";
            return result.put("state","answered").put("phase","done").put("blocked",false).put("blockKind",JSONObject.NULL).put("blocker",JSONObject.NULL).put("objectiveComplete",true)
                .put("answers",answers).put("answer","Executed hybrid workflow "+name+" through "+receipts.length()+" actual read/native nodes. Results: "+display);
        }
        String detail=suspended?"The workflow retained its exact cursor. Resume hybrid workflow "+name+" to continue.":"The workflow stopped before completion; actual partial receipts are retained.";
        return result.put("state","unresolved").put("phase","blocked").put("blocked",true).put("objectiveComplete",false).put("blockKind","hybrid-workflow-execution").put("blocker",new JSONObject().put("kind","hybrid-workflow-execution").put("detail",detail)).put("answers",answers).put("answer",detail);
    }
}
