package com.asterion.control;

import org.json.JSONObject;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;

/** Current accepted canonical foreground source, not a document or raster.
 * It is attached only at the actual native call boundary; the original
 * canonical request, Work task, checkpoints and history never contain the
 * captured signal or complete acoustic receipt. */
final class NativeConversationAcousticSource {
    private NativeConversationAcousticSource(){}
    private static final ConcurrentHashMap<String,Lease> ACTIVE=new ConcurrentHashMap<>();
    static final class Lease implements AutoCloseable {
        private NativeVoiceMicrophone.AcceptedPcmReceipt pcm;
        private NativeVoiceRuntime.Recognition recognition;
        private final String lease=UUID.randomUUID().toString();
        private String invocation="",source="",objective="";
        private JSONObject envelope;
        private boolean retired;
        Lease(NativeVoiceMicrophone.AcceptedPcmReceipt pcm,NativeVoiceRuntime.Recognition recognition){this.pcm=pcm;this.recognition=recognition;}
        synchronized void bind(JSONObject original,boolean durable){bind(original,durable,false);}
        synchronized void bindVisual(JSONObject original){bind(original,false,true);}
        private synchronized void bind(JSONObject original,boolean durable,boolean visual){
            if(retired||envelope!=null||pcm==null||recognition==null||recognition.nativeSource()==null||recognition.acousticRevisionReceipt()==null)return;
            try{
                String exact=original.getString("text"),requested=original.getString("language");boolean sourceLanguageMatches=requested.equals(recognition.language())||"auto".equals(requested)&&(visual||recognition.language().equals(original.optString("speechSourceLanguageHint")));
                if(!exact.equals(recognition.transcript())||!sourceLanguageMatches||!recognition.acquired()||!recognition.finalSegment())return;
                String root=durable?ControlNativeCognition.sourceIdentity(original):ControlNativeCognition.transientSourceIdentity(original);
                JSONObject capture=ElysiumReviewedVoiceSource.pcmReceipt(pcm),candidate=ElysiumReviewedVoiceSource.recognitionReceipt(pcm,exact,root,recognition.acousticRevisionReceipt(),capture);
                if(!candidate.has("actualNativeAcousticPrefixRevision"))return;
                String id=original.getString("requestId"),goal=original.getString("objectiveId");
                String scope=NexusLibraryProtocol.hash(new org.json.JSONArray().put(original.getString("project")).put(original.getString("conversation_id")).put(lease).toString().getBytes(java.nio.charset.StandardCharsets.UTF_8));
                JSONObject body=new JSONObject().put("schema","asterion.control.reviewed-native-dialogue-acoustic-source/1")
                    .put("actualForegroundSourceLease",lease).put("actualCanonicalConversationScopeSha256",scope)
                    .put("actualForegroundPcmCaptureReceipt",capture).put("actualNativeSpeechRecognitionCandidateReceipt",candidate)
                    .put("newMicrophoneOrScreenCaptureAuthorized",false).put("durableAudioOrConversationRetentionAuthorized",false);
                if(visual){
                    String packet=original.getString("sourcePacketLease"),conversation=original.getString("conversation_id");if(!ElysiumScreenUnderstanding.sourcePacketLeaseCurrent(conversation,packet))return;
                    boolean noScreen=original.optBoolean("actualForegroundConversationWithoutVisualCapture"),anchored=original.optBoolean("actualAnchoredForegroundConversation")||noScreen;org.json.JSONArray sources=original.getJSONArray("reviewedSources");
                    if(anchored){JSONObject anchor=sources.getJSONObject(0);if(!ElysiumScreenUnderstanding.foregroundConversationCurrent(conversation,anchor))return;
                        body.put("actualAnchoredForegroundSourcePacketLease",packet).put("actualOriginalForegroundConversationSourceRoot",anchor.getString("sourceRoot"));}
                    if(!noScreen){String raster=sources.getJSONObject(anchored?1:0).getString("sourceRoot");if(!raster.startsWith("reviewed-image:"))return;
                        body.put("actualVisualSourcePacketLease",packet).put("actualOriginalVisualRasterRoot",raster);}
                    else if(!ElysiumScreenUnderstanding.noActiveVisualAttachment(conversation))return;
                }
                JSONObject result=new JSONObject().put("actualOriginalSource",root).put("actualOriginalObjective",goal)
                    .put("actualInvocation",id).put("handle",recognition.nativeSource().handle()).put("epoch",recognition.nativeSource().epoch()).put("source",body);
                invocation=id;source=root;objective=goal;envelope=result;
                if(ACTIVE.putIfAbsent(id,this)!=null){envelope=null;invocation="";source="";objective="";}
            }catch(Exception|OutOfMemoryError unavailable){/* exact final typed transcript still follows the canonical path */}
            finally{pcm=null;recognition=null;}
        }
        private synchronized JSONObject forQuantum(JSONObject request){
            if(retired||envelope==null||!invocation.equals(request.optString("requestId"))||!source.equals(request.optString("sourceId"))||!objective.equals(request.optString("objectiveId")))return null;
            JSONObject candidate=envelope.optJSONObject("source").optJSONObject("actualNativeSpeechRecognitionCandidateReceipt");
            if(request.has("text")&&!candidate.optString("actualRecognitionCandidateText").equals(request.optString("text")))return null;
            return envelope;
        }
        @Override public synchronized void close(){if(retired)return;retired=true;if(!invocation.isEmpty())ACTIVE.remove(invocation,this);pcm=null;recognition=null;envelope=null;}
    }
    static JSONObject current(JSONObject request){
        if(!"cognition.interact".equals(request.optString("operation")))return null;
        Lease exact=ACTIVE.get(request.optString("requestId"));return exact==null?null:exact.forQuantum(request);
    }
}
