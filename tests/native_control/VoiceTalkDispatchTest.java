package com.asterion.control;

import android.content.Intent;
import android.os.Handler;
import android.os.Looper;
import android.speech.SpeechRecognizer;
import android.speech.tts.TextToSpeech;
import org.json.JSONObject;

/** Exercise the exact report used by the phone. No audio, storage, permissions or dispatch. */
public final class VoiceTalkDispatchTest {
    private static final VoiceDialogueService service=new VoiceDialogueService();
    private static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
    private static void send(String action){service.onStartCommand(new Intent(action),0,1);}
    private static void startSpeech(){Handler.flush();TextToSpeech.events.onStart(TextToSpeech.token);Handler.flush();}
    private static void done(){TextToSpeech.events.onDone(TextToSpeech.token);Handler.flush();}
    private static void dispatch(String expected)throws Exception{
        JSONObject r=service.report();
        String actual=r.getString("last_voice_dispatch");
        require(expected.equals(actual),"Expected "+expected+" but received "+actual+
            " phase="+r.getString("phase")+" mic="+r.getBoolean("microphone_active")+
            " owner="+r.getBoolean("voice_control_active"));
    }
    private static void settled(String phase)throws Exception{
        JSONObject r=service.report();
        require(phase.equals(r.getString("phase"))&&!r.getBoolean("voice_control_active")
            &&!r.getBoolean("microphone_active")&&!r.getBoolean("bounded_cpu_wake_held")
            &&!r.getBoolean("voice_request_awaiting_send")&&!r.getBoolean("assistant_dispatch_active"),
            "Talk has not actually settled");
        dispatch("owner_speech_not_submitted");
    }
    public static void main(String[] args)throws Exception{
        String mode=args[0];
        boolean direct=mode.equals("queued_direct")||mode.equals("direct_no_match");
        service.prefs.edit().putBoolean(VoiceDialogueService.MUSIC_SAFE_MIGRATION_PREF,true)
            .putBoolean(VoiceDialogueService.ALWAYS_ON_PREF,mode.equals("wake_after_error")).apply();
        service.onCreate();send("START");Handler.flush();
        try{
            if(mode.equals("rejected_talk")){
                service.sayOnly("ordinary playback","en-US");
                try{service.beginOwnerVoiceControl("en-US");throw new AssertionError("Overlapping talk admitted");}
                catch(IllegalStateException expected){}
                dispatch("not_started");return;
            }
            if(direct)service.beginOwnerVoiceControl("nl-NL");else send("TALK");
            if(mode.startsWith("queued_")){
                require(SpeechRecognizer.starts==0&&TextToSpeech.queued==0,"Admission fixture already ran");
                dispatch("owner_speech_requested");return;
            }
            if(mode.equals("provider_error"))SpeechRecognizer.onFactory=()->{throw new IllegalStateException();};
            if(direct)Handler.flush();
            else{
                startSpeech();
                switch(mode){
                    case "invitation_active":
                        require(service.report().getBoolean("speaker_active"),"No spoken invitation");
                        dispatch("owner_speech_requested");return;
                    case "prompt_error":
                        TextToSpeech.events.onError(TextToSpeech.token);Handler.flush();settled("failed");return;
                    case "prompt_timeout":Handler.advance(90000);settled("failed");return;
                    default:done();
                }
            }
            if(mode.equals("provider_error")){settled("failed");return;}
            if(mode.equals("provider_pending")){
                require(SpeechRecognizer.starts==1&&!service.report().getBoolean("microphone_active"),
                    "Provider readiness already confirmed");
                dispatch("owner_speech_requested");return;
            }
            SpeechRecognizer.events.onReadyForSpeech(null);
            switch(mode){
                case "ready":
                    require(service.report().getBoolean("microphone_active"),"Provider did not become ready");
                    dispatch("listening_for_owner");return;
                case "ready_while_revoked":
                    service.syntheticPermission=-1;dispatch("owner_speech_permission_required");return;
                case "endpoint":
                    SpeechRecognizer.events.onEndOfSpeech();
                    require(!service.report().getBoolean("microphone_active")&&Handler.waiting(45000),
                        "Endpoint did not leave the result window open");
                    dispatch("recognizing_owner_speech");return;
                case "mic_timeout":Handler.advance(45000);settled("failed");return;
                case "permission":
                    SpeechRecognizer.events.onError(SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS);
                    settled("permission_required");return;
                case "empty_final":SpeechRecognizer.result("   ");settled("failed");return;
                case "interrupted":service.interruptAudioFromOwner();dispatch("audio_interrupted_by_owner");return;
                case "stopped":send("STOP");settled("stopping");return;
                case "worker_stop":
                    Looper.worker=true;
                    try{VoiceDialogueService.stopFromOwnerApi(service);}finally{Looper.worker=false;}
                    dispatch("owner_speech_not_submitted");Handler.flush();settled("stopping");return;
                case "save_denied":
                    SpeechRecognizer.result("synthetic phrase");dispatch("recognized_not_persisted");return;
                case "no_match":case "direct_no_match":case "wake_after_error":case "another_talk":
                case "question_answer":case "test_answer":break;
                default:throw new AssertionError("Unknown Talk dispatch fixture");
            }
            SpeechRecognizer.events.onError(SpeechRecognizer.ERROR_NO_MATCH);
            switch(mode){
                case "wake_after_error":
                    Handler.advance(800);SpeechRecognizer.events.onReadyForSpeech(null);
                    require(service.report().getBoolean("ambient_recognizer_active")
                        &&service.report().getBoolean("microphone_active"),"Wake did not independently resume");
                    dispatch("owner_speech_not_submitted");return;
                case "another_talk":
                    send("TALK");startSpeech();done();SpeechRecognizer.events.onReadyForSpeech(null);
                    dispatch("listening_for_owner");service.interruptAudioFromOwner();
                    dispatch("audio_interrupted_by_owner");return;
                case "question_answer":case "test_answer":
                    boolean test=mode.equals("test_answer");
                    if(test)send("TEST");else service.ask("synthetic question","en-US","other-question");
                    startSpeech();done();SpeechRecognizer.events.onReadyForSpeech(null);
                    SpeechRecognizer.result("synthetic answer");
                    require("answered".equals(service.report().getString("phase"))
                        &&service.report().getBoolean("answer_pending_ack")!=test,"Wrong answer ownership");
                    dispatch("owner_speech_not_submitted");return;
                default:settled("failed");
            }
        }finally{
            service.onDestroy();Handler.flush();
            require(AssistantSession.INSTANCE.submissions==0&&PendingVoiceStore.clearAttempts==0
                &&PendingVoiceStore.writes==(mode.equals("save_denied")?1:0),
                "A Talk status transition caused unexpected retention or submission");
        }
    }
}
