package com.asterion.control;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import org.json.JSONArray;
import org.json.JSONObject;

import java.nio.ByteBuffer;
import java.security.MessageDigest;
import java.util.Arrays;
import java.util.UUID;
import java.util.LinkedHashMap;
import java.util.ArrayList;
import java.util.Map;
import java.util.Set;
import java.util.HashSet;
import java.util.function.BooleanSupplier;

/** One explicitly frozen, consent-bound screen preview. Elysium uses Control's
 * actual visual evidence pipeline and transient native cognition, never a
 * separate engine, durable foreground conversation, arbitrary connector or action resolver.
 * Exact selected canonical owner history can be read as revocable evidence;
 * the raster and foreground sources are destroyed when the overlay retires. */
final class ElysiumScreenUnderstanding {
    private ElysiumScreenUnderstanding(){}
    interface Engine {
        JSONObject ask(JSONObject request,JSONObject context,Set<String> priorTurns,BooleanSupplier cancelled)throws Exception;
        default ElysiumCanonicalHistory.Admission canonicalOwnerHistory(String question,BooleanSupplier cancelled)throws Exception{return null;}
        default boolean canonicalOwnerHistoryAllowed(){return false;}
        default JSONObject observeLiveDemand(String exact,String acousticHint,JSONObject prior,BooleanSupplier cancelled)throws Exception{return null;}
        default JSONObject observeLiveDemand(String exact,String acousticHint,JSONObject prior,String invocation,String originalSource,String sourcePacketLease,JSONObject existingVoiceWindow,BooleanSupplier cancelled)throws Exception{return observeLiveDemand(exact,acousticHint,prior,cancelled);}
        default JSONObject observeVoicePrefix(NativeVoiceRuntime.ProvisionalHypothesis source,String invocation,JSONObject context,BooleanSupplier cancelled)throws Exception{return null;}
        default JSONObject ask(JSONObject request,JSONObject context,Set<String> priorTurns,BooleanSupplier cancelled,ControlNativeCognition.EphemeralProgress resume,
                               java.util.function.Consumer<ControlNativeCognition.EphemeralProgress> progress)throws Exception{
            if(resume!=null)throw new SecurityException("exact native continuation route required");
            return ask(request,context,priorTurns,cancelled);
        }
    }
    record ProgressPresentation(String nativePreview,String label,boolean resumable,boolean awaitingResources,String nativeProgressiveSpeechOffer){}
    // This registry retains only opaque foreground source lease identities,
    // never pixels, text, source bodies or memory. A permission change
    // rotates the cache generation without changing the discourse identity.
    private static final java.util.concurrent.ConcurrentHashMap<String,String> CURRENT_SOURCE_CACHE_LEASES=new java.util.concurrent.ConcurrentHashMap<>();
    private static final java.util.concurrent.ConcurrentHashMap<String,ElysiumCanonicalHistory.Pin> CURRENT_CANONICAL_OWNER_HISTORY=new java.util.concurrent.ConcurrentHashMap<>();
    static ElysiumCanonicalHistory.Pin canonicalOwnerHistoryPin(String foreground){return CURRENT_CANONICAL_OWNER_HISTORY.get(foreground);}
    private static final java.util.concurrent.ConcurrentHashMap<String,String> CURRENT_CHARACTER_KNOWLEDGE=new java.util.concurrent.ConcurrentHashMap<>();
    static boolean characterKnowledgeCurrent(String conversation,String root){return root!=null&&root.equals(CURRENT_CHARACTER_KNOWLEDGE.get(conversation));}
    private static final java.util.concurrent.ConcurrentHashMap<String,String> CURRENT_CHARACTER_REPRESENTATION=new java.util.concurrent.ConcurrentHashMap<>();
    static boolean characterRepresentationCurrent(String conversation,JSONObject source)throws Exception{
        String root=source.getString("sourceRoot"),pin=source.getString("sourceRevision");
        if(!root.equals(CURRENT_CHARACTER_REPRESENTATION.get(conversation))||!root.equals("reviewed-elysium-character-representation:"+pin)||!pin.equals(source.opt("sourceSha256"))||
            !"typed-observation".equals(source.opt("kind"))||source.getJSONArray("rules").length()!=0||source.getJSONArray("facts").length()!=1)return false;
        JSONObject body=new JSONObject(source.getString("text")),fact=source.getJSONArray("facts").getJSONObject(0),atom=fact.getJSONObject("atom");JSONArray args=atom.getJSONArray("arguments"),roots=fact.getJSONArray("sources");
        return "asterion.control.reviewed-elysium-character-representation/1".equals(body.opt("schema"))&&
            characterKnowledgeCurrent(conversation,body.getString("exactOwnerReviewedCharacterDocumentSource"))&&Boolean.TRUE.equals(body.opt("actualDisplayedSourceAuthorityReviewed"))&&
            Boolean.FALSE.equals(body.opt("speakerIdentityEstablished"))&&Boolean.FALSE.equals(body.opt("externalEffectsAuthorized"))&&
            "elysium_current_reviewed_character_representation".equals(atom.opt("predicate"))&&Boolean.FALSE.equals(atom.opt("negative"))&&"observed".equals(fact.opt("epistemic"))&&
            (root+":source:fact").equals(fact.opt("id"))&&roots.length()==1&&root.equals(roots.optString(0))&&args.length()==2&&root.equals(args.optString(0))&&body.toString().equals(args.getJSONObject(1).toString());
    }


