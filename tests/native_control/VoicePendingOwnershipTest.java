package com.asterion.control;

import android.content.Intent;
import android.os.Handler;
import android.os.SystemClock;
import android.speech.SpeechRecognizer;
import android.speech.tts.TextToSpeech;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.TimeUnit;
import org.json.JSONObject;

/** Drive the service's real native-busy retry path with an inert retained request.
 * No recording, request submission, real assistant or external route is available. */
public final class VoicePendingOwnershipTest {
    private static final VoiceDialogueService service=new VoiceDialogueService();
    private static ExecutorService worker;
    private static String speechId;
    private static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
    private static void retry(long delay)throws Exception{
        // Complete the dispatch worker's read before processing the main-loop
        // notifications it posted. Do not short-circuit the rate limiter.
        Handler.runTimer(delay);
        worker.submit(()->{}).get(2,TimeUnit.SECONDS);
        Handler.flush();
        require(!service.report().getBoolean("assistant_dispatch_active"),"Worker did not settle");
    }
    private static void say(boolean start)throws Exception{
        speechId=service.sayOnly("synthetic playback","en-US").getString("speech_id");
        Handler.flush();
        if(start)start();
    }
    private static void start(){TextToSpeech.events.onStart(TextToSpeech.token);Handler.flush();}
    private static void done(){TextToSpeech.events.onDone(TextToSpeech.token);Handler.flush();}
    private static void receipt(String expected)throws Exception{
        JSONObject r=service.report().getJSONObject("playback_receipt");
        require(speechId.equals(r.optString("speech_id"))&&expected.equals(r.optString("phase")),
            "Retained request lost the explicit playback receipt: "+expected);
        require(speechId.equals(r.getJSONObject("audio_timing").getString("exchange_id")),
            "Retained request replaced the playback clock");
    }
    private static void live(boolean started)throws Exception{
        JSONObject r=service.report();
        require(r.getBoolean("audio_interruptible")&&"speaking".equals(r.getString("phase"))
            &&r.getBoolean("speaker_active")==started&&r.getBoolean("bounded_cpu_wake_held")
            &&Handler.waiting(90000),"A pending request retired the live speaker, Interrupt or the CPU hold");
        receipt(started?"started":"queued");
    }
    private static void pending(boolean expired,boolean mismatch)throws Exception{
        JSONObject r=service.report();
        require(r.getBoolean("voice_request_awaiting_send")!=expired&&!Handler.waiting(1400)
            &&r.getInt("chat_foreground_retries")==20,"Unexpected retry expansion or pending ownership loss");
        if(expired)require("saved_voice_record_unavailable".equals(r.getString("last_voice_dispatch")),
            "Expired request status was lost");
        else require("native".equals(r.getString("pending_voice_route")),"Retained route changed");
        if(mismatch)require("saved_voice_route_changed".equals(r.getString("last_voice_dispatch")),
            "Changed route was not kept separate from the recorded request");
    }
    public static void main(String[] args)throws Exception{
        String mode=args[0];
        boolean expired=mode.startsWith("expired"),mismatch=mode.startsWith("mismatch"),
            early=mode.endsWith("early_start"),
            idle=mode.contains("_idle"),earlierDone=mode.endsWith("earlier_done"),queued=mode.endsWith("pending_start");
        SystemClock.now=30000;
        PendingVoiceStore.fixture=true;
        AssistantSession.INSTANCE.conversation.generating=true;
        service.prefs.edit().putBoolean(VoiceDialogueService.MUSIC_SAFE_MIGRATION_PREF,true).apply();
        service.onCreate();service.onStartCommand(new Intent("START"),0,1);Handler.flush();
        var field=VoiceDialogueService.class.getDeclaredField("voiceControlWorker");
        field.setAccessible(true);worker=(ExecutorService)field.get(service);
        try{
            if(early)say(true);
            for(int i=1;i<=20;i++){
                retry(i==1?600:1400);
                JSONObject r=service.report();
                require(i==r.getInt("chat_foreground_retries")&&Handler.waiting(1400)
                    &&"native_assistant_busy".equals(r.getString("last_voice_dispatch"))
                    &&r.getBoolean("voice_request_awaiting_send"),"Did not exercise the bounded native retry path");
                if(early)live(true);
            }
            if(!idle&&!early)say(!queued);
            if(earlierDone)done();
            // The inert record can also cease to be available before a retry.
            if(expired)PendingVoiceStore.fixture=false;
            // A preference mismatch must stop before any route can be used.
            if(mismatch)service.prefs.edit().putString("owner_voice_route","chatgpt").apply();
            retry(1400);
            require(SystemClock.now==58600,"Unexpected retry timing");
            pending(expired,mismatch);
            if(idle||earlierDone){
                if(earlierDone)receipt("completed");
                JSONObject r=service.report();
                require((expired?"failed":"awaiting_device").equals(r.getString("phase"))
                    &&!r.getBoolean("bounded_cpu_wake_held")&&!r.getBoolean("audio_interruptible"),
                    "An actual idle status was suppressed");
                if(mode.equals("busy_idle_route"))require("native_assistant_busy".equals(r.getString("last_voice_dispatch")),
                    "Exhausted native wait was mislabeled as a ChatGPT request");
                return;
            }
            String expected;
            if(mode.endsWith("interrupt")){
                service.interruptAudioFromOwner();expected="interrupted";
            }else if(mode.endsWith("timeout")){
                Handler.advance(90000);
                require(TextToSpeech.stops==1,"Pending request stole the explicit playback timeout");
                expected="timed_out";
            }else if(mode.endsWith("error")){
                TextToSpeech.events.onError(TextToSpeech.token);Handler.flush();expected="failed";
            }else if(mode.equals("busy_active_stop")){
                TextToSpeech.events.onStop(TextToSpeech.token,true);Handler.flush();expected="stopped";
            }else if(mode.equals("busy_stop_service")){
                service.onStartCommand(new Intent("STOP"),0,2);expected="interrupted";
            }else{
                if(!mode.equals("busy_done"))live(!queued);
                if(queued)start();
                done();expected="completed";
            }
            done(); // A duplicate or late success must not change settlement.
            receipt(expected);pending(expired,mismatch);
            require(!service.report().getBoolean("bounded_cpu_wake_held")&&!Handler.waiting(90000)
                &&!service.report().getBoolean("audio_interruptible"),"Playback leaked a hold, timer or control");
        }finally{
            service.onDestroy();Handler.flush();
            require(AssistantSession.INSTANCE.submissions==0&&AssistantSession.INSTANCE.cancels==0
                &&PendingVoiceStore.writes==0&&!PendingVoiceStore.claimed&&PendingVoiceStore.clearAttempts==0
                &&SpeechRecognizer.starts==0,"A pending status changed assistant, request or microphone ownership");
        }
    }
}
