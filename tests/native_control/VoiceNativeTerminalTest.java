package com.asterion.control;

import android.content.Intent;
import android.os.Handler;
import android.speech.SpeechRecognizer;
import android.speech.tts.TextToSpeech;
import org.json.JSONObject;

/** Exact inert claim only. No live assistant, credentials, microphone or speech engine. */
public final class VoiceNativeTerminalTest {
    private static final VoiceDialogueService service=new VoiceDialogueService();
    private static final AssistantSession chat=AssistantSession.INSTANCE;
    private static final String ACTION="\u0060\u0060\u0060asterion_action\nsynthetic-proposal\n\u0060\u0060\u0060";
    private static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
    private static void create(boolean wake,boolean defer)throws Exception{
        PendingVoiceStore.fixture=true;
        service.prefs.edit().putBoolean(VoiceDialogueService.MUSIC_SAFE_MIGRATION_PREF,true)
            .putBoolean(VoiceDialogueService.ALWAYS_ON_PREF,wake).apply();
        service.onCreate();service.onStartCommand(new Intent("START"),0,1);Handler.flush();
        if(defer)return;
        var submit=VoiceDialogueService.class.getDeclaredMethod("dispatchNativeOwnerVoice");
        submit.setAccessible(true);submit.invoke(service);
        require(chat.submissions==1&&PendingVoiceStore.claimed&&chat.listeners.size()==1,
            "No synthetic native submission");
    }
    private static void retry(java.util.concurrent.ExecutorService worker,long delay)throws Exception{
        Handler.runTimer(delay);
        worker.submit(()->{}).get(2,java.util.concurrent.TimeUnit.SECONDS);
        Handler.flush();
    }
    private static void end(String role,String state,String text){
        chat.conversation.generating=false;
        if(role!=null){
            var response=new AssistantConversation.Message(text);
            response.role=role;response.state=state;
            chat.conversation.messages.add(response);
        }
        var copy=java.util.Set.copyOf(chat.listeners);
        for(var callback:copy)callback.run();
        // A stale notification must not release, resubmit or speak twice.
        for(var callback:copy)callback.run();
        Handler.flush();
        require(chat.listeners.isEmpty()&&chat.submissions==1&&chat.cancels==0&&PendingVoiceStore.writes==0
            &&PendingVoiceStore.clearAttempts==(PendingVoiceStore.claimReplaced||PendingVoiceStore.claimUnreadable?0:1),
            "Terminal observer did not settle once");
        if(role!=null){
            var message=chat.conversation.messages.get(0);
            require(java.util.Objects.equals(message.text,text)&&role.equals(message.role)&&state.equals(message.state),
                "Voice evidence modified the canonical message");
        }
    }
    public static void main(String[] args)throws Exception{
        String mode=args[0];
        boolean blocked=mode.contains("blocked"),manual=mode.contains("manual");
        boolean quiet=mode.contains("quiet"),wake=mode.startsWith("wake_");
        create(wake,mode.startsWith("source_"));
        try{
            if(mode.startsWith("source_")){
                var composer=chat.conversation;
                if(mode.equals("source_research"))composer.researchSelection=new Object();
                else composer.pendingSourceId="chat-document";
                var workerField=VoiceDialogueService.class.getDeclaredField("voiceControlWorker");
                workerField.setAccessible(true);
                var worker=(java.util.concurrent.ExecutorService)workerField.get(service);
                android.os.SystemClock.now=30000;
                retry(worker,600);
                JSONObject held=service.report();
                require(chat.submissions==0&&!PendingVoiceStore.claimed&&held.getBoolean("voice_request_awaiting_send")
                    &&"native_waiting_for_chat_source".equals(held.getString("last_voice_dispatch"))
                    &&(mode.equals("source_research")?composer.researchSelection!=null:"chat-document".equals(composer.pendingSourceId)),
                    "Voice took Chat’s selected source or lost the spoken request");
                composer.pendingSourceId="";composer.researchSelection=null;
                if(mode.equals("source_stop")){
                    service.onStartCommand(new Intent("STOP"),0,2);Handler.advance(1400);
                    require(chat.submissions==0&&!PendingVoiceStore.claimed,"Stop submitted the held voice request");
                    return;
                }
                if(mode.equals("source_switched")){
                    composer.id="chat-two";retry(worker,1400);
                    require(chat.submissions==0&&!PendingVoiceStore.claimed
                        &&"native_waiting_for_original_chat".equals(service.report().getString("last_voice_dispatch")),
                        "A different conversation received the deferred request");
                    composer.id="chat-one";
                }
                retry(worker,1400);
                require(chat.submissions==1&&PendingVoiceStore.claimed&&!service.report().getBoolean("voice_request_awaiting_send"),
                    "Voice did not resume once the original Chat released its source");
                end("assistant","completed","Response to deferred voice request");
                require(TextToSpeech.queued==1&&PendingVoiceStore.clears==1,"Resumed speech did not settle once");
                return;
            }
            if(mode.startsWith("claim_")){
                PendingVoiceStore.claimReplaced=mode.equals("claim_replaced");
                PendingVoiceStore.claimUnreadable=mode.equals("claim_unavailable");
                end("assistant","completed","Do not read a stale reply");
                JSONObject result=service.report();
                require(!result.getBoolean("assistant_dispatch_active")&&result.getBoolean("retained_voice_review_available")
                    &&"blocked_claim".equals(result.getString("native_readback_status"))
                    &&"claim_unverified".equals(result.getString("native_response_status"))
                    &&PendingVoiceStore.claimed&&PendingVoiceStore.clears==0&&TextToSpeech.queued==0
                    &&SpeechRecognizer.starts==0&&!result.toString().contains("private claim diagnostic"),
                    "Receipt loss left a stuck submission, leaked a stale reply, or changed the replacement claim");
                return;
            }
            if(mode.equals("readback_error")){
                require("pending".equals(service.report().getString("native_response_status")),
                    "Accepted request lacks pending evidence");
                end("assistant","completed","visible synthetic answer");
                TextToSpeech.events.onError(TextToSpeech.token);Handler.flush();
                JSONObject r=service.report();
                require("completed".equals(r.getString("native_response_status"))
                    &&"failed".equals(r.getString("native_readback_status"))
                    &&"native_response_completed".equals(r.getString("last_voice_dispatch"))
                    &&!r.getBoolean("speaker_finished"),"Speaker failure rewrote a completed native text result");
                return;
            }
            if(quiet)service.presence.edit().putBoolean("quiet",true).apply();
            String speechId="";
            if(manual){
                speechId=service.sayOnly("manual","en-US").getString("speech_id");Handler.flush();
                TextToSpeech.events.onStart(TextToSpeech.token);Handler.flush();
            }
            PendingVoiceStore.blockClear=blocked;
            PendingVoiceStore.clearUnavailable=mode.contains("throw");
            String role="assistant",state="completed",text="synthetic answer",outcome;
            switch(mode){
                case "empty":case "quiet_empty":case "manual_empty":case "blocked_empty":
                    text="";outcome="empty";break;
                case "blank":text=" \t\n";outcome="empty";break;
                case "null_text":text=null;outcome="empty";break;
                case "format":text="\u00a0\u200b\u202f\u2060";outcome="empty";break;
                case "missing":role=null;outcome="missing";break;
                case "wrong_role":role="user";outcome="invalid_role";break;
                case "superseded":chat.conversation.revision++;outcome="superseded";break;
                case "cancelled":case "blocked_cancelled":state="cancelled";text="";outcome=state;break;
                case "interrupted":case "truncated":state=mode;outcome=state;break;
                case "suspended":case "wake_suspended":case "blocked_suspended":
                    state="suspended";text="Waiting for resources.";outcome=state;break;
                case "unresolved":case "manual_unresolved":
                    state="unresolved";text="Evidence conflicts.";outcome=state;break;
                case "unknown":state="synthetic-private-diagnostic";outcome="failed";break;
                case "failed":case "wake_failed":case "wake_blocked_failed":
                case "wake_manual_failed":case "blocked_manual_failed":case "blocked_throw_failed":
                    state="failed";text="";outcome=state;break;
                case "review":case "quiet_review":case "blocked_review":case "blocked_throw_review":
                    text=ACTION;outcome="completed";break;
                case "ordinary":outcome="completed";break;
                default:throw new AssertionError("Unexpected terminal fixture");
            }
            end(role,state,text);
            JSONObject r=service.report();
            boolean review=mode.contains("review"),success=outcome.equals("completed");
            require(!r.getBoolean("assistant_dispatch_active")&&SpeechRecognizer.starts==0,
                "Terminal request remained busy or started another provider");
            require(r.getBoolean("native_response_review_required")==review,"Incorrect action review state");
            require(PendingVoiceStore.claimed==blocked&&PendingVoiceStore.clears==(blocked?0:1)
                &&r.getBoolean("retained_voice_requires_review")==blocked,"Claim review status lost");
            if(blocked){
                require("native_submission_cleanup_requires_review".equals(r.getString("last_voice_dispatch"))
                    &&"blocked_claim".equals(r.getString("native_readback_status"))&&!Handler.waiting(800),
                    "Failed claim cleanup was hidden or automatically retried");
                require(outcome.equals(r.getString("native_response_status")),
                    "Blocked cleanup erased the originating terminal result");
            }else{
                require(("native_response_"+outcome).equals(r.getString("last_voice_dispatch")),
                    "Incorrect native response disposition: "+r.getString("last_voice_dispatch"));
                require(!r.toString().contains("synthetic-private-diagnostic"),"Raw provider state escaped");
            }
            if(manual){
                require(TextToSpeech.queued==1&&r.getBoolean("audio_interruptible")&&r.getBoolean("speaker_active")
                    &&!Handler.waiting(800),"Response failure disturbed manual playback");
                TextToSpeech.events.onDone(TextToSpeech.token);Handler.flush();
                var receipt=service.report().getJSONObject("playback_receipt");
                require(speechId.equals(receipt.getString("speech_id"))&&"completed".equals(receipt.getString("phase")),
                    "Unrelated manual speaker receipt changed");
            }else if(!blocked&&(outcome.equals("suspended")||outcome.equals("unresolved"))){
                require("ready".equals(r.getString("phase"))&&outcome.equals(r.getString("native_response_status"))
                    &&r.getString("error").contains(outcome)&&TextToSpeech.queued==0&&!r.getBoolean("speaker_finished")
                    &&!r.getBoolean("bounded_cpu_wake_held"),
                    "An incomplete objective failed the voice transport, spoke a partial, or retained its CPU grant");
            }else if(!success||blocked){
                require(TextToSpeech.queued==0&&"failed".equals(r.getString("phase"))
                    &&!r.getBoolean("speaker_finished"),"Invalid response marked ready or played");
            }else if(quiet){
                require(TextToSpeech.queued==0&&"suppressed_quiet".equals(r.getString("native_readback_status")),
                    "Quiet response spoke or lost its receipt");
            }else{
                require(TextToSpeech.queued==1&&"queued".equals(r.getString("native_readback_status"))
                    &&!r.getString("question").contains("synthetic-proposal"),"Valid preview missing or spoke a proposal");
            }
            if(wake&&!blocked)require(Handler.waiting(800),"Settled failure stranded existing authorized wake");
        }finally{service.onDestroy();Handler.flush();}
    }
}
