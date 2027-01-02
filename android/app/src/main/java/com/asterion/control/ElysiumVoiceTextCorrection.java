package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

/** Explicit owner-reviewed text after native acoustic abstention. The
 * selected alternate is conditional evidence, never accepted speech. The
 * actual edited text is an ordinary owner-authored input, linked to the
 * earlier separately verified acoustic source only in its foreground lease. */
final class ElysiumVoiceTextCorrection {
    static final String PREFIX="reviewed-elysium-voice-text-correction:";
    static final String SCHEMA="asterion.control.elysium-owner-reviewed-alternate-voice-text/1";
    static final String PREDICATE="elysium_actual_owner_submitted_reviewed_alternate_voice_text";
    record Draft(String conversation,String acousticRoot,long hostEpoch,NativeVoicePrefixUnderstanding.ReviewedLanguageCandidate candidate,java.util.concurrent.atomic.AtomicBoolean consumed){
        Draft(String conversation,String acousticRoot,long hostEpoch,NativeVoicePrefixUnderstanding.ReviewedLanguageCandidate candidate){this(conversation,acousticRoot,hostEpoch,candidate,new java.util.concurrent.atomic.AtomicBoolean());}
        boolean claim(){return consumed.compareAndSet(false,true);}
    }
    private ElysiumVoiceTextCorrection(){}
    private static boolean pin(String p){return p!=null&&p.matches("[a-f0-9]{64}");}
    private static boolean alternateMatches(JSONObject r,String language,String acceptance,String artifact,String text,String textPin){
        return language.equals(r.optString("actualAlternateSelectedLanguage"))&&acceptance.equals(r.optString("actualAlternateAcceptanceId"))&&artifact.equals(r.optString("actualAlternateArtifactSha256"))&&text.equals(r.optString("actualConditionalCandidateText"))&&textPin.equals(r.optString("actualConditionalCandidateSha256"))&&
            Boolean.TRUE.equals(r.opt("actualIndependentModelGateProducedCandidate"))&&Boolean.FALSE.equals(r.opt("speechRecognitionAcquired"))&&Boolean.FALSE.equals(r.opt("ownerIntentEstablished"))&&Boolean.FALSE.equals(r.opt("automaticDialogueDispatchAuthorized"));
    }
    static boolean sourceMatches(JSONObject original,NativeVoicePrefixUnderstanding.ReviewedLanguageCandidate selected,long hostEpoch)throws Exception{
        if(original==null||selected==null||selected.text().isBlank()||!pin(selected.sourceSha256())||!pin(selected.textSha256())||!pin(selected.acceptance())||!pin(selected.artifact())||selected.sourceFrames()<=0||selected.generation()<=0)return false;
        JSONObject b=new JSONObject(original.getString("text")),pcm=b.getJSONObject("actualForegroundPcmCaptureReceipt");
        return "asterion.control.elysium-untranscribed-foreground-acoustic-source/1".equals(b.optString("schema"))&&
            selected.sourceSha256().equals(pcm.optString("actualPcm16LittleEndianSha256"))&&selected.sourceFrames()==pcm.optLong("actualAcceptedPcmFrameCount",-1)&&hostEpoch>0&&hostEpoch==pcm.optLong("actualNativeVoiceTurnEpoch",-1)&&selected.generation()==b.optLong("actualAcceptedBindingGeneration",-1)&&
            ControlReviewedEvidence.sha(selected.text()).equals(selected.textSha256())&&alternateMatches(new JSONObject(selected.exactAlternateRow()),selected.language(),selected.acceptance(),selected.artifact(),selected.text(),selected.textSha256());
    }
    static boolean modelCurrent(Draft draft){
        if(draft==null)return false;
        try{var selected=draft.candidate();var b=NativeVoiceKernelEngine.activeBinding(selected.language());return b.generation()==selected.generation()&&b.id().equals(selected.acceptance())&&b.artifact().equals(selected.artifact());}
        catch(Exception|LinkageError unavailable){return false;}
    }
    static JSONObject source(Draft draft,JSONObject original,String anchor,String target,String edited)throws Exception{
        if(draft==null||!draft.acousticRoot().equals(original.optString("sourceRoot"))||!sourceMatches(original,draft.candidate(),draft.hostEpoch())||edited==null||edited.isBlank()||!target.matches("transient:[a-f0-9]{64}"))return null;
        var c=draft.candidate();JSONObject b=new JSONObject(original.getString("text")),pcm=b.getJSONObject("actualForegroundPcmCaptureReceipt");if(!anchor.equals(b.optString("actualForegroundConversationSourceRoot")))return null;
        JSONObject body=new JSONObject().put("schema",SCHEMA).put("actualForegroundConversation",draft.conversation()).put("actualForegroundConversationSourceRoot",anchor)
            .put("actualOriginalUntranscribedAcousticSourceRoot",draft.acousticRoot()).put("actualOriginalAcceptedPcmSha256",c.sourceSha256()).put("actualOriginalAcceptedPcmSourceFrames",c.sourceFrames()).put("actualOriginalHostVoiceTurnEpoch",pcm.getLong("actualNativeVoiceTurnEpoch"))
            .put("actualOriginalSelectedBindingGeneration",c.generation()).put("actualConditionalAlternateLanguage",c.language()).put("actualConditionalAlternateAcceptanceId",c.acceptance()).put("actualConditionalAlternateArtifactSha256",c.artifact())
            .put("actualConditionalAlternateText",c.text()).put("actualConditionalAlternateTextSha256",c.textSha256()).put("actualExactNativeAlternateRowEncoded",c.exactAlternateRow()).put("actualExactNativeAlternateRowSha256",ControlReviewedEvidence.sha(c.exactAlternateRow())).put("actualTargetOwnerTextSource",target).put("actualExplicitOwnerEditedOrConfirmedText",edited).put("actualExactOwnerTextSha256",ControlReviewedEvidence.sha(edited))
            .put("actualOwnerExplicitlySubmittedTypedText",true).put("actualEditedFromConditionalCandidate",!edited.equals(c.text())).put("speechRecognitionAcquired",false).put("speakerIdentityEstablished",false).put("acousticTranscriptTruthEstablished",false)
            .put("newMicrophoneOrScreenCaptureAuthorized",false).put("durableAudioOrConversationRetentionAuthorized",false).put("externalEffectsAuthorized",false);
        String raw=body.toString(),hash=ControlReviewedEvidence.sha(raw),root=PREFIX+hash;
        JSONObject fact=new JSONObject().put("id",root+":source:fact").put("epistemic","observed").put("sources",new JSONArray().put(root))
            .put("atom",new JSONObject().put("predicate",PREDICATE).put("arguments",new JSONArray().put(root).put(body)).put("negative",false));
        return new JSONObject().put("sourceRoot",root).put("sourceRevision",hash).put("sourceSha256",hash).put("kind","typed-observation").put("text",raw).put("facts",new JSONArray().put(fact)).put("rules",new JSONArray());
    }
    static boolean valid(JSONObject source,String conversation,String anchor,JSONObject acoustic,java.util.Set<String> prior,String current,String currentText)throws Exception{
        String raw=source.getString("text"),hash=ControlReviewedEvidence.sha(raw),root=source.getString("sourceRoot");
        if(!root.equals(PREFIX+hash)||!hash.equals(source.optString("sourceRevision"))||!hash.equals(source.optString("sourceSha256"))||!"typed-observation".equals(source.optString("kind"))||source.getJSONArray("rules").length()!=0||source.getJSONArray("facts").length()!=1)return false;
        JSONObject b=new JSONObject(raw),f=source.getJSONArray("facts").getJSONObject(0),a=f.getJSONObject("atom"),old=new JSONObject(acoustic.getString("text")),pcm=old.getJSONObject("actualForegroundPcmCaptureReceipt");String target=b.optString("actualTargetOwnerTextSource"),edited=b.optString("actualExplicitOwnerEditedOrConfirmedText"),candidate=b.optString("actualConditionalAlternateText");
        return SCHEMA.equals(b.optString("schema"))&&conversation.equals(b.optString("actualForegroundConversation"))&&anchor.equals(b.optString("actualForegroundConversationSourceRoot"))&&anchor.equals(old.optString("actualForegroundConversationSourceRoot"))&&
            acoustic.optString("sourceRoot").equals(b.optString("actualOriginalUntranscribedAcousticSourceRoot"))&&pcm.optString("actualPcm16LittleEndianSha256").equals(b.optString("actualOriginalAcceptedPcmSha256"))&&pcm.getLong("actualAcceptedPcmFrameCount")==b.getLong("actualOriginalAcceptedPcmSourceFrames")&&pcm.getLong("actualNativeVoiceTurnEpoch")==b.getLong("actualOriginalHostVoiceTurnEpoch")&&old.getLong("actualAcceptedBindingGeneration")==b.getLong("actualOriginalSelectedBindingGeneration")&&
            target.matches("transient:[a-f0-9]{64}")&&(target.equals(current)?edited.equals(currentText):prior.contains(target))&&!edited.isBlank()&&!candidate.isBlank()&&ControlReviewedEvidence.sha(edited).equals(b.optString("actualExactOwnerTextSha256"))&&ControlReviewedEvidence.sha(candidate).equals(b.optString("actualConditionalAlternateTextSha256"))&&
            pin(b.optString("actualConditionalAlternateAcceptanceId"))&&pin(b.optString("actualConditionalAlternateArtifactSha256"))&&!b.optString("actualConditionalAlternateLanguage").isBlank()&&ControlReviewedEvidence.sha(b.getString("actualExactNativeAlternateRowEncoded")).equals(b.optString("actualExactNativeAlternateRowSha256"))&&alternateMatches(new JSONObject(b.getString("actualExactNativeAlternateRowEncoded")),b.getString("actualConditionalAlternateLanguage"),b.getString("actualConditionalAlternateAcceptanceId"),b.getString("actualConditionalAlternateArtifactSha256"),candidate,b.getString("actualConditionalAlternateTextSha256"))&&Boolean.TRUE.equals(b.opt("actualOwnerExplicitlySubmittedTypedText"))&&Boolean.valueOf(!edited.equals(candidate)).equals(b.opt("actualEditedFromConditionalCandidate"))&&
            Boolean.FALSE.equals(b.opt("speechRecognitionAcquired"))&&Boolean.FALSE.equals(b.opt("speakerIdentityEstablished"))&&Boolean.FALSE.equals(b.opt("acousticTranscriptTruthEstablished"))&&Boolean.FALSE.equals(b.opt("newMicrophoneOrScreenCaptureAuthorized"))&&Boolean.FALSE.equals(b.opt("durableAudioOrConversationRetentionAuthorized"))&&Boolean.FALSE.equals(b.opt("externalEffectsAuthorized"))&&
            (root+":source:fact").equals(f.optString("id"))&&"observed".equals(f.optString("epistemic"))&&f.getJSONArray("sources").length()==1&&root.equals(f.getJSONArray("sources").getString(0))&&PREDICATE.equals(a.optString("predicate"))&&Boolean.FALSE.equals(a.opt("negative"))&&a.getJSONArray("arguments").length()==2&&root.equals(a.getJSONArray("arguments").getString(0))&&b.toString().equals(a.getJSONArray("arguments").getJSONObject(1).toString());
    }
}
