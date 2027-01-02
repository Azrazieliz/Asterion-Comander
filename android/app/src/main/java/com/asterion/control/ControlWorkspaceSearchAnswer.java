package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.charset.StandardCharsets;
import java.util.UUID;
import java.util.function.BooleanSupplier;

/** A selected exact search occurrence identifies an existing retained source,
 * not a new conversation import or a rewritten excerpt. */
final class ControlWorkspaceSearchAnswer {
    interface Reasoner{JSONObject ask(JSONObject request,BooleanSupplier cancelled)throws Exception;}
    private static void stop(BooleanSupplier cancelled)throws InterruptedException{if(cancelled.getAsBoolean()||Thread.currentThread().isInterrupted())throw new InterruptedException("Workspace source question cancelled");}
    private static JSONObject current(Context app,ControlCognitiveStore store,String project,JSONObject hit)throws Exception{
        String id=hit.getString("sourceRoot"),sha=hit.getString("sourceSha256"),revision=hit.getString("sourceRevision");
        if(!NexusLibraryProtocol.sha(sha)||id.isBlank()||project==null||project.isBlank()||"*".equals(project))throw new SecurityException("Exact project original required");
        switch(hit.getString("sourceStore")){
            case "assistant"->{
                if(!revision.equals(sha)||!ControlAssistantMemory.projectSourceRevisionCurrent(app,project,id,sha))throw new SecurityException("Selected Chat source revoked or changed.");
                return new JSONObject().put("id",id).put("revision",revision).put("sha256",sha);
            }
            case "work"->{
                JSONObject source=store.sourceMetadataFor(java.util.List.of(id)).optJSONObject(id);
                if(source==null||!"project".equals(source.opt("kind"))||!project.equals(source.opt("project"))||
                    !source.optString("conversation_id","").isEmpty()||!revision.equals(source.opt("revision"))||!sha.equals(source.opt("sha256"))||
                    source.optLong("expiry_ms",Long.MAX_VALUE)<=System.currentTimeMillis())throw new SecurityException("Selected Work original revoked or changed.");
                return source;
            }
            default->throw new SecurityException("Unknown source owner");
        }
    }
    static JSONObject ask(Context app,ControlCognitiveStore store,String project,String literal,JSONObject hit,String question,Reasoner reasoner,BooleanSupplier cancelled)throws Exception{
        if(question==null||question.isBlank()||literal==null||literal.isEmpty())throw new IllegalArgumentException("Enter a question about this exact retained source.");
        stop(cancelled);JSONObject pin=current(app,store,project,hit);String id=pin.getString("id"),revision=pin.getString("revision"),sha=pin.getString("sha256");
        String held;
        if("assistant".equals(hit.getString("sourceStore")))held=ControlAssistantMemory.readProjectSource(app,project,id);
        else{
            // The search hit includes the exact authenticated UTF-16 extent.
            // Admit a conservative lower-bound reservation before materializing
            // the Work source; verify actual UTF-8 bytes afterward.
            ProjectSourceText.admitWholeSource(hit.getInt("sourceLengthUtf16"));
            JSONObject original=store.sourceSnapshot(id);if(original==null||!revision.equals(original.opt("revision"))||!sha.equals(original.opt("sha256")))throw new SecurityException("Selected Work source changed");held=original.getString("text");
        }
        long size=held.getBytes(StandardCharsets.UTF_8).length;ProjectSourceText.admitWholeSource(size);
        if(!sha.equals(ControlReviewedEvidence.sha(held))||held.length()!=hit.getInt("sourceLengthUtf16"))throw new SecurityException("Current retained source bytes changed.");
        int left=hit.getInt("excerptStartUtf16"),right=hit.getInt("excerptEndUtf16"),start=hit.getInt("matchStartUtf16"),end=hit.getInt("matchEndUtf16");
        if(left<0||start<left||end<start||right<end||right>held.length()||
            !hit.getString("exactExcerpt").equals(held.substring(left,right))||!literal.equals(held.substring(start,end)))
            throw new SecurityException("Original search occurrence changed.");
        stop(cancelled);current(app,store,project,hit);
        String root="reviewed-workspace-source:"+ControlReviewedEvidence.sha(hit.getString("sourceStore")+"\n"+project+"\n"+id+"\n"+revision+"\n"+sha);
        String invocation="workspace-source-question-"+UUID.randomUUID();
        JSONObject source=new JSONObject().put("sourceRoot",root).put("sourceRevision",revision).put("sourceSha256",sha)
            .put("kind","document").put("text",held).put("label",("assistant".equals(hit.getString("sourceStore"))?"Exact retained Chat text or document projection: ":"Exact retained Work original: ")+hit.getString("name"));
        JSONObject answer=reasoner.ask(new JSONObject().put("operation","cognition.interact").put("text",question).put("language","auto")
            .put("objectiveId",invocation).put("requestId",invocation).put("conversation_id",invocation).put("project",project)
            .put("reviewedSources",new JSONArray().put(source)),cancelled);
        stop(cancelled);current(app,store,project,hit);
        JSONObject reviewed=answer.optJSONObject("reviewedEvidence"),grounding=answer.optJSONObject("grounding");
        JSONArray receipts=reviewed==null?null:reviewed.optJSONArray("sourceReceipts");JSONObject receipt=receipts==null||receipts.length()!=1?null:receipts.getJSONObject(0);
        if(!"volatile-history-disabled".equals(answer.opt("retention"))||reviewed==null||reviewed.optInt("sourcesIntegrated")!=1||
            receipt==null||!root.equals(receipt.opt("sourceRoot"))||!revision.equals(receipt.opt("sourceRevision"))||!sha.equals(receipt.opt("sourceSha256"))||
            grounding==null||!Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted")))throw new SecurityException("Actual exact transient source reasoning unavailable.");
        return new JSONObject().put("schema","asterion.control.workspace-search-source-answer/1").put("sourceStore",hit.getString("sourceStore"))
            .put("sourceRoot",id).put("sourceRevision",revision).put("sourceSha256",sha).put("completeRetainedTextSupplied",true).put("nativeResult",answer)
            .put("newRetentionAuthorized",false).put("externalEffectsAuthorized",false);
    }
}
