package com.asterion.control;

import android.content.Context;
import android.os.Looper;

/** Voice transport to the EXISTING canonical assistant. No model or tool engine duplicated. */
final class VoiceNativeAssistant {
    interface Listener {
        void accepted();
        void completed(String text,boolean actionReviewRequired);
        default void completed(String text,boolean actionReviewRequired,String nativeResponseLanguage){completed(text,actionReviewRequired);}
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
        if(Looper.myLooper()!=Looper.getMainLooper())throw new IllegalStateException("Main thread required");
        if(busy()||session.busy())return false;
        target=session.conversation;revision=target.revision+1;callback=listener;
        session.listeners.add(observer);
        try{
            session.sendVoice(context,text,locale);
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
        if(!"completed".equals(last.state)){
            // The voice exchange can settle while the native objective remains open.
            // These canonical states carry no speakable answer and are not transport faults.
            boolean known="cancelled".equals(last.state)||"interrupted".equals(last.state)||"truncated".equals(last.state)
                ||"suspended".equals(last.state)||"unresolved".equals(last.state);
            done.failed(known?last.state:"failed");return;
        }
        if(!VoiceReplyPolicy.hasSpeechText(last.text)){done.failed("empty");return;}
        // Never speak or execute an assistant action block. The canonical
        // workspace already provides explicit owner review of tool proposals.
        int marker=last.text.indexOf("```asterion_action");
        String speech=marker<0?last.text:last.text.substring(0,marker).trim();
        done.completed(speech,marker>=0,last.nativeResponseLanguage);
    }
    void interrupt(){
        if(callback!=null&&session.conversation==target&&target.revision==revision&&target.running())
            session.cancel();
        detach();
    }
    private void detach(){session.listeners.remove(observer);target=null;callback=null;}
}
