package com.asterion.control;

import android.content.Intent;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.speech.SpeechRecognizer;
import android.speech.tts.TextToSpeech;
import org.json.JSONObject;

/** Synthetic elapsed time only. Waiting to inspect a result is not an audio exchange. */
public final class VoiceTerminalTimingTest {
    private static final VoiceDialogueService service=new VoiceDialogueService();
    private static final String REQUEST="ordinary-turn";
    private static final long ORIGIN=SystemClock.now;
    private static void at(long ms){SystemClock.now=ORIGIN+ms;}
    private static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
    private static void send(String action){service.onStartCommand(new Intent(action),0,1);}
    private static JSONObject timing()throws Exception{return service.report().getJSONObject("audio_timing");}
    private static JSONObject interrupted()throws Exception{return service.report().getJSONObject("interrupted_audio_timing");}
    private static void started(){Handler.flush();at(5);TextToSpeech.events.onStart(TextToSpeech.token);Handler.flush();}
    private static void done(){TextToSpeech.events.onDone(TextToSpeech.token);Handler.flush();}
    private static void listening(){
        at(15);done();at(20);SpeechRecognizer.events.onReadyForSpeech(null);
    }
    private static void processing(){
        at(30);SpeechRecognizer.events.onBeginningOfSpeech();at(50);SpeechRecognizer.events.onEndOfSpeech();
    }
    private static void fixed(JSONObject t,String owner,long ms,boolean cancelled)throws Exception{
        require(t.getBoolean("observed")&&owner.equals(t.getString("exchange_id")),"Wrong audio timing owner");
        require(t.getLong("elapsed_ms")==ms,"Expected "+ms+" ms, found "+t.getLong("elapsed_ms")+" ms");
        require(t.getBoolean("terminal")&&t.getBoolean("interrupted")==cancelled,"Wrong final timing state");
        require(!t.toString().contains("sample phrase")&&!t.toString().contains("test result"),"Timing retained text");
    }
    private static void cancelled(String owner,long ms)throws Exception{
        require(!timing().getBoolean("observed"),"Synthetic cancellation identifier reported as real audio");
        fixed(interrupted(),owner,ms,true);
        require(!service.report().getBoolean("bounded_cpu_wake_held")
            &&!service.report().getBoolean("microphone_active"),"Cancellation left audio resources active");
    }
    private static void ambient(String mode)throws Exception{
        if(mode.equals("ambient_denied"))service.syntheticPermission=-1;
        if(mode.equals("ambient_unavailable"))SpeechRecognizer.available=false;
        if(mode.equals("ambient_setup"))SpeechRecognizer.onInstall=()->SystemClock.now+=19;
        Handler.advance(500);
        if(mode.equals("ambient_denied")||mode.equals("ambient_unavailable")){
            require(!timing().getBoolean("observed")&&SpeechRecognizer.starts==0,
                "Unadmitted wake reported an actual timing");return;
        }
        if(mode.equals("ambient_setup")){
            require(timing().getLong("elapsed_ms")==19,"Wake setup latency excluded");
            require(SpeechRecognizer.starts==1,"Wake fixture failed to launch");return;
        }
        String id=service.report().getString("question_id");
        at(520);
        switch(mode){
            case "ambient_pause":service.setWakePausedFromOwner(true);break;
            case "ambient_error":SpeechRecognizer.events.onError(SpeechRecognizer.ERROR_NO_MATCH);break;
            case "ambient_completed":SpeechRecognizer.result("ordinary sample phrase");break;
            default:throw new AssertionError("Unexpected wake fixture");
        }
        at(620);fixed(timing(),id,20,false);
        if(mode.equals("ambient_error")){
            Handler.advance(400);JSONObject fresh=timing();
            require(!id.equals(fresh.getString("exchange_id"))&&!fresh.getBoolean("terminal")
                &&fresh.getLong("elapsed_ms")==0,"Wake retry reused the previous timing");
        }
    }
    public static void main(String[] args)throws Exception{
        String mode=args[0];
        service.prefs.edit().putBoolean(VoiceDialogueService.MUSIC_SAFE_MIGRATION_PREF,true)
            .putBoolean(VoiceDialogueService.ALWAYS_ON_PREF,mode.startsWith("ambient_")).apply();
        service.onCreate();send("START");
        try{
            if(mode.equals("startup_interrupt")){
                send("TEST");at(8);service.interruptAudioFromOwner();at(75);Handler.flush();
                require(!timing().getBoolean("observed")&&!interrupted().getBoolean("observed")
                    &&TextToSpeech.queued==0&&SpeechRecognizer.starts==0,"Cancelled startup invented a timed turn");return;
            }
            Handler.flush();
            if(mode.startsWith("ambient_")){ambient(mode);return;}
            if(mode.equals("direct_mic")||mode.equals("talk_unavailable_speaker")){
                if(mode.equals("direct_mic"))service.beginOwnerVoiceControl("nl-NL");
                else{
                    TextToSpeech.languageStatus=TextToSpeech.LANG_MISSING_DATA;
                    send("TALK");
                }
                String id=service.report().getString("question_id");
                at(15);Handler.flush();at(35);SpeechRecognizer.events.onReadyForSpeech(null);
                at(55);SpeechRecognizer.events.onError(SpeechRecognizer.ERROR_NO_MATCH);
                at(5055);fixed(timing(),id,55,false);
                require(timing().getLong("microphone_ready_ms")==35&&timing().isNull("speaker_start_ms")
                    &&TextToSpeech.queued==0&&SpeechRecognizer.starts==1,
                    "Speech setup or fallback was counted as a second admission");return;
            }
            if(mode.startsWith("test_"))send("TEST");
            else if(mode.startsWith("manual_"))service.sayOnly("sample phrase","en-US");
            else service.ask("sample phrase","en-US",REQUEST);
            String owner=service.report().getString("question_id");
            started();
            switch(mode){
                case "manual_completed":case "manual_failed":{
                    at(15);
                    if(mode.endsWith("failed")){TextToSpeech.events.onError(TextToSpeech.token);Handler.flush();}
                    else done();
                    at(5015);fixed(timing(),owner,15,false);
                    fixed(service.report().getJSONObject("playback_receipt").getJSONObject("audio_timing"),owner,15,false);
                    require(timing().isNull("speaker_playback_ms")==mode.endsWith("failed"),"Incorrect speaker proof");return;
                }
                case "manual_interrupt":case "question_interrupt":case "test_interrupt":
                    at(11);service.interruptAudioFromOwner();at(100);done();cancelled(owner,11);
                    require(interrupted().getLong("speaker_start_ms")==5&&interrupted().isNull("speaker_playback_ms")
                        &&SpeechRecognizer.starts==0,"Late completion mutated interrupted playback");
                    if(mode.startsWith("test_")||mode.startsWith("manual_")){
                        String key=mode.startsWith("test_")?"local_test_receipt":"playback_receipt";
                        fixed(service.report().getJSONObject(key).getJSONObject("audio_timing"),owner,11,true);
                    }
                    return;
                case "manual_worker_stop":
                    at(31);Looper.worker=true;VoiceDialogueService.stopFromOwnerApi(service);Looper.worker=false;
                    at(531);Handler.flush();done();
                    fixed(timing(),owner,31,true);fixed(interrupted(),owner,31,true);
                    fixed(service.report().getJSONObject("playback_receipt").getJSONObject("audio_timing"),owner,31,true);return;
                case "question_timeout":
                    Handler.advance(90000);at(100000);done();fixed(timing(),owner,90000,false);
                    require(!service.report().getBoolean("speaker_finished")&&SpeechRecognizer.starts==0,
                        "Late completion advanced a timed-out turn");return;
            }
            listening();
            switch(mode){
                case "question_failed":
                    at(42);SpeechRecognizer.events.onError(SpeechRecognizer.ERROR_NO_MATCH);at(5042);
                    fixed(timing(),owner,42,false);return;
                case "question_reuse":
                    at(28);service.interruptAudioFromOwner();at(38);SpeechRecognizer.result("test result");
                    at(40);service.ask("replacement","fr-FR",REQUEST);Handler.flush();
                    at(47);TextToSpeech.events.onStart(TextToSpeech.token);Handler.flush();
                    at(60);done();at(82);SpeechRecognizer.result("new answer");
                    require(timing().getLong("speaker_start_ms")==7&&timing().getLong("speaker_playback_ms")==13,
                        "Same ID reused the stopped turn's timestamps");
                    require(!interrupted().getBoolean("observed"),"Previous interruption survived new admission");
                    fixed(timing(),owner,42,false);return;
                case "question_interrupt_listening":
                    at(28);service.interruptAudioFromOwner();at(500);SpeechRecognizer.result("test result");
                    cancelled(owner,28);
                    require(interrupted().getLong("microphone_ready_ms")==20&&interrupted().isNull("final_recognition_ms")
                        &&service.report().getString("transcript").isEmpty(),"Late result changed cancellation evidence");return;
                case "test_permission":
                    at(65);service.syntheticPermission=-1;SpeechRecognizer.result("test result");at(5065);
                    fixed(timing(),owner,65,false);
                    fixed(service.report().getJSONObject("local_test_receipt").getJSONObject("audio_timing"),owner,65,false);
                    require(timing().isNull("final_recognition_ms"),"Denied result counted");return;
            }
            processing();
            if(mode.equals("question_live")){
                at(56);require(timing().getLong("elapsed_ms")==56,"Processing frozen before final result");
                at(67);require(timing().getLong("elapsed_ms")==67,"Active processing did not advance");return;
            }
            at(70);SpeechRecognizer.result("test result");
            switch(mode){
                case "question_answered":case "test_answered":break;
                case "question_acknowledged":at(251);service.acknowledge(REQUEST);break;
                case "question_stop_after_answer":at(251);send("STOP");break;
                default:throw new AssertionError("Unexpected fixture");
            }
            at(5070);fixed(timing(),owner,70,false);
            require(timing().getLong("speech_duration_ms")==20&&timing().getLong("final_recognition_after_speech_ms")==20
                &&timing().getLong("final_recognition_ms")==70&&!interrupted().getBoolean("observed"),
                "Later inspection, acknowledgement or Stop rewrote recognition timing");
            if(mode.startsWith("test_"))
                fixed(service.report().getJSONObject("local_test_receipt").getJSONObject("audio_timing"),owner,70,false);
        }finally{Looper.worker=false;service.onDestroy();Handler.flush();}
    }
}
