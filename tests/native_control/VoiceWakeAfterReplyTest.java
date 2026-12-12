package com.asterion.control;

import android.content.Intent;
import android.os.Handler;
import android.os.SystemClock;
import android.speech.SpeechRecognizer;
import android.speech.tts.TextToSpeech;
import org.json.JSONObject;

/** Synthetic only. A retained request and explicit speaker may settle in either order. */
public final class VoiceWakeAfterReplyTest {
    private static final VoiceDialogueService service=new VoiceDialogueService();
    private static final AssistantSession chat=AssistantSession.INSTANCE;
    private static final String REPLY="synthetic visible answer";
    private static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
    private static void send(String action){service.onStartCommand(new Intent(action),0,1);}
    private static void dispatch()throws Exception{
        var submit=VoiceDialogueService.class.getDeclaredMethod("dispatchNativeOwnerVoice");
        submit.setAccessible(true);submit.invoke(service);
        require(chat.submissions==1&&PendingVoiceStore.claimed,"Missing synthetic native turn");
    }
    private static void complete(){chat.complete(REPLY);Handler.flush();}
    private static void noWake(String reason)throws Exception{
        require(!Handler.waiting(800)&&!service.report().getBoolean("ambient_recognizer_active")
            &&SpeechRecognizer.starts==0,reason);
    }
    public static void main(String[] args)throws Exception{
        String mode=args[0];
        PendingVoiceStore.fixture=true;
        service.prefs.edit().putBoolean(VoiceDialogueService.MUSIC_SAFE_MIGRATION_PREF,true)
            .putBoolean(VoiceDialogueService.ALWAYS_ON_PREF,!mode.equals("disabled")).apply();
        service.onCreate();send("START");Handler.flush();
        try{
            if(!mode.equals("speaker_first"))dispatch();
            String id=service.sayOnly("manual speaker","fr-FR").getString("speech_id");
            Handler.flush();TextToSpeech.events.onStart(TextToSpeech.token);Handler.flush();
            if(mode.equals("speaker_first"))dispatch();
            if(mode.equals("paused"))service.setWakePausedFromOwner(true);
            if(mode.equals("quiet"))service.presence.edit().putBoolean("quiet",true).apply();
            if(mode.equals("reply_first")){
                complete();noWake("Wake overlapped the active manual speaker");
                require(service.report().getBoolean("speaker_active"),"Native completion interrupted the speaker");
            }
            String expected="completed";
            switch(mode){
                case "interrupted":
                    service.interruptAudioFromOwner();expected="interrupted";break;
                case "failed":
                    TextToSpeech.events.onError(TextToSpeech.token);expected="failed";break;
                case "timeout":
                    SystemClock.now+=90000;expected="timed_out";
                    TextToSpeech.events.onDone(TextToSpeech.token);break;
                default:TextToSpeech.events.onDone(TextToSpeech.token);
            }
            Handler.flush();
            JSONObject receipt=service.report().getJSONObject("playback_receipt");
            require(expected.equals(receipt.getString("phase"))&&id.equals(receipt.getString("speech_id"))
                &&!service.report().getBoolean("bounded_cpu_wake_held"),"Manual speaker did not settle independently");
            if(!mode.equals("reply_first")){
                noWake("Wake overlapped the native claim");
                if(mode.equals("unsettled_claim"))PendingVoiceStore.blockClear=true;
                if(mode.equals("denied"))service.syntheticPermission=-1;
                if(mode.equals("stopped"))send("STOP");
                complete();
            }
            JSONObject report=service.report();
            require(chat.submissions==1&&chat.cancels==0&&chat.conversation.messages.size()==1
                &&REPLY.equals(chat.conversation.messages.get(0).text)&&TextToSpeech.queued==1
                &&PendingVoiceStore.writes==0&&!report.getBoolean("assistant_dispatch_active"),
                "Reply was cancelled, replayed or read over explicit speech");
            require(receipt.toString().equals(report.getJSONObject("playback_receipt").toString()),
                "Native completion rewrote the speaker receipt");
            if(mode.equals("unsettled_claim")){
                require(PendingVoiceStore.claimed&&report.getBoolean("retained_voice_requires_review"),
                    "Unsettled voice claim lost review state");noWake("Wake bypassed claim review");return;
            }
            require(PendingVoiceStore.clears==1&&!PendingVoiceStore.claimed,"Submission settlement changed");
            if(mode.equals("stopped")){noWake("Stopped session rearmed");return;}
            require((mode.equals("quiet")?"suppressed_quiet":"suppressed_foreground")
                .equals(report.getString("native_readback_status")),"Reply suppression was lost");
            if(mode.equals("disabled")||mode.equals("paused")){
                noWake("Reply enabled an unrequested or paused wake session");return;
            }
            if(mode.equals("denied")){
                require(!report.getBoolean("background_cpu_wake_held")&&report.getBoolean("wake_blocked_for_permission")
                    &&report.getBoolean("wake_requested"),"Denied wake retained a CPU hold or lost saved intent");
                noWake("Denied session queued wake");return;
            }
            require(Handler.waiting(800)&&SpeechRecognizer.starts==0&&report.getBoolean("wake_requested"),
                "Eligible wake was stranded after the speaker and native request finished");
            switch(mode){
                case "pause_before_retry":
                    service.setWakePausedFromOwner(true);noWake("Pending retry survived Pause");return;
                case "stop_before_retry":
                    send("STOP");noWake("Pending retry survived Stop");return;
                case "deny_before_retry":
                    service.syntheticPermission=-1;Handler.advance(800);
                    noWake("Queued retry ignored permission loss");
                    require(!service.report().getBoolean("background_cpu_wake_held"),"Denied retry retained its hold");return;
                case "replace_with_test":case "replace_with_speaker":
                    if(mode.equals("replace_with_test"))send("TEST");else service.sayOnly("next","en-US");
                    Handler.flush();noWake("Wake retry survived a new foreground request");
                    require(TextToSpeech.queued==2,"New foreground request lost");return;
                default:Handler.advance(800);
            }
            JSONObject resumed=service.report();
            require(SpeechRecognizer.starts==1&&resumed.getBoolean("ambient_recognizer_active")
                &&Handler.waiting(20000)&&!Handler.waiting(800)&&TextToSpeech.queued==1,
                "Saved wake did not resume exactly once");
            require(receipt.toString().equals(resumed.getJSONObject("playback_receipt").toString()),
                "Wake replaced explicit speaker proof");
        }finally{service.onDestroy();Handler.flush();}
    }
}
