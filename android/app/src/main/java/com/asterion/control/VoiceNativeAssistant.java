package com.asterion.control;

import android.content.Context;
import android.os.Looper;

/** Voice transport to the EXISTING canonical assistant. No model or tool engine duplicated. */
final class VoiceNativeAssistant {
    interface Listener {
        void accepted();
        void completed(String text,boolean actionReviewRequired);
        default void completed(String text,boolean actionReviewRequired,String nativeResponseLanguage){completed(text,actionReviewRequired);}
        default void completed(String text,boolean actionReviewRequired,String nativeResponseLanguage,String nativeExpression,boolean objectiveFulfilled){completed(text,actionReviewRequired,nativeResponseLanguage);}
        default boolean wantsPresentation(){return false;}
        default boolean presented(CanonicalVoiceDelivery.Presentation actual){return false;}
        default void presentationOnly(){failed("empty");}
        void failed(String state);
    }
    private final AssistantSession session=AssistantSession.INSTANCE;
    private AssistantConversation target;
    private long revision;private String project,conversation;private AssistantConversation.Message question,reply;private boolean submitting;
    private Listener callback;
    private final Runnable observer=this::observe;
    boolean busy(){return callback!=null;}
    boolean submit(Context context,String text,Listener listener){
        return submit(context,text,VoiceLanguageSettings.locale(context),listener);
    }
    boolean submit(Context context,String text,String locale,Listener listener){
        return submit(context,text,locale,null,listener);
    }
    boolean submit(Context context,String text,String locale,NativeConversationAcousticSource.Lease acoustic,Listener listener){
        if(Looper.myLooper()!=Looper.getMainLooper())throw new IllegalStateException("Main thread required");
        if(busy()||session.busy())return false;
        target=session.conversation;project=target.project;conversation=target.id;revision=target.revision+1;callback=listener;
        AssistantConversation expected=target;int previousCount=target.messages.size();submitting=true;
        session.listeners.add(observer);
        try{
            session.sendVoice(context,text,locale,acoustic);
            if(!scopeCurrent()||expected.messages.size()!=previousCount+2){detach();return false;}
            question=expected.messages.get(previousCount);reply=expected.messages.get(previousCount+1);
            if(!"user".equals(question.role)||!"assistant".equals(reply.role)||!text.equals(question.text)){detach();return false;}
            listener.accepted();submitting=false;
            observe();
            return true;
        }catch(RuntimeException failure){detach();throw failure;}finally{submitting=false;}
    }
    private boolean scopeCurrent(){return target!=null&&session.conversation==target&&!session.deletingConversation()&&project.equals(target.project)&&conversation.equals(target.id)&&target.revision==revision;}
    private void observe(){
        if(callback==null||target==null||submitting)return;
        if(!scopeCurrent()){Listener done=callback;detach();done.failed("superseded");return;}
        if(target.running())return;
        AssistantConversation exactOwner=target;String exactProject=project;long exactRevision=revision;
        AssistantConversation.Message original=question,last=reply;int count=target.messages.size();
        boolean exactPair=count>=2&&target.messages.get(count-2)==original&&target.messages.get(count-1)==last;
        Listener done=callback;detach();if(!exactPair){done.failed("superseded");return;}
        // Never forward arbitrary provider state or label an empty terminal
        // message "completed". Preserve canonical cancellation/failure reasons.
        if(last==null){done.failed("missing");return;}
        if(!"assistant".equals(last.role)){done.failed("invalid_role");return;}
        org.json.JSONObject outcome=ControlObjectiveOutcome.restorePresentationSummary(last.nativeOutcomePresentation,last.text);
        boolean settledSurface=last.readableResponse()&&(!"unresolved".equals(last.state)||outcome!=null&&
            !"suspended".equals(outcome.opt("processingState"))&&!"deleted".equals(outcome.opt("processingState")));
        boolean reviewRequired=outcome!=null&&"awaiting-action".equals(outcome.opt("fulfillmentState"))||!last.nativeActionProposalDigest.isEmpty()||last.text.contains("```asterion_action");
        if(reviewRequired){done.completed("",true,last.nativeResponseLanguage,null,false);return;}
        CanonicalVoiceDelivery.Presentation display=done.wantsPresentation()?CanonicalVoiceDelivery.capture(exactOwner,exactProject,exactRevision,original,last,settledSurface):null;
        boolean displayed=false;if(display!=null)try{displayed=display.current()&&done.presented(display);}catch(RuntimeException|LinkageError|OutOfMemoryError unavailable){/* optional foreground presentation cannot replace native speech */}
        if(!settledSurface){
            if(displayed&&display.current()&&(display.hasVisual()||display.artifactAvailable())){done.presentationOnly();return;}
            boolean known="cancelled".equals(last.state)||"interrupted".equals(last.state)||"truncated".equals(last.state)||"suspended".equals(last.state)||"unresolved".equals(last.state);
            done.failed(known?last.state:"failed");return;
        }
        String speech=NativeReadbackText.prose(last.text);if(!VoiceReplyPolicy.hasSpeechText(speech)){if(displayed&&display.current())done.presentationOnly();else done.failed("empty");return;}
        boolean objectiveFulfilled=outcome==null?"completed".equals(last.state):Boolean.TRUE.equals(outcome.opt("objectiveComplete"));
        String expression=AssistantNativeSpeech.expressionForText(last.nativeSpeechExpression,speech);
        // Visible chat completion and exact spoken delivery remain distinct.
        // A settled communicative surface is speakable, even if not yet
        // independently meaningful. Provisional or action proposals are not.
        done.completed(speech,false,last.nativeResponseLanguage,expression,objectiveFulfilled);
    }
    void interrupt(){
        if(callback!=null&&scopeCurrent()&&target.running())
            session.cancel();
        detach();
    }
    private void detach(){session.listeners.remove(observer);target=null;question=null;reply=null;project=null;conversation=null;callback=null;}
}
