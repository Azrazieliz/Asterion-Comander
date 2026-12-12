package com.asterion.control;

import android.content.Intent;
import android.os.Bundle;
import android.os.Handler;
import android.os.SystemClock;
import android.speech.RecognitionListener;
import android.speech.SpeechRecognizer;
import android.speech.tts.TextToSpeech;
import org.json.JSONObject;

/** The follow-up window belongs to uninterrupted wake listening, not the next foreground turn.
 * Inert save() counts attempts then rejects them. No synthetic text can be retained or submitted. */
public final class VoiceWakeFollowupTest {
    private static final VoiceDialogueService service=new VoiceDialogueService();
    private static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
    private static void send(String action){service.onStartCommand(new Intent(action),0,1);Handler.flush();}
    private static void play(){
        Handler.flush();TextToSpeech.events.onStart(TextToSpeech.token);Handler.flush();
        TextToSpeech.events.onDone(TextToSpeech.token);Handler.flush();
    }
    private static void resume(long delay)throws Exception{
        Handler.advance(delay);
        JSONObject r=service.report();
        require(r.getBoolean("ambient_recognizer_active")&&r.getBoolean("always_listening_enabled")
            &&r.getBoolean("wake_requested")&&r.getBoolean("background_cpu_wake_held")
            &&!r.getBoolean("bounded_cpu_wake_held")&&Handler.waiting(20000),
            "Previously requested wake did not resume independently");
    }
    private static void bareWake(int count)throws Exception{
        SpeechRecognizer.result("Asterion");
        JSONObject r=service.report();
        require(r.getInt("recognized_wake_count")==count&&Handler.waiting(300)
            &&r.getString("transcript").isEmpty()&&PendingVoiceStore.writes==0,
            "Bare wake was not recognized or escaped to persistence");
    }
    private static void finish(boolean expected,boolean prefixed,int wakeCount)throws Exception{
        SpeechRecognizer.result(prefixed?"Asterion, synthetic phrase":"synthetic phrase");
        JSONObject r=service.report();
        require(PendingVoiceStore.writes==(expected?1:0),expected?
            "Independent wake follow-up no longer reached the disabled save boundary":
            "An unrelated phrase reached the disabled save boundary after a separate audio turn");
        require(r.getString("transcript").isEmpty()&&!r.getBoolean("microphone_active")
            &&!r.getBoolean("voice_request_awaiting_send")&&r.getInt("recognized_wake_count")==wakeCount
            &&SpeechRecognizer.destroys==SpeechRecognizer.starts,"Wake result leaked text, attempt or pending request");
        if(expected)require("recognized_not_persisted".equals(r.getString("last_voice_dispatch")),
            "Synthetic fixture did not deny recording");
        else require("ambient_ready".equals(r.getString("phase"))&&Handler.waiting(300),
            "Non-command interrupted ordinary wake monitoring");
    }
    public static void main(String[] args)throws Exception{
        String mode=args[0];
        service.prefs.edit().putBoolean(VoiceDialogueService.MUSIC_SAFE_MIGRATION_PREF,true)
            .putBoolean(VoiceDialogueService.ALWAYS_ON_PREF,true).apply();
        service.onCreate();send("START");
        try{
            resume(500);bareWake(1);
            long wakeTime=SystemClock.now;
            RecognitionListener old=SpeechRecognizer.events;
            if(mode.equals("speaker_active")||mode.equals("speaker_endpoint")){
                resume(300);old=SpeechRecognizer.events;old.onReadyForSpeech(null);
                if(mode.equals("speaker_endpoint"))old.onEndOfSpeech();
            }
            switch(mode){
                case "ordinary":case "expired":case "boundary":case "retry":case "repeated_wake":
                    resume(300);
                    if(mode.equals("retry")){SpeechRecognizer.events.onError(SpeechRecognizer.ERROR_NO_MATCH);resume(400);}
                    if(mode.equals("repeated_wake")){
                        SystemClock.now=wakeTime+11999;bareWake(2);resume(300);finish(true,false,2);return;
                    }
                    if(mode.equals("expired"))SystemClock.now=wakeTime+12001;
                    if(mode.equals("boundary"))SystemClock.now=wakeTime+12000;
                    finish(!mode.equals("expired"),false,1);return;
                case "rejected_speaker":
                    try{service.sayOnly("  ","en-US");throw new AssertionError("Blank speaker request admitted");}
                    catch(IllegalArgumentException expected){}
                    resume(300);finish(true,false,1);return;
                case "pause_resume":
                    service.setWakePausedFromOwner(true);service.setWakePausedFromOwner(false);resume(250);break;
                case "permission_resume":
                    resume(300);SpeechRecognizer.events.onError(SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS);
                    require(service.report().getBoolean("wake_blocked_for_permission"),"Provider denial not recorded");
                    service.setWakePausedFromOwner(false);resume(250);break;
                case "question_answer":case "question_error":
                    service.ask("synthetic question","en-US","foreground-question");play();
                    if(mode.equals("question_answer")){
                        SpeechRecognizer.result("unrelated answer");
                        require(service.report().getBoolean("answer_pending_ack")&&!Handler.waiting(300),
                            "Wake cleared a protected answer");
                        service.acknowledge("foreground-question");resume(600);
                    }else{SpeechRecognizer.events.onError(SpeechRecognizer.ERROR_NO_MATCH);resume(800);}
                    break;
                case "test_answer":case "test_error":
                    send("TEST");play();
                    if(mode.equals("test_answer")){SpeechRecognizer.result("test answer");resume(1500);}
                    else{SpeechRecognizer.events.onError(SpeechRecognizer.ERROR_NO_MATCH);resume(800);}
                    require((mode.equals("test_answer")?"answered":"failed").equals(
                        service.report().getJSONObject("local_test_receipt").getString("phase")),
                        "Wake replaced terminal test evidence");
                    break;
                case "talk_error":case "direct_error":
                    if(mode.equals("talk_error")){send("TALK");play();}
                    else{service.beginOwnerVoiceControl("nl-NL");Handler.flush();}
                    SpeechRecognizer.events.onError(SpeechRecognizer.ERROR_NO_MATCH);resume(800);break;
                case "speaker_gap":case "speaker_active":case "speaker_endpoint":case "speaker_error":
                case "speaker_interrupt":case "speaker_retry":case "new_wake":case "new_followup":
                    service.sayOnly("synthetic playback","en-US");Handler.flush();
                    if(mode.equals("speaker_error")){TextToSpeech.events.onError(TextToSpeech.token);Handler.flush();}
                    else if(mode.equals("speaker_interrupt"))service.interruptAudioFromOwner();
                    else play();
                    resume(800);
                    if(mode.equals("speaker_retry")){SpeechRecognizer.events.onError(SpeechRecognizer.ERROR_NO_MATCH);resume(400);}
                    if(mode.equals("new_wake")){finish(true,true,2);return;}
                    if(mode.equals("new_followup")){bareWake(2);resume(300);finish(true,false,2);return;}
                    break;
                default:throw new AssertionError("Unknown wake follow-up case");
            }
            require(SystemClock.now-wakeTime<12000,"Test accidentally crossed the original wake window");
            Bundle late=new Bundle();late.phrase="Asterion";old.onResults(late);
            require(service.report().getInt("recognized_wake_count")==1,"Stale recognizer rearmed follow-up");
            finish(false,false,1);
        }finally{
            service.onDestroy();Handler.flush();
            require(AssistantSession.INSTANCE.submissions==0&&PendingVoiceStore.clearAttempts==0,
                "No dispatch or stored claims are allowed in this fixture");
        }
    }
}
