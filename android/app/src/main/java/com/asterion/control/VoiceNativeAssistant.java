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
        void failed(String state);
    }
    private final AssistantSession session=AssistantSession.INSTANCE;
    private AssistantConversation target;
    private long revision;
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
        target=session.conversation;revision=target.revision+1;callback=listener;
        session.listeners.add(observer);
        try{
            session.sendVoice(context,text,locale,acoustic);
            if(target.revision!=revision){detach();return false;}
            listener.accepted();
            observe();
            return true;
        }catch(RuntimeException failure){detach();throw failure;}
    }
    private void observe(){
        if(callback==null||target==null)return;
        if(target.revision!=revision){Listener done=callback;detach();done.failed("superseded");return;}
        if(target.running())return;
        AssistantConversation.Message last=target.messages.isEmpty()?null:target.messages.get(target.messages.size()-1);
        Listener done=callback;detach();
        // Never forward arbitrary provider state or label an empty terminal
        // message "completed". Preserve canonical cancellation/failure reasons.
        if(last==null){done.failed("missing");return;}
        if(!"assistant".equals(last.role)){done.failed("invalid_role");return;}
        org.json.JSONObject outcome=ControlObjectiveOutcome.restorePresentationSummary(last.nativeOutcomePresentation,last.text);
        boolean settledUseful="completed".equals(last.state)||"unresolved".equals(last.state)&&outcome!=null&&Boolean.TRUE.equals(outcome.opt("meaningfulAnswerDelivered"))&&
            !"suspended".equals(outcome.opt("processingState"))&&!"deleted".equals(outcome.opt("processingState"));
        boolean reviewRequired=outcome!=null&&"awaiting-action".equals(outcome.opt("fulfillmentState"))||!last.nativeActionProposalDigest.isEmpty()||last.text.contains("```asterion_action");
        if(reviewRequired){done.completed("",true,last.nativeResponseLanguage,null,false);return;}
        if(!settledUseful){
            boolean known="cancelled".equals(last.state)||"interrupted".equals(last.state)||"truncated".equals(last.state)||"suspended".equals(last.state)||"unresolved".equals(last.state);
            done.failed(known?last.state:"failed");return;
        }
        String speech=NativeReadbackText.prose(last.text);if(!VoiceReplyPolicy.hasSpeechText(speech)){done.failed("empty");return;}
        boolean objectiveFulfilled=outcome==null?"completed".equals(last.state):Boolean.TRUE.equals(outcome.opt("objectiveComplete"));
        String expression=AssistantNativeSpeech.expressionForText(last.nativeSpeechExpression,speech);
        // Visible chat completion and exact spoken delivery remain distinct.
        // Useful settled partial answers are speakable, native suspended
        // provisional answers and proposals are not.
        done.completed(speech,false,last.nativeResponseLanguage,expression,objectiveFulfilled);
    }
    void interrupt(){
        if(callback!=null&&session.conversation==target&&target.revision==revision&&target.running())
            session.cancel();
        detach();
    }
    private void detach(){session.listeners.remove(observer);target=null;callback=null;}
}
