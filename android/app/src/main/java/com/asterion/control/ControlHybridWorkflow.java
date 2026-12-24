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
        JSONObject clarification=plan.optJSONObject("collectionClarification");
        boolean resume=text.equals("resume hybrid workflow "+name)||clarification!=null&&text.startsWith("resume hybrid workflow "+name+" using collection ");
        if(clarification!=null){String raw=owner.optString("text","").trim(),prefix="resume hybrid workflow "+name+" using collection ";String choice=raw.substring(prefix.length());int fields=choice.toLowerCase(Locale.ROOT).indexOf(" with fields ");String path=fields<0?choice.trim():choice.substring(0,fields).trim();JSONObject originalFields=fields<0?new JSONObject():new JSONObject(choice.substring(fields+" with fields ".length()).trim());if(!ControlCognitiveTasks.requestSha256(originalFields).equals(ControlCognitiveTasks.requestSha256(clarification.getJSONObject("fieldChoices")))||!path.equals(clarification.optString("collectionPath"))||!Boolean.FALSE.equals(clarification.opt("externalEffectsAuthorized"))||!clarification.optString("ownerSource").equals(plan.optString("originalSource")))throw new SecurityException("exact_owner_collection_clarification_required");}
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
            sourceRoot=retained.getString("sourceRoot");state=new JSONObject().put("state","suspended").put("checkpoint",retained.getJSONObject("checkpoint"));JSONObject blocked=retained.getJSONObject("checkpoint").getJSONObject("body").optJSONObject("awaitingCollectionChoice");if(blocked!=null)state.put("blocker",blocked);
        }else state=invoke.call(new JSONObject().put("operation",PREFIX+"start").put("definition",definition).put("requestId",requestId).put("grant",grant));
        // A bounded quantum can issue exact nonmutating reads and pure native
        // steps. No arbitrary service URL, mutation, credential or device action.
        for(int quantum=0;quantum<8;quantum++){
            if(Thread.currentThread().isInterrupted())throw new InterruptedException("hybrid_workflow_cancelled");
            String status=state.optString("state");
            String blocker=state.optJSONObject("blocker")==null?"":state.getJSONObject("blocker").optString("kind");
            if("completed".equals(status)||"blocked".equals(status)||"primitive-grant".equals(blocker)||"owner-collection-clarification".equals(blocker)&&clarification==null)break;
            JSONObject checkpoint=state.getJSONObject("checkpoint");
            // Retain the last exact native checkpoint before asking the host
            // for anything. A failed or offline read does not erase prior work.
            cursors.put(name,new JSONObject().put("workflowDigest",digest).put("requestId",requestId).put("sourceRoot",sourceRoot).put("checkpoint",checkpoint));
            JSONObject step=new JSONObject().put("operation",PREFIX+"advance").put("checkpoint",checkpoint).put("grant",grant);if(clarification!=null){step.put("collectionClarification",clarification);clarification=null;}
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
            JSONArray receipts=state.getJSONArray("receipts");JSONObject outputs=state.getJSONObject("outputs");String display;
            JSONObject report=null,draft=ControlHybridDrafts.extracted(state);
            for(java.util.Iterator<String> it=outputs.keys();it.hasNext();){JSONObject value=outputs.optJSONObject(it.next());if(value!=null&&"asterion.control.source-evidence-document/1".equals(value.opt("schema"))&&"native-document-created".equals(value.opt("state"))&&Boolean.TRUE.equals(value.opt("actualConventionalDocumentEncoded"))&&Boolean.FALSE.equals(value.opt("publicationAuthorized"))&&Boolean.FALSE.equals(value.opt("externalEffectsAuthorized"))){if(report!=null)throw new SecurityException("ambiguous_hybrid_document_candidate");report=value;}}
            if(draft!=null){
                JSONObject drafts=discourse.optJSONObject("hybridReviewedDrafts");if(drafts==null)discourse.put("hybridReviewedDrafts",drafts=new JSONObject());
                drafts.put(name,new JSONObject().put("draft",draft).put("workflowDigest",digest).put("sourceRoot",sourceRoot).put("requestId",requestId));
                answers.put("reviewDraft",draft).put("authorizationPending",false).put("providerInvoked",false);display=ControlHybridDrafts.preview(name,draft);
            }else if(report!=null){
                JSONObject candidate=new JSONObject(report.toString()).put("sourceRoot",plan.getString("originalSource"));answers.put("candidate",candidate).put("publicationAuthorized",false);
                display="Created an editable Word document, Markdown report and visual evidence map from "+report.getJSONArray("sourceReceiptDigests").length()+" actual source observations. The exact artifacts are retained for review/export; nothing was published.";
            }else{display=ControlHybridFindings.renderExecution(state);if(display==null)display=outputs.toString();if(display.length()>12000)display=display.substring(0,12000)+" … (complete receipt retained)";}
            return result.put("state","answered").put("phase","done").put("blocked",false).put("blockKind",JSONObject.NULL).put("blocker",JSONObject.NULL).put("objectiveComplete",true)
                .put("answers",answers).put("answer","Executed hybrid workflow "+name+" through "+receipts.length()+(report==null?" actual read/native nodes. Results: ":" actual read/document nodes. Results: ")+display);
        }
        String detail=suspended?"The workflow retained its exact cursor. Resume hybrid workflow "+name+" to continue.":"The workflow stopped before completion; actual partial receipts are retained.";
        if(suspended&&state.optJSONObject("blocker")!=null&&"owner-collection-clarification".equals(state.getJSONObject("blocker").optString("kind")))detail="The actual source contained multiple possible collections or fields. Exact reads are retained. Candidate collection paths: "+state.getJSONObject("blocker").optJSONArray("candidatePaths")+". Say Resume hybrid workflow "+name+" using collection /chosenPath (with fields {\"/native/input\":\"/actualField\"} if needed).";
        if(suspended&&state.optJSONObject("blocker")!=null&&"primitive-grant".equals(state.getJSONObject("blocker").optString("kind")))detail="The exact source reads are retained. The next document or computation stage requires a larger admitted work grant; use the Work task to continue with resource admission.";
        return result.put("state","unresolved").put("phase","blocked").put("blocked",true).put("objectiveComplete",false).put("blockKind","hybrid-workflow-execution").put("blocker",new JSONObject().put("kind","hybrid-workflow-execution").put("detail",detail)).put("answers",answers).put("answer",detail);
    }
}
