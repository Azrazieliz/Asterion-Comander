package com.asterion.control;

import android.content.Intent;
import android.os.Bundle;
import android.os.Handler;
import android.os.SystemClock;
import android.speech.RecognitionListener;
import android.speech.SpeechRecognizer;
import android.speech.tts.TextToSpeech;
import org.json.JSONObject;

/** One inert, unsegmented recognizer attempt. Endpoint is not a final result. */
public final class VoiceRecognizerProgressTest {
    private static final VoiceDialogueService service=new VoiceDialogueService();
    private static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
    private static void send(String action){service.onStartCommand(new Intent(action),0,1);}
    private static void play(){
        Handler.flush();TextToSpeech.events.onStart(TextToSpeech.token);Handler.flush();
        TextToSpeech.events.onDone(TextToSpeech.token);Handler.flush();
    }
    private static void partial(RecognitionListener attempt){
        Bundle data=new Bundle();data.phrase="Asterion";attempt.onPartialResults(data);
    }
    private static void endpoint(boolean ambient)throws Exception{
        JSONObject r=service.report();
        require("processing".equals(r.getString("phase"))&&!r.getBoolean("microphone_active"),
            "Late progress reopened listening after end-of-speech");
        require(!r.getBoolean("answer_pending_ack")&&r.getString("transcript").isEmpty()
            &&!r.getJSONObject("audio_timing").getBoolean("terminal")&&Handler.waiting(ambient?20000:45000)
            &&SpeechRecognizer.destroys==0,"Endpoint settled or discarded the in-flight response");
    }
    private static void suspended()throws Exception{
        JSONObject r=service.report();
        require("permission_required".equals(r.getString("phase"))&&!r.getBoolean("microphone_active")
            &&!r.getBoolean("background_cpu_wake_held")&&!r.getBoolean("bounded_cpu_wake_held")
            &&SpeechRecognizer.destroys==1&&r.getString("transcript").isEmpty(),
            "Out-of-order progress hid permission loss");
    }
    private static void cleanupReplacement(RecognitionListener first)throws Exception{
        // A prior worker callback posts cleanup to the main queue. A second
        // admitted turn can finish before the old provider returns from destroy.
        android.os.Looper.worker=true;
        try{first.onError(SpeechRecognizer.ERROR_NO_MATCH);}
        finally{android.os.Looper.worker=false;}
        SpeechRecognizer.onDestroy=()->{
            SpeechRecognizer.onDestroy=()->{};
            try{
                service.ask("second question","en-US","replacement");play();
                service.interruptAudioFromOwner();
            }catch(Exception error){throw new AssertionError(error);}
        };
        Handler.flush();first.onReadyForSpeech(null);
        JSONObject c=service.report().getJSONObject("recognizer_cleanup");
        require(SpeechRecognizer.destroys==2&&SpeechRecognizer.cancels==1
            &&"replacement".equals(c.getString("question_id"))&&c.getBoolean("cancel_returned")
            &&c.getBoolean("destroy_returned")&&!service.report().getBoolean("microphone_active"),
            "Older provider teardown replaced a newer turn's cleanup result");
    }
    private static void cleanup(String mode,RecognitionListener first)throws Exception{
        String id=service.report().getString("question_id");
        boolean async=mode.endsWith("async"),failure=mode.endsWith("failure");
        boolean cancelFails=failure||mode.endsWith("cancel"),destroyFails=failure||mode.endsWith("destroy");
        SpeechRecognizer.rejectCancel=cancelFails;
        if(destroyFails)SpeechRecognizer.onDestroy=()->{throw new IllegalStateException("private provider detail");};
        if(async){
            android.os.Looper.worker=true;
            try{first.onError(SpeechRecognizer.ERROR_NO_MATCH);}
            finally{android.os.Looper.worker=false;}
            JSONObject pending=service.report().getJSONObject("recognizer_cleanup");
            require(pending.getBoolean("pending")&&!pending.getBoolean("cancel_requested")
                &&pending.isNull("cancel_returned")&&pending.isNull("destroy_returned")
                &&SpeechRecognizer.destroys==0,"A deferred cleanup reported completion too early");
        }else if(mode.contains("_timeout_"))Handler.advance(mode.startsWith("ambient_")?20000:45000);
        else if(mode.contains("_stop_worker_")){
            android.os.Looper.worker=true;
            try{VoiceDialogueService.stopFromOwnerApi(service);}
            finally{android.os.Looper.worker=false;}
        }else if(mode.contains("_stop_"))send("STOP");
        else{
            boolean warned=false;
            try{service.interruptAudioFromOwner();}
            catch(IllegalStateException warning){warned=warning.getMessage().contains("Recognition stop was not confirmed");}
            require(warned==failure,"Interrupt did not distinguish a failed stop from local retirement");
        }
        Handler.flush();
        first.onReadyForSpeech(null);SpeechRecognizer.result("stale private transcript");first.onError(7);
        JSONObject r=service.report();
        require(!r.getBoolean("microphone_active")&&!r.getBoolean("answer_pending_ack")
            &&!r.getBoolean("bounded_cpu_wake_held")&&!Handler.waiting(45000)&&SpeechRecognizer.starts==1
            &&SpeechRecognizer.cancels==(async?0:1)&&SpeechRecognizer.destroys==1
            &&!r.toString().contains("private provider detail")&&!r.toString().contains("stale private transcript"),
            "A cleanup exception escaped, left the turn alive, retried it or retained a late transcript");
        require(!r.getString("error").contains("microphone closed")
            &&r.getString("error").contains("Recognition stop was not confirmed")==failure,
            "False recognition stop evidence: "+r.getString("error"));
        if(mode.startsWith("test_"))require(r.getJSONObject("local_test_receipt").getString("error")
            .contains("Recognition stop was not confirmed"),"Phone test lost recognition stop warning");
        JSONObject c=r.getJSONObject("recognizer_cleanup");
        require(id.equals(c.getString("question_id"))&&!c.getBoolean("pending")
            &&c.getBoolean("cancel_requested")!=async&&c.getBoolean("destroy_returned")!=destroyFails
            &&(async?c.isNull("cancel_returned"):c.getBoolean("cancel_returned")!=cancelFails)
            &&c.getBoolean("stop_unconfirmed")==failure,"Wrong callback ownership or cleanup result");
    }
    public static void main(String[] args)throws Exception{
        String mode=args[0];
        boolean ambient=mode.startsWith("ambient_"),test=mode.startsWith("test_");
        service.prefs.edit().putBoolean(VoiceDialogueService.MUSIC_SAFE_MIGRATION_PREF,true)
            .putBoolean(VoiceDialogueService.ALWAYS_ON_PREF,ambient).apply();
        service.onCreate();send("START");Handler.flush();
        try{
            if(ambient)Handler.advance(500);
            else if(mode.startsWith("talk_")){service.beginOwnerVoiceControl("nl-NL");Handler.flush();}
            else{
                if(test)send("TEST");else service.ask("synthetic prompt","en-US","progress-question");
                play();
            }
            RecognitionListener first=SpeechRecognizer.events;
            require(SpeechRecognizer.starts==1&&first!=null,"Missing synthetic recognizer");
            long admitted=SystemClock.now;
            if(mode.equals("ambient_early_partial"))partial(first);
            if(!mode.equals("question_no_ready"))first.onReadyForSpeech(null);
            if(mode.equals("question_cleanup_replacement")){cleanupReplacement(first);return;}
            if(mode.contains("_cleanup_")){cleanup(mode,first);return;}
            if(mode.equals("ambient_duplicate_ready")||mode.equals("ambient_early_partial")){
                if(mode.equals("ambient_duplicate_ready")){partial(first);first.onReadyForSpeech(null);}
                require("ambient_listening".equals(service.report().getString("phase"))
                    &&service.report().getBoolean("microphone_active")
                    &&service.report().getInt("recognized_wake_count")==0,
                    "Ready notification erased a valid pending wake preview");
            }
            if(mode.equals("question_no_endpoint")){
                SpeechRecognizer.result("valid answer");
                require(service.report().getBoolean("answer_pending_ack")
                    &&service.report().getJSONObject("audio_timing").isNull("speech_duration_ms"),
                    "Final result now requires an optional endpoint");return;
            }
            SystemClock.now+=5;first.onBeginningOfSpeech();SystemClock.now+=10;first.onEndOfSpeech();
            endpoint(ambient);
            String atEnd=service.report().getJSONObject("local_test_receipt").toString();
            SystemClock.now+=13;
            switch(mode){
                case "question_revoked_ready":case "ambient_revoked_partial":
                    service.syntheticPermission=-1;
                    if(ambient)partial(first);else first.onReadyForSpeech(null);
                    suspended();return;
                case "test_permission_error":
                    first.onError(SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS);suspended();
                    require("permission_required".equals(service.report().getJSONObject("local_test_receipt").getString("phase")),
                        "Permission error lost the admitted test");return;
                case "question_expired_ready":case "ambient_expired_partial":
                    SystemClock.now=admitted+(ambient?20000:45000);
                    if(ambient)partial(first);else first.onReadyForSpeech(null);
                    require((ambient?"ambient_retry":"failed").equals(service.report().getString("phase"))
                        &&SpeechRecognizer.destroys==1&&!service.report().getBoolean("microphone_active"),
                        "Late progress hid the original deadline");return;
                case "question_replacement":case "ambient_retry":
                    first.onError(SpeechRecognizer.ERROR_NO_MATCH);
                    if(ambient)Handler.advance(400);else{service.ask("new prompt","en-US","next-question");play();}
                    RecognitionListener next=SpeechRecognizer.events;
                    require(next!=first,"Replacement not admitted");
                    next.onReadyForSpeech(null);first.onEndOfSpeech();first.onError(SpeechRecognizer.ERROR_NO_MATCH);
                    require("listening".equals(service.report().getString("phase"))&&service.report().getBoolean("microphone_active")
                        &&SpeechRecognizer.starts==2&&SpeechRecognizer.destroys==1,"Prior endpoint retired a fresh attempt");return;
                case "question_interrupt":
                    service.interruptAudioFromOwner();first.onReadyForSpeech(null);SpeechRecognizer.result("late answer");
                    require("interrupted".equals(service.report().getString("phase"))
                        &&!service.report().getBoolean("microphone_active")&&!service.report().getBoolean("answer_pending_ack"),
                        "Progress escaped interruption");return;
                case "question_terminal":
                    SpeechRecognizer.result("one answer");first.onReadyForSpeech(null);first.onEndOfSpeech();
                    first.onError(SpeechRecognizer.ERROR_NO_MATCH);SpeechRecognizer.result("late answer");
                    require(service.report().getBoolean("answer_pending_ack")&&"one answer".equals(service.report().getString("transcript"))
                        &&SpeechRecognizer.destroys==1,"Terminal result did not retire later callbacks");return;
                case "test_repeat_endpoint":first.onEndOfSpeech();break;
                case "ambient_late_partial":partial(first);break;
                case "ambient_duplicate_ready":case "ambient_early_partial":break;
                case "question_late_ready":case "question_no_ready":case "question_error":
                case "test_late_ready":case "ambient_late_ready":case "talk_late_ready":
                    first.onReadyForSpeech(null);break;
                default:throw new AssertionError("Unexpected progress fixture");
            }
            endpoint(ambient);
            if(test)require(atEnd.equals(service.report().getJSONObject("local_test_receipt").toString()),
                "Stale progress rewrote the test's endpoint evidence");
            if(mode.equals("question_no_ready"))require(service.report().getJSONObject("audio_timing").isNull("microphone_ready_ms"),
                "Late ready notification invented microphone timing");
            if(mode.equals("question_error")||mode.equals("talk_late_ready")){
                first.onError(SpeechRecognizer.ERROR_NO_MATCH);
                require("failed".equals(service.report().getString("phase"))&&SpeechRecognizer.destroys==1
                    &&!service.report().getBoolean("bounded_cpu_wake_held"),"Terminal error was blocked");return;
            }
            SpeechRecognizer.result(ambient?"Asterion":"valid answer");
            JSONObject r=service.report(),times=r.getJSONObject("audio_timing");
            require(SpeechRecognizer.destroys==1&&times.getLong("speech_duration_ms")==10
                &&times.getLong("final_recognition_after_speech_ms")==13&&!r.getBoolean("microphone_active"),
                "Progress replaced endpoint timing or retained provider");
            if(ambient)require(r.getInt("recognized_wake_count")==1&&Handler.waiting(300),
                "Final wake detection did not survive endpoint");
            else require("answered".equals(r.getString("phase"))&&r.getBoolean("answer_pending_ack")!=test
                &&"valid answer".equals(r.getString("transcript")),"Final answer not bound to its original turn");
        }finally{
            service.onDestroy();Handler.flush();
            require(PendingVoiceStore.writes==0&&AssistantSession.INSTANCE.submissions==0,
                "A preview or rejected callback reached dispatch");
        }
    }
}