    private static final java.util.concurrent.ConcurrentHashMap<String,java.util.Set<String>> CURRENT_UNTRANSCRIBED_ACOUSTIC_OBSERVATIONS=new java.util.concurrent.ConcurrentHashMap<>();
    static boolean untranscribedAcousticObservationCurrent(String conversation,String root){Set<String> observed=CURRENT_UNTRANSCRIBED_ACOUSTIC_OBSERVATIONS.get(conversation);return observed!=null&&observed.contains(root);}
    private static final java.util.concurrent.ConcurrentHashMap<String,java.util.Set<String>> CURRENT_VOICE_TEXT_CORRECTIONS=new java.util.concurrent.ConcurrentHashMap<>();
    static boolean voiceTextCorrectionSourceCurrent(String conversation,String root){Set<String> observed=CURRENT_VOICE_TEXT_CORRECTIONS.get(conversation);return observed!=null&&observed.contains(root);}
    private static final java.util.concurrent.ConcurrentHashMap<String,java.util.Set<String>> CURRENT_PRESENCE_RECEIPTS=new java.util.concurrent.ConcurrentHashMap<>();
    /** Exact source ownership of the adaptive frontier's successive prompts.
     * Each subsequent presentation depends on the earlier reviewed display
     * and actual accepted owner choice; the current display is not approval. */
    private static java.util.SortedSet<String> semanticFrontierDependencies(JSONObject record,Set<String> turns,Set<String> priorDisplays)throws Exception{
        String original=record.getString("originalSource"),prompt=record.optString("actualPromptSource",original),previous=original;
        if(!turns.contains(original)||!turns.contains(prompt))return null;
        java.util.SortedSet<String> roots=new java.util.TreeSet<>();roots.add(original);JSONArray history=record.optJSONArray("actualPriorNarrowingSelections");
        for(int i=0;history!=null&&i<history.length();i++){
            JSONObject row=history.getJSONObject(i);String choice=row.getString("actualChoiceSource"),display=row.getString("actualPriorReviewedDisplaySourceRoot"),text=row.getString("actualChoiceText");
            if(choice.equals(previous)||choice.equals(original)||!turns.contains(choice)||!previous.equals(row.getString("actualPriorPromptSource"))||
                !Boolean.TRUE.equals(row.opt("actualNotFinalSenseSelection"))||!NexusLibraryProtocol.hash(text.getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(row.getString("actualChoiceTextSha256"))||
                !display.startsWith("reviewed-elysium-presence:")||!priorDisplays.contains(display)||!roots.add(choice)||!roots.add(display))return null;
            previous=choice;
        }
        return previous.equals(prompt)?roots:null;
    }
    private static boolean semanticFrontierDisplaySchema(JSONObject body){
        String schema=body.optString("schema");return "asterion.control.elysium-native-semantic-frontier-display/1".equals(schema)||"asterion.control.elysium-native-semantic-frontier-display/2".equals(schema);
    }
    static boolean initiativeDisplayCurrent(String conversation,JSONObject source,Set<String> priorTurns)throws Exception{
        String root=source.getString("sourceRoot"),pin=source.getString("sourceRevision");Set<String> live=CURRENT_PRESENCE_RECEIPTS.get(conversation);
        if(live==null||!live.contains(root)||!root.equals("reviewed-elysium-presence:"+pin)||!pin.equals(source.opt("sourceSha256"))||!"typed-observation".equals(source.opt("kind"))||source.getJSONArray("rules").length()!=0||source.getJSONArray("facts").length()!=1)return false;
        String raw=source.getString("text");if(!pin.equals(NexusLibraryProtocol.hash(raw.getBytes(java.nio.charset.StandardCharsets.UTF_8))))return false;
        JSONObject body=new JSONObject(raw),fact=source.getJSONArray("facts").getJSONObject(0),atom=fact.getJSONObject("atom");JSONArray args=atom.getJSONArray("arguments"),roots=fact.getJSONArray("sources");
        boolean exactCommon=priorTurns.contains(body.optString("actualOriginalUtteranceSource"))&&
            Boolean.FALSE.equals(body.opt("ownerReadOrUnderstoodEstablished"))&&Boolean.FALSE.equals(body.opt("ownerApprovalOrNewExecutionEstablished"))&&Boolean.FALSE.equals(body.opt("externalEffectsAuthorized"))&&
            Boolean.FALSE.equals(atom.opt("negative"))&&"observed".equals(fact.opt("epistemic"))&&(root+":source:fact").equals(fact.opt("id"))&&
            roots.length()==1&&root.equals(roots.optString(0))&&args.length()==2&&root.equals(args.optString(0))&&body.toString().equals(args.getJSONObject(1).toString());
        if(!exactCommon)return false;
        if("asterion.control.elysium-native-completed-voice-delivery/1".equals(body.opt("schema"))){
            if(!"elysium_actual_native_voice_device_delivery_completed".equals(atom.opt("predicate"))||
                !Boolean.TRUE.equals(body.opt("actualForegroundAudioDeviceDrainObserved"))||!sourcePacketLeaseCurrent(conversation,body.optString("actualOriginalSourcePacketLease")))return false;
            JSONObject completed=body.getJSONObject("actualNativeDeviceDelivery");JSONArray dependencies=body.getJSONArray("actualSourceRoots");
            return completeVoiceDelivery(completed)&&dependencies.length()==2&&body.optString("actualOriginalReviewedVoiceSourceRoot").startsWith("reviewed-elysium-voice:")&&
                body.optString("actualOriginalReviewedVoiceSourceRoot").equals(dependencies.optString(0))&&body.optString("actualOriginalUtteranceSource").equals(dependencies.optString(1));
        }
        if("asterion.control.elysium-native-owner-interruption/1".equals(body.opt("schema"))){
            JSONObject event=body.getJSONObject("actualOwnerInterruption");String previous=body.getString("actualOriginalReviewedVoiceSourceRoot"),target=body.getString("actualTargetOrdinaryTextSource");JSONArray deps=body.getJSONArray("actualSourceRoots");
            return "elysium_actual_owner_native_dialogue_interruption".equals(atom.opt("predicate"))&&sourcePacketLeaseCurrent(conversation,body.optString("actualOriginalSourcePacketLease"))&&
                Boolean.TRUE.equals(body.opt("actualOrdinaryTextContinuationNotSpeech"))&&Boolean.TRUE.equals(event.opt("actualForegroundOwnerInterruptionTap"))&&Boolean.FALSE.equals(event.opt("actualPreviousReplyFullyHeardEstablished"))&&
                previous.startsWith("reviewed-elysium-voice:")&&previous.equals(event.optString("actualPreviousReviewedVoiceSourceRoot"))&&event.optLong("actualPreviousHostVoiceTurnEpoch",-1)>0&&event.optLong("actualOwnerInterruptionElapsedMs",-1)>=0&&
                target.startsWith("transient:")&&!target.equals(body.optString("actualOriginalUtteranceSource"))&&body.optString("actualTargetOrdinaryTextSha256").matches("[0-9a-f]{64}")&&deps.length()==3&&previous.equals(deps.optString(0))&&body.optString("actualOriginalUtteranceSource").equals(deps.optString(1))&&target.equals(deps.optString(2));
        }
        if("asterion.control.elysium-native-completed-text-delivery/1".equals(body.opt("schema"))){
            JSONObject offer=body.getJSONObject("actualNativeTextDeliveryOffer"),b=offer.getJSONObject("body");JSONArray deps=body.getJSONArray("actualSourceRoots");
            return "elysium_actual_native_text_delivery_completed".equals(atom.opt("predicate"))&&Boolean.TRUE.equals(body.opt("actualDisplayedInForeground"))&&sourcePacketLeaseCurrent(conversation,body.optString("actualOriginalSourcePacketLease"))&&
                "asterion.control.native-interrupted-text-delivery-offer/1".equals(b.opt("schema"))&&offer.optString("digest").matches("[0-9a-f]{64}")&&body.optString("actualOriginalUtteranceSource").equals(b.optString("actualContinuationOwnerSource"))&&
                body.optString("actualOriginalSourcePacketLease").equals(b.optString("actualSourcePacketLease"))&&body.optString("actualDisplayedCoreTextSha256").equals(b.optString("actualExactContinuationTextSha256"))&&body.optLong("actualDisplayedCoreTextByteExtent",-1)==b.optLong("actualExactContinuationTextByteExtent",-2)&&
                Boolean.TRUE.equals(b.opt("actualCompletePendingProofSetReRealized"))&&Boolean.FALSE.equals(b.opt("actualTextWasDisplayed"))&&Boolean.FALSE.equals(b.opt("newCaptureOrExternalExecutionAuthorized"))&&deps.toString().equals(b.getJSONArray("actualOriginalSourceRoots").toString());
        }
        if("asterion.control.elysium-native-completed-progressive-voice-delivery/1".equals(body.opt("schema"))){
            JSONObject delivery=body.getJSONObject("actualNativeProgressiveDeviceDelivery"),binding=delivery.getJSONObject("actualNativeProgressiveFinalBinding");JSONArray deliveryRoots=body.getJSONArray("actualSourceRoots");
            return "elysium_actual_native_progressive_voice_delivery_completed".equals(atom.opt("predicate"))&&sourcePacketLeaseCurrent(conversation,body.optString("actualOriginalSourcePacketLease"))&&completeProgressiveDelivery(delivery)&&
                body.optString("actualOriginalUtteranceSource").equals(binding.optString("actualOriginalOwnerSource"))&&body.optString("actualOriginalSourcePacketLease").equals(binding.optString("actualSourcePacketLease"))&&body.optString("actualOriginalReviewedVoiceSourceRoot").startsWith("reviewed-elysium-voice:")&&deliveryRoots.length()>=2;
        }
        if(!Boolean.TRUE.equals(body.opt("actualDisplayedInForeground")))return false;
        if("asterion.control.elysium-native-initiative-display/1".equals(body.opt("schema")))return "elysium_actual_native_initiative_displayed".equals(atom.opt("predicate"));
        if(semanticFrontierDisplaySchema(body)){
            if(!"elysium_actual_native_semantic_frontier_displayed".equals(atom.opt("predicate"))||!Boolean.FALSE.equals(body.opt("actualOwnerSelectionEstablished"))||
                !sourcePacketLeaseCurrent(conversation,body.optString("actualOriginalSourcePacketLease")))return false;
            String encoded=body.getString("actualNativeFrontierRecordEncoded");JSONObject reviewed=new JSONObject(encoded);JSONArray dependencies=body.getJSONArray("actualSourceRoots");
            String original=reviewed.getString("originalSource"),prompt=reviewed.optString("actualPromptSource",original);
            java.util.SortedSet<String> exact=semanticFrontierDependencies(reviewed,priorTurns,live);if(exact==null||dependencies.length()!=exact.size()||exact.contains(root))return false;
            int at=0;for(String dependency:exact)if(!dependency.equals(dependencies.getString(at++)))return false;
            boolean first="asterion.control.elysium-native-semantic-frontier-display/1".equals(body.getString("schema"));
            return NexusLibraryProtocol.hash(encoded.getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(body.optString("actualNativeFrontierRecordSha256"))&&
                "asterion.control.native-meaning-frontier-clarification/1".equals(reviewed.optString("schema"))&&Boolean.TRUE.equals(reviewed.opt("actualEphemeralElysiumContextOnly"))&&Boolean.FALSE.equals(reviewed.opt("externalEffectsAuthorized"))&&
                body.optString("actualOriginalSourcePacketLease").equals(reviewed.optString("actualEphemeralElysiumSourcePacketLease"))&&original.equals(body.optString("actualOriginalUtteranceSource"))&&
                body.optString("actualPresentedPromptSha256").equals(reviewed.optString("actualClarificationTextSha256"))&&
                (first?original.equals(prompt)&&exact.size()==1:!original.equals(prompt)&&prompt.equals(body.optString("actualPromptSource")));
        }
        if(!"asterion.control.elysium-native-acoustic-clarification-display/1".equals(body.opt("schema"))||
            !"elysium_actual_native_acoustic_clarification_displayed".equals(atom.opt("predicate"))||!Boolean.FALSE.equals(body.opt("actualOwnerSelectionEstablished")))return false;
        String encoded=body.getString("actualNativeClarificationEncoded");JSONObject reviewed=new JSONObject(encoded);
        if(!NexusLibraryProtocol.hash(encoded.getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(body.optString("actualNativeClarificationSha256"))||
            !"asterion.control.native-same-acoustic-path-meaning-clarification/1".equals(reviewed.optString("schema"))||
            !body.getString("actualOriginalUtteranceSource").equals(reviewed.optString("actualOriginalUtteranceSource"))||
            !body.getString("actualPresentedAnswerSha256").equals(reviewed.optString("actualFinalAnswerSha256"))||
            !sourcePacketLeaseCurrent(conversation,reviewed.optString("actualOriginalSourcePacketLease"))||
            !Boolean.TRUE.equals(reviewed.opt("actualCompleteSemanticReadingsCompared"))||!Boolean.FALSE.equals(reviewed.opt("otherCandidateAdmittedAsOwnerIntent"))||!Boolean.FALSE.equals(reviewed.opt("newCaptureOrExternalExecutionAuthorized")))return false;
        JSONArray dependencies=body.getJSONArray("actualSourceRoots");String voice=reviewed.optString("actualReviewedVoiceSourceRoot");
        return voice.startsWith("reviewed-elysium-voice:")&&dependencies.length()==2&&voice.equals(dependencies.optString(0))&&body.getString("actualOriginalUtteranceSource").equals(dependencies.optString(1));
    }
    static boolean completeVoiceDelivery(JSONObject receipt)throws Exception{
        if(receipt==null||!"asterion.control.native-observed-complete-expression-device-delivery/1".equals(receipt.optString("schema"))||
            !receipt.optString("actualNativeExpressionReceiptSha256").matches("[a-f0-9]{64}")||!receipt.optString("actualSpeakableTextSha256").matches("[a-f0-9]{64}")||
            receipt.optLong("actualPlaybackSourceHostTurnEpoch",0)<=0||receipt.optInt("actualPlaybackSampleRateHz",0)<=0||
            !Boolean.TRUE.equals(receipt.opt("actualNativePlannedDeviceStreamDrained"))||!Boolean.TRUE.equals(receipt.opt("actualPlaybackDeviceClosed"))||
            !Boolean.FALSE.equals(receipt.opt("heardWordsOrUnderstandingEstablished"))||!Boolean.FALSE.equals(receipt.opt("rawPcmOrAnswerRetained"))||
            !Boolean.FALSE.equals(receipt.opt("newCaptureOrExternalExecutionAuthorized")))return false;
        long frames=receipt.optLong("actualPlayedPcmFrames",0);if(frames<=0||frames!=receipt.optLong("actualAcceptedPcmFrames",-1)||
            frames!=receipt.optLong("actualWrittenPcmFrames",-1)||receipt.optLong("actualDroppedPcmFrames",-1)!=0)return false;
        JSONArray extents=receipt.getJSONArray("actualCompletedPlannedPhraseSourceByteSpans");long end=0;
        if(extents.length()==0)return false;
        for(int i=0;i<extents.length();i++){JSONArray span=extents.getJSONArray(i);long a=span.getLong(0),b=span.getLong(1);if(span.length()!=2||a<end||b<=a)return false;end=b;}
        return receipt.optLong("actualRenderedSourceByteBoundary",-1)==end;
    }
    static boolean completeProgressiveDelivery(JSONObject receipt)throws Exception{
        if(receipt==null||!"asterion.control.native-observed-progressive-expression-delivery/1".equals(receipt.optString("schema"))||!Boolean.TRUE.equals(receipt.opt("actualBothExactNativeSourceSegmentsDrained"))||!Boolean.FALSE.equals(receipt.opt("ownerReadOrUnderstoodEstablished"))||!Boolean.FALSE.equals(receipt.opt("newCaptureOrExternalExecutionAuthorized")))return false;
        JSONObject b=receipt.getJSONObject("actualNativeProgressiveFinalBinding"),prefix=receipt.optJSONObject("actualObservedPrefixDeviceReceipt"),tail=receipt.optJSONObject("actualObservedRemainderDeviceReceipt");long turn=receipt.optLong("actualPlaybackSourceHostTurnEpoch",-1);
        long head=b.optLong("actualExactPrefixUtf8Bytes",-1),start=b.optLong("actualExactFinalRemainderFromByte",-1),end=b.optLong("actualFullFinalSourceByteExtent",-1);
        if(!"asterion.control.native-progressive-speech-final-binding/1".equals(b.optString("schema"))||turn<=0||head<=0||start<head||end<start||!Boolean.FALSE.equals(b.opt("actualPlaybackOrOwnerUnderstandingEstablished"))||!Boolean.FALSE.equals(b.opt("newCaptureOrExternalExecutionAuthorized"))||!completeVoiceDelivery(prefix)||prefix.optLong("actualPlaybackSourceHostTurnEpoch",-2)!=turn||
            !b.optString("actualExactPrefixSha256").equals(prefix.optString("actualSpeakableTextSha256"))||!b.optString("actualPrefixExpressionSha256").equals(prefix.optString("actualNativeExpressionReceiptSha256"))||prefix.optLong("actualRenderedSourceByteBoundary",-1)!=head)return false;
        return end==start?tail==null&&b.isNull("actualRemainderExpressionSha256"):completeVoiceDelivery(tail)&&tail.optLong("actualPlaybackSourceHostTurnEpoch",-2)==turn&&b.optString("actualRemainderTextSha256").equals(tail.optString("actualSpeakableTextSha256"))&&b.optString("actualRemainderExpressionSha256").equals(tail.optString("actualNativeExpressionReceiptSha256"))&&tail.optLong("actualRenderedSourceByteBoundary",-1)==end-start;
    }
    /** A native source lexical frontier really asks for a choice. Retain the
     * exact question in text/voice presentations even where a generic
     * incomplete-answer label is also required. This is not completion. */
    static JSONObject semanticFrontierPrompt(JSONObject result){
        if(result==null)return null;
        try{
            JSONObject answers=result.optJSONObject("answers"),record=answers==null?null:answers.optJSONObject("actualSourceRoleClarification");
            JSONObject blocker=result.optJSONObject("blocker");String answer=result.optString("answer");
            if(record==null||blocker==null||!"unresolved".equals(result.optString("state"))||!"blocked".equals(result.optString("phase"))||!"clarification".equals(answers.optString("status"))||
                !"native-source-concept-clarification".equals(blocker.optString("kind"))||!"asterion.control.native-meaning-frontier-clarification/1".equals(record.optString("schema"))||
                !Boolean.TRUE.equals(record.opt("actualEphemeralElysiumContextOnly"))||!Boolean.FALSE.equals(record.opt("externalEffectsAuthorized")))return null;
            String text=record.optString("actualExactClarificationPrompt",answer);
            if(text.isBlank()||!answer.contains(text)||!NexusLibraryProtocol.hash(text.getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(record.optString("actualClarificationTextSha256")))return null;
            return new JSONObject().put("record",record).put("exactPrompt",text);
        }catch(Exception invalid){return null;}
    }
    private static final java.util.concurrent.ConcurrentHashMap<String,String> CURRENT_INITIATIVE_PREFERENCE=new java.util.concurrent.ConcurrentHashMap<>();
    static boolean initiativePreferenceCurrent(String conversation,JSONObject source)throws Exception{
        String root=source.getString("sourceRoot"),pin=source.getString("sourceRevision");if(!root.equals(CURRENT_INITIATIVE_PREFERENCE.get(conversation))||!root.equals("reviewed-elysium-initiative-preference:"+pin)||!pin.equals(source.opt("sourceSha256"))||!"typed-observation".equals(source.opt("kind"))||source.getJSONArray("rules").length()!=0||source.getJSONArray("facts").length()!=1)return false;
        String raw=source.getString("text");if(!pin.equals(NexusLibraryProtocol.hash(raw.getBytes(java.nio.charset.StandardCharsets.UTF_8))))return false;JSONObject body=new JSONObject(raw),fact=source.getJSONArray("facts").getJSONObject(0),atom=fact.getJSONObject("atom");JSONArray args=atom.getJSONArray("arguments"),roots=fact.getJSONArray("sources");
        return "asterion.control.elysium-foreground-initiative-preference/1".equals(body.optString("schema"))&&conversation.equals(body.optString("actualForegroundConversation"))&&Boolean.TRUE.equals(body.opt("actualOwnerSelectedContextualInitiativeSpeech"))&&Boolean.TRUE.equals(body.opt("foregroundOnly"))&&Boolean.FALSE.equals(body.opt("newCaptureOrExternalExecutionAuthorized"))&&Boolean.FALSE.equals(body.opt("externalEffectsAuthorized"))&&"elysium_owner_explicit_foreground_initiative_preference".equals(atom.optString("predicate"))&&Boolean.FALSE.equals(atom.opt("negative"))&&"observed".equals(fact.optString("epistemic"))&&(root+":source:fact").equals(fact.optString("id"))&&roots.length()==1&&root.equals(roots.optString(0))&&args.length()==2&&root.equals(args.optString(0))&&body.toString().equals(args.getJSONObject(1).toString());
    }
    static boolean sourcePacketLeaseCurrent(String conversation,String scope){return scope!=null&&scope.equals(CURRENT_SOURCE_CACHE_LEASES.get(conversation));}
    private static final java.util.concurrent.ConcurrentHashMap<String,ElysiumCameraSource.Pin> CURRENT_CAMERA_PHOTOS=new java.util.concurrent.ConcurrentHashMap<>();
    private static final java.util.concurrent.ConcurrentHashMap<String,String> CURRENT_NATIVE_SCREEN_DETAILS=new java.util.concurrent.ConcurrentHashMap<>();
    static boolean nativeScreenDetailCurrent(String conversation,JSONObject original)throws Exception{
        String detail=ElysiumNativeScreenDetail.detailPin(original),current=CURRENT_NATIVE_SCREEN_DETAILS.get(conversation);
        return detail.isEmpty()?current==null:detail.equals(current);
    }
    static ElysiumCameraSource.Pin cameraPhotoPin(String conversation){return CURRENT_CAMERA_PHOTOS.get(conversation);}
    private static final java.util.concurrent.ConcurrentHashMap<String,String> CURRENT_NO_SCREEN_FOREGROUND=new java.util.concurrent.ConcurrentHashMap<>();
    private static final java.util.concurrent.ConcurrentHashMap<String,java.util.Set<String>> CURRENT_VISUAL_ATTACHMENT_RECEIPTS=new java.util.concurrent.ConcurrentHashMap<>();
    private static final java.util.concurrent.ConcurrentHashMap<String,String> ACTIVE_VISUAL_ATTACHMENT=new java.util.concurrent.ConcurrentHashMap<>();
    static boolean noActiveVisualAttachment(String conversation){return !ACTIVE_VISUAL_ATTACHMENT.containsKey(conversation);}
    static boolean visualAttachmentCurrent(String conversation,JSONObject source,boolean requireActive)throws Exception{
        String raw=source.getString("text"),pin=NexusLibraryProtocol.hash(raw.getBytes(java.nio.charset.StandardCharsets.UTF_8)),root=source.getString("sourceRoot");Set<String> live=CURRENT_VISUAL_ATTACHMENT_RECEIPTS.get(conversation);
        if(live==null||!live.contains(root)||requireActive&&!root.equals(ACTIVE_VISUAL_ATTACHMENT.get(conversation))||!root.equals("reviewed-elysium-presence:"+pin)||!pin.equals(source.optString("sourceRevision"))||!pin.equals(source.optString("sourceSha256"))||!"typed-observation".equals(source.optString("kind"))||source.getJSONArray("facts").length()!=1||source.getJSONArray("rules").length()!=0)return false;
        JSONObject b=new JSONObject(raw),f=source.getJSONArray("facts").getJSONObject(0),a=f.getJSONObject("atom");JSONArray args=a.getJSONArray("arguments"),roots=f.getJSONArray("sources");
        return "asterion.control.elysium-foreground-visual-attachment/1".equals(b.optString("schema"))&&conversation.equals(b.optString("actualForegroundConversation"))&&b.optString("actualForegroundConversationSourceRoot").equals(CURRENT_NO_SCREEN_FOREGROUND.get(conversation))&&b.optString("actualReviewedFrozenOriginalRasterRoot").matches("reviewed-image:[a-f0-9]{64}")&&b.optLong("actualFrozenPreviewElapsedMs",-1)>=0&&b.optLong("actualCaptureGeneration",-1)>=0&&b.optInt("actualNativeWidth",0)>0&&b.optInt("actualNativeHeight",0)>0&&Boolean.TRUE.equals(b.opt("actualOwnerExplicitlySelectedExistingScreenPreview"))&&Boolean.TRUE.equals(b.opt("actualExistingCaptureConsentRevalidated"))&&Boolean.FALSE.equals(b.opt("newCaptureOrExternalExecutionAuthorized"))&&Boolean.FALSE.equals(b.opt("durableVisualOrConversationRetentionAuthorized"))&&
            "elysium_actual_owner_attached_reviewed_screen_source".equals(a.optString("predicate"))&&Boolean.FALSE.equals(a.opt("negative"))&&"observed".equals(f.optString("epistemic"))&&(root+":source:fact").equals(f.optString("id"))&&roots.length()==1&&root.equals(roots.optString(0))&&args.length()==2&&root.equals(args.optString(0))&&b.toString().equals(args.getJSONObject(1).toString());
    }

    static boolean foregroundConversationCurrent(String conversation,JSONObject source)throws Exception{
        String raw=source.getString("text"),pin=NexusLibraryProtocol.hash(raw.getBytes(java.nio.charset.StandardCharsets.UTF_8)),root=source.getString("sourceRoot");
        if(!root.equals(CURRENT_NO_SCREEN_FOREGROUND.get(conversation))||!root.equals("reviewed-elysium-presence:"+pin)||!pin.equals(source.optString("sourceRevision"))||!pin.equals(source.optString("sourceSha256"))||!"typed-observation".equals(source.optString("kind"))||source.getJSONArray("facts").length()!=1||source.getJSONArray("rules").length()!=0)return false;
        JSONObject b=new JSONObject(raw),f=source.getJSONArray("facts").getJSONObject(0),a=f.getJSONObject("atom");JSONArray args=a.getJSONArray("arguments"),roots=f.getJSONArray("sources");
        return "asterion.control.elysium-owner-opened-foreground-conversation/1".equals(b.optString("schema"))&&conversation.equals(b.optString("actualForegroundConversation"))&&b.optLong("actualForegroundConversationOpenedElapsedMs",-1)>=0&&Boolean.TRUE.equals(b.opt("actualOwnerOpenedForegroundConversation"))&&Boolean.FALSE.equals(b.opt("actualVisualObservationSelected"))&&Boolean.FALSE.equals(b.opt("newMicrophoneOrScreenCaptureAuthorized"))&&Boolean.FALSE.equals(b.opt("durableConversationRetentionAuthorized"))&&Boolean.FALSE.equals(b.opt("externalEffectsAuthorized"))&&
            "elysium_actual_owner_opened_foreground_conversation".equals(a.optString("predicate"))&&Boolean.FALSE.equals(a.opt("negative"))&&"observed".equals(f.optString("epistemic"))&&(root+":source:fact").equals(f.optString("id"))&&roots.length()==1&&root.equals(roots.optString(0))&&args.length()==2&&root.equals(args.optString(0))&&b.toString().equals(args.getJSONObject(1).toString());
    }
    /** Exact already-authorized capture scope observed at the owner's opening
     * gesture. A later publication may enter the dialogue only within this
     * same session and geometry generation; no display permission is minted. */
    record OpeningVisualScope(long session,long generation,ControlScreenContext.Session capture){
        static OpeningVisualScope current(){
            CaptureService.Frame frame=CaptureService.currentFrame(ControlScreenContext.FRESH_MS);long session=CaptureService.activeSession();
            ControlScreenContext.Session capture=CaptureService.observationSession(frame);
            return frame==null||session<=0||capture==null?null:new OpeningVisualScope(session,frame.generation,capture);
        }
        CaptureService.Frame published(){
            CaptureService.Frame frame=CaptureService.currentFrame(ControlScreenContext.FRESH_MS);
            return frame!=null&&CaptureService.activeSession()==session&&frame.generation==generation&&CaptureService.observationSession(frame)==capture?frame:null;
        }
    }
    static final class Lease implements AutoCloseable {
        private final Context app;
        private volatile long captureSession,generation,frozenElapsed;
        private volatile ControlScreenContext.Session capture;
        private final BooleanSupplier foregroundOnly;
        private volatile int originalWidth,originalHeight,expectedWidth,expectedHeight;
        private final long foregroundOpened;private JSONObject foregroundAnchor,activeAttachment;
        private final LinkedHashMap<String,JSONObject> visualAttachmentReceipts=new LinkedHashMap<>();
        private volatile boolean sourceChangeInProgress;
        private volatile boolean contextualPreviewTurns;
        private final String frameIdentity;
        private byte[] encoded,decodedRaster;
        private ElysiumNativeScreenDetail.Snapshot nativeDetail;
        private final HashSet<String> nativeDetailAnalyses=new HashSet<>();
        private void retireNativeDetail(){if(nativeDetail!=null)nativeDetail.close();nativeDetail=null;nativeDetailAnalyses.clear();CURRENT_NATIVE_SCREEN_DETAILS.remove(conversation());}
        private String decodedRasterPin,sourceCacheScope,activeInvocation;
        private boolean sourceCacheRegistered;
        private volatile long sourceCacheGeneration;
        private final HashSet<String> leaseRetiredSourceRoots=new HashSet<>();
        private final ControlSourceVisualObjectiveEvidence.FrozenTransport rawTransport=new ControlSourceVisualObjectiveEvidence.FrozenTransport();
        private long sourceGeneration,turnGeneration;
        private record PendingDialogue(JSONObject original,JSONObject prior,Set<String> priorTurns,Object tracking,long sourceGeneration,String packetDigest,
                                       ControlNativeCognition.EphemeralProgress nativeProgress){}
        private PendingDialogue pendingDialogue;
        private String pausedVoiceTextHandoffInvocation;
        private static String packetPin(JSONArray sources)throws Exception{return ControlCognitiveTasks.requestSha256(new JSONObject().put("reviewedSources",sources));}
        private synchronized boolean pendingCurrent(){
            PendingDialogue pending=pendingDialogue;if(pending==null||!pending.nativeProgress().resumable()||!current()||pending.sourceGeneration()!=sourceGeneration||discourse!=pending.prior()||
                !utteranceSources.equals(pending.priorTurns())||pending.tracking()!=null&&!capture.trackingReviewCurrent(pending.tracking()))return false;
            return sourcePacketLeaseCurrent(conversation(),pending.nativeProgress().sourcePacketLease());
        }
        synchronized boolean resumeAvailable(){return activeInvocation==null&&pendingCurrent();}
        /** A missing transport result is not proof that the original
         * objective became meaningless. Retain only the exact independently
         * accepted native cursor, with the current source packet and lease. */
        private synchronized boolean currentCheckpointForMissingResult(JSONObject request,long generation){
            PendingDialogue pending=pendingDialogue;if(pending==null||generation!=sourceGeneration||!pendingCurrent()||
                !pending.original().optString("requestId").equals(request.optString("requestId")))return false;
            try{return pending.nativeProgress().matches(request)&&pending.packetDigest().equals(packetPin(currentReviewedSources()));}catch(Exception revoked){return false;}
        }
        synchronized ProgressPresentation resumableFailurePresentation(){
            return resumeAvailable()?pendingPresentation():null;
        }
        synchronized String pendingQuestion(){return pendingCurrent()?pendingDialogue.original().optString("text",""):"";}
        synchronized ProgressPresentation pendingPresentation(){
            if(!pendingCurrent())return null;var p=pendingDialogue.nativeProgress();return new ProgressPresentation(p.preview(),p.label(),p.resumable(),p.resourcePaused(),null);
        }
        private void rememberProgress(JSONObject original,JSONObject prior,Set<String> turns,Object tracking,long generation,String packet,
                                      ControlNativeCognition.EphemeralProgress result,BooleanSupplier stop,java.util.function.Consumer<ProgressPresentation> observer){
            try{
                synchronized(this){
                    if(stop.getAsBoolean()||!current()||generation!=sourceGeneration||!original.getString("requestId").equals(activeInvocation)||!result.matches(original))return;
                    // Retain one exact checkpoint only. The native result is
                    // already owned by this turn; no duplicated source or
                    // speculative durable history is constructed.
                    pendingDialogue=new PendingDialogue(original,prior,turns,tracking,generation,packet,result);
                }
                if(observer!=null&&!stop.getAsBoolean())observer.accept(new ProgressPresentation(result.preview(),result.label(),result.resumable(),result.resourcePaused(),original.optBoolean("nativeSpeechExpressionRequested")?result.progressiveSpeechOffer(original):null));
            }catch(Exception|OutOfMemoryError unavailable){/* No fabricated progress or checkpoint. */}
        }
        private final LinkedHashMap<String,JSONObject> cameraSources=new LinkedHashMap<>();
        private ElysiumCameraSource.Pin cameraPin;
        private ElysiumCameraSource.WorkingRaster cameraWorkingRaster;
        private String firstCameraObjective;
        private final HashSet<String> cameraAcquiredObjectives=new HashSet<>(),cameraLocalAnalyses=new HashSet<>();
        synchronized boolean cameraRasterAvailable(){return cameraWorkingRaster!=null;}
        private void wipeCameraRaster(){if(cameraWorkingRaster!=null)cameraWorkingRaster.close();cameraWorkingRaster=null;firstCameraObjective=null;cameraAcquiredObjectives.clear();cameraLocalAnalyses.clear();}

        synchronized boolean hasCameraPhoto(){return cameraPin!=null;}
        boolean attachCameraPhoto(ElysiumCameraHandoff.Photo photo,BooleanSupplier cancelled)throws Exception{
            final String anchor;
            synchronized(this){if(!anchoredForeground()||!current()||hasVisualObservation()||sourceChangeInProgress||cancelled.getAsBoolean())return false;
                sourceChangeInProgress=true;anchor=foregroundAnchor.getString("sourceRoot");}
            ElysiumCameraSource.Admission admitted=null;boolean committed=false;
            try{
                admitted=ElysiumCameraSource.collect(app,photo,conversation(),anchor,foregroundOpened,()->cancelled.getAsBoolean()||!current());
                synchronized(this){
                    if(admitted==null||cancelled.getAsBoolean()||!current()||hasVisualObservation()||!ElysiumCameraSource.permission(app))return false;
                    long bytes=0;for(JSONObject source:admitted.sources())bytes=Math.addExact(bytes,sourceBytes(source));if(bytes>additionalSourceBudget())return false;
                    detachCameraPhoto();cancelActiveTurn();pendingDialogue=null;sourceGeneration++;
                    for(JSONObject source:admitted.sources())cameraSources.put(source.getString("sourceRoot"),source);
                    cameraPin=admitted.pin();cameraWorkingRaster=admitted.workingRaster();firstCameraObjective=ControlReviewedEvidence.sha(photo.question());CURRENT_CAMERA_PHOTOS.put(conversation(),cameraPin);committed=true;return true;
                }
            }finally{if(!committed&&admitted!=null)admitted.close();synchronized(this){sourceChangeInProgress=false;}}
        }
        synchronized void detachCameraPhoto(){
            if(cameraPin==null)return;CURRENT_CAMERA_PHOTOS.remove(conversation(),cameraPin);cameraPin=null;wipeCameraRaster();
            cancelActiveTurn();pendingDialogue=null;sourceGeneration++;previousNativeVisualContext=null;
            String before=sourceCacheScope;retireSources(cameraSources);
            if(before!=null&&sourceCacheScope==null){discourse=null;lastCommittedUtteranceSource=null;utteranceSources.clear();voiceSources.clear();retireUntranscribedAcousticSources();presenceReceipts.clear();CURRENT_PRESENCE_RECEIPTS.remove(conversation());visualAttachmentReceipts.clear();CURRENT_VISUAL_ATTACHMENT_RECEIPTS.remove(conversation());formingVoice=null;interruptedVoice=null;interruptedNativeFrontier=null;}
            try{prunePresenceReceipts();}catch(Exception unavailable){}
        }
        /** Acquire additional exact observations of the owner-selected still,
         * never a new camera frame and never a screen source. The encoded
         * camera output is already gone; only this bounded decoded original
         * may be borrowed while the foreground photo permission remains. */
        private void enrichCameraPhoto(String question,BooleanSupplier cancelled)throws Exception{
            final String key=ControlReviewedEvidence.sha(question);final ElysiumCameraSource.Pin selected;final ElysiumCameraSource.WorkingRaster raster;final JSONObject original;final Set<String> priorLocal;final boolean nativePrior;
            synchronized(this){
                check(cancelled);selected=cameraPin;raster=cameraWorkingRaster;
                if(selected==null||raster==null)return;
                if(key.equals(firstCameraObjective)){firstCameraObjective=null;return;}
                firstCameraObjective=null;
                original=cameraSources.get(selected.image());if(original==null||!("reviewed-image:"+raster.pin).equals(selected.image()))throw new SecurityException("elysium_camera_original_raster_changed");priorLocal=Set.copyOf(cameraLocalAnalyses);nativePrior=cameraAcquiredObjectives.contains(key);
                if(nativePrior&&!ElysiumFrozenSourceReobservation.needed(original,question,priorLocal))return;
            }
            byte[] rgb=raster.copy();if(rgb==null)return;
            BooleanSupplier stop=()->cancelled.getAsBoolean()||!current()||cameraPhotoPin(conversation())!=selected||!ElysiumCameraSource.permission(app);
            try{
                if(stop.getAsBoolean())throw new InterruptedException("elysium_camera_photo_revoked");
                JSONObject enriched=new JSONObject(original.toString());
                boolean pixel=ControlImageMeasurements.exactPixelObjective(question);
                if(pixel){
                    ControlImageMeasurements.Result actual=ControlImageMeasurements.inspect(question,raster.originalWidth,raster.originalHeight,raster.width,raster.height,rgb,stop);
                    addFacts(enriched,ControlImageEvidence.source(raster.pin,raster.originalWidth,raster.originalHeight,raster.width,raster.height,actual));
                }
                ElysiumFrozenSourceReobservation.Outcome local=ElysiumFrozenSourceReobservation.needed(enriched,question,priorLocal)?ElysiumFrozenSourceReobservation.observe(enriched,raster.originalWidth,raster.originalHeight,raster.width,raster.height,rgb,question,priorLocal,stop):new ElysiumFrozenSourceReobservation.Outcome(Set.of(),false);
                ControlSourceVisualObjectiveEvidence.Result computed=null;
                try{if(!nativePrior)computed=ControlSourceVisualObjectiveEvidence.inspectDecoded(rgb,raster.width,raster.height,raster.pin,question,stop);}
                catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){/* Keep independently measured original facts and existing camera observations. */}
                synchronized(this){
                    check(stop);if(cameraPin!=selected||cameraWorkingRaster!=raster||cameraSources.get(selected.image())!=original)throw new InterruptedException("elysium_camera_photo_revoked");
                    LinkedHashMap<String,JSONObject> next=new LinkedHashMap<>(cameraSources);long remaining=additionalSourceBudget();
                    boolean nativeDeferred=!nativePrior&&(computed==null||computed.sourceObservationDeferred());ArrayList<JSONObject> added=new ArrayList<>();
                    if(computed!=null)for(JSONObject source:computed.sources()){
                        String root=source.getString("sourceRoot");JSONObject previous=next.get(root);
                        if(previous!=null){if(!ControlCognitiveTasks.requestSha256(previous).equals(ControlCognitiveTasks.requestSha256(source)))throw new SecurityException("same camera projection changed");continue;}
                        long bytes=sourceBytes(source);if(bytes>remaining){nativeDeferred=true;continue;}remaining-=bytes;added.add(source);
                    }
                    if(computed!=null)ControlSourceVisualObjectiveEvidence.bindSameRaster(enriched,computed.sameDecodedRaster(),added);
                    long extra=Math.max(0,sourceBytes(enriched)-sourceBytes(original));
                    if(extra>remaining)return;
                    next.put(selected.image(),enriched);
                    for(JSONObject source:added)next.put(source.getString("sourceRoot"),source);
                    var binding=ControlSourceVisualObjectiveEvidence.screenBinding(enriched);Set<String> peers=new HashSet<>();
                    for(JSONObject candidate:next.values())if(ControlSourceVisualObjectiveEvidence.verifyBoundScreenProjection(candidate,binding))peers.add(candidate.getString("sourceRoot"));
                    if(!peers.equals(binding.projectionRoots()))throw new SecurityException("elysium_camera_projection_lineage_changed");
                    Map<String,String> digests=new LinkedHashMap<>();for(var entry:next.entrySet())digests.put(entry.getKey(),ControlCognitiveTasks.requestSha256(entry.getValue()));
                    var successor=new ElysiumCameraSource.Pin(selected.conversation(),selected.anchor(),selected.attachment(),selected.image(),Map.copyOf(digests));
                    if(!CURRENT_CAMERA_PHOTOS.replace(conversation(),selected,successor))throw new InterruptedException("elysium_camera_photo_revoked");
                    cameraSources.clear();cameraSources.putAll(next);cameraPin=successor;cameraLocalAnalyses.addAll(local.observed());if(!nativeDeferred)cameraAcquiredObjectives.add(key);
                }
            }finally{Arrays.fill(rgb,(byte)0);}
        }
        private final LinkedHashMap<String,JSONObject> canonicalOwnerSources=new LinkedHashMap<>();
        private ElysiumCanonicalHistory.Pin canonicalOwnerPin;
        private boolean canonicalOwnerAttempted,canonicalHistoryEnabled=true;
        private String canonicalOwnerQueryPin="";
        private long canonicalHistoryEpoch;
        private synchronized void retireCanonicalOwnerHistory(){
            canonicalHistoryEpoch++;ElysiumCanonicalHistory.Pin old=canonicalOwnerPin;canonicalOwnerPin=null;if(old!=null)CURRENT_CANONICAL_OWNER_HISTORY.remove(conversation(),old);
            String before=sourceCacheScope;if(!canonicalOwnerSources.isEmpty())retireSources(canonicalOwnerSources);
            if(before!=null&&sourceCacheScope==null){ // No stale imported meaning on failed native retirement.
                discourse=null;lastCommittedUtteranceSource=null;utteranceSources.clear();voiceSources.clear();retireUntranscribedAcousticSources();presenceReceipts.clear();CURRENT_PRESENCE_RECEIPTS.remove(conversation());formingVoice=null;interruptedVoice=null;interruptedNativeFrontier=null;previousNativeVisualContext=null;
            }
            try{prunePresenceReceipts();}catch(Exception unavailable){/* exact native retirement remains authoritative */}
        }
        synchronized boolean canonicalHistoryEnabled(){return canonicalHistoryEnabled;}
        /** Explicit owner source selection, not automatic new history access.
         * Retire obsolete native roots and pending objectives before re-opening
         * this same selected encrypted row on the next submitted question. */
        synchronized boolean configureCanonicalHistory(boolean enabled){
            if(!anchoredForeground()||!current())return false;
            cancelActiveTurn();pendingDialogue=null;ordinaryExchange=null;sourceGeneration++;
            retireCanonicalOwnerHistory();canonicalHistoryEnabled=enabled;canonicalOwnerAttempted=!enabled;canonicalOwnerQueryPin="";
            return true;
        }
        /** Revalidate the exact selected row. For partial retrieval, a later
         * question can discover omitted passages within that same row and
         * physical memory allowance, preserving already admitted roots. An
         * edited row is not silently selected: only owner refresh reopens it. */
        private void refreshCanonicalOwnerHistory(String question,Engine engine,BooleanSupplier cancelled,boolean allowOpen)throws Exception{
            if(!anchoredForeground())return;ElysiumCanonicalHistory.Pin old;long historyEpoch;String queryPin=ControlReviewedEvidence.sha(question);
            synchronized(this){check(cancelled);old=canonicalOwnerPin;historyEpoch=canonicalHistoryEpoch;if(!canonicalHistoryEnabled){if(old!=null)retireCanonicalOwnerHistory();return;}}
            if(old!=null){boolean valid=false;try{valid=engine.canonicalOwnerHistoryAllowed()&&old.current(app);}catch(Exception unavailable){}
                if(!valid){synchronized(this){if(canonicalOwnerPin==old)retireCanonicalOwnerHistory();}return;}}
            synchronized(this){check(cancelled);if(canonicalHistoryEpoch!=historyEpoch||canonicalOwnerPin!=old||!canonicalHistoryEnabled||!engine.canonicalOwnerHistoryAllowed()||!allowOpen)return;
                if(old==null&&canonicalOwnerAttempted||old!=null&&(!old.partial()||queryPin.equals(canonicalOwnerQueryPin)))return;
                canonicalOwnerAttempted=true;canonicalOwnerQueryPin=queryPin;}
            ElysiumCanonicalHistory.Admission opened;
            try{opened=engine.canonicalOwnerHistory(question,cancelled);}catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){return;}
            if(opened==null)return;
            synchronized(this){check(cancelled);if(canonicalHistoryEpoch!=historyEpoch||!canonicalHistoryEnabled||canonicalOwnerPin!=old||!engine.canonicalOwnerHistoryAllowed()||!opened.pin().current(app))return;
                if(old!=null&&!old.rowPin().equals(opened.pin().rowPin())){retireCanonicalOwnerHistory();return;}
                var extended=ElysiumCanonicalHistory.extend(old,canonicalOwnerSources.values(),opened,additionalSourceBudget(),this::sourceBytes);
                canonicalOwnerSources.clear();for(JSONObject source:extended.sources())canonicalOwnerSources.put(source.getString("sourceRoot"),source);
                canonicalOwnerPin=extended.pin();CURRENT_CANONICAL_OWNER_HISTORY.put(conversation(),canonicalOwnerPin);
            }
        }
        private JSONArray currentReviewedSources()throws Exception{
            JSONArray current=new JSONArray();if(foregroundAnchor!=null)current.put(foregroundAnchor);if(reviewed!=null)current.put(reviewed);for(JSONObject a:visualAttachmentReceipts.values())current.put(a);
            for(JSONObject v:nativeVisualSources.values())current.put(v);for(JSONObject v:temporalSources.values())current.put(v);for(JSONObject v:semanticPairSources.values())current.put(v);for(JSONObject v:trackingSources.values())current.put(v);
            if(characterKnowledge!=null)current.put(characterKnowledge);if(characterRepresentation!=null)current.put(characterRepresentation);
            for(JSONObject v:cameraSources.values())current.put(v);for(JSONObject v:canonicalOwnerSources.values())current.put(v);
            for(JSONObject v:voiceSources.values())current.put(v);for(JSONObject v:untranscribedAcousticSources.values())current.put(v);for(JSONObject v:voiceTextCorrections.values())current.put(v);for(JSONObject v:presenceReceipts.values())current.put(v);if(initiativePreference!=null)current.put(initiativePreference);return current;
        }

        private String conversation(){return "elysium-screen:"+frameIdentity;}
        private synchronized String prepareSourceCache(BooleanSupplier cancelled)throws Exception{
            check(cancelled);
            if(sourceCacheScope==null)sourceCacheScope="elysium-screen:"+UUID.randomUUID();
            if(!sourceCacheRegistered)try{
                JSONObject r=NativeControlKernel.callAuthenticatedContinuation(new JSONObject().put("operation","cognition.elysium.open_source_lease").put("sourcePacketLease",sourceCacheScope));
                sourceCacheRegistered="asterion.control.ephemeral-elysium-source-cache-lease/1".equals(r.opt("schema"))&&sourceCacheScope.equals(r.opt("sourcePacketLease"))&&Boolean.TRUE.equals(r.opt("opened"))&&Boolean.FALSE.equals(r.opt("newCaptureAuthorized"))&&Boolean.FALSE.equals(r.opt("externalEffectsAuthorized"))&&r.optLong("actualSourcePacketGeneration",0)>0;
                sourceCacheGeneration=sourceCacheRegistered?r.getLong("actualSourcePacketGeneration"):0;
            }catch(Exception|LinkageError unavailable){/* Exact source evidence is still admitted below, uncached. */}
            CURRENT_SOURCE_CACHE_LEASES.put(conversation(),sourceCacheScope);
            return sourceCacheScope;
        }
        private void retireSourceCache(){
            String old=sourceCacheScope;sourceCacheScope=null;sourceCacheRegistered=false;sourceCacheGeneration=0;leaseRetiredSourceRoots.clear();sourceGeneration++;rawTransport.retire();pendingDialogue=null;pendingOwnerInterruptions.clear();
            if(old==null)return;CURRENT_SOURCE_CACHE_LEASES.remove(conversation(),old);
            try{NativeControlKernel.callAuthenticatedContinuation(new JSONObject().put("operation","cognition.elysium.retire_source_lease").put("sourcePacketLease",old));}catch(Exception|LinkageError unavailable){/* No subsequent request can reuse this generation. */}
        }
        private static void signalInvocation(String id){
            if(id==null)return;
            try{NativeControlKernel.call(new JSONObject().put("operation","foundation.cancel").put("requestId",id));}catch(Exception|LinkageError unavailable){/* The current host generation also rejects late delivery. */}
        }
        synchronized void cancelActiveTurn(){turnGeneration++;String old=activeInvocation;activeInvocation=null;signalInvocation(old);}
        private synchronized void retainDecodedRaster(byte[] rgb,String pin,BooleanSupplier cancelled)throws InterruptedException{
            check(cancelled);if(decodedRaster!=null||rgb.length>ProjectSourceText.availableHeap()/8)return;
            try{decodedRaster=rgb.clone();decodedRasterPin=pin;}catch(OutOfMemoryError unavailable){decodedRaster=null;decodedRasterPin=null;}
        }
        private synchronized byte[] copyDecodedRaster(String pin,BooleanSupplier cancelled)throws InterruptedException{
            check(cancelled);if(decodedRaster==null||!pin.equals(decodedRasterPin))return null;try{return decodedRaster.clone();}catch(OutOfMemoryError unavailable){return null;}
        }
        private volatile boolean closed;
        // Explicit input-language choice for this foreground conversation,
        // not an account preference and not model activation authority.
        private String selectedForegroundInputLanguage;
        synchronized String foregroundInputLanguage(String fallback){return selectedForegroundInputLanguage==null?fallback:selectedForegroundInputLanguage;}
        synchronized boolean chooseForegroundInputLanguage(String selected){if(!current()||selected==null||!selected.matches("[a-z]{2,8}"))return false;selectedForegroundInputLanguage=selected;return true;}
        private JSONObject reviewed,discourse;
        private String lastCommittedUtteranceSource;
        // The visual is only a volatile delivery of the last actually
        // admitted native result. A new accepted objective or original
        // source generation retires the prior presentation.
        private ElysiumDialogueVisual.Presentation dialogueVisual;
        synchronized ElysiumDialogueVisual.Presentation dialogueVisual(){return dialogueVisualCurrent(dialogueVisual)?dialogueVisual:null;}
        synchronized boolean dialogueVisualCurrent(ElysiumDialogueVisual.Presentation offer){return offer!=null&&offer==dialogueVisual&&!closed&&current()&&offer.sourceGeneration()==sourceGeneration;}

        synchronized JSONObject currentVoicePrefixContext(){revalidateCharacterKnowledge();if(!current()||discourse==null)return null;if(retiredSourceRoots.isEmpty())return discourse;JSONArray deps=discourse.optJSONArray("sourceDependencies");if(deps==null)return null;for(int i=0;i<deps.length();i++)if(retiredSourceRoots.contains(deps.optString(i)))return null;return discourse;}
        /** The selected voice is presentation state of this same volatile
         * foreground dialogue, not a second intelligence or a durable grant. */
        record VoicePresentation(ElysiumVoiceCandidate candidate,ControlCognitionRuntime.ReadingPin readings){}
        private VoicePresentation suspendedVoicePresentation;
        private void clearSuspendedVoicePresentation(){
            VoicePresentation old=suspendedVoicePresentation;suspendedVoicePresentation=null;
            if(old!=null&&old.candidate()!=null)old.candidate().close();
        }
        synchronized void retainVoicePresentation(ElysiumVoiceCandidate candidate,ControlCognitionRuntime.ReadingPin readings){
            clearSuspendedVoicePresentation();
            if(!current()){if(candidate!=null)candidate.close();return;}
            if(candidate!=null&&!candidate.current()){candidate.close();candidate=null;}
            if(readings!=null&&!readings.equals(ControlCognitionRuntime.selectedReadingPin(app)))readings=null;
            if(candidate!=null||readings!=null)suspendedVoicePresentation=new VoicePresentation(candidate,readings);
        }
        private void revalidateSuspendedVoicePresentation(){
            VoicePresentation old=suspendedVoicePresentation;if(old==null)return;
            ElysiumVoiceCandidate candidate=old.candidate();ControlCognitionRuntime.ReadingPin readings=old.readings();
            if(candidate!=null&&!candidate.current()){candidate.close();candidate=null;}
            if(readings!=null&&!readings.equals(ControlCognitionRuntime.selectedReadingPin(app)))readings=null;
            suspendedVoicePresentation=candidate==null&&readings==null?null:new VoicePresentation(candidate,readings);
        }
        synchronized VoicePresentation takeVoicePresentation(){
            if(!current()){clearSuspendedVoicePresentation();return null;}
            revalidateSuspendedVoicePresentation();VoicePresentation result=suspendedVoicePresentation;suspendedVoicePresentation=null;return result;
        }
        /** Owner-selected voice sources live only inside this one dialogue,
         * independently of transient artwork. A new exact display authority
         * must be current before any source can be rebound for synthesis. */
        private record CharacterVoiceKey(String namespace,String identity,String revision,String representation,String form){
            static CharacterVoiceKey of(ElysiumFloatingCharacter.ReviewedPresentation value){return value==null?null:new CharacterVoiceKey(value.namespace(),value.identity(),value.revision(),value.representation(),value.form());}
        }
        private final LinkedHashMap<CharacterVoiceKey,ElysiumVoiceCandidate> characterVoices=new LinkedHashMap<>(16,.75f,true);
        private final HashSet<CharacterVoiceKey> suppressedCharacterVoiceReferences=new HashSet<>();
        synchronized void rememberCharacterVoice(ElysiumVoiceCandidate selected){
            if(!current()||selected==null||selected.characterScope()==null||!selected.current())return;
            CharacterVoiceKey key=CharacterVoiceKey.of(selected.characterScope());suppressedCharacterVoiceReferences.remove(key);ElysiumVoiceCandidate remembered=null;
            try{remembered=selected.copyForCharacterRecovery();
                ElysiumVoiceCandidate replaced=characterVoices.remove(key);if(replaced!=null)replaced.close();
                long budget=Math.max(0,ProjectSourceText.availableHeap()/16),used=remembered.retainedBytes();
                for(ElysiumVoiceCandidate value:characterVoices.values())used+=value.retainedBytes();
                for(var it=characterVoices.entrySet().iterator();used>budget&&it.hasNext();){ElysiumVoiceCandidate old=it.next().getValue();it.remove();used-=old.retainedBytes();old.close();}
                if(used<=budget){characterVoices.put(key,remembered);remembered=null;}
            }catch(Exception|OutOfMemoryError unavailable){/* keep only admitted sources */}
            finally{if(remembered!=null)remembered.close();}
        }
        synchronized ElysiumVoiceCandidate recoverCharacterVoice(ElysiumFloatingCharacter.ReviewedPresentation displayed){
            if(!current()||displayed==null||!displayed.current().getAsBoolean())return null;
            ElysiumVoiceCandidate selected=characterVoices.get(CharacterVoiceKey.of(displayed));
            if(selected==null)return null;try{return selected.forCharacter(displayed);}catch(Exception|OutOfMemoryError unavailable){return null;}
        }
        synchronized void forgetCharacterVoice(ElysiumFloatingCharacter.ReviewedPresentation displayed){
            if(displayed==null||!displayed.current().getAsBoolean())return;CharacterVoiceKey key=CharacterVoiceKey.of(displayed);suppressedCharacterVoiceReferences.add(key);ElysiumVoiceCandidate old=characterVoices.remove(key);if(old!=null)old.close();
        }
        synchronized boolean rememberedVoiceReferenceAllowed(ElysiumFloatingCharacter.ReviewedPresentation displayed){return displayed!=null&&displayed.current().getAsBoolean()&&!suppressedCharacterVoiceReferences.contains(CharacterVoiceKey.of(displayed));}
        private void clearCharacterVoices(){for(ElysiumVoiceCandidate source:characterVoices.values())source.close();characterVoices.clear();suppressedCharacterVoiceReferences.clear();}
        private JSONObject characterKnowledge,characterRepresentation;
        private long characterSelectionGeneration;
        synchronized long characterSelectionGeneration(){return characterSelectionGeneration;}
        synchronized boolean hasIndependentCharacterKnowledge(){return characterKnowledge!=null&&characterPresentation==null;}
        private final LinkedHashMap<String,JSONObject> presenceReceipts=new LinkedHashMap<>();
        private JSONObject initiativePreference;
        synchronized boolean initiativeSpeechEnabled(){return initiativePreference!=null&&current();}
        /** Explicit owner selection, only in an idle foreground visual voice
         * session. The source receipt is never retained outside the lease. */
        synchronized boolean setInitiativeSpeech(boolean enabled){
            if(!current()||activeInvocation!=null)return false;
            if(initiativePreference!=null){String old=initiativePreference.optString("sourceRoot");initiativePreference=null;CURRENT_INITIATIVE_PREFERENCE.remove(conversation());retireSource(old);}
            if(!enabled)return true;try{
                JSONObject body=new JSONObject().put("schema","asterion.control.elysium-foreground-initiative-preference/1").put("actualForegroundConversation",conversation()).put("actualOwnerSelectedContextualInitiativeSpeech",true).put("actualOwnerSelectionElapsedMs",android.os.SystemClock.elapsedRealtime()).put("foregroundOnly",true).put("newCaptureOrExternalExecutionAuthorized",false).put("externalEffectsAuthorized",false);
                String raw=body.toString(),pin=NexusLibraryProtocol.hash(raw.getBytes(java.nio.charset.StandardCharsets.UTF_8)),root="reviewed-elysium-initiative-preference:"+pin;
                JSONObject fact=new JSONObject().put("id",root+":source:fact").put("epistemic","observed").put("sources",new JSONArray().put(root)).put("atom",new JSONObject().put("predicate","elysium_owner_explicit_foreground_initiative_preference").put("arguments",new JSONArray().put(root).put(body)).put("negative",false));
                initiativePreference=new JSONObject().put("sourceRoot",root).put("sourceRevision",pin).put("sourceSha256",pin).put("kind","typed-observation").put("text",raw).put("facts",new JSONArray().put(fact)).put("rules",new JSONArray());CURRENT_INITIATIVE_PREFERENCE.put(conversation(),root);return true;
            }catch(Exception|OutOfMemoryError unavailable){initiativePreference=null;return false;}
        }
        private ElysiumFloatingCharacter.ReviewedPresentation characterPresentation;
        private ElysiumCharacterKnowledgeReference.ReferenceLease characterReference;
        private String sourceSelection;
        synchronized void trackSourceSelection(String token){ElysiumSourceSelectionActivity.retire(sourceSelection);sourceSelection=closed?null:token;if(closed)ElysiumSourceSelectionActivity.retire(token);}
        synchronized boolean hasCharacterKnowledge(){return characterKnowledge!=null;}
        synchronized void selectCharacterKnowledge(String original,ElysiumFloatingCharacter.ReviewedPresentation displayed)throws Exception{
            if(!current()||displayed!=null&&!displayed.current().getAsBoolean())throw new InterruptedException("elysium_screen_or_character_source_revoked");
            if(original==null||original.isBlank()||original.getBytes(java.nio.charset.StandardCharsets.UTF_8).length>additionalSourceBudget())throw new ProjectSourceText.ResourceLimit("original selected character Knowledge exceeds current memory");
            String sha=NexusLibraryProtocol.hash(original.getBytes(java.nio.charset.StandardCharsets.UTF_8)),root="reviewed-elysium-character:"+sha;
            // Prepare both original snapshots before replacing the current
            // reviewed sources. A partial selection is never admitted.
            JSONObject selectedDocument=new JSONObject().put("sourceRoot",root).put("sourceRevision",sha).put("sourceSha256",sha).put("kind","document").put("label","Elysium owner-reviewed character Knowledge description").put("text",original).put("facts",new JSONArray()).put("rules",new JSONArray());
            JSONObject selectedRepresentation=null;
            if(displayed!=null){
                JSONObject body=new JSONObject().put("schema","asterion.control.reviewed-elysium-character-representation/1")
                    .put("exactOwnerReviewedCharacterDocumentSource",root).put("actualDisplayedSourceAuthorityReviewed",true)
                    .put("actualSelectedSourceNamespace",displayed.namespace()).put("actualSelectedSourceIdentity",displayed.identity())
                    .put("actualSelectedSourceRevision",displayed.revision()).put("actualSelectedRepresentation",displayed.representation())
                    .put("actualSelectedSourceForm",displayed.form()).put("actualSelectedDisplayName",displayed.displayName())
                    .put("characterDescriptionIsConditionalKnowledge",true).put("speakerIdentityEstablished",false).put("externalEffectsAuthorized",false);
                String raw=body.toString(),pin=NexusLibraryProtocol.hash(raw.getBytes(java.nio.charset.StandardCharsets.UTF_8)),representationRoot="reviewed-elysium-character-representation:"+pin;
                JSONObject fact=new JSONObject().put("id",representationRoot+":source:fact").put("epistemic","observed").put("sources",new JSONArray().put(representationRoot))
                    .put("atom",new JSONObject().put("predicate","elysium_current_reviewed_character_representation").put("arguments",new JSONArray().put(representationRoot).put(body)).put("negative",false));
                selectedRepresentation=new JSONObject().put("sourceRoot",representationRoot).put("sourceRevision",pin).put("sourceSha256",pin).put("kind","typed-observation").put("text",raw).put("facts",new JSONArray().put(fact)).put("rules",new JSONArray());
            }
            if(!current()||displayed!=null&&!displayed.current().getAsBoolean())throw new InterruptedException("elysium_character_source_revoked_before_admission");
            characterSelectionGeneration++;cancelActiveTurn();pendingDialogue=null;
            if(characterKnowledge!=null&&!root.equals(characterKnowledge.getString("sourceRoot")))retireSource(characterKnowledge.getString("sourceRoot"));
            String selectedRoot=selectedRepresentation==null?null:selectedRepresentation.getString("sourceRoot");
            if(characterRepresentation!=null&&!characterRepresentation.optString("sourceRoot").equals(selectedRoot))retireSource(characterRepresentation.optString("sourceRoot"));
            if(characterReference!=null){characterReference.close();characterReference=null;}characterKnowledge=selectedDocument;characterRepresentation=selectedRepresentation;characterPresentation=displayed;
            CURRENT_CHARACTER_KNOWLEDGE.put(conversation(),root);
            if(selectedRoot==null)CURRENT_CHARACTER_REPRESENTATION.remove(conversation());else CURRENT_CHARACTER_REPRESENTATION.put(conversation(),selectedRoot);
        }
        synchronized void bindPersistentCharacterReference(ElysiumCharacterKnowledgeReference.ReferenceLease reference){
            if(reference==null)return;if(!current()||characterKnowledge==null||!reference.sourceSha.equals(characterKnowledge.optString("sourceSha256"))||!reference.current()){reference.close();return;}
            if(characterReference!=null)characterReference.close();characterReference=reference;reference.onInvalidated(()->{synchronized(this){if(characterReference==reference)retireCharacterKnowledge();}});
        }
        synchronized void revalidateCharacterKnowledge(){revalidateSuspendedVoicePresentation();if(characterPresentation!=null&&!characterPresentation.current().getAsBoolean()||characterReference!=null&&!characterReference.current())retireCharacterKnowledge();}
        synchronized void retireCharacterKnowledge(){
            characterSelectionGeneration++;cancelActiveTurn();if(characterKnowledge!=null)retireSource(characterKnowledge.optString("sourceRoot"));if(characterRepresentation!=null)retireSource(characterRepresentation.optString("sourceRoot"));
            if(characterReference!=null){characterReference.close();characterReference=null;}characterKnowledge=null;characterRepresentation=null;characterPresentation=null;CURRENT_CHARACTER_KNOWLEDGE.remove(conversation());CURRENT_CHARACTER_REPRESENTATION.remove(conversation());
        }

        private final LinkedHashMap<String,JSONObject> temporalSources=new LinkedHashMap<>();
        private final LinkedHashMap<String,JSONObject> nativeVisualSources=new LinkedHashMap<>();
        private final HashSet<String> retiredSourceRoots=new HashSet<>();
        // The last explicitly reviewed later endpoint is lease-local, never
        // a background screenshot history or durable memory. It enables the
        // next user-requested comparison against the actual prior sample.
        private long lastSemanticPreviewElapsed=-1;
        private byte[] lastReviewedEndpoint;
        private String lastReviewedEndpointPairRoot,lastReviewedEndpointSamplePin;
        private final LinkedHashMap<String,Set<String>> pairProjectionRoots=new LinkedHashMap<>();
        private final LinkedHashMap<String,JSONObject> semanticPairSources=new LinkedHashMap<>();
        private final LinkedHashMap<String,JSONObject> trackingSources=new LinkedHashMap<>();
        private final LinkedHashMap<String,JSONObject> voiceSources=new LinkedHashMap<>();
        private final LinkedHashMap<String,JSONObject> untranscribedAcousticSources=new LinkedHashMap<>();
        // A final admitted acoustic candidate, observed before native
        // interpretation finishes. Never durable or replayed as a command.
        private record VoiceScope(String root,long frozen,long generation,int width,int height,String foreground,long foregroundOpened,String attachment){
            JSONObject source(NativeVoiceMicrophone.AcceptedPcmReceipt pcm,String text,String utterance,String revision,JSONObject interruption,JSONObject demand)throws Exception{
                if(root==null)return null;return ElysiumReviewedVoiceSource.source(pcm,text,utterance,root,frozen,generation,width,height,revision,interruption,demand,foreground,foregroundOpened,attachment);
            }
        }
        private VoiceScope voiceScope(){
            String anchor=foregroundAnchor==null?null:foregroundAnchor.optString("sourceRoot"),attachment=activeAttachment==null?null:activeAttachment.optString("sourceRoot");
            if(!hasVisualObservation()&&anchor!=null)return new VoiceScope(anchor,foregroundOpened,-1,0,0,anchor,foregroundOpened,null);
            return new VoiceScope(reviewed==null?null:reviewed.optString("sourceRoot"),frozenElapsed,generation,originalWidth,originalHeight,anchor,foregroundOpened,attachment);
        }
        private record FormingVoice(String invocation,String text,NativeVoiceMicrophone.AcceptedPcmReceipt pcm,String revision,JSONObject interruption,JSONObject originalContextPin,VoiceScope scope){}
        private FormingVoice formingVoice,interruptedVoice;
        /** Actual tap/accepted input or device-expression interruption belongs
         * to the foreground source lease, not to the disposable mic runtime.
         * All entries remain volatile and independently scoped. */
        private record PendingOwnerInterruption(String lease,long sourceGeneration,JSONObject observed,FormingVoice prior,JSONObject frontier){}
        private final LinkedHashMap<Long,PendingOwnerInterruption> pendingOwnerInterruptions=new LinkedHashMap<>();
        private record VoicePreviewWindow(long epoch,CaptureService.Frame first,CaptureService.Frame last){}
        private VoicePreviewWindow samplingVoicePreview,acceptedVoicePreview;
        private String acceptedVoicePreviewInvocation;
        private JSONObject previousNativeVisualContext;
        /** Sample references from an already published preview only while the
         * foreground microphone is physically live. Do not copy/decode any
         * pixels until the accepted objective independently needs the source. */
        synchronized void observeVoicePreview(long epoch){
            if(!hasVisualObservation())return;
            if(!current()||epoch<=0)return;CaptureService.Frame frame=CaptureService.currentFrame(ControlScreenContext.FRESH_MS);
            if(frame==null||frame.generation!=generation||CaptureService.observationSession(frame)!=capture||frame.width!=expectedWidth||frame.height!=expectedHeight||frame.nativeWidth!=originalWidth||frame.nativeHeight!=originalHeight||frame.jpeg==null||frame.jpeg.length==0||frame.jpeg.length>4*1024*1024||frame.capturedElapsedMs<=frozenElapsed)return;
            VoicePreviewWindow a=samplingVoicePreview;if(a==null||a.epoch()!=epoch)samplingVoicePreview=new VoicePreviewWindow(epoch,frame,frame);
            else if(frame.capturedElapsedMs>a.last().capturedElapsedMs)samplingVoicePreview=new VoicePreviewWindow(epoch,a.first(),frame);
        }
        private synchronized VoicePreviewWindow acceptVoicePreview(NativeVoiceMicrophone.AcceptedPcmReceipt pcm){
            if(pcm==null||!hasVisualObservation()){samplingVoicePreview=null;return null;}VoicePreviewWindow observed=samplingVoicePreview;samplingVoicePreview=null;long opened=pcm.openedElapsedMs(),closed=pcm.closedElapsedMs();
            // Never replace a genuine in-envelope endpoint with a newer
            // sample taken after the microphone closed.
            CaptureService.Frame latest=CaptureService.currentFrame(ControlScreenContext.FRESH_MS);
            if(latest!=null&&latest.capturedElapsedMs>=opened&&latest.capturedElapsedMs<=closed&&latest.capturedElapsedMs>frozenElapsed&&latest.generation==generation&&CaptureService.observationSession(latest)==capture&&latest.width==expectedWidth&&latest.height==expectedHeight&&latest.nativeWidth==originalWidth&&latest.nativeHeight==originalHeight&&latest.jpeg!=null&&latest.jpeg.length>0&&latest.jpeg.length<=4*1024*1024){if(observed==null||observed.epoch()!=pcm.epoch())observed=new VoicePreviewWindow(pcm.epoch(),latest,latest);else if(latest.capturedElapsedMs>observed.last().capturedElapsedMs)observed=new VoicePreviewWindow(pcm.epoch(),observed.first(),latest);}
            if(observed==null||observed.epoch()!=pcm.epoch())return null;CaptureService.Frame a=observed.first(),b=observed.last();
            boolean first=a.capturedElapsedMs>=opened&&a.capturedElapsedMs<=closed,last=b.capturedElapsedMs>=opened&&b.capturedElapsedMs<=closed;
            if(!first&&!last)return null;if(!first)a=b;if(!last)b=a;return new VoicePreviewWindow(pcm.epoch(),a,b);
        }
        private synchronized VoicePreviewWindow takeVoicePreview(String invocation,NativeVoiceMicrophone.AcceptedPcmReceipt pcm){
            VoicePreviewWindow chosen=acceptedVoicePreview;boolean exact=pcm!=null&&chosen!=null&&chosen.epoch()==pcm.epoch()&&invocation.equals(acceptedVoicePreviewInvocation);acceptedVoicePreview=null;acceptedVoicePreviewInvocation=null;return exact?chosen:null;
        }
        private JSONObject interruptedNativeFrontier;
        /** Preserve only compact native graph identity at the moment the
         * actual earlier accepted utterance was submitted, not a second
         * copy of conversation or a newly interpreted owner intention. */
        private JSONObject formingContextPin(String text){
            if(discourse==null||!retiredSourceRoots.isEmpty()||!sourceCacheRegistered||sourceCacheScope==null||sourceCacheGeneration<=0)return null;
            try{JSONObject d=discourse.optJSONObject("discourse"),record=d==null?null:d.optJSONObject("sourceNativeSemanticMeaningContext"),graph=record==null?null:record.optJSONObject("graph");
                if(graph==null||!sourceCacheScope.equals(record.optString("actualEphemeralElysiumSourcePacketLease"))||!Boolean.TRUE.equals(record.opt("actualEphemeralElysiumContextOnly"))||!record.optString("actualExactNativeRetainedGraphSha256").matches("[a-f0-9]{64}"))return null;
                JSONObject sourcePins=graph.getJSONObject("sources"),expressions=graph.getJSONObject("expressions");java.util.TreeSet<String> roots=new java.util.TreeSet<>(),proofRoots=new java.util.TreeSet<>(),allowed=new java.util.TreeSet<>();
                for(var it=sourcePins.keys();it.hasNext();){roots.add(sourcePins.getJSONObject(it.next()).getString("root"));}
                for(var it=expressions.keys();it.hasNext();){JSONArray refs=expressions.getJSONObject(it.next()).optJSONArray("proofReferences");for(int i=0;refs!=null&&i<refs.length();i++){JSONArray r=refs.getJSONObject(i).optJSONArray("sourceRoots");for(int j=0;r!=null&&j<r.length();j++)proofRoots.add(r.getString(j));}}
                JSONArray dependencies=discourse.getJSONArray("sourceDependencies");for(int i=0;i<dependencies.length();i++)allowed.add(dependencies.getString(i));if(roots.isEmpty()||!allowed.containsAll(roots)||!allowed.containsAll(proofRoots))return null;
                JSONObject pin=new JSONObject().put("schema","asterion.control.elysium-original-interrupted-context-pin/1").put("actualOriginalSourcePacketLease",sourceCacheScope).put("actualOriginalSourcePacketGeneration",sourceCacheGeneration)
                    .put("actualOriginalInterruptedCandidateSha256",NexusLibraryProtocol.hash(text.getBytes(java.nio.charset.StandardCharsets.UTF_8))).put("actualOriginalNativeGraphSha256",record.getString("actualExactNativeRetainedGraphSha256"))
                    .put("actualOriginalGraphSourceRoots",new JSONArray(roots)).put("actualOriginalGraphProofSourceRoots",new JSONArray(proofRoots)).put("actualOriginalAllowedContextSourceRoots",new JSONArray(allowed))
                    .put("actualOriginalContextLastOwnerSource",record.opt("lastOriginalOwnerSource")).put("actualOriginalContextLastSemanticTurnPosition",record.getLong("lastSemanticTurnPosition"))
                    .put("actualOriginalContextKnowledgeRevision",record.opt("actualKnowledgeRevisionAtObservation")).put("actualPriorContextOnlyNotSelectedMeaning",true).put("externalEffectsAuthorized",false);
                JSONObject visual=currentNativeVisualContext();if(visual!=null)pin.put("actualOriginalPriorNativeVisualContext",visual);
                return sourceBytes(pin)<=additionalSourceBudget()/8?pin:null;
            }catch(Exception|OutOfMemoryError unavailable){return null;}
        }
        synchronized void prepareVoiceInput(String text,NativeVoiceMicrophone.AcceptedPcmReceipt pcm,String revision,JSONObject interruption){
            if(closed||pcm==null||text==null||text.isBlank())return;
            formingVoice=new FormingVoice("elysium-screen-"+UUID.randomUUID(),text,pcm,revision,interruption,formingContextPin(text),voiceScope());acceptedVoicePreview=acceptVoicePreview(pcm);acceptedVoicePreviewInvocation=formingVoice.invocation();
        }
        synchronized String markInterruptedVoiceInput(long epoch)throws Exception{
            if(!current()||formingVoice==null||formingVoice.pcm().epoch()!=epoch)return null;
            interruptedVoice=formingVoice;interruptedNativeFrontier=null;
            PendingDialogue pending=pendingDialogue;if(pending!=null&&pendingCurrent()&&formingVoice.invocation().equals(pending.original().optString("requestId"))){try{interruptedNativeFrontier=pending.nativeProgress().interruptedMeaning(pending.original());}catch(Exception|OutOfMemoryError unavailable){/* exact accepted candidate remains */}}
            return NexusLibraryProtocol.hash(formingVoice.text().getBytes(java.nio.charset.StandardCharsets.UTF_8));
        }
        synchronized void unmarkInterruptedVoiceInput(long epoch){pendingOwnerInterruptions.remove(epoch);if(interruptedVoice!=null&&interruptedVoice.pcm().epoch()==epoch){interruptedVoice=null;interruptedNativeFrontier=null;}}
        private long pendingInterruptionBytes(PendingOwnerInterruption row){
            long bytes=sourceBytes(row.observed())+(row.frontier()==null?0:sourceBytes(row.frontier()));
            FormingVoice p=row.prior();if(p==null)return bytes;var pcm=p.pcm();
            return bytes+p.text().length()*4L+(p.revision()==null?0:p.revision().length()*4L)+(p.originalContextPin()==null?0:sourceBytes(p.originalContextPin()))+
                pcm.acousticSpans().size()*128L+pcm.deviceClockAnchors().size()*96L+(pcm.nativeTurnBoundaryReceipt()==null?0:pcm.nativeTurnBoundaryReceipt().length()*4L);
        }
        private boolean interruptionScopeCurrent(PendingOwnerInterruption row){
            if(closed||!current())return false;
            if(row.lease()!=null){if(!sourcePacketLeaseCurrent(conversation(),row.lease())||!row.lease().equals(sourceCacheScope))return false;}
            else if(row.sourceGeneration()!=sourceGeneration)return false;
            String root=row.observed().optString("actualPreviousReviewedVoiceSourceRoot");
            if(!root.isBlank()&&(retiredSourceRoots.contains(root)||leaseRetiredSourceRoots.contains(root)||!voiceSources.containsKey(root)))return false;
            FormingVoice p=row.prior();if(p!=null){VoiceScope scope=p.scope();for(String r:new String[]{scope.root(),scope.foreground(),scope.attachment()})if(r!=null&&(retiredSourceRoots.contains(r)||leaseRetiredSourceRoots.contains(r)))return false;}
            return true;
        }
        synchronized boolean rememberOwnerInterruption(JSONObject observed){
            if(observed==null||!current()||!Boolean.TRUE.equals(observed.opt("actualForegroundOwnerInterruptionTap"))||
                !Boolean.FALSE.equals(observed.opt("actualPreviousReplyFullyHeardEstablished"))||!Boolean.FALSE.equals(observed.opt("wordLevelPlaybackTimingEstablished")))return false;
            try{
                long epoch=observed.getLong("actualPreviousHostVoiceTurnEpoch"),at=observed.getLong("actualOwnerInterruptionElapsedMs");
                if(epoch<=0||at<0||at>android.os.SystemClock.elapsedRealtime())return false;
                String stage=observed.optString("actualNativeInterruptedHostStage");FormingVoice prior=null;JSONObject frontier=null,copy=new JSONObject(observed.toString());
                if(Set.of("forming-response","forming-with-progressive-delivery").contains(stage)){
                    prior=interruptedVoice;if(prior==null||prior.pcm().epoch()!=epoch||prior.pcm().closedElapsedMs()>at||
                        !NexusLibraryProtocol.hash(prior.text().getBytes(java.nio.charset.StandardCharsets.UTF_8)).equals(copy.optString("actualInterruptedPriorCandidateInputSha256")))return false;
                    frontier=interruptedNativeFrontier;
                    if("forming-with-progressive-delivery".equals(stage)){
                        JSONObject proof=copy.getJSONObject("actualProgressiveProofDeliveryAtInterruption");String source=ControlNativeCognition.transientSourceIdentity(voiceRequest(prior.invocation(),prior.text(),prior.pcm()));
                        if(!ElysiumReviewedVoiceSource.validProgressiveInterruption(copy)||!source.equals(proof.optString("actualOriginalOwnerSource"))||!sourceCacheScope.equals(proof.optString("actualOriginalSourcePacketLease"))||proof.optLong("actualOriginalSourcePacketGeneration",-1)!=sourceCacheGeneration)return false;
                    }
                }else if("speaking".equals(stage)){
                    for(var entry:voiceSources.entrySet()){JSONObject b=new JSONObject(entry.getValue().getString("text"));if(b.getJSONObject("actualForegroundPcmCaptureReceipt").optLong("actualNativeVoiceTurnEpoch",-1)==epoch){if(copy.has("actualPreviousReviewedVoiceSourceRoot"))return false;copy.put("actualPreviousReviewedVoiceSourceRoot",entry.getKey());}}
                    if(!copy.has("actualPreviousReviewedVoiceSourceRoot"))return false;
                }else return false;
                PendingOwnerInterruption row=new PendingOwnerInterruption(sourceCacheScope,sourceGeneration,copy,prior,frontier);
                if(!interruptionScopeCurrent(row))return false;
                pendingOwnerInterruptions.entrySet().removeIf(e->!interruptionScopeCurrent(e.getValue()));
                long bytes=pendingInterruptionBytes(row);for(var e:pendingOwnerInterruptions.entrySet())if(e.getKey()!=epoch)bytes+=pendingInterruptionBytes(e.getValue());
                if(bytes>additionalSourceBudget())return false;pendingOwnerInterruptions.put(epoch,row);return true;
            }catch(Exception|OutOfMemoryError unavailable){return false;}
        }
        synchronized JSONObject pendingOwnerInterruption(NativeVoiceMicrophone.AcceptedPcmReceipt currentPcm){
            if(currentPcm==null||!current())return null;pendingOwnerInterruptions.entrySet().removeIf(e->!interruptionScopeCurrent(e.getValue()));
            // The latest independently observed actual interruption is the
            // immediate host event. Older still-pending source objectives
            // stay separate; do not overwrite or invent their completion.
            PendingOwnerInterruption selected=null;
            for(var row:pendingOwnerInterruptions.values())if(row.observed().optLong("actualPreviousHostVoiceTurnEpoch",Long.MAX_VALUE)<currentPcm.epoch()&&row.observed().optLong("actualOwnerInterruptionElapsedMs",Long.MAX_VALUE)<=currentPcm.openedElapsedMs())selected=row;
            if(selected==null)return null;try{return new JSONObject(selected.observed().toString());}catch(Exception|OutOfMemoryError unavailable){return null;}
        }
        private void recordOwnerInterruptionForText(String target,String text)throws Exception{
            if(!current()||!sourceCacheRegistered||!sourcePacketLeaseCurrent(conversation(),sourceCacheScope))return;
            pendingOwnerInterruptions.entrySet().removeIf(e->!interruptionScopeCurrent(e.getValue()));
            PendingOwnerInterruption selected=null;for(var row:pendingOwnerInterruptions.values())selected=row;if(selected==null)return;
            JSONObject event=new JSONObject(selected.observed().toString());retainInterruptedVoice(event);
            String voiceRoot=event.optString("actualPreviousReviewedVoiceSourceRoot");JSONObject voice=voiceSources.get(voiceRoot);if(voice==null||retiredSourceRoots.contains(voiceRoot)||leaseRetiredSourceRoots.contains(voiceRoot))return;
            JSONObject capture=new JSONObject(voice.getString("text"));JSONObject pcm=capture.getJSONObject("actualForegroundPcmCaptureReceipt"),rec=capture.getJSONObject("actualNativeSpeechRecognitionCandidateReceipt");String owner=rec.getString("actualNativeUtteranceSource");
            if(!utteranceSources.contains(owner)||owner.equals(target)||!Boolean.TRUE.equals(rec.opt("actualAcceptedNativeRecognitionDispatch"))||pcm.optLong("actualNativeVoiceTurnEpoch",-1)!=event.optLong("actualPreviousHostVoiceTurnEpoch",-2)||pcm.optLong("actualCaptureClosedElapsedMs",Long.MAX_VALUE)>event.optLong("actualOwnerInterruptionElapsedMs",-1))return;
            JSONObject body=new JSONObject().put("schema","asterion.control.elysium-native-owner-interruption/1").put("actualOriginalUtteranceSource",owner).put("actualOriginalReviewedVoiceSourceRoot",voiceRoot).put("actualOriginalSourcePacketLease",sourceCacheScope)
                .put("actualTargetOrdinaryTextSource",target).put("actualTargetOrdinaryTextSha256",NexusLibraryProtocol.hash(text.getBytes(java.nio.charset.StandardCharsets.UTF_8))).put("actualOwnerInterruption",event)
                .put("actualOrdinaryTextContinuationNotSpeech",true).put("ownerReadOrUnderstoodEstablished",false).put("ownerApprovalOrNewExecutionEstablished",false).put("externalEffectsAuthorized",false).put("actualSourceRoots",new JSONArray().put(voiceRoot).put(owner).put(target));
            String raw=body.toString(),pin=NexusLibraryProtocol.hash(raw.getBytes(java.nio.charset.StandardCharsets.UTF_8)),root="reviewed-elysium-presence:"+pin;
            if(leaseRetiredSourceRoots.contains(root)||retiredSourceRoots.contains(root)||presenceReceipts.containsKey(root))return;
            JSONObject fact=new JSONObject().put("id",root+":source:fact").put("epistemic","observed").put("sources",new JSONArray().put(root)).put("atom",new JSONObject().put("predicate","elysium_actual_owner_native_dialogue_interruption").put("arguments",new JSONArray().put(root).put(body)).put("negative",false));
            JSONObject source=new JSONObject().put("sourceRoot",root).put("sourceRevision",pin).put("sourceSha256",pin).put("kind","typed-observation").put("text",raw).put("facts",new JSONArray().put(fact)).put("rules",new JSONArray());
            if(sourceBytes(source)>additionalSourceBudget())return;presenceReceipts.put(root,source);
            CURRENT_PRESENCE_RECEIPTS.put(conversation(),Set.copyOf(presenceReceipts.keySet()));
        }
        private void updateBoundInterruption(JSONObject observed)throws Exception{
            long epoch=observed.getLong("actualPreviousHostVoiceTurnEpoch");PendingOwnerInterruption row=pendingOwnerInterruptions.get(epoch);
            if(row!=null&&interruptionScopeCurrent(row)&&observed.optString("actualPreviousReviewedVoiceSourceRoot").startsWith("reviewed-elysium-voice:"))pendingOwnerInterruptions.put(epoch,new PendingOwnerInterruption(sourceCacheScope,sourceGeneration,new JSONObject(observed.toString()),null,null));
        }
        private void acknowledgeInterruptionConsumption(JSONObject result){
            JSONObject answers=result==null?null:result.optJSONObject("answers"),ctx=result==null?null:result.optJSONObject("context");if(answers==null)return;
            for(String field:new String[]{"actualNativeRealtimeFormingResponseTransition","actualNativeInterruptedSpeechSourceConsumption"}){
                JSONObject proof=answers.optJSONObject(field);if(proof==null||!Boolean.TRUE.equals(proof.opt("actualOriginalHostInterruptionReceiptConsumed"))||!Boolean.TRUE.equals(proof.opt("actualHostInterruptionSettledWithoutFurtherRetention"))&&(ctx==null||ctx.optJSONObject("discourse")==null))continue;
                long epoch=proof.optLong("actualConsumedPreviousHostVoiceTurnEpoch",-1);PendingOwnerInterruption row=pendingOwnerInterruptions.get(epoch);
                if(row==null||!row.observed().optString("actualPreviousReviewedVoiceSourceRoot").equals(proof.optString("actualConsumedPreviousReviewedVoiceSourceRoot"))||
                    row.observed().optLong("actualOwnerInterruptionElapsedMs",-1)!=proof.optLong("actualConsumedOwnerInterruptionElapsedMs",-2))continue;
                boolean retained=Boolean.TRUE.equals(proof.opt("actualHostInterruptionSettledWithoutFurtherRetention"));
                JSONObject state=ctx==null?null:ctx.optJSONObject("discourse");
                if(!retained&&state!=null){
                    JSONArray records;if("actualNativeRealtimeFormingResponseTransition".equals(field))records=state.optJSONArray("nativeLiveInterruptedReadOnlyObjectives");else{JSONObject delivered=state.optJSONObject("nativeLiveInterruptedDeliveryContinuations");records=delivered==null?null:delivered.optJSONArray("rows");}
                    for(int i=0;records!=null&&i<records.length();i++){JSONObject saved=records.optJSONObject(i),body=saved==null?null:saved.optJSONObject("body");if(body==null)continue;JSONObject container=body.optJSONObject("context");JSONObject event=container==null?null:container.optJSONObject("actualCurrentForegroundInterruptionReceipt");
                        if(event==null){JSONObject delivery=body.optJSONObject("delivery");event=delivery==null?null:delivery.optJSONObject("actualPriorReplyInterruption");}
                        if(event!=null&&event.optLong("actualPreviousHostVoiceTurnEpoch",-1)==epoch&&event.optLong("actualOwnerInterruptionElapsedMs",-1)==proof.optLong("actualConsumedOwnerInterruptionElapsedMs",-2)&&event.optString("actualPreviousReviewedVoiceSourceRoot").equals(proof.optString("actualConsumedPreviousReviewedVoiceSourceRoot"))){retained=true;break;}
                    }
                }
                if(retained)pendingOwnerInterruptions.remove(epoch);
            }
        }
        private JSONObject voiceRequest(String invocation,String text,NativeVoiceMicrophone.AcceptedPcmReceipt pcm)throws Exception{
            JSONObject request=new JSONObject().put("operation","cognition.interact").put("objectiveId",invocation).put("requestId",invocation).put("text",text).put("language","auto").put("project","Control").put("conversation_id","elysium-screen:"+frameIdentity);
            // Actual accepted recognition locale is only a candidate for
            // common meaning inference, not an instruction to force the
            // conversation or reply language. Bind every derived original
            // source identity consistently, including interrupted requests.
            if(pcm!=null&&pcm.language()!=null&&pcm.language().matches("[a-z]{2,8}"))request.put("speechSourceLanguageHint",pcm.language());
            return request;
        }
        private void retainInterruptedVoice(JSONObject previousInterruption)throws Exception{
            if(previousInterruption==null||!Set.of("forming-response","forming-with-progressive-delivery").contains(previousInterruption.optString("actualNativeInterruptedHostStage")))return;
            long epoch=previousInterruption.optLong("actualPreviousHostVoiceTurnEpoch",-1);PendingOwnerInterruption pending=pendingOwnerInterruptions.get(epoch);
            if(pending!=null&&!interruptionScopeCurrent(pending))return;
            FormingVoice prior=pending==null?interruptedVoice:pending.prior();JSONObject frontier=pending==null?interruptedNativeFrontier:pending.frontier();
            if(prior==null)return;if(prior.pcm().epoch()!=epoch)return;
            String utterance=ControlNativeCognition.transientSourceIdentity(voiceRequest(prior.invocation(),prior.text(),prior.pcm()));
            JSONObject source=null;
            for(JSONObject old:voiceSources.values()){JSONObject b=new JSONObject(old.getString("text"));if(utterance.equals(b.getJSONObject("actualNativeSpeechRecognitionCandidateReceipt").optString("actualNativeUtteranceSource"))){source=old;break;}}
            if(source==null){VoiceScope scope=prior.scope();if(scope.root()==null&&scope.generation()==generation&&scope.frozen()==frozenElapsed)scope=voiceScope();source=scope.source(prior.pcm(),prior.text(),utterance,prior.revision(),null,null);}
            if(source==null||retiredSourceRoots.contains(source.optString("sourceRoot"))||leaseRetiredSourceRoots.contains(source.optString("sourceRoot"))||sourceBytes(source)>additionalSourceBudget())return;
            voiceSources.put(source.getString("sourceRoot"),source);utteranceSources.add(utterance);previousInterruption.put("actualPreviousReviewedVoiceSourceRoot",source.getString("sourceRoot"));
            if(prior.originalContextPin()!=null&&sourcePacketLeaseCurrent(conversation(),prior.originalContextPin().optString("actualOriginalSourcePacketLease")))previousInterruption.put("actualInterruptedOriginalContextPin",prior.originalContextPin());
            if(frontier!=null&&utterance.equals(frontier.optString("actualOriginalSource"))&&sourcePacketLeaseCurrent(conversation(),frontier.optString("actualOriginalSourcePacketLease"))){
                Set<String> live=new HashSet<>(utteranceSources);JSONArray active=currentReviewedSources();for(int i=0;i<active.length();i++)live.add(active.getJSONObject(i).getString("sourceRoot"));JSONArray dependencies=frontier.getJSONArray("actualOriginalSourceDependencies");boolean allowed=true;for(int i=0;i<dependencies.length();i++)if(!live.contains(dependencies.getString(i))||retiredSourceRoots.contains(dependencies.getString(i))){allowed=false;break;}
                if(allowed)previousInterruption.put("actualInterruptedNativeSemanticFrontier",frontier);
            }
            if(frontier!=null&&!previousInterruption.has("actualInterruptedNativeSemanticFrontier"))previousInterruption.put("actualPriorNativeSelectedFrontierNotCarried",true);
            updateBoundInterruption(previousInterruption);if(interruptedVoice!=null&&interruptedVoice.pcm().epoch()==epoch){interruptedNativeFrontier=null;interruptedVoice=null;}
        }
        private Object trackingScope;
        private final HashSet<String> utteranceSources=new HashSet<>(),acquiredAnalyses=new HashSet<>();
        private final HashSet<String> activeTurnAnalyses=new HashSet<>();
        private Lease(Context app,CaptureService.Frame frame,ControlScreenContext.Session capture,long captureSession){
            this.app=app.getApplicationContext();this.capture=capture;this.foregroundOnly=null;this.foregroundOpened=-1;this.captureSession=captureSession;generation=frame.generation;frozenElapsed=frame.capturedElapsedMs;
            originalWidth=frame.nativeWidth;originalHeight=frame.nativeHeight;expectedWidth=frame.width;expectedHeight=frame.height;
            frameIdentity=UUID.randomUUID().toString();encoded=frame.jpeg.clone();
            nativeDetail=CaptureService.samePublicationNativeDetail(frame,capture,captureSession);
        }
        private Lease(Context app,BooleanSupplier visible)throws Exception{
            this.app=app.getApplicationContext();capture=null;foregroundOnly=visible;captureSession=-1;generation=-1;foregroundOpened=android.os.SystemClock.elapsedRealtime();frozenElapsed=foregroundOpened;
            originalWidth=originalHeight=expectedWidth=expectedHeight=0;frameIdentity=UUID.randomUUID().toString();
            JSONObject body=new JSONObject().put("schema","asterion.control.elysium-owner-opened-foreground-conversation/1").put("actualForegroundConversation",conversation()).put("actualForegroundConversationOpenedElapsedMs",frozenElapsed)
                .put("actualOwnerOpenedForegroundConversation",true).put("actualVisualObservationSelected",false).put("newMicrophoneOrScreenCaptureAuthorized",false).put("durableConversationRetentionAuthorized",false).put("externalEffectsAuthorized",false);
            String raw=body.toString(),pin=NexusLibraryProtocol.hash(raw.getBytes(java.nio.charset.StandardCharsets.UTF_8)),root="reviewed-elysium-presence:"+pin;
            JSONObject fact=new JSONObject().put("id",root+":source:fact").put("epistemic","observed").put("sources",new JSONArray().put(root)).put("atom",new JSONObject().put("predicate","elysium_actual_owner_opened_foreground_conversation").put("arguments",new JSONArray().put(root).put(body)).put("negative",false));
            foregroundAnchor=new JSONObject().put("sourceRoot",root).put("sourceRevision",pin).put("sourceSha256",pin).put("kind","typed-observation").put("text",raw).put("facts",new JSONArray().put(fact)).put("rules",new JSONArray());CURRENT_NO_SCREEN_FOREGROUND.put(conversation(),root);
        }
        boolean anchoredForeground(){return foregroundOnly!=null;}
        boolean hasVisualObservation(){return capture!=null;}
        boolean sourceChangeInProgress(){return sourceChangeInProgress;}
        boolean contextualPreviewTurns(){return current()&&hasVisualObservation()&&contextualPreviewTurns;}
        synchronized boolean contextualPreviewTurns(boolean enabled){
            if(!current()||!hasVisualObservation()||sourceChangeInProgress)return false;
            if(contextualPreviewTurns!=enabled){cancelActiveTurn();pendingDialogue=null;contextualPreviewTurns=enabled;}
            return true;
        }

        private boolean visualCaptureCurrent(){
            ControlScreenContext.Session expected=capture;long session=captureSession,gen=generation;if(closed||expected==null||CaptureService.activeSession()!=session)return false;
            CaptureService.Frame frame=CaptureService.currentFrame(ControlScreenContext.FRESH_MS);
            return frame!=null&&frame.generation==gen&&CaptureService.observationSession(frame)==expected&&!closed;
        }
        boolean current(){
            if(foregroundOnly!=null){try{
                if(closed||!foregroundOnly.getAsBoolean()||foregroundAnchor==null||!foregroundAnchor.optString("sourceRoot").equals(CURRENT_NO_SCREEN_FOREGROUND.get(conversation())))return false;
                if(hasVisualObservation()&&!visualCaptureCurrent())detachVisualObservation();if(cameraPin!=null&&!ElysiumCameraSource.permission(app))detachCameraPhoto();
                return !closed&&foregroundOnly.getAsBoolean();
            }catch(RuntimeException unavailable){return false;}}
            return visualCaptureCurrent();
        }
        /** Explicit owner selection of an already authorized published
         * screen preview. The existing dialogue lease and source graph do
         * not change identity; no capture session is opened. */
        boolean attachVisualObservation(BooleanSupplier cancelled)throws Exception{
            final CaptureService.Frame frame=CaptureService.currentFrame(ControlScreenContext.FRESH_MS);
            final long session=CaptureService.activeSession();final ControlScreenContext.Session selected=CaptureService.observationSession(frame);
            return attachVisualObservation(frame,session,selected,cancelled);
        }
        /** A visual-first dialogue is really opened before its attachment.
         * On a static screen the existing capture may not publish a later
         * frame. Wait only within its actual fresh-observation window, never
         * backdate the owner-opening event or switch capture authority. */
        boolean attachOpeningVisualObservation(OpeningVisualScope scope,BooleanSupplier cancelled)throws Exception{
            if(scope==null||!anchoredForeground())return false;
            long wait=Math.min(ControlScreenContext.FRESH_MS,Math.max(250L,3L*PerformanceManager.captureIntervalMs()));
            long deadline=android.os.SystemClock.elapsedRealtime()+wait;
            while(!cancelled.getAsBoolean()&&current()){
                CaptureService.Frame frame=scope.published();if(frame==null)return false;
                if(frame.capturedElapsedMs>=foregroundOpened)return attachVisualObservation(frame,scope.session(),scope.capture(),cancelled);
                long remaining=deadline-android.os.SystemClock.elapsedRealtime();if(remaining<=0)return false;Thread.sleep(Math.min(35L,remaining));
            }
            return false;
        }
        private boolean attachVisualObservation(CaptureService.Frame frame,long session,ControlScreenContext.Session selected,BooleanSupplier cancelled)throws Exception{
            if(frame==null||frame.jpeg==null||frame.jpeg.length==0||frame.jpeg.length>4*1024*1024||frame.capturedElapsedMs<foregroundOpened||session<=0||selected==null||CaptureService.activeSession()!=session||CaptureService.observationSession(frame)!=selected)return false;
            byte[] selectedBytes=frame.jpeg.clone();
            ElysiumNativeScreenDetail.Snapshot selectedDetail=CaptureService.samePublicationNativeDetail(frame,selected,session);
            synchronized(this){if(!anchoredForeground()||!current()||hasVisualObservation()||hasCameraPhoto()||sourceChangeInProgress||cancelled.getAsBoolean()){Arrays.fill(selectedBytes,(byte)0);if(selectedDetail!=null)selectedDetail.close();return false;}
                sourceChangeInProgress=true;cancelActiveTurn();pendingDialogue=null;sourceGeneration++;captureSession=session;capture=selected;generation=frame.generation;frozenElapsed=frame.capturedElapsedMs;
                originalWidth=frame.nativeWidth;originalHeight=frame.nativeHeight;expectedWidth=frame.width;expectedHeight=frame.height;encoded=selectedBytes;reviewed=null;nativeDetail=selectedDetail;
            }
            BooleanSupplier stop=()->cancelled.getAsBoolean()||!current()||capture!=selected||generation!=frame.generation;
            JSONObject raster=null;boolean committed=false;
            try{
                raster=inspect(ControlImageMeasurements.DEFAULT_QUESTION,stop,false);
                synchronized(this){if(stop.getAsBoolean()||raster==null)return false;String image=raster.getString("sourceRoot");if(retiredSourceRoots.contains(image)||leaseRetiredSourceRoots.contains(image))return false;
                    JSONObject body=new JSONObject().put("schema","asterion.control.elysium-foreground-visual-attachment/1").put("actualForegroundConversation",conversation()).put("actualForegroundConversationSourceRoot",foregroundAnchor.getString("sourceRoot")).put("actualReviewedFrozenOriginalRasterRoot",image)
                        .put("actualFrozenPreviewElapsedMs",frozenElapsed).put("actualCaptureGeneration",generation).put("actualNativeWidth",originalWidth).put("actualNativeHeight",originalHeight).put("actualOwnerExplicitlySelectedExistingScreenPreview",true).put("actualExistingCaptureConsentRevalidated",true).put("newCaptureOrExternalExecutionAuthorized",false).put("durableVisualOrConversationRetentionAuthorized",false);
                    String raw=body.toString(),pin=NexusLibraryProtocol.hash(raw.getBytes(java.nio.charset.StandardCharsets.UTF_8)),root="reviewed-elysium-presence:"+pin;
                    JSONObject fact=new JSONObject().put("id",root+":source:fact").put("epistemic","observed").put("sources",new JSONArray().put(root)).put("atom",new JSONObject().put("predicate","elysium_actual_owner_attached_reviewed_screen_source").put("arguments",new JSONArray().put(root).put(body)).put("negative",false));
                    JSONObject receipt=new JSONObject().put("sourceRoot",root).put("sourceRevision",pin).put("sourceSha256",pin).put("kind","typed-observation").put("text",raw).put("facts",new JSONArray().put(fact)).put("rules",new JSONArray());reviewed=raster;activeAttachment=receipt;visualAttachmentReceipts.put(root,receipt);CURRENT_VISUAL_ATTACHMENT_RECEIPTS.put(conversation(),Set.copyOf(visualAttachmentReceipts.keySet()));ACTIVE_VISUAL_ATTACHMENT.put(conversation(),root);committed=true;return true;
                }
            }finally{synchronized(this){if(!committed&&capture==selected){if(raster!=null&&reviewed==null)reviewed=raster;detachVisualObservation();}sourceChangeInProgress=false;}}
        }
        synchronized void detachVisualObservation(){
            if(!anchoredForeground()||capture==null)return;
            contextualPreviewTurns=false;cancelActiveTurn();pendingDialogue=null;sourceGeneration++;retireNativeDetail();Set<String> retiring=new HashSet<>();if(reviewed!=null)retiring.add(reviewed.optString("sourceRoot"));
            retiring.addAll(nativeVisualSources.keySet());retiring.addAll(temporalSources.keySet());retiring.addAll(semanticPairSources.keySet());retiring.addAll(trackingSources.keySet());
            nativeVisualSources.clear();temporalSources.clear();semanticPairSources.clear();pairProjectionRoots.clear();trackingSources.clear();acquiredAnalyses.clear();activeTurnAnalyses.clear();trackingScope=null;previousNativeVisualContext=null;samplingVoicePreview=null;acceptedVoicePreview=null;acceptedVoicePreviewInvocation=null;
            if(encoded!=null){Arrays.fill(encoded,(byte)0);encoded=null;}if(decodedRaster!=null){Arrays.fill(decodedRaster,(byte)0);decodedRaster=null;}decodedRasterPin=null;retireReviewedEndpoint();reviewed=null;
            activeAttachment=null;ACTIVE_VISUAL_ATTACHMENT.remove(conversation());capture=null;captureSession=-1;generation=-1;frozenElapsed=foregroundOpened;originalWidth=originalHeight=expectedWidth=expectedHeight=0;
            String before=sourceCacheScope;retireSourceRoots(retiring);
            if(before!=null&&sourceCacheScope==null){ // Native lease had to fail closed; do not carry old graph into a new lease.
                discourse=null;lastCommittedUtteranceSource=null;utteranceSources.clear();voiceSources.clear();retireUntranscribedAcousticSources();presenceReceipts.clear();CURRENT_PRESENCE_RECEIPTS.remove(conversation());visualAttachmentReceipts.clear();CURRENT_VISUAL_ATTACHMENT_RECEIPTS.remove(conversation());formingVoice=null;interruptedVoice=null;interruptedNativeFrontier=null;
            }
            try{prunePresenceReceipts();}catch(Exception unavailable){/* native exact retirement remains authoritative */}
        }
        @Override public synchronized void close(){
            if(closed)return;closed=true;contextualPreviewTurns=false;retireNativeDetail();ordinaryExchange=null;dialogueVisual=null;pausedVoiceTextHandoffInvocation=null;if(cameraPin!=null)CURRENT_CAMERA_PHOTOS.remove(conversation(),cameraPin);cameraPin=null;wipeCameraRaster();cameraSources.clear();ElysiumCanonicalHistory.Pin canonical=canonicalOwnerPin;canonicalOwnerPin=null;if(canonical!=null)CURRENT_CANONICAL_OWNER_HISTORY.remove(conversation(),canonical);canonicalOwnerSources.clear();clearSuspendedVoicePresentation();clearCharacterVoices();retireUntranscribedAcousticSources();selectedForegroundInputLanguage=null;if(foregroundOnly!=null){CURRENT_NO_SCREEN_FOREGROUND.remove(conversation());CURRENT_VISUAL_ATTACHMENT_RECEIPTS.remove(conversation());ACTIVE_VISUAL_ATTACHMENT.remove(conversation());visualAttachmentReceipts.clear();activeAttachment=null;foregroundAnchor=null;}cancelActiveTurn();retireSourceCache();retireCharacterKnowledge();CURRENT_PRESENCE_RECEIPTS.remove(conversation());presenceReceipts.clear();CURRENT_INITIATIVE_PREFERENCE.remove(conversation());initiativePreference=null;ElysiumSourceSelectionActivity.retire(sourceSelection);sourceSelection=null;
            if(encoded!=null){Arrays.fill(encoded,(byte)0);encoded=null;}if(decodedRaster!=null){Arrays.fill(decodedRaster,(byte)0);decodedRaster=null;}decodedRasterPin=null;retireReviewedEndpoint();reviewed=null;discourse=null;lastCommittedUtteranceSource=null;temporalSources.clear();nativeVisualSources.clear();utteranceSources.clear();acquiredAnalyses.clear();activeTurnAnalyses.clear();retiredSourceRoots.clear();lastSemanticPreviewElapsed=-1;semanticPairSources.clear();pairProjectionRoots.clear();trackingSources.clear();voiceSources.clear();formingVoice=null;interruptedVoice=null;interruptedNativeFrontier=null;samplingVoicePreview=null;acceptedVoicePreview=null;acceptedVoicePreviewInvocation=null;trackingScope=null;previousNativeVisualContext=null;
        }
        private void check(BooleanSupplier cancelled)throws InterruptedException{
            if(!current()){close();throw new InterruptedException("elysium_screen_observation_revoked");}if(cancelled.getAsBoolean())throw new InterruptedException("elysium_screen_observation_revoked");
        }
        private synchronized byte[] copyFrame(BooleanSupplier cancelled)throws InterruptedException{
            check(cancelled);if(encoded==null)throw new InterruptedException("elysium_screen_frame_retired");return encoded.clone();
        }
        // A live lease retains actual reviewed sources until real memory
        // admission requires retirement, not until an arbitrary turn count.
        private long sourceBytes(JSONObject value){return Math.max(1,value.toString().length()*4L);}
        private synchronized long additionalSourceBudget(){return Math.max(0,ProjectSourceText.availableHeap()/4);}
        private void retireSource(String root){if(root!=null&&!root.isEmpty())retireSourceRoots(Set.of(root));}
        private synchronized void retireSourceRoots(java.util.Collection<String> roots){
            java.util.TreeSet<String> retiring=new java.util.TreeSet<>();for(String root:roots)if(root!=null&&!root.isEmpty()&&retiredSourceRoots.add(root))retiring.add(root);
            pendingOwnerInterruptions.entrySet().removeIf(e->!interruptionScopeCurrent(e.getValue()));
            if(retiring.isEmpty()||sourceCacheScope==null)return;
            // Forget the exact removed observations, not every unrelated
            // accepted utterance in the still-current foreground dialogue.
            // Native generation fencing prevents previous in-flight work
            // republishing a retired original source. On any failure, use
            // the previous complete lease teardown rather than weaken it.
            if(sourceCacheRegistered&&sourceCacheGeneration>0){try{
                long expected=sourceCacheGeneration;
                JSONObject r=NativeControlKernel.callAuthenticatedContinuation(new JSONObject().put("operation","cognition.elysium.retire_source_roots").put("sourcePacketLease",sourceCacheScope).put("actualExpectedSourcePacketGeneration",expected).put("retiredOriginalSourceRoots",new JSONArray(retiring)));
                JSONArray removed=r.optJSONArray("actualRetiredOriginalSourceRoots");long next=r.optLong("actualSourcePacketGeneration",0);Set<String> actual=new HashSet<>();for(int i=0;removed!=null&&i<removed.length();i++)actual.add(removed.getString(i));
                if("asterion.control.ephemeral-elysium-source-root-retirement/1".equals(r.optString("schema"))&&sourceCacheScope.equals(r.optString("sourcePacketLease"))&&removed!=null&&removed.length()==retiring.size()&&actual.equals(retiring)&&next>=expected&&(leaseRetiredSourceRoots.containsAll(retiring)||next>expected)&&Boolean.TRUE.equals(r.opt("foregroundLeaseRemainsActive"))&&Boolean.FALSE.equals(r.opt("externalEffectsAuthorized"))&&Boolean.FALSE.equals(r.opt("newCaptureAuthorized"))){
                    sourceCacheGeneration=next;leaseRetiredSourceRoots.addAll(retiring);sourceGeneration++;rawTransport.retire();pendingDialogue=null;return;
                }
            }catch(Exception|LinkageError unavailable){/* fail closed to previous lease retirement */}}
            retireSourceCache();
        }
        private void retireSources(java.util.Map<String,JSONObject> sources){retireSourceRoots(new HashSet<>(sources.keySet()));sources.clear();}
        /** Only called after the actual suggestion enters a visible UI. No
         * reading, agreement, new dialogue or external action is inferred. */
        synchronized void recordPresentedInitiative(JSONObject plan){
            if(!current()||plan==null)return;try{
                JSONObject proposal=plan.optJSONObject("actualCurrentInitiative");if(proposal==null||!Boolean.TRUE.equals(proposal.opt("reviewOnly"))||!Boolean.FALSE.equals(proposal.opt("newCaptureOrExternalExecutionAuthorized")))return;
                String previous=plan.getString("originalUtteranceSource"),event=plan.getString("actualPresenceObservationIdentity"),initiative=proposal.getString("actualPresenceInitiativeIdentity"),answer=plan.getString("actualOriginalAnswerSha256"),text=proposal.getString("actualGroundedPresentationText");
                if(!utteranceSources.contains(previous)||text.isBlank()||!event.matches("[a-f0-9]{64}")||!initiative.matches("[a-f0-9]{64}")||!answer.matches("[a-f0-9]{64}"))return;
                Set<String> live=new HashSet<>(utteranceSources);JSONArray actual=currentReviewedSources();for(int i=0;i<actual.length();i++)live.add(actual.getJSONObject(i).getString("sourceRoot"));JSONArray dependencies=proposal.getJSONArray("actualSourceRoots");for(int i=0;i<dependencies.length();i++)if(!live.contains(dependencies.getString(i))||retiredSourceRoots.contains(dependencies.getString(i)))return;
                JSONObject receipt=new JSONObject().put("schema","asterion.control.elysium-native-initiative-display/1").put("actualOriginalUtteranceSource",previous).put("actualPresenceObservationIdentity",event).put("actualPresenceInitiativeIdentity",initiative).put("actualOriginalAnswerSha256",answer).put("actualGroundedPresentationTextSha256",NexusLibraryProtocol.hash(text.getBytes(java.nio.charset.StandardCharsets.UTF_8))).put("actualSourceRoots",new JSONArray(dependencies.toString())).put("actualDisplayedInForeground",true).put("ownerReadOrUnderstoodEstablished",false).put("ownerApprovalOrNewExecutionEstablished",false).put("externalEffectsAuthorized",false);
                String raw=receipt.toString(),pin=NexusLibraryProtocol.hash(raw.getBytes(java.nio.charset.StandardCharsets.UTF_8)),root="reviewed-elysium-presence:"+pin;
                JSONObject atom=new JSONObject().put("predicate","elysium_actual_native_initiative_displayed").put("arguments",new JSONArray().put(root).put(receipt)).put("negative",false);
                JSONObject fact=new JSONObject().put("id",root+":source:fact").put("epistemic","observed").put("sources",new JSONArray().put(root)).put("atom",atom);
                JSONObject source=new JSONObject().put("sourceRoot",root).put("sourceRevision",pin).put("sourceSha256",pin).put("kind","typed-observation").put("text",raw).put("facts",new JSONArray().put(fact)).put("rules",new JSONArray());
                if(presenceReceipts.containsKey(root))return;
                while(!presenceReceipts.isEmpty()&&sourceBytes(source)>additionalSourceBudget()){String old=presenceReceipts.keySet().iterator().next();presenceReceipts.remove(old);retireSource(old);}
                if(sourceBytes(source)>additionalSourceBudget())return;presenceReceipts.put(root,source);CURRENT_PRESENCE_RECEIPTS.put(conversation(),Set.copyOf(presenceReceipts.keySet()));
            }catch(Exception|OutOfMemoryError unavailable){/* suggestion presentation remains intact */}
        }
        /** Displayed conditional semantic repair is an observation of the
         * actual foreground surface, not proof it was heard or understood.
         * Store exact native hashes and references only, never the alternative
         * utterance or an authorization to select it later. */
        synchronized void recordPresentedAcousticClarification(JSONObject nativeReceipt,String exactDisplayedAnswer){
            if(!current()||nativeReceipt==null||exactDisplayedAnswer==null||lastCommittedUtteranceSource==null)return;
            try{
                if(!"asterion.control.native-same-acoustic-path-meaning-clarification/1".equals(nativeReceipt.optString("schema"))||
                    !lastCommittedUtteranceSource.equals(nativeReceipt.optString("actualOriginalUtteranceSource"))||
                    !sourcePacketLeaseCurrent(conversation(),nativeReceipt.optString("actualOriginalSourcePacketLease"))||
                    !Boolean.TRUE.equals(nativeReceipt.opt("actualCompleteSemanticReadingsCompared"))||
                    !Boolean.FALSE.equals(nativeReceipt.opt("otherCandidateAdmittedAsOwnerIntent"))||!Boolean.FALSE.equals(nativeReceipt.opt("newCaptureOrExternalExecutionAuthorized")))return;
                String answer=NexusLibraryProtocol.hash(exactDisplayedAnswer.getBytes(java.nio.charset.StandardCharsets.UTF_8));
                if(!answer.equals(nativeReceipt.optString("actualFinalAnswerSha256")))return;
                String voice=nativeReceipt.getString("actualReviewedVoiceSourceRoot");
                JSONObject source=voiceSources.get(voice);if(source==null||retiredSourceRoots.contains(voice)||!utteranceSources.contains(lastCommittedUtteranceSource))return;
                JSONObject accepted=new JSONObject(source.getString("text")).getJSONObject("actualNativeSpeechRecognitionCandidateReceipt");
                if(!lastCommittedUtteranceSource.equals(accepted.optString("actualNativeUtteranceSource"))||
                    !nativeReceipt.getString("actualAcceptedCandidateSha256").equals(accepted.optString("actualRecognitionCandidateTextSha256"))||
                    !Boolean.TRUE.equals(accepted.opt("actualAcceptedNativeRecognitionDispatch")))return;
                String proof=nativeReceipt.toString();
                JSONObject body=new JSONObject().put("schema","asterion.control.elysium-native-acoustic-clarification-display/1")
                    .put("actualOriginalUtteranceSource",lastCommittedUtteranceSource).put("actualNativeClarificationEncoded",proof)
                    .put("actualNativeClarificationSha256",NexusLibraryProtocol.hash(proof.getBytes(java.nio.charset.StandardCharsets.UTF_8)))
                    .put("actualPresentedAnswerSha256",answer).put("actualSourceRoots",new JSONArray().put(voice).put(lastCommittedUtteranceSource))
                    .put("actualDisplayedInForeground",true).put("ownerReadOrUnderstoodEstablished",false).put("actualOwnerSelectionEstablished",false)
                    .put("ownerApprovalOrNewExecutionEstablished",false).put("externalEffectsAuthorized",false);
                String raw=body.toString(),pin=NexusLibraryProtocol.hash(raw.getBytes(java.nio.charset.StandardCharsets.UTF_8)),root="reviewed-elysium-presence:"+pin;
                JSONObject atom=new JSONObject().put("predicate","elysium_actual_native_acoustic_clarification_displayed").put("arguments",new JSONArray().put(root).put(body)).put("negative",false);
                JSONObject fact=new JSONObject().put("id",root+":source:fact").put("epistemic","observed").put("sources",new JSONArray().put(root)).put("atom",atom);
                JSONObject displaySource=new JSONObject().put("sourceRoot",root).put("sourceRevision",pin).put("sourceSha256",pin).put("kind","typed-observation").put("text",raw).put("facts",new JSONArray().put(fact)).put("rules",new JSONArray());
                if(presenceReceipts.containsKey(root)||sourceBytes(displaySource)>additionalSourceBudget())return;
                presenceReceipts.put(root,displaySource);CURRENT_PRESENCE_RECEIPTS.put(conversation(),Set.copyOf(presenceReceipts.keySet()));
            }catch(Exception|OutOfMemoryError unavailable){/* displayed answer remains intact; no fabricated correction eligibility */}
        }
        /** Admit presentation of the exact unresolved source-role question
         * only after it appeared on this still-current foreground surface. */
        synchronized void recordPresentedSemanticFrontier(JSONObject presentation,String displayed){
            if(!current()||presentation==null||displayed==null||lastCommittedUtteranceSource==null)return;
            try{
                JSONObject record=presentation.getJSONObject("record");String prompt=presentation.getString("exactPrompt"),packet=record.getString("actualEphemeralElysiumSourcePacketLease");
                String promptPin=NexusLibraryProtocol.hash(prompt.getBytes(java.nio.charset.StandardCharsets.UTF_8)),original=record.getString("originalSource"),promptSource=record.optString("actualPromptSource",original);
                java.util.SortedSet<String> dependencies=semanticFrontierDependencies(record,utteranceSources,presenceReceipts.keySet());
                if(prompt.isBlank()||!displayed.contains(prompt)||!lastCommittedUtteranceSource.equals(promptSource)||dependencies==null||
                    dependencies.stream().anyMatch(retiredSourceRoots::contains)||!sourcePacketLeaseCurrent(conversation(),packet)||!promptPin.equals(record.optString("actualClarificationTextSha256"))||
                    !"asterion.control.native-meaning-frontier-clarification/1".equals(record.optString("schema"))||
                    !Boolean.TRUE.equals(record.opt("actualEphemeralElysiumContextOnly"))||!Boolean.FALSE.equals(record.opt("externalEffectsAuthorized")))return;
                // Recheck the previously displayed prompt payload, not just
                // the presence of a root with a matching prefix.
                JSONArray stages=record.optJSONArray("actualPriorNarrowingSelections");
                for(int i=0;stages!=null&&i<stages.length();i++){JSONObject step=stages.getJSONObject(i),source=presenceReceipts.get(step.getString("actualPriorReviewedDisplaySourceRoot"));
                    if(source==null)return;JSONObject priorBody=new JSONObject(source.getString("text"));if(!semanticFrontierDisplaySchema(priorBody)||!packet.equals(priorBody.optString("actualOriginalSourcePacketLease"))||!original.equals(priorBody.optString("actualOriginalUtteranceSource"))||
                        !step.getString("actualPriorPromptSource").equals(priorBody.optString("actualPromptSource",original))||!step.getString("actualPriorPromptSha256").equals(priorBody.optString("actualPresentedPromptSha256")))return;
                }
                String proof=record.toString();boolean first=original.equals(promptSource);
                JSONObject body=new JSONObject().put("schema",first?"asterion.control.elysium-native-semantic-frontier-display/1":"asterion.control.elysium-native-semantic-frontier-display/2")
                    .put("actualOriginalUtteranceSource",original).put("actualOriginalSourcePacketLease",packet)
                    .put("actualNativeFrontierRecordEncoded",proof).put("actualNativeFrontierRecordSha256",NexusLibraryProtocol.hash(proof.getBytes(java.nio.charset.StandardCharsets.UTF_8)))
                    .put("actualPresentedPromptSha256",promptPin).put("actualSourceRoots",new JSONArray(dependencies))
                    .put("actualDisplayedInForeground",true).put("ownerReadOrUnderstoodEstablished",false).put("actualOwnerSelectionEstablished",false)
                    .put("ownerApprovalOrNewExecutionEstablished",false).put("externalEffectsAuthorized",false);
                if(!first)body.put("actualPromptSource",promptSource);
                String raw=body.toString(),pin=NexusLibraryProtocol.hash(raw.getBytes(java.nio.charset.StandardCharsets.UTF_8)),root="reviewed-elysium-presence:"+pin;
                JSONObject atom=new JSONObject().put("predicate","elysium_actual_native_semantic_frontier_displayed").put("arguments",new JSONArray().put(root).put(body)).put("negative",false);
                JSONObject fact=new JSONObject().put("id",root+":source:fact").put("epistemic","observed").put("sources",new JSONArray().put(root)).put("atom",atom);
                JSONObject source=new JSONObject().put("sourceRoot",root).put("sourceRevision",pin).put("sourceSha256",pin).put("kind","typed-observation").put("text",raw).put("facts",new JSONArray().put(fact)).put("rules",new JSONArray());
                if(presenceReceipts.containsKey(root)||sourceBytes(source)>additionalSourceBudget())return;
                presenceReceipts.put(root,source);CURRENT_PRESENCE_RECEIPTS.put(conversation(),Set.copyOf(presenceReceipts.keySet()));
            }catch(Exception|OutOfMemoryError unavailable){/* no actual source proof retained */}
        }
        /** Existing accepted PCM output actually drained and closed. This
         * receipt is lease-local and binds the prior canonical owner and
         * reviewed input voice source, never assumed hearing or approval. */
        synchronized void recordCompletedVoiceDelivery(JSONObject observed,long turn){
            if(!current()||lastCommittedUtteranceSource==null||sourceCacheScope==null||observed==null)return;
            try{
                if(!completeVoiceDelivery(observed)||observed.optLong("actualPlaybackSourceHostTurnEpoch",-1)!=turn||
                    !sourcePacketLeaseCurrent(conversation(),sourceCacheScope)||!utteranceSources.contains(lastCommittedUtteranceSource))return;
                String matched=null;for(var entry:voiceSources.entrySet()){
                    if(retiredSourceRoots.contains(entry.getKey()))continue;
                    JSONObject body=new JSONObject(entry.getValue().getString("text")),pcm=body.getJSONObject("actualForegroundPcmCaptureReceipt"),accepted=body.getJSONObject("actualNativeSpeechRecognitionCandidateReceipt");
                    if(pcm.optLong("actualNativeVoiceTurnEpoch",-1)!=turn||!lastCommittedUtteranceSource.equals(accepted.optString("actualNativeUtteranceSource"))||
                        !Boolean.TRUE.equals(accepted.opt("actualAcceptedNativeRecognitionDispatch")))continue;
                    if(matched!=null)return;matched=entry.getKey();
                }
                if(matched==null)return;
                JSONObject body=new JSONObject().put("schema","asterion.control.elysium-native-completed-voice-delivery/1")
                    .put("actualOriginalUtteranceSource",lastCommittedUtteranceSource).put("actualOriginalReviewedVoiceSourceRoot",matched)
                    .put("actualOriginalSourcePacketLease",sourceCacheScope).put("actualNativeDeviceDelivery",new JSONObject(observed.toString()))
                    .put("actualForegroundAudioDeviceDrainObserved",true).put("ownerReadOrUnderstoodEstablished",false)
                    .put("ownerApprovalOrNewExecutionEstablished",false).put("externalEffectsAuthorized",false)
                    .put("actualSourceRoots",new JSONArray().put(matched).put(lastCommittedUtteranceSource));
                String raw=body.toString(),pin=NexusLibraryProtocol.hash(raw.getBytes(java.nio.charset.StandardCharsets.UTF_8)),root="reviewed-elysium-presence:"+pin;
                JSONObject atom=new JSONObject().put("predicate","elysium_actual_native_voice_device_delivery_completed").put("arguments",new JSONArray().put(root).put(body)).put("negative",false);
                JSONObject fact=new JSONObject().put("id",root+":source:fact").put("epistemic","observed").put("sources",new JSONArray().put(root)).put("atom",atom);
                JSONObject source=new JSONObject().put("sourceRoot",root).put("sourceRevision",pin).put("sourceSha256",pin).put("kind","typed-observation").put("text",raw).put("facts",new JSONArray().put(fact)).put("rules",new JSONArray());
                if(presenceReceipts.containsKey(root)||sourceBytes(source)>additionalSourceBudget())return;
                presenceReceipts.put(root,source);CURRENT_PRESENCE_RECEIPTS.put(conversation(),Set.copyOf(presenceReceipts.keySet()));
            }catch(Exception|OutOfMemoryError unavailable){/* keep prior semantic delivery pending without a completion witness */}
        }
        /** A separately planned prefix and final remainder each actually
         * closed their own device stream. Preserve only pins and frame/span
         * receipts; never substitute their sum for a fabricated monolithic
         * native expression clock or owner comprehension. */
        synchronized void recordCompletedProgressiveVoiceDelivery(JSONObject observed,long turn){
            if(!current()||lastCommittedUtteranceSource==null||sourceCacheScope==null||discourse==null)return;
            try{
                if(!completeProgressiveDelivery(observed)||observed.optLong("actualPlaybackSourceHostTurnEpoch",-1)!=turn||!sourcePacketLeaseCurrent(conversation(),sourceCacheScope))return;
                JSONObject b=observed.getJSONObject("actualNativeProgressiveFinalBinding"),state=discourse.optJSONObject("discourse");if(state==null||!lastCommittedUtteranceSource.equals(b.optString("actualOriginalOwnerSource"))||!sourceCacheScope.equals(b.optString("actualSourcePacketLease"))||!b.toString().equals(String.valueOf(state.opt("nativeProgressiveSpeechFinalBinding"))))return;
                String matched=null;for(var entry:voiceSources.entrySet()){JSONObject source=new JSONObject(entry.getValue().getString("text")),pcm=source.getJSONObject("actualForegroundPcmCaptureReceipt"),rec=source.getJSONObject("actualNativeSpeechRecognitionCandidateReceipt");if(pcm.optLong("actualNativeVoiceTurnEpoch",-1)==turn&&lastCommittedUtteranceSource.equals(rec.optString("actualNativeUtteranceSource"))&&Boolean.TRUE.equals(rec.opt("actualAcceptedNativeRecognitionDispatch"))){if(matched!=null)return;matched=entry.getKey();}}
                if(matched==null)return;JSONObject deliveryState=state.optJSONObject("nativeSpeechDeliverySemanticFrontier");JSONArray records=deliveryState==null?null:deliveryState.optJSONArray("records");boolean full=false;for(int i=0;records!=null&&i<records.length();i++){JSONObject row=records.getJSONObject(i);if(matched.equals(row.optString("actualReviewedVoiceSourceRoot"))&&lastCommittedUtteranceSource.equals(row.optString("actualOriginalUtteranceSource"))&&b.optString("actualOriginalFullExpressionSha256").equals(row.optString("actualNativeExpressionReceiptSha256"))&&b.optString("actualExactFinalSpeakableSha256").equals(row.optString("actualSpeakableTextSha256")))full=true;}
                if(!full)return;
                java.util.TreeSet<String> deps=new java.util.TreeSet<>();deps.add(matched);deps.add(lastCommittedUtteranceSource);JSONArray proof=b.getJSONArray("actualOriginalSourceRoots");for(int i=0;i<proof.length();i++)deps.add(proof.getString(i));
                Set<String> live=new HashSet<>(utteranceSources);JSONArray active=currentReviewedSources();for(int i=0;i<active.length();i++)live.add(active.getJSONObject(i).getString("sourceRoot"));for(String r:deps)if(!live.contains(r)||retiredSourceRoots.contains(r)||leaseRetiredSourceRoots.contains(r))return;
                JSONObject body=new JSONObject().put("schema","asterion.control.elysium-native-completed-progressive-voice-delivery/1").put("actualOriginalUtteranceSource",lastCommittedUtteranceSource).put("actualOriginalSourcePacketLease",sourceCacheScope).put("actualOriginalReviewedVoiceSourceRoot",matched)
                    .put("actualNativeProgressiveDeviceDelivery",observed).put("actualSourceRoots",new JSONArray(deps)).put("ownerReadOrUnderstoodEstablished",false).put("ownerApprovalOrNewExecutionEstablished",false).put("externalEffectsAuthorized",false);
                String raw=body.toString(),pin=NexusLibraryProtocol.hash(raw.getBytes(java.nio.charset.StandardCharsets.UTF_8)),root="reviewed-elysium-presence:"+pin;
                if(presenceReceipts.containsKey(root)||leaseRetiredSourceRoots.contains(root)||retiredSourceRoots.contains(root))return;
                JSONObject fact=new JSONObject().put("id",root+":source:fact").put("epistemic","observed").put("sources",new JSONArray().put(root)).put("atom",new JSONObject().put("predicate","elysium_actual_native_progressive_voice_delivery_completed").put("arguments",new JSONArray().put(root).put(body)).put("negative",false));
                JSONObject source=new JSONObject().put("sourceRoot",root).put("sourceRevision",pin).put("sourceSha256",pin).put("kind","typed-observation").put("text",raw).put("facts",new JSONArray().put(fact)).put("rules",new JSONArray());
                if(sourceBytes(source)>additionalSourceBudget())return;presenceReceipts.put(root,source);CURRENT_PRESENCE_RECEIPTS.put(conversation(),Set.copyOf(presenceReceipts.keySet()));
            }catch(Exception|OutOfMemoryError unavailable){/* No inferred complete output. */}
        }
        /** A complete native continuation was actually presented in the
         * ordinary foreground text dialog. Neither display nor generation
         * proves the owner read, understood or approved anything. */
        synchronized void recordPresentedTextContinuation(JSONObject offer,String exactDisplayedCore){
            if(!current()||offer==null||exactDisplayedCore==null||discourse==null||lastCommittedUtteranceSource==null||sourceCacheScope==null)return;
            try{
                JSONObject b=offer.getJSONObject("body");byte[] displayed=exactDisplayedCore.getBytes(java.nio.charset.StandardCharsets.UTF_8);int extent=b.optInt("actualExactContinuationTextByteExtent",-1);if(extent<=0||extent>displayed.length)return;
                byte[] core=java.util.Arrays.copyOf(displayed,extent);String prefix=new String(core,java.nio.charset.StandardCharsets.UTF_8);if(!exactDisplayedCore.startsWith(prefix)||!java.util.Arrays.equals(core,prefix.getBytes(java.nio.charset.StandardCharsets.UTF_8)))return;
                String pin=NexusLibraryProtocol.hash(core);
                if(!"asterion.control.native-interrupted-text-delivery-offer/1".equals(b.opt("schema"))||!lastCommittedUtteranceSource.equals(b.optString("actualContinuationOwnerSource"))||!sourceCacheScope.equals(b.optString("actualSourcePacketLease"))||!sourcePacketLeaseCurrent(conversation(),sourceCacheScope)||!pin.equals(b.optString("actualExactContinuationTextSha256"))||!Boolean.TRUE.equals(b.opt("actualCompletePendingProofSetReRealized"))||!Boolean.FALSE.equals(b.opt("actualTextWasDisplayed"))||!Boolean.FALSE.equals(b.opt("newCaptureOrExternalExecutionAuthorized")))return;
                JSONObject state=discourse.optJSONObject("discourse");JSONArray available=state==null?null:state.optJSONArray("nativeLiveInterruptedTextDeliveryOffers");boolean found=false;for(int i=0;available!=null&&i<available.length();i++)if(offer.toString().equals(available.getJSONObject(i).toString()))found=true;if(!found)return;
                Set<String> live=new HashSet<>(utteranceSources);JSONArray active=currentReviewedSources();for(int i=0;i<active.length();i++)live.add(active.getJSONObject(i).getString("sourceRoot"));JSONArray deps=b.getJSONArray("actualOriginalSourceRoots");
                for(int i=0;i<deps.length();i++)if(!live.contains(deps.getString(i))||retiredSourceRoots.contains(deps.getString(i))||leaseRetiredSourceRoots.contains(deps.getString(i)))return;
                JSONObject body=new JSONObject().put("schema","asterion.control.elysium-native-completed-text-delivery/1").put("actualOriginalUtteranceSource",lastCommittedUtteranceSource).put("actualOriginalSourcePacketLease",sourceCacheScope)
                    .put("actualNativeTextDeliveryOffer",offer).put("actualDisplayedCoreTextSha256",pin).put("actualDisplayedCoreTextByteExtent",extent).put("actualDisplayedInForeground",true).put("ownerReadOrUnderstoodEstablished",false).put("ownerApprovalOrNewExecutionEstablished",false).put("externalEffectsAuthorized",false).put("actualSourceRoots",deps);
                String raw=body.toString(),sha=NexusLibraryProtocol.hash(raw.getBytes(java.nio.charset.StandardCharsets.UTF_8)),root="reviewed-elysium-presence:"+sha;
                if(presenceReceipts.containsKey(root)||leaseRetiredSourceRoots.contains(root)||retiredSourceRoots.contains(root))return;
                JSONObject fact=new JSONObject().put("id",root+":source:fact").put("epistemic","observed").put("sources",new JSONArray().put(root)).put("atom",new JSONObject().put("predicate","elysium_actual_native_text_delivery_completed").put("arguments",new JSONArray().put(root).put(body)).put("negative",false));
                JSONObject source=new JSONObject().put("sourceRoot",root).put("sourceRevision",sha).put("sourceSha256",sha).put("kind","typed-observation").put("text",raw).put("facts",new JSONArray().put(fact)).put("rules",new JSONArray());
                if(sourceBytes(source)>additionalSourceBudget())return;presenceReceipts.put(root,source);CURRENT_PRESENCE_RECEIPTS.put(conversation(),Set.copyOf(presenceReceipts.keySet()));
            }catch(Exception|OutOfMemoryError unavailable){/* Pending until an exact actual presentation receipt exists. */}
        }
        private void prunePresenceReceipts()throws Exception{prunePresenceReceipts(null);}
        private void prunePresenceReceipts(String currentTextSource)throws Exception{
            Set<String> current=new HashSet<>(utteranceSources);if(currentTextSource!=null)current.add(currentTextSource);JSONArray source=currentReviewedSources();for(int i=0;i<source.length();i++)current.add(source.getJSONObject(i).getString("sourceRoot"));
            // Iteratively retire any receipt whose original support is no
            // longer available, including a dependency on an earlier receipt.
            Set<String> retired=new HashSet<>();boolean changed;do{changed=false;var it=presenceReceipts.entrySet().iterator();while(it.hasNext()){var row=it.next();JSONObject body=new JSONObject(row.getValue().getString("text"));JSONArray deps=body.getJSONArray("actualSourceRoots");boolean retained=current.contains(body.getString("actualOriginalUtteranceSource"));
                if(retained&&"asterion.control.elysium-native-acoustic-clarification-display/1".equals(body.optString("schema")))retained=sourcePacketLeaseCurrent(conversation(),new JSONObject(body.getString("actualNativeClarificationEncoded")).optString("actualOriginalSourcePacketLease"));
                if(retained&&semanticFrontierDisplaySchema(body))retained=sourcePacketLeaseCurrent(conversation(),body.optString("actualOriginalSourcePacketLease"));
                if(retained&&("asterion.control.elysium-native-completed-voice-delivery/1".equals(body.optString("schema"))||"asterion.control.elysium-native-owner-interruption/1".equals(body.optString("schema"))||"asterion.control.elysium-native-completed-text-delivery/1".equals(body.optString("schema"))||"asterion.control.elysium-native-completed-progressive-voice-delivery/1".equals(body.optString("schema"))))retained=sourcePacketLeaseCurrent(conversation(),body.optString("actualOriginalSourcePacketLease"));
                for(int i=0;retained&&i<deps.length();i++)retained=current.contains(deps.getString(i))&&!retiredSourceRoots.contains(deps.getString(i));if(!retained){String root=row.getKey();it.remove();current.remove(root);retired.add(root);changed=true;}}}while(changed);
            retireSourceRoots(retired);CURRENT_PRESENCE_RECEIPTS.put(conversation(),Set.copyOf(presenceReceipts.keySet()));
        }
        private final LinkedHashMap<String,JSONObject> voiceTextCorrections=new LinkedHashMap<>();
        synchronized ElysiumVoiceTextCorrection.Draft reviewAlternateVoiceText(NativeVoicePrefixUnderstanding.ReviewedLanguageCandidate candidate,long hostEpoch){
            if(closed||!current()||candidate==null||hostEpoch<=0)return null;String matched=null;
            try{if(anchoredForeground())for(JSONObject original:untranscribedAcousticSources.values())if(ElysiumVoiceTextCorrection.sourceMatches(original,candidate,hostEpoch)){
                if(matched!=null){matched=null;break;}matched=original.getString("sourceRoot");}}
            catch(Exception unavailable){matched=null;}
            return new ElysiumVoiceTextCorrection.Draft(conversation(),matched,hostEpoch,candidate);
        }
        private synchronized boolean voiceTextCorrectionScopeCurrent(ElysiumVoiceTextCorrection.Draft draft){
            if(draft==null||closed||!current()||!anchoredForeground()||!conversation().equals(draft.conversation())||draft.acousticRoot()==null)return false;
            try{return !retiredSourceRoots.contains(draft.acousticRoot())&&ElysiumVoiceTextCorrection.sourceMatches(untranscribedAcousticSources.get(draft.acousticRoot()),draft.candidate(),draft.hostEpoch());}
            catch(Exception unavailable){return false;}
        }
        boolean voiceTextCorrectionCurrent(ElysiumVoiceTextCorrection.Draft draft){return voiceTextCorrectionScopeCurrent(draft)&&!draft.consumed().get()&&ElysiumVoiceTextCorrection.modelCurrent(draft);}
        private synchronized void retireVoiceTextCorrections(String acousticRoot){
            Set<String> retiring=new HashSet<>();var it=voiceTextCorrections.entrySet().iterator();
            while(it.hasNext()){var row=it.next();try{JSONObject body=new JSONObject(row.getValue().getString("text"));if(acousticRoot!=null&&!acousticRoot.equals(body.optString("actualOriginalUntranscribedAcousticSourceRoot")))continue;}catch(Exception invalid){}
                retiring.add(row.getKey());it.remove();}
            CURRENT_VOICE_TEXT_CORRECTIONS.put(conversation(),Set.copyOf(voiceTextCorrections.keySet()));retireSourceRoots(retiring);
        }
        private synchronized void pruneVoiceTextCorrections(String currentTextSource)throws Exception{
            Set<String> retiring=new HashSet<>();var it=voiceTextCorrections.entrySet().iterator();while(it.hasNext()){var row=it.next();JSONObject body=new JSONObject(row.getValue().getString("text"));String audio=body.getString("actualOriginalUntranscribedAcousticSourceRoot"),text=body.getString("actualTargetOwnerTextSource");
                if(untranscribedAcousticSources.containsKey(audio)&&(text.equals(currentTextSource)||utteranceSources.contains(text)))continue;retiring.add(row.getKey());it.remove();}
            CURRENT_VOICE_TEXT_CORRECTIONS.put(conversation(),Set.copyOf(voiceTextCorrections.keySet()));retireSourceRoots(retiring);
        }
        private synchronized void admitVoiceTextCorrection(ElysiumVoiceTextCorrection.Draft draft,String target,String text)throws Exception{
            if(!voiceTextCorrectionScopeCurrent(draft)||!draft.consumed().get())throw new SecurityException("elysium_original_voice_text_correction_retired");
            JSONObject source=ElysiumVoiceTextCorrection.source(draft,untranscribedAcousticSources.get(draft.acousticRoot()),foregroundAnchor.getString("sourceRoot"),target,text);
            if(source==null||sourceBytes(source)>additionalSourceBudget())throw new ProjectSourceText.ResourceLimit("original voice text review exceeds current source memory");
            String root=source.getString("sourceRoot");if(retiredSourceRoots.contains(root)||leaseRetiredSourceRoots.contains(root))throw new SecurityException("elysium_voice_text_correction_retired");
            voiceTextCorrections.put(root,source);CURRENT_VOICE_TEXT_CORRECTIONS.put(conversation(),Set.copyOf(voiceTextCorrections.keySet()));
        }
        /** The already owner-opened conversation has one independent
         * acoustic source inventory. An abstention does not create an
         * owner turn, launch cognition, or authorize another capture. */
        synchronized boolean recordUntranscribedAcousticObservation(NativeVoiceMicrophone.AcceptedPcmReceipt pcm,String nativeObservation){
            if(closed||!current()||!anchoredForeground()||foregroundAnchor==null||pcm==null||nativeObservation==null)return false;
            try{
                JSONObject source=ElysiumReviewedVoiceSource.untranscribedSource(pcm,nativeObservation,foregroundAnchor.getString("sourceRoot"),foregroundOpened);
                if(source==null||pcm.closedElapsedMs()>android.os.SystemClock.elapsedRealtime())return false;
                String root=source.getString("sourceRoot");
                if(retiredSourceRoots.contains(root)||leaseRetiredSourceRoots.contains(root))return false;
                if(untranscribedAcousticSources.containsKey(root))return true;
                for(JSONObject old:untranscribedAcousticSources.values()){JSONObject p=new JSONObject(old.getString("text")).getJSONObject("actualForegroundPcmCaptureReceipt");if(p.optLong("actualNativeVoiceTurnEpoch")==pcm.epoch()&&pcm.pcm16LeSha256().equals(p.optString("actualPcm16LittleEndianSha256")))return false;}
                for(JSONObject old:voiceSources.values()){JSONObject p=new JSONObject(old.getString("text")).getJSONObject("actualForegroundPcmCaptureReceipt");if(p.optLong("actualNativeVoiceTurnEpoch")==pcm.epoch()&&pcm.pcm16LeSha256().equals(p.optString("actualPcm16LittleEndianSha256")))return false;}
                long incoming=sourceBytes(source),used=0;for(JSONObject v:untranscribedAcousticSources.values())used+=sourceBytes(v);long budget=additionalSourceBudget()/8;
                while(!untranscribedAcousticSources.isEmpty()&&used+incoming>budget){String old=untranscribedAcousticSources.keySet().iterator().next();JSONObject removed=untranscribedAcousticSources.remove(old);used-=sourceBytes(removed);retireVoiceTextCorrections(old);retireSource(old);}
                if(used+incoming>budget){CURRENT_UNTRANSCRIBED_ACOUSTIC_OBSERVATIONS.put(conversation(),Set.copyOf(untranscribedAcousticSources.keySet()));return false;}
                untranscribedAcousticSources.put(root,source);CURRENT_UNTRANSCRIBED_ACOUSTIC_OBSERVATIONS.put(conversation(),Set.copyOf(untranscribedAcousticSources.keySet()));return true;
            }catch(Exception|OutOfMemoryError unavailable){return false;}
        }
        private void retireUntranscribedAcousticSources(){
            retireVoiceTextCorrections(null);CURRENT_VOICE_TEXT_CORRECTIONS.remove(conversation());
            CURRENT_UNTRANSCRIBED_ACOUSTIC_OBSERVATIONS.remove(conversation());if(!untranscribedAcousticSources.isEmpty())retireSources(untranscribedAcousticSources);
        }
        private void trimVoiceSources(long incoming){Set<String> retired=new HashSet<>(),needed=new HashSet<>();for(var p:pendingOwnerInterruptions.values()){String root=p.observed().optString("actualPreviousReviewedVoiceSourceRoot");if(!root.isBlank())needed.add(root);}JSONArray nativeDependencies=discourse==null?null:discourse.optJSONArray("sourceDependencies");for(int i=0;nativeDependencies!=null&&i<nativeDependencies.length();i++)needed.add(nativeDependencies.optString(i));while(!voiceSources.isEmpty()&&incoming>additionalSourceBudget()){String root=null;for(String candidate:voiceSources.keySet())if(!needed.contains(candidate)){root=candidate;break;}if(root==null)root=voiceSources.keySet().iterator().next();voiceSources.remove(root);retired.add(root);}retireSourceRoots(retired);}
        private String nativeObjectiveKey(String question)throws Exception{return "native-visual:"+NexusLibraryProtocol.hash(question.getBytes(java.nio.charset.StandardCharsets.UTF_8));}
        private record NativeRasterObservation(String key,ControlSourceVisualObjectiveEvidence.Result result){}
        /** Native acquisition may outlive local observation or be cancelled.
         * Do not publish projection roots before the original's binding facts
         * are committed under the same exact foreground/source gate. */
        private NativeRasterObservation acquireNativeVisual(byte[] rgb,int w,int h,String shapedPin,String question,BooleanSupplier cancelled)throws Exception{
            String key=nativeObjectiveKey(question);
            final String lease,invocation;
            synchronized(this){check(cancelled);if(acquiredAnalyses.contains(key)||!activeTurnAnalyses.add(key))return null;String scope=prepareSourceCache(cancelled);lease=sourceCacheRegistered?scope:null;invocation=activeInvocation;}
            return new NativeRasterObservation(key,ControlSourceVisualObjectiveEvidence.inspectFrozen(rgb,w,h,shapedPin,question,rawTransport,lease,invocation,()->cancelled.getAsBoolean()||!current()));
        }
        /** Caller holds the session lock and has rechecked the exact source. */
        private void admitNativeVisual(JSONObject original,NativeRasterObservation observation)throws Exception{
            if(observation==null)return;
            var result=observation.result();long remaining=additionalSourceBudget();
            java.util.ArrayList<JSONObject> added=new java.util.ArrayList<>();boolean deferred=result.sourceObservationDeferred();
            for(JSONObject p:result.sources()){String root=p.getString("sourceRoot");if(nativeVisualSources.containsKey(root)||semanticPairSources.containsKey(root))continue;long bytes=sourceBytes(p);if(bytes>remaining){deferred=true;continue;}remaining-=bytes;added.add(p);}
            ControlSourceVisualObjectiveEvidence.bindSameRaster(original,result.sameDecodedRaster(),added);
            for(JSONObject p:added)nativeVisualSources.put(p.getString("sourceRoot"),p);
            if(!deferred)acquiredAnalyses.add(observation.key());
        }
        private void nativeVisual(JSONObject original,byte[] rgb,int w,int h,String shapedPin,String question,BooleanSupplier cancelled)throws Exception{
            NativeRasterObservation observation=acquireNativeVisual(rgb,w,h,shapedPin,question,cancelled);
            synchronized(this){check(cancelled);admitNativeVisual(original,observation);}
        }
        private JSONObject inspect(String question,BooleanSupplier cancelled)throws Exception{return inspect(question,cancelled,true);}
        private JSONObject inspect(String question,BooleanSupplier cancelled,boolean nativeAnalysis)throws Exception{
            byte[] jpeg=copyFrame(cancelled);Bitmap bitmap=null;byte[] rgb=null;int[] row=null;
            try{
                bitmap=BitmapFactory.decodeByteArray(jpeg,0,jpeg.length);
                if(bitmap==null||bitmap.getWidth()!=expectedWidth||bitmap.getHeight()!=expectedHeight||expectedWidth>ControlImageMeasurements.MAX_SIDE||expectedHeight>ControlImageMeasurements.MAX_SIDE)
                    throw new IllegalStateException("elysium_screen_preview_dimensions");
                final int w=bitmap.getWidth(),h=bitmap.getHeight();if(w<1||h<1||(long)w*h>4194304L)throw new IllegalStateException("elysium_screen_pixel_budget");
                rgb=new byte[w*h*3];row=new int[w];int peak=0;
                for(int y=0;y<h;y++){check(cancelled);bitmap.getPixels(row,0,w,0,y,w,1);for(int x=0;x<w;x++){
                    int p=row[x],at=(y*w+x)*3,r=(p>>>16)&255,g=(p>>>8)&255,b=p&255;rgb[at]=(byte)r;rgb[at+1]=(byte)g;rgb[at+2]=(byte)b;peak=Math.max(peak,Math.max(r,Math.max(g,b)));
                }}
                if(peak<=3)throw new IllegalStateException("elysium_no_visible_raster_evidence");
                MessageDigest hash=MessageDigest.getInstance("SHA-256");hash.update(ByteBuffer.allocate(8).putInt(w).putInt(h).array());
                StringBuilder hex=new StringBuilder(64);for(byte b:hash.digest(rgb))hex.append(String.format(java.util.Locale.ROOT,"%02x",b&255));
                BooleanSupplier stop=()->cancelled.getAsBoolean()||!current();
                ControlImageMeasurements.Result measurements=ControlImageMeasurements.inspect(ControlImageMeasurements.DEFAULT_QUESTION,originalWidth,originalHeight,w,h,rgb,stop);
                ControlVisualTextLines.Result text=null;ControlVisualIconRecognition.Result icons=null;ControlVisualLayoutModel.Result layout=null;
                try{text=ControlImageTextRecognition.inspect(w,h,rgb,stop);}catch(InterruptedException stopped){throw stopped;}catch(RuntimeException|OutOfMemoryError unavailable){}
                try{icons=ControlVisualIconAsset.inspect(app,w,h,rgb,text,stop);}catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){}
                try{layout=ControlVisualLayoutAsset.inspect(app,w,h,rgb,measurements,text,stop);}catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){}
                try{text=ControlImageTextRecognition.refineDiagramNodes(w,h,rgb,layout,text,stop);}catch(InterruptedException stopped){throw stopped;}catch(RuntimeException|OutOfMemoryError unavailable){}
                boolean refinedText=false;
                try{text=ControlImageTextRecognition.refineTable(w,h,rgb,text,question,stop);refinedText=ControlVisualTableRefinement.applicable(question)&&text!=null&&text.resourceAdmitted();}catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){}
                JSONObject source=ControlImageEvidence.source(hex.toString(),originalWidth,originalHeight,w,h,measurements,text,icons,layout);
                if(nativeAnalysis)try{nativeVisual(source,rgb,w,h,hex.toString(),question,cancelled);}catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){/* Original frozen measurements remain available. */}
                retainDecodedRaster(rgb,hex.toString(),cancelled);synchronized(this){check(cancelled);if(refinedText)acquiredAnalyses.add(ElysiumFrozenSourceReobservation.textKey(question));}return source;
            }finally{Arrays.fill(jpeg,(byte)0);if(rgb!=null)Arrays.fill(rgb,(byte)0);if(row!=null)Arrays.fill(row,0);if(bitmap!=null)bitmap.recycle();}
        }
        private static void addFacts(JSONObject target,JSONObject added)throws Exception{
            JSONArray facts=target.getJSONArray("facts"),newFacts=added.getJSONArray("facts");java.util.HashMap<String,String> seen=new java.util.HashMap<>();
            for(int i=0;i<facts.length();i++){JSONObject f=facts.getJSONObject(i);seen.put(f.getString("id"),ControlCognitiveTasks.requestSha256(f));}
            for(int i=0;i<newFacts.length();i++){
                JSONObject f=newFacts.getJSONObject(i);String id=f.getString("id"),pin=ControlCognitiveTasks.requestSha256(f),old=seen.putIfAbsent(id,pin);
                if(old==null)facts.put(f);else if(!old.equals(pin))throw new SecurityException("same_frozen_visual_observation_disagrees");
            }
        }
        /** Acquire additional real measurements only when the new objective
         * needs a previously unobserved mechanism, using the original pixels. */
        private void enrich(String question,BooleanSupplier cancelled)throws Exception{
            String pixelKey=ControlImageMeasurements.exactPixelObjective(question)?"pixel:"+NexusLibraryProtocol.hash(question.getBytes(java.nio.charset.StandardCharsets.UTF_8)):"";
            JSONObject original;boolean pixel,nativeNeed,detailNeed;ElysiumNativeScreenDetail.Snapshot exactDetail;Set<String> priorLocal;ControlScreenContext.Session exactCapture;long exactFrozen,exactGeneration;int exactWidth,exactHeight,exactOriginalWidth,exactOriginalHeight;
            synchronized(this){check(cancelled);original=reviewed;pixel=!pixelKey.isEmpty()&&!acquiredAnalyses.contains(pixelKey);nativeNeed=!acquiredAnalyses.contains(nativeObjectiveKey(question));priorLocal=Set.copyOf(acquiredAnalyses);exactCapture=capture;exactFrozen=frozenElapsed;exactGeneration=generation;exactWidth=expectedWidth;exactHeight=expectedHeight;exactOriginalWidth=originalWidth;exactOriginalHeight=originalHeight;exactDetail=nativeDetail;
                detailNeed=sourceCacheRegistered&&exactDetail!=null&&!nativeDetailAnalyses.contains(ElysiumFrozenSourceReobservation.textKey(question));}
            BooleanSupplier exactStop=()->{synchronized(this){return cancelled.getAsBoolean()||!current()||reviewed!=original||capture!=exactCapture||frozenElapsed!=exactFrozen||generation!=exactGeneration;}};
            boolean localNeed=ElysiumFrozenSourceReobservation.needed(original,question,priorLocal);
            if(!pixel&&!localNeed&&!nativeNeed&&!detailNeed)return;
            byte[] jpeg=null,rgb=copyDecodedRaster(original.getString("sourceRevision"),exactStop);Bitmap bitmap=null;int[] row=null;
            try{
                int w=exactWidth,h=exactHeight;
                if(rgb==null){jpeg=copyFrame(exactStop);bitmap=BitmapFactory.decodeByteArray(jpeg,0,jpeg.length);if(bitmap==null||bitmap.getWidth()!=w||bitmap.getHeight()!=h)throw new SecurityException("frozen_visual_raster_changed");
                rgb=new byte[w*h*3];row=new int[w];
                for(int y=0;y<h;y++){check(exactStop);bitmap.getPixels(row,0,w,0,y,w,1);for(int x=0;x<w;x++){int v=row[x],i=(y*w+x)*3;rgb[i]=(byte)(v>>>16);rgb[i+1]=(byte)(v>>>8);rgb[i+2]=(byte)v;}}}
                MessageDigest hash=MessageDigest.getInstance("SHA-256");hash.update(ByteBuffer.allocate(8).putInt(w).putInt(h).array());StringBuilder hex=new StringBuilder();for(byte v:hash.digest(rgb))hex.append(String.format(java.util.Locale.ROOT,"%02x",v&255));
                if(!original.getString("sourceRevision").equals(hex.toString()))throw new SecurityException("frozen_visual_raster_changed");
                retainDecodedRaster(rgb,hex.toString(),exactStop);
                JSONObject enriched=new JSONObject(original.toString());Set<String> done=new HashSet<>();
                if(pixel){var specific=ControlImageMeasurements.inspect(question,exactOriginalWidth,exactOriginalHeight,w,h,rgb,exactStop);addFacts(enriched,ControlImageEvidence.source(hex.toString(),exactOriginalWidth,exactOriginalHeight,w,h,specific));done.add(pixelKey);}
                if(localNeed){var local=ElysiumFrozenSourceReobservation.observe(enriched,exactOriginalWidth,exactOriginalHeight,w,h,rgb,question,priorLocal,exactStop);done.addAll(local.observed());}
                boolean detailAdmitted=false;String detailKey=ElysiumFrozenSourceReobservation.textKey(question),detailPin=null;
                if(detailNeed){byte[] actualDetail=null;try{
                    synchronized(this){check(exactStop);if(nativeDetail!=exactDetail)throw new InterruptedException("native screen detail source retired");if(exactDetail.bytes()<=ProjectSourceText.availableHeap()/8)actualDetail=exactDetail.copy();}
                    if(actualDetail!=null){
                        JSONObject withDetail=new JSONObject(enriched.toString());
                        if(ElysiumNativeScreenDetail.observe(withDetail,exactDetail,actualDetail,question,exactStop)&&Math.max(0,sourceBytes(withDetail)-sourceBytes(original))<=additionalSourceBudget()){
                            detailPin=ElysiumNativeScreenDetail.detailPin(withDetail);enriched=withDetail;detailAdmitted=true;
                        }
                    }
                }catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){/* Preserve independently admitted preview facts. */}
                finally{if(actualDetail!=null)Arrays.fill(actualDetail,(byte)0);}}
                if(Math.max(0,sourceBytes(enriched)-sourceBytes(original))>additionalSourceBudget()){enriched=new JSONObject(original.toString());done.clear();detailAdmitted=false;}
                NativeRasterObservation observation=null;
                if(nativeNeed)try{observation=acquireNativeVisual(rgb,w,h,hex.toString(),question,exactStop);}catch(InterruptedException stopped){throw stopped;}catch(Exception|OutOfMemoryError unavailable){}
                synchronized(this){
                    check(exactStop);
                    // Both the binding on the original and the corresponding
                    // projection source map become visible together. A Stop
                    // before this point cannot leave orphan native roots in
                    // the still-open foreground session's next turn.
                    try{admitNativeVisual(enriched,observation);}catch(Exception|OutOfMemoryError unavailable){}
                    if(detailAdmitted){
                        if(nativeDetail!=exactDetail)throw new InterruptedException("native screen detail source retired");
                        CURRENT_NATIVE_SCREEN_DETAILS.put(conversation(),detailPin);
                        nativeDetailAnalyses.add(detailKey);nativeDetailAnalyses.add(ElysiumFrozenSourceReobservation.textKey(question));
                    }
                    reviewed=enriched;acquiredAnalyses.addAll(done);
                }
            }finally{if(jpeg!=null)Arrays.fill(jpeg,(byte)0);if(rgb!=null)Arrays.fill(rgb,(byte)0);if(row!=null)Arrays.fill(row,0);if(bitmap!=null)bitmap.recycle();}
        }
        private synchronized void retireReviewedEndpoint(){if(lastReviewedEndpoint!=null){Arrays.fill(lastReviewedEndpoint,(byte)0);lastReviewedEndpoint=null;}lastReviewedEndpointPairRoot=null;lastReviewedEndpointSamplePin=null;lastSemanticPreviewElapsed=-1;}
        private record PendingComparison(ControlVisualTemporalEvidence.Comparison comparison,byte[] latestEndpoint,long latestElapsed){}
        // A current prior-region reference may be reused only while its
        // exact semantic origin and every intervening source endpoint are
        // still in this consent-bound lease's retained original history.
        // Never reconstruct a retired original scope from a cached label.
        private record RetainedPreviewObservationLineage(java.util.Set<String> regionOrigins,boolean broaderObserverEvidence){}
        private RetainedPreviewObservationLineage retainedPreviewRegionOrigins(String predecessor,JSONObject prior,BooleanSupplier cancelled)throws Exception{
            if(predecessor==null||prior==null)return new RetainedPreviewObservationLineage(java.util.Set.of(),false);
            java.util.Map<String,JSONObject> deltas=new java.util.HashMap<>(),clocks=new java.util.HashMap<>();
            java.util.Map<String,JSONObject> regions=new java.util.HashMap<>();java.util.Set<String> ambiguous=new java.util.HashSet<>();
            for(var entry:temporalSources.entrySet()){check(cancelled);String root=entry.getKey();if(!root.matches("reviewed-preview:[a-f0-9]{64}"))continue;JSONArray facts=entry.getValue().getJSONArray("facts");JSONObject delta=null,clock=null;
                for(int k=0;k<facts.length();k++){JSONObject atom=facts.getJSONObject(k).getJSONObject("atom");JSONArray a=atom.optJSONArray("arguments");if(a==null||a.length()!=2||!root.equals(a.optString(0)))continue;
                    if("preview_original_selective_region_delta_hypothesis".equals(atom.optString("predicate")))delta=a.optJSONObject(1);
                    if("preview_original_same_lease_clock_receipt".equals(atom.optString("predicate")))clock=a.optJSONObject(1);}
                if(delta==null||clock==null||!delta.optString("actualLaterSampledRgbSha256").equals(clock.optString("actualLaterSampledRgbSha256"))||!reviewed.getString("sourceRoot").equals(clock.optString("reviewedFrozenOriginalRasterRoot"))||clock.optLong("actualCaptureGeneration",-1)!=generation)continue;
                deltas.put(root,delta);clocks.put(root,clock);JSONArray rows=delta.optJSONArray("actualCurrentRegionReceipts");if(rows==null)continue;for(int k=0;k<rows.length();k++){JSONObject r=rows.optJSONObject(k);if(r==null)continue;String id=r.optString("actualCurrentRegionReceiptId");if(!id.matches("[a-f0-9]{64}"))continue;String key=root+":"+id;if(regions.put(key,r)!=null)ambiguous.add(key);}
            }
            for(String key:ambiguous)regions.remove(key);
            JSONObject actual=deltas.get(predecessor);if(actual==null||!actual.toString().equals(prior.toString()))return new RetainedPreviewObservationLineage(java.util.Set.of(),false);
            java.util.Map<String,Boolean> memo=new java.util.HashMap<>();java.util.Set<String> eligible=new java.util.HashSet<>();JSONArray rows=prior.optJSONArray("actualCurrentRegionReceipts");if(rows==null)return new RetainedPreviewObservationLineage(java.util.Set.of(),false);
            for(int i=0;i<rows.length();i++){check(cancelled);JSONObject row=rows.optJSONObject(i);if(row==null)continue;String id=row.optString("actualCurrentRegionReceiptId"),root=predecessor,key=root+":"+id;
                java.util.List<String> path=new java.util.ArrayList<>();java.util.Set<String> seen=new java.util.HashSet<>();boolean qualified=false;
                while(seen.add(key)){check(cancelled);Boolean known=memo.get(key);if(known!=null){qualified=known;break;}path.add(key);JSONObject r=regions.get(key),clock=clocks.get(root);if(r==null||clock==null||!r.optString("actualCurrentSampledRasterSha256").equals(clock.optString("actualLaterSampledRgbSha256")))break;
                    if(Boolean.TRUE.equals(r.opt("freshCurrentRegionNativeRanking"))){qualified=r.optString("actualNativeSourceModelDigest").matches("[a-f0-9]{64}")&&r.optString("actualCurrentRegionSourcePixelSha256").matches("[a-f0-9]{64}")&&r.optJSONArray("conditionalRegionClassAlternatives")!=null;break;}
                    if(!Boolean.TRUE.equals(r.opt("exactPreviousRegionUnchangedReference")))break;String previous=r.optString("actualPreviousReviewedPairRoot"),pid=r.optString("actualPreviousRegionReceiptId");JSONObject pc=clocks.get(previous),p=regions.get(previous+":"+pid);
                    if(pc==null||p==null||!previous.equals(clock.optString("actualPriorReviewedPreviewPairRoot"))||pc.optLong("actualLaterPreviewElapsedMs",-1)!=clock.optLong("actualEarlierPreviewElapsedMs",-2)
                        ||!pc.optString("actualLaterSampledRgbSha256").equals(r.optString("actualPreviousSampledRasterSha256"))
                        ||!r.optString("actualCurrentRegionSourcePixelSha256").equals(p.optString("actualCurrentRegionSourcePixelSha256"))
                        ||!r.optString("actualPreviousRegionSourcePixelSha256").equals(p.optString("actualCurrentRegionSourcePixelSha256"))
                        ||r.optJSONArray("actualSampleRasterRegionPixelBounds")==null||p.optJSONArray("actualSampleRasterRegionPixelBounds")==null
                        ||!r.optJSONArray("actualSampleRasterRegionPixelBounds").toString().equals(p.optJSONArray("actualSampleRasterRegionPixelBounds").toString()))break;
                    root=previous;key=root+":"+pid;
                }
                for(String visited:path)memo.put(visited,qualified);if(qualified)eligible.add(id);
            }
            // Only skip wider observation if a previous wider native source
            // packet for this exact objective is still live along the same
            // actual endpoint chain. A delta alone is not a broad scene.
            boolean broad=false;String root=predecessor;java.util.Set<String> checked=new java.util.HashSet<>();String objective=prior.optString("normalizedOriginalObjective");
            while(root!=null&&checked.add(root)){check(cancelled);JSONObject d=deltas.get(root),clock=clocks.get(root);if(d==null||clock==null||!objective.equals(d.optString("normalizedOriginalObjective")))break;
                Set<String> projectionRoots=pairProjectionRoots.get(root);
                if(projectionRoots!=null&&!projectionRoots.isEmpty()&&projectionRoots.stream().allMatch(semanticPairSources::containsKey)){broad=true;break;}
                if(!Boolean.TRUE.equals(d.opt("selectiveRegionObservationCanAvoidRepeatedFullObjectiveObserver")))break;
                String previous=clock.optString("actualPriorReviewedPreviewPairRoot","");JSONObject pc=clocks.get(previous);
                if(pc==null||pc.optLong("actualLaterPreviewElapsedMs",-1)!=clock.optLong("actualEarlierPreviewElapsedMs",-2)
                    ||!pc.optString("actualLaterSampledRgbSha256").equals(clock.optString("actualEarlierSampledRgbSha256")))break;root=previous;
            }
            return new RetainedPreviewObservationLineage(java.util.Set.copyOf(eligible),broad);
        }
        private boolean contextualEndpointCurrent(CaptureService.Frame frame,NativeVoiceMicrophone.AcceptedPcmReceipt pcm){
            if(frame==null||!hasVisualObservation()||CaptureService.activeSession()!=captureSession||frame.generation!=generation||
                frame.width!=expectedWidth||frame.height!=expectedHeight||frame.nativeWidth!=originalWidth||frame.nativeHeight!=originalHeight||
                frame.jpeg==null||frame.jpeg.length==0||frame.jpeg.length>4*1024*1024)return false;
            if(pcm==null)return CaptureService.observationSession(frame)==capture;
            return frame.capturedElapsedMs>=pcm.openedElapsedMs()&&frame.capturedElapsedMs<=pcm.closedElapsedMs()&&CaptureService.currentCaptureGeneration(frame);
        }
        /** One owner-enabled contextual turn uses only an already-published
         * exact source endpoint. If unavailable, keep ordinary dialogue on
         * the earlier source and identify the gap rather than mislabeling it. */
        private JSONObject contextualObservation(String question,NativeVoiceMicrophone.AcceptedPcmReceipt pcm,VoicePreviewWindow window,BooleanSupplier cancelled)throws Exception{
            check(cancelled);CaptureService.Frame endpoint=pcm==null?CaptureService.currentFrame(ControlScreenContext.FRESH_MS):window==null?null:window.last();
            long elapsed=endpoint==null?-1:endpoint.capturedElapsedMs;ElysiumContextualPreviewTurn.Endpoint selected;
            synchronized(this){check(cancelled);selected=ElysiumContextualPreviewTurn.select(contextualEndpointCurrent(endpoint,pcm),pcm!=null,window!=null,elapsed,frozenElapsed,lastSemanticPreviewElapsed);}
            String root=null;boolean reused=false;
            if(selected==ElysiumContextualPreviewTurn.Endpoint.FROZEN_REUSE){
                enrich(question,cancelled);synchronized(this){check(cancelled);if(reviewed!=null&&encoded!=null&&Arrays.equals(encoded,endpoint.jpeg)){root=reviewed.optString("sourceRoot");reused=true;}}
            }else if(selected==ElysiumContextualPreviewTurn.Endpoint.REVIEWED_REUSE){
                synchronized(this){check(cancelled);if(lastReviewedEndpointPairRoot!=null&&temporalSources.containsKey(lastReviewedEndpointPairRoot)&&lastReviewedEndpoint!=null&&Arrays.equals(lastReviewedEndpoint,endpoint.jpeg)){root=lastReviewedEndpointPairRoot;reused=true;}}
            }else if(selected==ElysiumContextualPreviewTurn.Endpoint.NEWER){
                try{admitPreviewComparison(compareCurrent(question,cancelled,endpoint,pcm,true),cancelled);}
                catch(Exception|LinkageError unavailable){check(cancelled);}
                synchronized(this){check(cancelled);if(lastSemanticPreviewElapsed==elapsed&&lastReviewedEndpointPairRoot!=null&&temporalSources.containsKey(lastReviewedEndpointPairRoot)&&lastReviewedEndpoint!=null&&Arrays.equals(lastReviewedEndpoint,endpoint.jpeg))root=lastReviewedEndpointPairRoot;}
            }
            if(root==null)enrich(question,cancelled);
            return new JSONObject().put("schema","asterion.control.same-lease-contextual-turn-preview/1").put("actualOwnerEnabledContextualTurns",true)
                .put("actualCurrentEndpointReviewed",root!=null).put("actualEndpointReused",reused).put("actualOriginalReviewedSourceRoot",root==null?JSONObject.NULL:root)
                .put("actualReviewedEndpointElapsedMs",root==null?JSONObject.NULL:elapsed).put("actualVoiceWindowRequired",pcm!=null)
                .put("actualNewCaptureAuthorized",false).put("actualBackgroundObservationAuthorized",false).put("semanticSceneTruthEstablished",false);
        }
        private PendingComparison compareCurrent(String question,BooleanSupplier cancelled,CaptureService.Frame acceptedEndpoint,NativeVoiceMicrophone.AcceptedPcmReceipt acceptedPcm,boolean continuousPair)throws Exception{
            check(cancelled);CaptureService.Frame current=acceptedEndpoint==null?CaptureService.currentFrame(ControlScreenContext.FRESH_MS):acceptedEndpoint;
            boolean historical=acceptedEndpoint!=null&&acceptedPcm!=null&&current.capturedElapsedMs>=acceptedPcm.openedElapsedMs()&&current.capturedElapsedMs<=acceptedPcm.closedElapsedMs()&&CaptureService.currentCaptureGeneration(current);
            if(current==null||current.capturedElapsedMs<=frozenElapsed||current.generation!=generation||(!historical&&CaptureService.observationSession(current)!=capture)||CaptureService.activeSession()!=captureSession||current.width!=expectedWidth||current.height!=expectedHeight||current.nativeWidth!=originalWidth||current.nativeHeight!=originalHeight||current.jpeg==null||current.jpeg.length==0||current.jpeg.length>4*1024*1024)throw new InterruptedException("elysium_temporal_preview_unavailable");
            byte[] first=null,second=current.jpeg.clone();
            try{long earlier;String predecessor=null,previousPin=null;JSONObject priorDelta=null,priorOcr=null;RetainedPreviewObservationLineage retainedPrior=null;boolean againstFrozen;
                synchronized(this){check(cancelled);boolean initial=initialPreviewReference(question)&&!continuousPair;againstFrozen=initial||lastReviewedEndpoint==null||lastReviewedEndpointPairRoot==null||!temporalSources.containsKey(lastReviewedEndpointPairRoot);
                    if(current.capturedElapsedMs<lastSemanticPreviewElapsed||current.capturedElapsedMs==lastSemanticPreviewElapsed&&!initial)return null;
                    if(againstFrozen){earlier=frozenElapsed;first=copyFrame(cancelled);if(initial&&current.capturedElapsedMs==lastSemanticPreviewElapsed){for(JSONObject p:temporalSources.values()){JSONArray facts=p.getJSONArray("facts");for(int k=0;k<facts.length();k++){JSONObject a=facts.getJSONObject(k).getJSONObject("atom");if(!"preview_original_same_lease_clock_receipt".equals(a.optString("predicate")))continue;JSONObject clock=a.getJSONArray("arguments").getJSONObject(1);if(clock.optLong("actualEarlierPreviewElapsedMs",-1)==frozenElapsed&&clock.optLong("actualLaterPreviewElapsedMs",-1)==current.capturedElapsedMs)return null;}}}}
                    else{earlier=lastSemanticPreviewElapsed;predecessor=lastReviewedEndpointPairRoot;previousPin=lastReviewedEndpointSamplePin;first=lastReviewedEndpoint.clone();JSONObject p=temporalSources.get(predecessor);if(p!=null){JSONArray facts=p.getJSONArray("facts");for(int k=0;k<facts.length();k++){JSONObject a=facts.getJSONObject(k).getJSONObject("atom");if("preview_original_selective_region_delta_hypothesis".equals(a.optString("predicate"))){JSONObject candidate=a.getJSONArray("arguments").getJSONObject(1);if(previousPin.equals(candidate.optString("actualLaterSampledRgbSha256")))priorDelta=new JSONObject(candidate.toString());}else if("preview_original_ocr_transition_hypothesis".equals(a.optString("predicate"))){JSONObject candidate=a.getJSONArray("arguments").getJSONObject(1);if(previousPin.equals(candidate.optString("actualLaterSampledRgbSha256")))priorOcr=new JSONObject(candidate.toString());}}}}
                    if(priorDelta!=null)retainedPrior=retainedPreviewRegionOrigins(predecessor,priorDelta,cancelled);
                }
                check(cancelled);JSONObject clock=new JSONObject().put("reviewedFrozenOriginalRasterRoot",reviewed.getString("sourceRoot")).put("actualFrozenPreviewElapsedMs",frozenElapsed).put("actualEarlierPreviewElapsedMs",earlier).put("actualLaterPreviewElapsedMs",current.capturedElapsedMs).put("actualCaptureGeneration",generation).put("actualNativeWidth",originalWidth).put("actualNativeHeight",originalHeight).put("bothPreviewRastersMapEntireSameNativeSourceViewport",true).put("actualEarlierEndpointAuthority",againstFrozen?"frozen-original-reviewed-preview":"previous-explicitly-reviewed-pair-endpoint").put("actualPriorReviewedPreviewPairRoot",predecessor==null?JSONObject.NULL:predecessor).put("actualPriorReviewedEndpointSampledRgbSha256",previousPin==null?JSONObject.NULL:previousPin).put("noUnrequestedNewCaptureOrDurableHistoryAuthorized",true);
                if(historical)clock.put("actualAcceptedVoiceWindowEndpointBinding",new JSONObject().put("schema","asterion.control.same-lease-accepted-voice-preview-endpoint/1").put("actualAcceptedPcmSha256",acceptedPcm.pcm16LeSha256()).put("actualAcceptedNativeVoiceEpoch",acceptedPcm.epoch()).put("actualAcceptedCaptureOpenedElapsedMs",acceptedPcm.openedElapsedMs()).put("actualAcceptedCaptureClosedElapsedMs",acceptedPcm.closedElapsedMs()).put("actualObservedExistingPreviewElapsedMs",current.capturedElapsedMs).put("actualExistingPreviewCapturedWithinAcceptedHostEnvelope",true).put("newCaptureOrExternalExecutionAuthorized",false).put("wordOrPhysicalEventIdentityEstablished",false));
                var result=ControlVisualTemporalEvidence.compare(first,second,expectedWidth,expectedHeight,Math.multiplyExact(current.capturedElapsedMs-earlier,1000L),question,clock,priorDelta,priorOcr,retainedPrior==null?null:retainedPrior.regionOrigins(),retainedPrior!=null&&retainedPrior.broaderObserverEvidence(),()->cancelled.getAsBoolean()||!current());check(cancelled);
                return new PendingComparison(result,second.clone(),current.capturedElapsedMs);}
            finally{if(first!=null)Arrays.fill(first,(byte)0);Arrays.fill(second,(byte)0);}
        }
        private void admitPreviewComparison(PendingComparison pending,BooleanSupplier cancelled)throws Exception{
            if(pending!=null){try{var comparison=pending.comparison();JSONObject pair=ControlVisualTemporalEvidence.reviewedSource(comparison.originalMeasurement());
                synchronized(this){check(cancelled);String root=pair.getString("sourceRoot");if(!temporalSources.containsKey(root)){
                    long candidateSize=sourceBytes(pair);for(JSONObject p:comparison.semanticProjections())candidateSize+=sourceBytes(p);
                    while(!temporalSources.isEmpty()&&candidateSize>additionalSourceBudget())retireOldestPair();
                    var admitted=new java.util.ArrayList<JSONObject>();long remaining=Math.max(0,additionalSourceBudget()-sourceBytes(pair));
                    for(JSONObject p:comparison.semanticProjections()){String id=p.getString("sourceRoot");if(nativeVisualSources.containsKey(id)||semanticPairSources.containsKey(id)||sourceBytes(p)>remaining)continue;
                        JSONArray pins=comparison.originalMeasurement().getJSONArray("sourceFrameHashes");var candidate=new ControlSourceVisualObjectiveEvidence.PairBinding(root,pins.getString(0),pins.getString(1),Set.of(id));
                        if(ControlSourceVisualObjectiveEvidence.verifyBoundPreviewProjection(p,candidate)){admitted.add(p);remaining-=sourceBytes(p);}}
                    ControlSourceVisualObjectiveEvidence.bindPreviewPair(pair,comparison.originalMeasurement(),admitted);
                    java.util.HashSet<String> pairRoots=new java.util.HashSet<>();for(JSONObject p:admitted){String id=p.getString("sourceRoot");semanticPairSources.put(id,p);pairRoots.add(id);}pairProjectionRoots.put(root,Set.copyOf(pairRoots));temporalSources.put(root,pair);
                    JSONArray endpointPins=comparison.originalMeasurement().getJSONArray("sourceFrameHashes");retireReviewedEndpoint();lastReviewedEndpoint=pending.latestEndpoint().clone();lastReviewedEndpointPairRoot=root;lastReviewedEndpointSamplePin=endpointPins.getString(1);lastSemanticPreviewElapsed=pending.latestElapsed();
                }}}finally{Arrays.fill(pending.latestEndpoint(),(byte)0);}}
        }
        private void retireOldestPair(){if(temporalSources.isEmpty())return;String oldest=temporalSources.keySet().iterator().next();temporalSources.remove(oldest);Set<String> retired=new HashSet<>();retired.add(oldest);if(oldest.equals(lastReviewedEndpointPairRoot))retireReviewedEndpoint();Set<String> roots=pairProjectionRoots.remove(oldest);if(roots!=null)for(String r:roots){semanticPairSources.remove(r);retired.add(r);}retireSourceRoots(retired);}
        private synchronized void retireTrackingIfRevoked(){if(trackingScope!=null&&!capture.trackingReviewCurrent(trackingScope)){trackingScope=null;retireSources(trackingSources);}}
        private void reviewContinuousTracking(String question,boolean temporalFollowup,BooleanSupplier cancelled)throws Exception{
            synchronized(this){check(cancelled);retireTrackingIfRevoked();}if(!trackingObjective(question)&&!temporalFollowup)return;
            CaptureService.Frame frame=CaptureService.currentFrame(ControlScreenContext.FRESH_MS);if(frame==null||CaptureService.observationSession(frame)!=capture||frame.generation!=generation)return;
            var review=capture.reviewTracking(frame);if(review==null)return;JSONObject source;
            synchronized(this){check(cancelled);if(!capture.trackingReviewCurrent(review.scope()))return;retireTrackingIfRevoked();if(trackingScope!=null&&trackingScope!=review.scope()){retireSources(trackingSources);}trackingScope=review.scope();source=ControlScreenTrackingEvidence.source(review.timeline(),reviewed.getString("sourceRoot"),frozenElapsed);
                String root=source.getString("sourceRoot");if(!trackingSources.containsKey(root)){if(sourceBytes(source)>additionalSourceBudget())retireSources(trackingSources);if(sourceBytes(source)<=additionalSourceBudget())trackingSources.put(root,source);}
            }
        }
        /** Transfer a genuinely paused accepted voice objective to typed
         * delivery. Its original request, source packet and checkpoint remain
         * immutable; no microphone, newer preview or uncertain playback is
         * used to reconstruct the old input. */
        synchronized boolean transferPausedVoiceCheckpointToText(long hostEpoch){
            if(hostEpoch<=0||!resumeAvailable())return false;
            PendingDialogue pending=pendingDialogue;
            try{
                if(!pending.original().optBoolean("nativeSpeechExpressionRequested")||!pending.nativeProgress().matches(pending.original())||!pending.packetDigest().equals(packetPin(currentReviewedSources())))return false;
                String owner=ControlNativeCognition.transientSourceIdentity(pending.original());boolean accepted=false;
                for(JSONObject source:voiceSources.values()){
                    JSONObject body=new JSONObject(source.getString("text")),pcm=body.getJSONObject("actualForegroundPcmCaptureReceipt"),recognition=body.getJSONObject("actualNativeSpeechRecognitionCandidateReceipt");
                    if(pcm.optLong("actualNativeVoiceTurnEpoch",-1)==hostEpoch&&owner.equals(recognition.optString("actualNativeUtteranceSource"))&&Boolean.TRUE.equals(recognition.opt("actualAcceptedNativeRecognitionDispatch"))){accepted=true;break;}
                }
                if(!accepted)return false;
                pausedVoiceTextHandoffInvocation=pending.original().getString("requestId");
                formingVoice=null;interruptedVoice=null;interruptedNativeFrontier=null;samplingVoicePreview=null;acceptedVoicePreview=null;acceptedVoicePreviewInvocation=null;
                return true;
            }catch(Exception|OutOfMemoryError unavailable){return false;}
        }
        synchronized boolean pausedVoiceTextCheckpointCurrent(){
            return pausedVoiceTextHandoffInvocation!=null&&resumeAvailable()&&pausedVoiceTextHandoffInvocation.equals(pendingDialogue.original().optString("requestId"));
        }
        synchronized void discardPendingSpeechInputRetainingReviewedSources(){
            cancelActiveTurn();pendingDialogue=null;pausedVoiceTextHandoffInvocation=null;formingVoice=null;interruptedVoice=null;interruptedNativeFrontier=null;samplingVoicePreview=null;acceptedVoicePreview=null;acceptedVoicePreviewInvocation=null;
        }
        synchronized void retireSpeechSources(){
            cancelActiveTurn();pausedVoiceTextHandoffInvocation=null;formingVoice=null;interruptedVoice=null;interruptedNativeFrontier=null;pendingOwnerInterruptions.clear();samplingVoicePreview=null;acceptedVoicePreview=null;acceptedVoicePreviewInvocation=null;
            // Keep the accepted, delivered language discourse in this
            // still-current screen lease. Audio source evidence is revoked,
            // not reinterpreted as a reason to erase all previous text.
            if(!voiceSources.isEmpty())retireSources(voiceSources);retireUntranscribedAcousticSources();
        }
        JSONObject ask(String question,BooleanSupplier cancelled,Engine engine)throws Exception{return askInternal(question,null,null,null,cancelled,engine,null);}
        JSONObject ask(String question,BooleanSupplier cancelled,Engine engine,java.util.function.Consumer<ProgressPresentation> progress)throws Exception{return askInternal(question,null,null,null,cancelled,engine,progress);}
        JSONObject askReviewedVoiceText(String question,ElysiumVoiceTextCorrection.Draft correction,BooleanSupplier cancelled,Engine engine,java.util.function.Consumer<ProgressPresentation> progress)throws Exception{
            if(!voiceTextCorrectionCurrent(correction)||!correction.claim())throw new SecurityException("elysium_original_voice_text_correction_retired");
            return askInternal(question,null,null,null,cancelled,engine,progress,null,correction);
        }
        JSONObject askVoice(String acceptedRecognitionCandidate,NativeVoiceMicrophone.AcceptedPcmReceipt actualPcm,BooleanSupplier cancelled,Engine engine)throws Exception{if(actualPcm==null)throw new SecurityException("elysium_accepted_acoustic_source_required");return askInternal(acceptedRecognitionCandidate,actualPcm,null,null,cancelled,engine,null);}
        JSONObject askVoice(String acceptedRecognitionCandidate,NativeVoiceMicrophone.AcceptedPcmReceipt actualPcm,String nativeRevision,BooleanSupplier cancelled,Engine engine)throws Exception{if(actualPcm==null)throw new SecurityException("elysium_accepted_acoustic_source_required");return askInternal(acceptedRecognitionCandidate,actualPcm,nativeRevision,null,cancelled,engine,null);}
        JSONObject askVoice(String acceptedRecognitionCandidate,NativeVoiceMicrophone.AcceptedPcmReceipt actualPcm,String nativeRevision,JSONObject previousInterruption,BooleanSupplier cancelled,Engine engine)throws Exception{return askVoice(acceptedRecognitionCandidate,actualPcm,nativeRevision,previousInterruption,cancelled,engine,null);}
        JSONObject askVoice(String acceptedRecognitionCandidate,NativeVoiceMicrophone.AcceptedPcmReceipt actualPcm,String nativeRevision,JSONObject previousInterruption,BooleanSupplier cancelled,Engine engine,java.util.function.Consumer<ProgressPresentation> progress)throws Exception{if(actualPcm==null)throw new SecurityException("elysium_accepted_acoustic_source_required");return askInternal(acceptedRecognitionCandidate,actualPcm,nativeRevision,previousInterruption,cancelled,engine,progress);}
        JSONObject askVoice(String acceptedRecognitionCandidate,NativeVoiceMicrophone.AcceptedPcmReceipt actualPcm,String nativeRevision,JSONObject interruption,BooleanSupplier cancelled,Engine engine,java.util.function.Consumer<ProgressPresentation> progress,NativeVoiceRuntime.Recognition recognition)throws Exception{
            if(actualPcm==null)throw new SecurityException("elysium_accepted_acoustic_source_required");return askInternal(acceptedRecognitionCandidate,actualPcm,nativeRevision,interruption,cancelled,engine,progress,recognition);
        }
        private synchronized boolean currentInvocation(String invocation,long generation){return !closed&&turnGeneration==generation&&invocation.equals(activeInvocation);}
        private JSONObject askInternal(String question,NativeVoiceMicrophone.AcceptedPcmReceipt voicePcm,String nativeRevision,JSONObject previousInterruption,BooleanSupplier cancelled,Engine engine,java.util.function.Consumer<ProgressPresentation> progress)throws Exception{return askInternal(question,voicePcm,nativeRevision,previousInterruption,cancelled,engine,progress,null);}
        private JSONObject askInternal(String question,NativeVoiceMicrophone.AcceptedPcmReceipt voicePcm,String nativeRevision,JSONObject previousInterruption,BooleanSupplier cancelled,Engine engine,java.util.function.Consumer<ProgressPresentation> progress,NativeVoiceRuntime.Recognition recognition)throws Exception{return askInternal(question,voicePcm,nativeRevision,previousInterruption,cancelled,engine,progress,recognition,null);}
        private JSONObject askInternal(String question,NativeVoiceMicrophone.AcceptedPcmReceipt voicePcm,String nativeRevision,JSONObject previousInterruption,BooleanSupplier cancelled,Engine engine,java.util.function.Consumer<ProgressPresentation> progress,NativeVoiceRuntime.Recognition recognition,ElysiumVoiceTextCorrection.Draft correction)throws Exception{
            final String invocation;final long generation;
            synchronized(this){check(cancelled);if(sourceChangeInProgress)throw new InterruptedException("elysium_source_selection_in_progress");
                invocation=voicePcm!=null&&formingVoice!=null&&formingVoice.pcm().epoch()==voicePcm.epoch()&&formingVoice.text().equals(question)?formingVoice.invocation():"elysium-screen-"+UUID.randomUUID();
                if(activeInvocation!=null&&!activeInvocation.equals(invocation))signalInvocation(activeInvocation);
                generation=++turnGeneration;activeInvocation=invocation;activeTurnAnalyses.clear();pendingDialogue=null;dialogueVisual=null;
            }
            BooleanSupplier currentTurn=()->cancelled.getAsBoolean()||!currentInvocation(invocation,generation);
            try{return askCurrent(question,voicePcm,nativeRevision,previousInterruption,currentTurn,engine,invocation,progress,recognition,false,false,correction);}
            catch(SecurityException changed){synchronized(this){if(generation==turnGeneration)pendingDialogue=null;}throw changed;}
            finally{synchronized(this){if(generation==turnGeneration&&invocation.equals(activeInvocation))activeInvocation=null;}}
        }
        private JSONObject askCurrent(String question,NativeVoiceMicrophone.AcceptedPcmReceipt voicePcm,String nativeRevision,JSONObject previousInterruption,BooleanSupplier cancelled,Engine engine,String invocation,java.util.function.Consumer<ProgressPresentation> progress,NativeVoiceRuntime.Recognition recognition)throws Exception{return askCurrent(question,voicePcm,nativeRevision,previousInterruption,cancelled,engine,invocation,progress,recognition,false,false);}
        private JSONObject askCurrent(String question,NativeVoiceMicrophone.AcceptedPcmReceipt voicePcm,String nativeRevision,JSONObject previousInterruption,BooleanSupplier cancelled,Engine engine,String invocation,java.util.function.Consumer<ProgressPresentation> progress,NativeVoiceRuntime.Recognition recognition,boolean resumeLiveObservation,boolean retainSpeechExpression)throws Exception{return askCurrent(question,voicePcm,nativeRevision,previousInterruption,cancelled,engine,invocation,progress,recognition,resumeLiveObservation,retainSpeechExpression,null);}
        private JSONObject askCurrent(String question,NativeVoiceMicrophone.AcceptedPcmReceipt voicePcm,String nativeRevision,JSONObject previousInterruption,BooleanSupplier cancelled,Engine engine,String invocation,java.util.function.Consumer<ProgressPresentation> progress,NativeVoiceRuntime.Recognition recognition,boolean resumeLiveObservation,boolean retainSpeechExpression,ElysiumVoiceTextCorrection.Draft correction)throws Exception{
            if(question==null||question.isBlank())throw new IllegalArgumentException("elysium_screen_question");if(question.length()*8L>additionalSourceBudget())throw new ProjectSourceText.ResourceLimit("elysium original utterance exceeds available memory");
            check(cancelled);refreshCanonicalOwnerHistory(question,engine,cancelled,!resumeLiveObservation);JSONObject source;JSONArray sources=new JSONArray();
            // Every turn retains the same frozen source root. Explicit later
            // observation requests compare the actually reviewed previous
            // endpoint; ordinary pronouns alone grant no new capture.
            boolean temporalFollowup;JSONObject priorNative; synchronized(this){source=reviewed;temporalFollowup=hasVisualObservation()&&discourse!=null&&explicitCurrentPreviewFollowup(question);priorNative=currentNativeVisualContext();}
            VoicePreviewWindow window=takeVoicePreview(invocation,voicePcm);
            // The same exact lease/invocation permits the original native
            // structural reader to reuse completed source-demand work.
            // Supplying timing metadata of a previously sampled endpoint
            // does not acquire further pixels or authorize a new capture.
            String structureLease=null;String structureSource=ControlNativeCognition.transientSourceIdentity(voiceRequest(invocation,question,voicePcm));JSONObject existingWindow=null;
            if(!resumeLiveObservation){synchronized(this){check(cancelled);String proposed=prepareSourceCache(cancelled);if(sourceCacheRegistered)structureLease=proposed;
                if(structureLease!=null&&window!=null&&voicePcm!=null&&window.epoch()==voicePcm.epoch()&&window.last().capturedElapsedMs>=lastSemanticPreviewElapsed){
                    existingWindow=new JSONObject().put("schema","asterion.control.same-lease-existing-accepted-voice-preview-window/1").put("actualSourcePacketLease",structureLease)
                        .put("actualOriginalAcceptedVoiceDialogueSource",structureSource).put("actualSourcePacketGeneration",sourceCacheGeneration).put("actualAcceptedPcmSha256",voicePcm.pcm16LeSha256()).put("actualAcceptedNativeVoiceEpoch",voicePcm.epoch())
                        .put("actualAcceptedCaptureOpenedElapsedMs",voicePcm.openedElapsedMs()).put("actualAcceptedCaptureClosedElapsedMs",voicePcm.closedElapsedMs())
                        .put("actualFirstExistingPreviewElapsedMs",window.first().capturedElapsedMs).put("actualLastExistingPreviewElapsedMs",window.last().capturedElapsedMs)
                        .put("actualExistingPublishedPreviewOnly",true).put("newCaptureOrExternalExecutionAuthorized",false);
                }
            }}
            JSONObject nativeDemand=null;if(hasVisualObservation()&&!resumeLiveObservation){try{nativeDemand=engine.observeLiveDemand(question,voicePcm==null?null:voicePcm.language(),priorNative,invocation,structureSource,structureLease,existingWindow,cancelled);}catch(InterruptedException stopped){throw stopped;}catch(Exception|LinkageError unavailable){/* preserve the already supported explicit source route */}}
            check(cancelled);JSONArray nativeScopes=nativeDemand==null?null:nativeDemand.optJSONArray("actualRequestedLiveObservationScopes");boolean nativeLive=false,concurrent=false;JSONArray acceptedPresentScopes=new JSONArray();
            for(int i=0;nativeScopes!=null&&i<nativeScopes.length();i++){JSONObject row=nativeScopes.optJSONObject(i);if(row==null||!row.optBoolean("actualRequestedExistingLivePreviewEndpoint"))continue;
                // An implicitly present perception demand is only eligible
                // for this exact already observed voice-window endpoint,
                // not a later current screen or a new microphone capture.
                if(row.optBoolean("actualExistingAcceptedVoiceWindowRequired")&&(existingWindow==null||window==null||voicePcm==null||
                    !sourcePacketLeaseCurrent(conversation(),structureLease)||existingWindow.optLong("actualSourcePacketGeneration",-1)!=sourceCacheGeneration||nativeDemand.optLong("actualObserverSourcePacketGeneration",-2)!=sourceCacheGeneration||!voicePcm.pcm16LeSha256().equals(row.optString("actualAcceptedVoiceWindowPcmSha256"))))continue;
                nativeLive=true;concurrent|=row.optBoolean("actualRequestedConcurrentAcousticVisualInterval");
                if(row.optBoolean("actualExistingAcceptedVoiceWindowRequired"))acceptedPresentScopes.put(row);
            }
            boolean negative=nativeDemand!=null&&nativeDemand.optBoolean("actualExplicitNegativeVisualObservationScope");
            if(hasVisualObservation()&&source==null){source=inspect(question,cancelled);synchronized(this){check(cancelled);reviewed=source;}}
            // Legacy explicit owner routes remain available if native
            // structure/lexical acquisition is incomplete; negative native
            // scope never authorizes a new endpoint by surface keywords.
            boolean legacy=temporalObjective(question)||currentVisualObjective(question)||initialPreviewReference(question)||temporalFollowup;
            boolean latestRequested=hasVisualObservation()&&(resumeLiveObservation||nativeLive||!negative&&legacy&&(nativeDemand==null||!nativeDemand.optBoolean("actualScopeAcquisitionComplete")));
            boolean contextualRequested=ElysiumContextualPreviewTurn.requested(contextualPreviewTurns,hasVisualObservation(),negative,latestRequested,resumeLiveObservation);
            JSONObject contextualReview=null;
            temporalFollowup|=nativeLive&&priorNative!=null;
            // Do not repeatedly reinterpret the frozen initial raster as
            // current when the owner explicitly requests a later observation
            // or enables contextual existing previews for ordinary turns.
            if(hasVisualObservation()){if(contextualRequested)contextualReview=contextualObservation(question,voicePcm,window,cancelled);else if(!latestRequested)enrich(question,cancelled);reviewContinuousTracking(question,temporalFollowup,cancelled);}
            if(hasCameraPhoto()&&!resumeLiveObservation)enrichCameraPhoto(question,cancelled);
            if(latestRequested){
                // Prefer the actual already-published endpoint observed while
                // this accepted utterance was being captured. For an explicit
                // audiovisual interval, two distinct endpoints can expose
                // a measured change inside that envelope, not an interpolated
                // event or guessed referent. The native delta path reuses the
                // first reviewed endpoint for the second.
                if(window!=null&&concurrent&&window.first().capturedElapsedMs<window.last().capturedElapsedMs&&window.first().capturedElapsedMs>lastSemanticPreviewElapsed)
                    admitPreviewComparison(compareCurrent(question,cancelled,window.first(),voicePcm,false),cancelled);
                CaptureService.Frame endpoint=window==null?null:window.last();admitPreviewComparison(compareCurrent(question,cancelled,endpoint,voicePcm,window!=null&&concurrent),cancelled);
            }
            if(correction!=null&&!ElysiumVoiceTextCorrection.modelCurrent(correction))throw new SecurityException("elysium_alternate_voice_binding_changed_before_review");
            JSONObject request=voiceRequest(invocation,question,voicePcm);
            JSONObject prior;Set<String> priorTurns;Object activeTracking;
            synchronized(this){revalidateCharacterKnowledge();check(cancelled);retireTrackingIfRevoked();if(voicePcm!=null){
                // If the owner explicitly interrupted native processing,
                // preserve the exact previous independently accepted input
                // even if its cancelled interpretation never committed.
                if(interruptedVoice!=null){
                    boolean priorAdmitted=false;for(JSONObject old:voiceSources.values()){JSONObject b=new JSONObject(old.getString("text"));if(b.getJSONObject("actualForegroundPcmCaptureReceipt").optLong("actualNativeVoiceTurnEpoch",-1)==interruptedVoice.pcm().epoch()){priorAdmitted=true;break;}}
                    if(!priorAdmitted&&additionalSourceBudget()==0)retireSources(voiceSources);
                }
                retainInterruptedVoice(previousInterruption);
                JSONObject interruption=null;if(previousInterruption!=null){for(JSONObject previous:voiceSources.values()){JSONObject b=new JSONObject(previous.getString("text"));if(b.getJSONObject("actualForegroundPcmCaptureReceipt").optLong("actualNativeVoiceTurnEpoch",-1)==previousInterruption.optLong("actualPreviousHostVoiceTurnEpoch",-2)){if(!retiredSourceRoots.contains(previous.getString("sourceRoot"))&&!leaseRetiredSourceRoots.contains(previous.getString("sourceRoot"))){interruption=new JSONObject(previousInterruption.toString()).put("actualPreviousReviewedVoiceSourceRoot",previous.getString("sourceRoot"));updateBoundInterruption(interruption);}break;}}}JSONObject presentDemand=null;
                // Bind interpretation to the actual latest accepted endpoint,
                // even if its immutable comparison was reviewed previously.
                // A missing projection remains a real unresolved obligation.
                if(acceptedPresentScopes.length()>0&&existingWindow!=null&&window!=null){
                    long observed=window.last().capturedElapsedMs;
                    String pair=observed==lastSemanticPreviewElapsed&&lastReviewedEndpointPairRoot!=null&&temporalSources.containsKey(lastReviewedEndpointPairRoot)?lastReviewedEndpointPairRoot:null;
                    presentDemand=new JSONObject().put("schema","asterion.control.same-lease-present-perception-observer-demand/1")
                        .put("actualOriginalDialogueSource",structureSource).put("actualOriginalObjectiveSha256",nativeDemand.getString("actualOriginalObjectiveSha256"))
                        .put("actualNativeStructuralModelRevision",nativeDemand.getString("actualNativeStructuralModelRevision"))
                        .put("actualOriginalRequestContractSha256",nativeDemand.getString("actualOriginalRequestContractSha256"))
                        .put("actualExistingAcceptedVoiceWindow",existingWindow).put("actualOriginalCurrentPerceptionScopes",acceptedPresentScopes)
                        .put("actualOriginalObserverSourcePacketGeneration",nativeDemand.getLong("actualObserverSourcePacketGeneration"))
                        .put("actualPriorNativeVisualSourceRoots",priorNative==null||priorNative.optJSONArray("actualPriorSourceRoots")==null?new JSONArray():priorNative.getJSONArray("actualPriorSourceRoots"))
                        .put("actualReviewedEndpointPairRoot",pair==null?JSONObject.NULL:pair)
                        .put("actualOnlySourceObserverDemandNotCompleteMeaning",true).put("newCaptureOrExternalExecutionAuthorized",false);
                }
                VoiceScope scope=voiceScope();JSONObject voice=scope.source(voicePcm,question,ControlNativeCognition.transientSourceIdentity(request),nativeRevision,interruption,presentDemand);if(voice==null)throw new SecurityException("elysium_exact_accepted_acoustic_source_unavailable");trimVoiceSources(sourceBytes(voice));if(sourceBytes(voice)>additionalSourceBudget())throw new ProjectSourceText.ResourceLimit("accepted acoustic source exceeds current memory admission");voiceSources.put(voice.getString("sourceRoot"),voice);}else if(!resumeLiveObservation){prunePresenceReceipts(structureSource);try{recordOwnerInterruptionForText(structureSource,question);}catch(Exception|OutOfMemoryError unavailable){/* The original ordinary text still dispatches without an unavailable interruption proof. */}}if(foregroundAnchor!=null)sources.put(foregroundAnchor);if(reviewed!=null)sources.put(reviewed);for(JSONObject a:visualAttachmentReceipts.values())sources.put(a);for(JSONObject v:nativeVisualSources.values())sources.put(v);for(JSONObject v:temporalSources.values())sources.put(v);for(JSONObject v:semanticPairSources.values())sources.put(v);for(JSONObject v:trackingSources.values())sources.put(v);if(characterKnowledge!=null)sources.put(characterKnowledge);if(characterRepresentation!=null)sources.put(characterRepresentation);for(JSONObject v:cameraSources.values())sources.put(v);for(JSONObject v:canonicalOwnerSources.values())sources.put(v);
                String currentTurn=ControlNativeCognition.transientSourceIdentity(request);var keep=voiceSources.entrySet().iterator();while(keep.hasNext()){var entry=keep.next();JSONObject body=new JSONObject(entry.getValue().getString("text"));String utterance=body.getJSONObject("actualNativeSpeechRecognitionCandidateReceipt").getString("actualNativeUtteranceSource");if(!utterance.equals(currentTurn)&&!utteranceSources.contains(utterance)){retireSource(entry.getKey());keep.remove();continue;}sources.put(entry.getValue());}
                for(JSONObject audioObservation:untranscribedAcousticSources.values())sources.put(audioObservation);
                pruneVoiceTextCorrections(currentTurn);if(correction!=null)admitVoiceTextCorrection(correction,currentTurn,question);for(JSONObject corrected:voiceTextCorrections.values())sources.put(corrected);
                prunePresenceReceipts(voicePcm==null?currentTurn:null);for(JSONObject receipt:presenceReceipts.values())sources.put(receipt);if(initiativePreference!=null)sources.put(initiativePreference);prior=discourse;priorTurns=Set.copyOf(utteranceSources);if(prior!=null&&!retiredSourceRoots.isEmpty()){JSONArray deps=prior.optJSONArray("sourceDependencies"),retired=new JSONArray();for(int i=0;deps!=null&&i<deps.length();i++){String dep=deps.optString(i);boolean active=false;for(int j=0;j<sources.length();j++)if(dep.equals(sources.getJSONObject(j).optString("sourceRoot"))){active=true;break;}if(!active&&retiredSourceRoots.contains(dep))retired.put(dep);}if(retired.length()>0)request.put("retiredElysiumSourceRoots",retired);}activeTracking=trackingSources.isEmpty()?null:trackingScope;}
            request.put("reviewedSources",sources);if(contextualReview!=null){
                String contextualRoot=contextualReview.optString("actualOriginalReviewedSourceRoot","");boolean included=false;
                for(int i=0;i<sources.length();i++)if(contextualRoot.equals(sources.getJSONObject(i).optString("sourceRoot")))included=true;
                if(!included)contextualReview.put("actualCurrentEndpointReviewed",false).put("actualEndpointReused",false).put("actualOriginalReviewedSourceRoot",JSONObject.NULL).put("actualReviewedEndpointElapsedMs",JSONObject.NULL);
                request.put("actualContextualTurnPreviewReview",contextualReview);
            }if(voicePcm!=null||retainSpeechExpression)request.put("nativeSpeechExpressionRequested",true);
            request.put("actualLiveObservationScopeRequested",hasVisualObservation()&&(latestRequested||trackingObjective(question))).put("actualLiveObservationScopeReviewedThroughElapsedMs",lastSemanticPreviewElapsed);if(anchoredForeground()){request.put("actualAnchoredForegroundConversation",true);if(hasCameraPhoto())request.put("actualForegroundCameraPhotoOnly",true).put("actualActiveCameraPhotoSourceRoot",cameraPin.attachment());else if(!hasVisualObservation())request.put("actualForegroundConversationWithoutVisualCapture",true);else if(activeAttachment!=null)request.put("actualActiveVisualAttachmentSourceRoot",activeAttachment.getString("sourceRoot"));}
            observeOrdinaryRetentionScope(request);
            final long exactSourceGeneration;
            synchronized(this){check(cancelled);
                // A fresh explicitly reviewed immutable identity could be
                // identical to an evicted one. Never lift its tombstone by
                // merely re-presenting it in the same generation. In that
                // rare case start the prior fully fresh source lease.
                for(int i=0;i<sources.length();i++){if(leaseRetiredSourceRoots.contains(sources.getJSONObject(i).getString("sourceRoot"))){retireSourceCache();break;}}
                request.put("sourcePacketLease",prepareSourceCache(cancelled));if(anchoredForeground()&&!sourceCacheRegistered)throw new SecurityException("elysium_foreground_source_lease_unavailable");exactSourceGeneration=sourceGeneration;}
            BooleanSupplier stop=()->cancelled.getAsBoolean()||!current()||activeTracking!=null&&!capture.trackingReviewCurrent(activeTracking);
            String packet=packetPin(sources);
            JSONObject result;
            try(NativeConversationAcousticSource.Lease acoustic=new NativeConversationAcousticSource.Lease(voicePcm,recognition)){
                acoustic.bindVisual(request);
                result=engine.ask(request,prior,priorTurns,stop,null,p->rememberProgress(request,prior,priorTurns,activeTracking,exactSourceGeneration,packet,p,stop,progress));
            }
            if(stop.getAsBoolean())throw new InterruptedException("elysium_turn_retired");
            return commitResult(request,result,exactSourceGeneration,activeTracking,cancelled);
        }
        /** Explicit owner continuation of the original objective, not a new
         * utterance and never a new capture, acoustic input or replay of a
         * superseded correction. The current reviewed packet must be exact. */
        JSONObject resume(BooleanSupplier cancelled,Engine engine,java.util.function.Consumer<ProgressPresentation> progress)throws Exception{
            return resumeInternal(cancelled,engine,progress,true);
        }
        // Continuation of already approved foreground computation. Unlike an
        // explicit Resume tap this never replaces the reviewed frame, admits
        // new source material or obtains new capture authority.
        JSONObject resumeExact(BooleanSupplier cancelled,Engine engine,java.util.function.Consumer<ProgressPresentation> progress)throws Exception{
            return resumeInternal(cancelled,engine,progress,false);
        }
        private JSONObject resumeInternal(BooleanSupplier cancelled,Engine engine,java.util.function.Consumer<ProgressPresentation> progress,boolean allowReviewedPreviewRefresh)throws Exception{
            final PendingDialogue selected;final long generation;final String invocation;final boolean refreshLiveObservation;
            refreshCanonicalOwnerHistory("",engine,cancelled,false);
            synchronized(this){
                revalidateCharacterKnowledge();retireTrackingIfRevoked();check(cancelled);
                if(!resumeAvailable())throw new SecurityException("elysium_original_checkpoint_not_current");
                selected=pendingDialogue;if(!selected.packetDigest().equals(packetPin(currentReviewedSources()))||!selected.nativeProgress().matches(selected.original())){pendingDialogue=null;throw new SecurityException("elysium_original_resume_source_changed");}
                invocation=selected.nativeProgress().requestId();generation=++turnGeneration;activeInvocation=invocation;
                boolean exactTransferredVoice=pausedVoiceTextHandoffInvocation!=null&&pausedVoiceTextHandoffInvocation.equals(invocation);
                CaptureService.Frame available=allowReviewedPreviewRefresh&&!exactTransferredVoice&&hasVisualObservation()?CaptureService.currentFrame(ControlScreenContext.FRESH_MS):null;
                long through=selected.original().optLong("actualLiveObservationScopeReviewedThroughElapsedMs",-1);
                // The original objective explicitly used the live foreground
                // preview, and this explicit Resume tap continues that same
                // scope. A newly available same-lease frame is not a new
                // capture permission. A frozen-only objective never refreshes.
                refreshLiveObservation=selected.original().optBoolean("actualLiveObservationScopeRequested")&&through>=0&&available!=null&&available.generation==this.generation&&CaptureService.activeSession()==captureSession&&CaptureService.observationSession(available)==capture&&available.capturedElapsedMs>through&&available.width==expectedWidth&&available.height==expectedHeight&&available.nativeWidth==originalWidth&&available.nativeHeight==originalHeight&&available.jpeg!=null&&available.jpeg.length>0&&available.jpeg.length<=4*1024*1024&&(lastReviewedEndpoint==null||!Arrays.equals(lastReviewedEndpoint,available.jpeg));
                if(refreshLiveObservation){
                    // The original lease has not changed; only the source
                    // packet used by its earlier checkpoint is superseded.
                    // Keep independently live anterior evidence usable, but
                    // make the discarded cursor impossible to resume.
                    pendingDialogue=null;sourceGeneration++;activeTurnAnalyses.clear();
                }
            }
            BooleanSupplier stop=()->cancelled.getAsBoolean()||!currentInvocation(invocation,generation)||!current()||selected.tracking()!=null&&!capture.trackingReviewCurrent(selected.tracking());
            try{
                if(refreshLiveObservation){
                    // The previous checkpoint is tied to older observation
                    // evidence. Re-enter the actual original objective with
                    // the same accepted input and source identity, retaining
                    // the original scope. Never resume stale native proof or
                    // claim that two sampled frames establish an event cause.
                    JSONObject refreshed=askCurrent(selected.original().getString("text"),null,null,null,stop,engine,invocation,progress,null,true,selected.original().optBoolean("nativeSpeechExpressionRequested"));
                    if(refreshed!=null){long earlier=selected.original().optLong("actualLiveObservationScopeReviewedThroughElapsedMs",-1);synchronized(this){if(lastSemanticPreviewElapsed>earlier)refreshed.put("actualResumedLiveObservationRevision",new JSONObject().put("actualOriginalObjective",selected.original().getString("objectiveId")).put("actualOriginalNativeSource",ControlNativeCognition.transientSourceIdentity(selected.original())).put("actualRetiredEarlierCheckpointDigest",selected.nativeProgress().checkpointDigest()).put("actualEarlierReviewedEndpointElapsedMs",earlier).put("actualNewlyReviewedEndpointElapsedMs",lastSemanticPreviewElapsed).put("actualOriginalAcceptedInputPreserved",true).put("actualEarlierCheckpointReplayed",false).put("newMicrophoneOrScreenCaptureAuthorized",false).put("physicalEventCauseOrOwnerIntentInferred",false));}}
                    return refreshed;
                }
                JSONObject result=engine.ask(selected.original(),selected.prior(),selected.priorTurns(),stop,selected.nativeProgress(),
                    p->rememberProgress(selected.original(),selected.prior(),selected.priorTurns(),selected.tracking(),selected.sourceGeneration(),selected.packetDigest(),p,stop,progress));
                if(stop.getAsBoolean())throw new InterruptedException("elysium_turn_retired");
                return commitResult(selected.original(),result,selected.sourceGeneration(),selected.tracking(),stop);
            }catch(SecurityException revoked){synchronized(this){if(generation==turnGeneration)pendingDialogue=null;}throw revoked;}
            finally{synchronized(this){if(generation==turnGeneration&&invocation.equals(activeInvocation))activeInvocation=null;}}
        }
        private synchronized JSONObject currentNativeVisualContext(){
            if(!hasVisualObservation()&&!hasCameraPhoto())return null;
            revalidateCharacterKnowledge();if(previousNativeVisualContext==null||!current())return null;JSONArray roots=previousNativeVisualContext.optJSONArray("actualPriorSourceRoots");if(roots==null)return null;try{Set<String> live=new HashSet<>(utteranceSources);JSONArray current=currentReviewedSources();for(int i=0;i<current.length();i++)live.add(current.getJSONObject(i).getString("sourceRoot"));for(int i=0;i<roots.length();i++)if(!live.contains(roots.getString(i))||retiredSourceRoots.contains(roots.getString(i)))return null;return previousNativeVisualContext;}catch(Exception unavailable){return null;}
        }
        private JSONObject nativeVisualContext(JSONObject result,JSONObject request,ControlObjectiveOutcome.View outcome)throws Exception{
            if(!outcome.valid()||!outcome.meaningful()||outcome.awaitingAction())return null;JSONObject meaning=result.optJSONObject("meaning"),answers=result.optJSONObject("answers"),context=result.optJSONObject("context");if(meaning==null||answers==null||context==null)return null;
            JSONArray selected=meaning.optJSONArray("operandSources");JSONObject scene=answers.optJSONObject("actualNativeUnifiedVisualScene"),shared=answers.optJSONObject("sharedVisualGoalEvidence");if(scene==null&&shared!=null)scene=shared.optJSONObject("actualNativeUnifiedVisualScene");if(selected==null&&scene!=null)selected=scene.optJSONArray("actualSourceRoots");if(selected==null)return null;
            java.util.TreeSet<String> roots=new java.util.TreeSet<>();boolean visual=false;JSONArray dependencies=context.optJSONArray("sourceDependencies");Set<String> known=new HashSet<>();for(int i=0;dependencies!=null&&i<dependencies.length();i++)known.add(dependencies.getString(i));for(int i=0;i<selected.length();i++){String root=selected.getString(i);if(!known.contains(root))continue;roots.add(root);visual|=root.startsWith("reviewed-image:")||root.startsWith("reviewed-preview:");}
            if(!visual)return null;return new JSONObject().put("actualPriorNativeVisualSourceBound",true).put("actualPriorOriginalUtteranceSource",ControlNativeCognition.transientSourceIdentity(request)).put("actualPriorNativeMeaningSha256",ControlCognitiveTasks.requestSha256(meaning)).put("actualPriorSourceRoots",new JSONArray(roots)).put("externalEffectsAuthorized",false);
        }
        private boolean nonOrdinaryConversationUsed;
        private ElysiumOrdinaryHandoff.Exchange ordinaryExchange;private long ordinaryExchangeGeneration;
        /** Retention is only ordinary text. The exact accepted voice
         * transcript is separately owner-reviewed before saving; no original
         * acoustic source, sensor, Work, initiative/action or graph transfers. */
        private synchronized void observeOrdinaryRetentionScope(JSONObject request){
            ordinaryExchange=null;if(nonOrdinaryConversationUsed)return;
            if(!anchoredForeground()||!request.optBoolean("actualForegroundConversationWithoutVisualCapture")||request.has("actualForegroundCameraPhotoOnly")||hasCameraPhoto()||hasVisualObservation()||foregroundAnchor==null||characterKnowledge!=null||characterRepresentation!=null||!untranscribedAcousticSources.isEmpty()){nonOrdinaryConversationUsed=true;return;}
            JSONArray sources=request.optJSONArray("reviewedSources");if(sources==null){nonOrdinaryConversationUsed=true;return;}
            for(int i=0;i<sources.length();i++){JSONObject source=sources.optJSONObject(i);String root=source==null?"":source.optString("sourceRoot");
                if(!foregroundAnchor.optString("sourceRoot").equals(root)&&!canonicalOwnerSources.containsKey(root)&&!voiceSources.containsKey(root)){nonOrdinaryConversationUsed=true;return;}}
        }
        private boolean exactCurrentVoiceTranscript(JSONObject request)throws Exception{
            String ownerSource=ControlNativeCognition.transientSourceIdentity(request),text=request.getString("text");int matches=0;
            for(JSONObject source:voiceSources.values()){
                JSONObject body=new JSONObject(source.getString("text"));
                if(!"asterion.control.elysium-reviewed-foreground-voice-source/2".equals(body.opt("schema"))||
                    !Boolean.TRUE.equals(body.opt("actualNoScreenObservationSelected"))||!foregroundAnchor.optString("sourceRoot").equals(body.opt("actualForegroundConversationSourceRoot")))return false;
                JSONObject accepted=body.getJSONObject("actualNativeSpeechRecognitionCandidateReceipt");
                if(ownerSource.equals(accepted.opt("actualNativeUtteranceSource"))){
                    if(!text.equals(accepted.opt("actualRecognitionCandidateText"))||!ControlReviewedEvidence.sha(text).equals(accepted.opt("actualRecognitionCandidateTextSha256"))||
                        !Boolean.TRUE.equals(accepted.opt("actualAcceptedNativeRecognitionDispatch"))||!ElysiumReviewedVoiceSource.valid(source,foregroundAnchor.getString("sourceRoot"),utteranceSources,ownerSource,text))return false;
                    matches++;
                }
            }
            return matches==1;
        }
        private void retainOrdinaryCandidate(JSONObject request,JSONObject result,ControlObjectiveOutcome.View outcome){
            ordinaryExchange=null;JSONObject context=result.optJSONObject("context"),answers=result.optJSONObject("answers");
            if(context!=null&&context.has("screenPureCompetencePin")||answers!=null&&answers.has("projectCompetenceBinding")&&!answers.isNull("projectCompetenceBinding")){nonOrdinaryConversationUsed=true;return;}
            if(dialogueVisual!=null){nonOrdinaryConversationUsed=true;return;}
            if(nonOrdinaryConversationUsed||!outcome.valid()||!outcome.objectiveComplete()||!outcome.meaningful()||!ControlAssistantPreferences.reuseHistory(app))return;
            try{
                var shown=ControlCognitivePresentation.interaction(result);
                if(shown==null||!shown.objectiveComplete()||!shown.communicative()||shown.exactActionProposal()||!"completed".equals(shown.state())||answers==null||answers.has("nativePublication")&&!answers.isNull("nativePublication")||answers.has("execution")&&!answers.isNull("execution")||answers.has("candidate")&&!answers.isNull("candidate")||answers.has("nativeVisual")&&!answers.isNull("nativeVisual")||answers.has("visualAugmentation")&&!answers.isNull("visualAugmentation")||AssistantCapabilities.proposal(shown.text())!=null)return;
                boolean voice=request.optBoolean("nativeSpeechExpressionRequested");
                if(voice&&(!exactCurrentVoiceTranscript(request)||answers.has("actualNativeConditionalAcousticClarification")&&!answers.isNull("actualNativeConditionalAcousticClarification")||
                    AssistantNativeSpeech.distinctConditionalAcousticMeaning(result)))return;
                String displayed=shown.text();
                if(voice){
                    String exactNative=result.optString("answer","");
                    String speechText=NativeReadbackText.prose(shown.communicative()&&!exactNative.isBlank()?exactNative:shown.text());
                    // The speech host can remove code/structured content.
                    // Offer retention only when the displayed native answer
                    // remains exactly the ordinary response, not a rewrite.
                    if(!displayed.equals(speechText))return;
                }
                JSONObject summary=ControlObjectiveOutcome.presentationSummary(outcome,displayed);
                var candidate=new ElysiumOrdinaryHandoff.Exchange(conversation(),ControlNativeCognition.transientSourceIdentity(request),request.getString("text"),displayed,summary,ControlCognitiveTasks.requestSha256(result),voice?ElysiumOrdinaryHandoff.VOICE:ElysiumOrdinaryHandoff.TYPED);
                if(candidate.valid()){ordinaryExchange=candidate;ordinaryExchangeGeneration=sourceGeneration;}
            }catch(Exception|OutOfMemoryError unavailable){/* No retention offer without exact original proof. */}
        }
        synchronized ElysiumOrdinaryHandoff.Exchange ordinaryExchangePresented(String question,String shown){
            var candidate=ordinaryExchange;return ordinaryExchangeCurrent(candidate)&&!candidate.voiceOrigin()&&candidate.ownerText().equals(question)&&candidate.replyText().equals(shown)?candidate:null;
        }
        synchronized ElysiumOrdinaryHandoff.Exchange voiceExchangePresented(String displayed){
            var candidate=ordinaryExchange;
            return ordinaryExchangeCurrent(candidate)&&candidate.voiceOrigin()&&candidate.replyText().equals(displayed)?candidate:null;
        }
        synchronized boolean ordinaryExchangeCurrent(ElysiumOrdinaryHandoff.Exchange candidate){
            if(candidate==null||ordinaryExchange!=candidate||ordinaryExchangeGeneration!=sourceGeneration||!current()||!ControlAssistantPreferences.reuseHistory(app)||!candidate.ownerSource().equals(lastCommittedUtteranceSource))return false;
            try{
                if(candidate.voiceOrigin()){int matches=0;for(JSONObject source:voiceSources.values()){JSONObject b=new JSONObject(source.getString("text")),r=b.getJSONObject("actualNativeSpeechRecognitionCandidateReceipt");if(candidate.ownerSource().equals(r.opt("actualNativeUtteranceSource"))&&candidate.ownerText().equals(r.opt("actualRecognitionCandidateText"))&&"asterion.control.elysium-reviewed-foreground-voice-source/2".equals(b.opt("schema")))matches++;}if(matches!=1)return false;}
                return canonicalOwnerPin==null||canonicalOwnerPin.current(app);
            }catch(Exception unavailable){return false;}
        }
        private JSONObject commitResult(JSONObject request,JSONObject result,long exactSourceGeneration,Object activeTracking,BooleanSupplier cancelled)throws Exception{
            check(cancelled);if(activeTracking!=null&&!capture.trackingReviewCurrent(activeTracking)){synchronized(this){retireTrackingIfRevoked();}throw new InterruptedException("elysium_continuous_tracking_revoked");}
            // No saved conversation, no action resolver, no imported memory:
            // use the same validated native objective result, including an
            // actual partial answer/clarification when that is all Control
            // established. A waiting action is never authorized by this
            // screen lease or turned into a successful external effect.
            if(result==null){synchronized(this){if(!currentCheckpointForMissingResult(request,exactSourceGeneration))pendingDialogue=null;}return null;}
            ControlObjectiveOutcome.View outcome=ControlObjectiveOutcome.inspectOwner(result,request,ControlNativeCognition.transientSourceIdentity(request));
            JSONObject grounding=result.optJSONObject("grounding");
            if(outcome.present()&&!outcome.valid()||grounding==null||!Boolean.FALSE.equals(grounding.opt("worldEffectsExecuted"))||
                outcome.verifiedExternalEffect()||outcome.ownerSatisfied()&&!"answered".equals(result.opt("state"))){synchronized(this){pendingDialogue=null;}return null;}
            if(("awaiting-action".equals(result.opt("phase"))||"awaiting-action".equals(result.opt("state")))&&!outcome.present()){synchronized(this){pendingDialogue=null;}return null;}
            // Keep the exact admitted current conversational context even
            // when the original objective remains open. A suspended cursor
            // may expose partial evidence but cannot replace the last
            // settled discourse; interruption still revokes the delivery.
            JSONObject next=result.optJSONObject("context");
            ElysiumDialogueVisual.Presentation visual=null;
            try{if(outcome.valid()&&!outcome.awaitingAction()&&!outcome.verifiedExternalEffect()&&!"suspended".equals(result.opt("state"))){
                var shown=ControlCognitivePresentation.interaction(result);
                if(shown!=null&&!shown.exactActionProposal())visual=ElysiumDialogueVisual.capture(result,request.getString("text"),ControlNativeCognition.transientSourceIdentity(request),exactSourceGeneration);
            }}catch(Exception|OutOfMemoryError unavailable){/* optional visual presentation never discards the original native response */}

            if(!"suspended".equals(result.opt("state")))synchronized(this){
                check(cancelled);if(exactSourceGeneration!=sourceGeneration)throw new InterruptedException("elysium_turn_superseded");
                dialogueVisual=visual;pendingDialogue=null;if(request.optString("requestId").equals(pausedVoiceTextHandoffInvocation))pausedVoiceTextHandoffInvocation=null;if(next!=null){acknowledgeInterruptionConsumption(result);discourse=next;retiredSourceRoots.clear();lastCommittedUtteranceSource=ControlNativeCognition.transientSourceIdentity(request);utteranceSources.add(lastCommittedUtteranceSource);previousNativeVisualContext=nativeVisualContext(result,request,outcome);retainOrdinaryCandidate(request,result,outcome);}
            }
            JSONObject contextual=request.optJSONObject("actualContextualTurnPreviewReview");
            if(contextual!=null)result.put("actualContextualTurnPreviewReview",new JSONObject(contextual.toString()));
            return result;
        }
    }
    static String contextualPreviewNote(JSONObject result){
        JSONObject review=result==null?null:result.optJSONObject("actualContextualTurnPreviewReview");
        if(review==null||!"asterion.control.same-lease-contextual-turn-preview/1".equals(review.optString("schema")))return "";
        return review.optBoolean("actualCurrentEndpointReviewed")?(review.optBoolean("actualEndpointReused")?"Current published preview already reviewed.":"New same-consent preview reviewed for this turn."):
            "No current contextual preview was reviewed; any screen answer uses earlier evidence only.";
    }
    static boolean temporalObjective(String question){
        String q=question==null?"":question.toLowerCase(java.util.Locale.ROOT);
        boolean compare=q.matches("(?s).*\\b(changed|changes|different|difference|moved|compare|comparison)\\b.*");
        boolean time=q.matches("(?s).*\\b(since|previous|current|earlier|before|now|later|first|last)\\b.*");
        // Clear comparative temporal intent within this already consented
        // screen dialog, not merely a follow-up pronoun or visual question.
        boolean screen=q.matches("(?s).*\\b(screen|preview|display|image|frame)\\b.*");
        boolean direct=q.matches("(?s)^\\s*(what|which|how|where|has|have|did|is|are)\\b.*")&&!q.matches("(?s).*\\b(file|project|code|repository|software|requirements)\\b.*");
        return compare&&time&&(screen||direct);
    }
    static boolean currentVisualObjective(String question){String q=question==null?"":question.toLowerCase(java.util.Locale.ROOT);return q.matches("(?s).*\\b(now|current|currently|latest|present)\\b.*")&&q.matches("(?s).*\\b(screen|preview|display|image|frame)\\b.*")&&q.matches("(?s)^\\s*(what|which|where|how|describe|show|read|explain|is|are)\\b.*");}
    static boolean initialPreviewReference(String question){String q=question==null?"":question.toLowerCase(java.util.Locale.ROOT);return q.matches("(?s).*\\b(first|initial|original|frozen|beginning|start)\\b.*")&&q.matches("(?s).*\\b(since|compare|before|versus|changed|different|from)\\b.*");}
    static boolean explicitCurrentPreviewFollowup(String question){String q=question==null?"":question.toLowerCase(java.util.Locale.ROOT);boolean current=q.matches("(?s).*\\b(now|currently|latest|last time|since then|yet|still|again|changed|different|change)\\b.*");boolean deictic=q.matches("(?s).*\\b(it|that|there|this|changed|different|done|finished|complete|screen|preview)\\b.*");boolean query=q.matches("(?s)^\\s*(what|which|where|how|is|are|has|have|did|does|do|can|describe|explain)\\b.*");boolean unrelated=q.matches("(?s).*\\b(repository|codebase|project requirements|email|calendar|file transfer)\\b.*");return current&&deictic&&query&&!unrelated;}
    static boolean trackingObjective(String question){String q=question==null?"":question.toLowerCase(java.util.Locale.ROOT);return temporalObjective(question)||q.matches("(?s).*\\b(tracking|tracked|continuous|timeline|history|intervals|over time|since tracking|last minute)\\b.*");}
    /** The owner opened the foreground live conversation explicitly. No
     * CaptureService, camera, screen or microphone is accessed here. The
     * microphone still needs its separate ordinary Start talking grant. */
    static Lease foregroundConversation(Context app,BooleanSupplier visible){
        try{if(visible==null||!visible.getAsBoolean())return null;Lease lease=new Lease(app,visible);if(!lease.current()){lease.close();return null;}return lease;}catch(Exception|OutOfMemoryError unavailable){return null;}
    }
    static Lease capture(Context app){return capture(app,OpeningVisualScope.current());}
    static Lease capture(Context app,OpeningVisualScope scope){
        if(scope==null)return null;CaptureService.Frame frame=scope.published();
        if(frame==null||frame.jpeg==null||frame.jpeg.length==0||frame.jpeg.length>4*1024*1024)return null;
        Lease lease=new Lease(app,frame,scope.capture(),scope.session());
        if(!lease.current()){lease.close();return null;}return lease;
    }
}
