package com.asterion.control;

import android.content.Intent;
import android.os.Handler;
import android.os.SystemClock;
import android.speech.SpeechRecognizer;
import android.speech.tts.TextToSpeech;
import org.json.JSONObject;

/** Simulated callback timestamps and a delayed main queue, never physical audio timings. */
public final class VoiceCallbackTimingTest {
    private static final VoiceDialogueService service=new VoiceDialogueService();
    private static final long ORIGIN=SystemClock.now;
    private static void at(long ms){SystemClock.now=ORIGIN+ms;}
    private static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
    private static void send(String action){service.onStartCommand(new Intent(action),0,1);}
    private static void start(){TextToSpeech.events.onStart(TextToSpeech.token);}
    private static void done(){TextToSpeech.events.onDone(TextToSpeech.token);}
    private static JSONObject evidence(String mode)throws Exception{
        JSONObject r=service.report();
        if(mode.startsWith("test_"))return r.getJSONObject("local_test_receipt");
        if(mode.startsWith("manual_"))return r.getJSONObject("playback_receipt");
        return r;
    }
    private static void checkTiming(JSONObject r,long start,long duration,long startLag,long endLag)throws Exception{
        JSONObject t=r.getJSONObject("audio_timing");
        require(t.getLong("speaker_start_ms")==start,"Handler wait counted as startup: start="
            +t.optLong("speaker_start_ms")+"ms, playback="+t.optLong("speaker_playback_ms")+"ms");
        require(t.getLong("speaker_playback_ms")==duration,"Speaker interval measured between Handler deliveries");
        require(t.getLong("speaker_start_handling_lag_ms")==startLag
            &&t.getLong("speaker_finish_handling_lag_ms")==endLag,"Callback handling delays missing or conflated");
        require(r.getBoolean("speaker_started")&&r.getBoolean("speaker_finished"),"Accepted callbacks lost");
    }
    private static void unconfirmed(JSONObject r,boolean started)throws Exception{
        JSONObject t=r.getJSONObject("audio_timing");
        require(!r.getBoolean("speaker_finished")&&t.isNull("speaker_playback_ms")
            &&t.isNull("speaker_finish_handling_lag_ms")&&SpeechRecognizer.starts==0,
            "Cancelled or unconfirmed completion qualified playback or opened a microphone");
        require(r.getBoolean("speaker_started")==started,"Stale start crossed cancellation");
        if(started)require(t.getLong("speaker_start_ms")==11&&t.getLong("speaker_start_handling_lag_ms")==10,
            "Lost accepted start proof at cancellation");
        else require(t.isNull("speaker_start_ms")&&t.isNull("speaker_start_handling_lag_ms"),
            "Invented timing for a rejected callback");
    }
    public static void main(String[] args)throws Exception{
        String mode=args[0];
        PendingVoiceStore.fixture=mode.startsWith("native_");
        service.prefs.edit().putBoolean(VoiceDialogueService.MUSIC_SAFE_MIGRATION_PREF,true).apply();
        service.onCreate();send("START");Handler.flush();
        try{
            if(mode.startsWith("manual_"))service.sayOnly("manual","fr-FR");
            else if(mode.startsWith("test_"))send("TEST");
            else if(mode.startsWith("native_")){
                var submit=VoiceDialogueService.class.getDeclaredMethod("dispatchNativeOwnerVoice");
                submit.setAccessible(true);submit.invoke(service);
                AssistantSession.INSTANCE.complete("synthetic answer");
            }else service.ask("synthetic question","en-US","timed-question");
            at(3);Handler.flush();
            require(TextToSpeech.queued==1,"Speaker not admitted");
            if(mode.equals("manual_without_start")){
                at(47);done();at(97);Handler.flush();unconfirmed(evidence(mode),false);return;
            }
            at(11);start();
            switch(mode){
                case "manual_cancel_before_start":
                    at(15);service.interruptAudioFromOwner();at(47);done();at(97);Handler.flush();
                    unconfirmed(evidence(mode),false);return;
                case "manual_replacement":{
                    var previous=TextToSpeech.events;String token=TextToSpeech.token;
                    at(12);service.interruptAudioFromOwner();
                    String replacement=service.sayOnly("new","en-US").getString("speech_id");
                    at(21);Handler.flush();at(25);previous.onDone(token);
                    at(29);start();at(70);done();at(93);Handler.flush();
                    JSONObject r=evidence(mode);
                    require(replacement.equals(r.getString("speech_id")),"Wrong replacement owner");
                    checkTiming(r,17,41,64,23);return;
                }
                case "native_quiet":
                    at(16);service.presence.edit().putBoolean("quiet",true).apply();
                    at(47);done();at(97);Handler.flush();unconfirmed(evidence(mode),false);
                    require("suppressed_quiet".equals(service.report().getString("native_readback_status")),
                        "Queued callback ignored quiet");return;
                case "manual_batch":case "question_batch":case "test_batch":case "native_batch":
                    at(47);done();at(97);Handler.flush();checkTiming(evidence(mode),11,36,86,50);
                    require(SpeechRecognizer.starts==((mode.equals("question_batch")||mode.equals("test_batch"))?1:0),
                        "Callback timing changed the turn's recognition policy");return;
                case "question_late_pair":
                    at(47);done();at(90000);Handler.flush();unconfirmed(evidence(mode),false);
                    require("failed".equals(service.report().getString("phase")),"Early timestamps bypassed expiry");return;
            }
            at(21);Handler.flush();
            if(mode.equals("test_live")){
                JSONObject r=evidence(mode);
                require("speaking".equals(r.getString("phase"))&&r.getBoolean("speaker_started")
                    &&!r.getBoolean("speaker_finished"),"Phone test hid a confirmed speaker start");
                unconfirmed(r,true);return;
            }
            at(27);
            switch(mode){
                case "manual_split":case "manual_duplicate_start":
                    if(mode.equals("manual_duplicate_start"))start();
                    at(47);done();at(97);Handler.flush();checkTiming(evidence(mode),11,36,10,50);
                    require(evidence(mode).getJSONObject("audio_timing").getLong("elapsed_ms")==97,
                        "Handler-inclusive turn duration was shortened");return;
                case "manual_provider_stop":TextToSpeech.events.onStop(TextToSpeech.token,true);break;
                case "manual_provider_error":TextToSpeech.events.onError(TextToSpeech.token);break;
                case "manual_cancel_after_start":case "test_interrupt":
                    done();at(35);service.interruptAudioFromOwner();break;
                case "test_stop":
                    done();at(35);send("STOP");break;
                case "question_late_done":
                    done();at(90000);Handler.flush();unconfirmed(evidence(mode),true);
                    require("failed".equals(service.report().getString("phase"))
                        &&!service.report().getBoolean("bounded_cpu_wake_held"),"Expired completion retained hold");return;
                default:throw new AssertionError("Unexpected callback fixture");
            }
            at(97);Handler.flush();unconfirmed(evidence(mode),true);
            if(mode.startsWith("test_"))require("interrupted".equals(evidence(mode).getString("phase")),
                "Pending completion overwrote an interrupted phone test");
        }finally{service.onDestroy();Handler.flush();}
    }
}
