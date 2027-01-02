package com.asterion.control;

import android.content.Context;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.function.BooleanSupplier;
import org.json.JSONObject;

/** A revocable, read-only projection of the owner's selected canonical chat.
 * The native historical-owner document contract supplies provenance; no raw
 * sensor body, previous action or permission is transferred. Prior assistant replies remain attributed statements, not facts.
 * Only opaque digests are retained by the cross-runtime source registry. */
final class ElysiumCanonicalHistory {
    private ElysiumCanonicalHistory(){}
    record Pin(String project,String conversation,String rowPin,Map<String,String> sourceDigests,boolean partial){
        Pin{sourceDigests=Map.copyOf(sourceDigests);}
        boolean current(Context app)throws Exception{return ControlAssistantMemory.canonicalOwnerHistoryCurrent(app,project,conversation,rowPin);}
        boolean matches(JSONObject source)throws Exception{
            String root=source.getString("sourceRoot");return (root.startsWith("reviewed-project:")&&("document".equals(source.opt("kind"))||"typed-observation".equals(source.opt("kind")))||root.startsWith("reviewed-elysium-assistant-history:")&&"typed-observation".equals(source.opt("kind")))&&
                ControlCognitiveTasks.requestSha256(source).equals(sourceDigests.get(root));
        }
    }
    record Admission(Pin pin,List<JSONObject> sources){Admission{sources=List.copyOf(sources);}}
    static Admission open(Context app,String project,String conversation,String question,BooleanSupplier cancelled)throws Exception{
        if(cancelled.getAsBoolean()||!ControlAssistantPreferences.reuseHistory(app))return null;
        var history=ControlAssistantMemory.canonicalOwnerHistory(app,project,conversation,question,cancelled);if(history==null)return null;
        ControlReviewedEvidence exact=new ControlReviewedEvidence(app);
        exact.historicalOwnerPassages(project,new ControlAssistantMemory.HistoricalOwnerSearch(history.passages(),history.partial()),cancelled);
        List<JSONObject> sources=new ArrayList<>();Map<String,String> digests=new LinkedHashMap<>();
        for(int i=0;i<exact.sources().length();i++){
            JSONObject row=exact.sources().getJSONObject(i);String root=row.getString("sourceRoot");
            if(!root.startsWith("reviewed-project:")||!"document".equals(row.opt("kind"))||digests.put(root,ControlCognitiveTasks.requestSha256(row))!=null)throw new SecurityException("elysium_canonical_owner_source_changed");
            sources.add(row);
        }
        for(var reply:history.replies()){
            if(cancelled.getAsBoolean())throw new InterruptedException("elysium_canonical_assistant_history_revoked");
            JSONObject body=new JSONObject().put("schema","asterion.control.elysium-canonical-assistant-statement/1").put("actualOriginalProject",project)
                .put("actualOriginalConversation",conversation).put("actualOriginalAssistantMessage",reply.message()).put("actualOriginalPriorOwnerMessage",reply.ownerMessage())
                .put("actualOriginalPriorOwnerTextSha256",reply.ownerTextSha256()).put("actualOriginalAssistantTextSha256",reply.replyTextSha256())
                .put("actualOriginalMessageIndex",reply.messageIndex()).put("actualExactOriginalUtf16Start",reply.start()).put("actualExactOriginalUtf16End",reply.end())
                .put("actualCompleteOriginalAssistantMessage",reply.complete()).put("actualOriginalAssistantText",reply.text())
                .put("actualExactPassageSha256",ControlReviewedEvidence.sha(reply.text())).put("actualPriorAssistantRoleNotOwnerStatement",true)
                .put("currentSourceTruthEstablished",false).put("currentOwnerInstructionOrExecutionAuthorized",false).put("externalEffectsAuthorized",false);
            String raw=body.toString(),digest=ControlReviewedEvidence.sha(raw),root="reviewed-elysium-assistant-history:"+digest;
            JSONObject fact=new JSONObject().put("id",root+":source:fact").put("epistemic","observed").put("sources",new org.json.JSONArray().put(root))
                .put("atom",new JSONObject().put("predicate","elysium_prior_canonical_assistant_statement").put("arguments",new org.json.JSONArray().put(root).put(body)).put("negative",false));
            JSONObject source=new JSONObject().put("sourceRoot",root).put("sourceRevision",digest).put("sourceSha256",digest).put("kind","typed-observation").put("text",raw).put("facts",new org.json.JSONArray().put(fact)).put("rules",new org.json.JSONArray());
            if(digests.put(root,ControlCognitiveTasks.requestSha256(source))!=null)throw new SecurityException("elysium_canonical_assistant_source_changed");sources.add(source);
        }
        // Voice-origin transcripts are intentionally excluded from the
        // unlabelled historical-owner search. Reopen their exact approved
        // role pairs in this selected canonical row, with the original
        // marker/revision and source provenance, just as ordinary Control.
        var retained=ControlAssistantMemory.retainedElysiumHistory(app,project,conversation,cancelled);
        var voiceOnly=new ControlAssistantMemory.ElysiumHandoffSearch(retained.passages().stream().filter(p->ElysiumOrdinaryHandoff.VOICE.equals(p.originalInputOrigin())).toList(),retained.partial());
        ControlReviewedEvidence exactVoice=new ControlReviewedEvidence(app);exactVoice.retainedElysiumPassages(project,conversation,voiceOnly,cancelled);
        for(int i=0;i<exactVoice.sources().length();i++){
            JSONObject row=exactVoice.sources().getJSONObject(i);String root=row.getString("sourceRoot");
            if(!root.startsWith("reviewed-project:")||!("document".equals(row.opt("kind"))||"typed-observation".equals(row.opt("kind")))||digests.put(root,ControlCognitiveTasks.requestSha256(row))!=null)
                throw new SecurityException("elysium_canonical_voice_text_origin_changed");
            sources.add(row);
        }
        Pin pin=new Pin(project,conversation,history.rowPin(),digests,history.partial()||voiceOnly.partial());
        if(cancelled.getAsBoolean()||!pin.current(app))throw new InterruptedException("elysium_canonical_owner_history_revoked");
        return new Admission(pin,sources);
    }
}
