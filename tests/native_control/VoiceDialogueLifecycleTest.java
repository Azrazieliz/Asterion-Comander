package com.asterion.control;

import android.content.Intent;
import android.os.Handler;
import android.speech.SpeechRecognizer;
import android.speech.tts.TextToSpeech;
import android.speech.tts.Voice;
import org.json.JSONObject;

/** Host-only synthetic provider callbacks. No audio, account, model, or live device. */
public final class VoiceDialogueLifecycleTest {
    private static final VoiceDialogueService service=new VoiceDialogueService();
    private static void require(boolean value,String reason){
        if(!value)throw new AssertionError(reason);
    }
    private static void send(Intent intent){service.onStartCommand(intent,0,1);}
    private static void create(boolean ambient){
        service.prefs.edit().putBoolean(VoiceDialogueService.MUSIC_SAFE_MIGRATION_PREF,true)
            .putBoolean(VoiceDialogueService.ALWAYS_ON_PREF,ambient).apply();
        service.onCreate();send(new Intent("START"));Handler.flush();
    }
    private static void queuedQuestion()throws Exception{
        service.ask("fixture","fr-FR","host-request");Handler.flush();
    }
    private static void start(){
        TextToSpeech.events.onStart(TextToSpeech.token);Handler.flush();
    }
    private static void done(){
        TextToSpeech.events.onDone(TextToSpeech.token);Handler.flush();
    }
    private static void stop(){send(new Intent("STOP"));}
    private static void completedQuestion()throws Exception{
        queuedQuestion();start();done();
        require(SpeechRecognizer.starts==1,"Expected one synthetic recognizer start");
        SpeechRecognizer.result("test answer");
    }
    public static void main(String[] args)throws Exception{
        create(args[0].startsWith("ambient_")||args[0].equals("speaker_then_ambient")||args[0].equals("blank_ambient")||args[0].equals("wake_release_race"));
        try{
            switch(args[0]){
                case "speaker_then_ambient":{
                    service.sayOnly("fixture","fr-FR");Handler.flush();start();done();
                    require(service.report().getBoolean("speaker_finished"),"Speaker fixture did not finish");
                    Handler.advance(800);
                    JSONObject r=service.report();
                    require(r.getBoolean("ambient_recognizer_active")&&"en-US".equals(r.getString("locale")),"No new wake exchange");
                    require(!r.getBoolean("speaker_finished")&&!r.getBoolean("speaker_started")
                        &&!r.getBoolean("high_quality_offline_voice")&&!r.getBoolean("applied_voice_confirmed")
                        &&r.getInt("voice_quality")==-1,"Ambient turn inherited prior French playback evidence");break;
                }
                case "test_missing_locale":{
                    completedQuestion();service.acknowledge("host-request");
                    SpeechRecognizer.available=false;TextToSpeech.languageStatus=TextToSpeech.LANG_MISSING_DATA;
                    send(new Intent("TEST").putExtra("test_id","selftest-11111111-2222-3333-4444-555555555555"));Handler.flush();
                    JSONObject r=service.report(),receipt=r.getJSONObject("local_test_receipt");
                    require("failed".equals(receipt.getString("phase")),"Missing pack must fail the speaker test");
                    require(!r.getBoolean("applied_voice_confirmed")&&!r.getBoolean("offline_locale_recognition_observed")
                        &&"none".equals(receipt.getString("recognizer_backend"))&&r.getInt("voice_quality")==-1,
                        "Failed test inherited unrelated voice or recognition success");break;
                }
                case "stop_before_playback":
                    service.ask("fixture","en-US","prior");stop();Handler.flush();
                    require(TextToSpeech.queued==0,"Queued playback survived explicit Stop");break;
                case "stop_before_done":
                    queuedQuestion();start();stop();done();
                    require(SpeechRecognizer.starts==0&&!service.report().getBoolean("speaker_finished"),
                        "Late playback completion reopened the microphone after Stop");break;
                case "stop_before_listen":
                    service.beginOwnerVoiceControl("nl-NL");stop();Handler.flush();
                    require(SpeechRecognizer.starts==0,"Queued microphone-only turn survived Stop");break;
                case "stop_before_final":
                    queuedQuestion();start();done();stop();SpeechRecognizer.result("late synthetic result");
                    require(!service.report().getBoolean("answer_pending_ack")&&service.report().getString("transcript").isEmpty(),
                        "Post-stop result retained");break;
                case "blank_answer":
                    queuedQuestion();start();done();SpeechRecognizer.result("   \t\u3000");
                    require("failed".equals(service.report().getString("phase"))&&!service.report().getBoolean("answer_pending_ack"),
                        "Whitespace result was acknowledged as an answer");break;
                case "blank_command":
                    service.beginOwnerVoiceControl("nl-NL");Handler.flush();SpeechRecognizer.result("   \t\u3000");
                    require(PendingVoiceStore.writes==0&&!service.report().getBoolean("voice_request_awaiting_send"),
                        "Whitespace command reached retention or dispatch");break;
                case "normal_turn":{
                    completedQuestion();JSONObject r=service.report();
                    require(r.getBoolean("answer_pending_ack")&&r.getBoolean("speaker_finished")
                        &&r.getBoolean("offline_locale_recognition_observed")&&r.getBoolean("high_quality_offline_voice")
                        &&"test answer".equals(r.getString("transcript")),"Valid evidence did not survive its own turn");break;
                }
                case "done_without_start":
                    queuedQuestion();done();require(SpeechRecognizer.starts==0&&!service.report().getBoolean("speaker_finished"),
                        "Unconfirmed playback opened microphone");break;
                case "wrong_token":
                    queuedQuestion();TextToSpeech.events.onStart("different");TextToSpeech.events.onDone("different");Handler.flush();
                    require(SpeechRecognizer.starts==0&&!service.report().getBoolean("speaker_started"),"Mismatched token admitted");break;
                case "network_voice":case "uninstalled_voice":
                    Voice.network=args[0].equals("network_voice");Voice.absent=!Voice.network;
                    queuedQuestion();require(TextToSpeech.queued==0&&!service.report().getBoolean("applied_voice_confirmed")
                        &&!service.report().getBoolean("high_quality_offline_voice"),"Voice policy bypass");break;
                case "stop_from_api":{
                    queuedQuestion();start();done();SpeechRecognizer.events.onReadyForSpeech(null);
                    require(service.report().getBoolean("microphone_active"),"Microphone fixture was not active");
                    VoiceDialogueService.stopFromOwnerApi(service);
                    JSONObject r=service.report();
                    require(!r.getBoolean("enabled")&&!r.getBoolean("microphone_active")&&!r.getBoolean("audio_interruptible")
                        &&SpeechRecognizer.cancels==1&&SpeechRecognizer.destroys==1,"Stop did not retire active recognition");
                    break;
                }
                case "stop_during_test":{
                    send(new Intent("TEST").putExtra("test_id","selftest-11111111-2222-3333-4444-555555555555"));Handler.flush();
                    start();stop();done();
                    JSONObject receipt=service.report().getJSONObject("local_test_receipt");
                    require("interrupted".equals(receipt.getString("phase"))&&TextToSpeech.stops==1
                        &&receipt.getBoolean("speaker_started")&&!receipt.getBoolean("speaker_finished"),
                        "Interrupted test reported completion or retained speaking state");break;
                }
                case "blank_ambient":
                    Handler.advance(500);SpeechRecognizer.result("Asterion, \u00a0\u200b");
                    require(PendingVoiceStore.writes==0,"Format-only wake tail reached dispatch");break;
                case "format_only_answer":
                    queuedQuestion();start();done();SpeechRecognizer.result("\u00a0\u200b\u202f");
                    require("failed".equals(service.report().getString("phase"))
                        &&!service.report().getBoolean("locale_recognition_observed"),"Invisible text passed as speech");break;
                case "completed_test_stop":{
                    send(new Intent("TEST").putExtra("test_id","selftest-11111111-2222-3333-4444-555555555555"));Handler.flush();
                    start();done();SpeechRecognizer.result("valid fixture");stop();
                    JSONObject receipt=service.report().getJSONObject("local_test_receipt");
                    require("answered".equals(receipt.getString("phase"))&&"valid fixture".equals(receipt.getString("transcript")),
                        "Stop destroyed a completed self-test receipt");break;
                }
                case "queued_worker_stop":{
                    queuedQuestion();start();
                    TextToSpeech.events.onDone(TextToSpeech.token); // ahead of cleanup in Android's queue
                    android.os.Looper.worker=true;
                    try{VoiceDialogueService.stopFromOwnerApi(service);}
                    finally{android.os.Looper.worker=false;}
                    Handler.flush();
                    require(SpeechRecognizer.starts==0&&TextToSpeech.stops==1,
                        "A pending completion outran Stop from a worker thread");break;
                }
                case "stop_on_speaker_setup":
                    TextToSpeech.onInstall=VoiceDialogueLifecycleTest::stop;queuedQuestion();
                    require(TextToSpeech.queued==0,"Speaker queued after stop during provider setup");break;
                case "stop_on_recognizer_setup":{
                    send(new Intent("TEST").putExtra("test_id","selftest-11111111-2222-3333-4444-555555555555"));Handler.flush();
                    SpeechRecognizer.onInstall=VoiceDialogueLifecycleTest::stop;start();done();
                    require(SpeechRecognizer.starts==0&&"interrupted".equals(
                        service.report().getJSONObject("local_test_receipt").getString("phase")),
                        "Late recognizer setup undid Stop or overwrote the interrupted test receipt");break;
                }
                case "wake_release_race":
                    Handler.advance(500);
                    android.os.PowerManager.WakeLock.expired=true;stop();
                    require(SpeechRecognizer.cancels==1&&SpeechRecognizer.destroys==1
                        &&!VoiceDialogueService.wakeRequested(service),"Wake timeout prevented Stop");break;
                case "ambient_setup_throws":
                case "ambient_start_throws":{
                    boolean failedAtStart=args[0].equals("ambient_start_throws");
                    Runnable unavailable=()->{throw new IllegalStateException("Synthetic unavailable provider");};
                    if(failedAtStart)SpeechRecognizer.onStart=unavailable;
                    else SpeechRecognizer.onInstall=unavailable;
                    Handler.advance(500);
                    JSONObject r=service.report();
                    require("ambient_retry".equals(r.getString("phase"))&&r.getInt("ambient_recognizer_failures")==1
                        &&!r.getBoolean("ambient_recognizer_active"),"Failed provider was reported as active");
                    require(SpeechRecognizer.destroys==1&&SpeechRecognizer.starts==(failedAtStart?1:0),
                        "Partially initialized recognizer leaked or started twice");
                    require(!Handler.waiting(20000)&&Handler.waiting(2000),
                        "Aborted provider left an orphan deadline or no retry");break;
                }
                case "ambient_setup_late_result":{
                    SpeechRecognizer.onInstall=()->{throw new IllegalStateException("Synthetic listener rejection");};
                    Handler.advance(500);
                    SpeechRecognizer.events.onReadyForSpeech(null);
                    SpeechRecognizer.result("late synthetic callback");
                    JSONObject r=service.report();
                    require("ambient_retry".equals(r.getString("phase"))&&!r.getBoolean("microphone_active")
                        &&r.getString("transcript").isEmpty()&&!r.getBoolean("locale_recognition_observed")
                        &&PendingVoiceStore.writes==0,"Failed listener delivered a late result as foreground speech");break;
                }
                case "ambient_setup_retry":{
                    SpeechRecognizer.onInstall=()->{throw new IllegalStateException("Synthetic listener rejection");};
                    Handler.advance(500);
                    android.speech.RecognitionListener orphan=SpeechRecognizer.events;
                    SpeechRecognizer.onInstall=()->{};
                    Handler.advance(2000);
                    require(SpeechRecognizer.starts==1&&SpeechRecognizer.events!=orphan&&Handler.waiting(20000),
                        "Aborted listener prevented the scheduled wake retry");
                    orphan.onEndOfSpeech();orphan.onReadyForSpeech(null);
                    require(!service.report().getBoolean("microphone_active"),"Aborted provider updated the retry");
                    SpeechRecognizer.events.onReadyForSpeech(null);
                    require(service.report().getBoolean("microphone_active"),"Valid retry was not admitted");break;
                }
                case "ambient_setup_early_result":
                    SpeechRecognizer.onInstall=()->{
                        SpeechRecognizer.result("Asterion, synthetic fixture");
                        throw new IllegalStateException("Synthetic listener rejection");
                    };
                    Handler.advance(500);
                    require(PendingVoiceStore.writes==0&&SpeechRecognizer.starts==0
                        &&service.report().getInt("recognized_wake_count")==0,"A callback before start reached wake dispatch");break;
                case "ambient_factory_stop":
                    SpeechRecognizer.onFactory=VoiceDialogueLifecycleTest::stop;
                    Handler.advance(500);
                    require(SpeechRecognizer.destroys==1&&SpeechRecognizer.events==null
                        &&SpeechRecognizer.starts==0&&!Handler.waiting(20000),"Stop during provider creation leaked a recognizer");break;
                case "ambient_setup_pause":
                    SpeechRecognizer.onInstall=()->{
                        try{service.setWakePausedFromOwner(true);}catch(Exception e){throw new AssertionError(e);}
                        throw new IllegalStateException("Synthetic listener rejection");
                    };
                    Handler.advance(500);
                    require("ready".equals(service.report().getString("phase"))&&service.report().getBoolean("wake_paused_by_owner")
                        &&!service.report().getBoolean("background_cpu_wake_held")&&SpeechRecognizer.destroys==1
                        &&!Handler.waiting(20000)&&!Handler.waiting(2000),"Listener setup failure overrode wake pause");break;
                case "ambient_setup_replaced":
                    SpeechRecognizer.onInstall=()->{
                        try{service.sayOnly("fixture","fr-FR");}catch(Exception e){throw new AssertionError(e);}
                        throw new IllegalStateException("Synthetic listener rejection");
                    };
                    Handler.advance(500);
                    require(TextToSpeech.queued==1&&"speaking".equals(service.report().getString("phase"))
                        &&SpeechRecognizer.destroys==1&&!Handler.waiting(20000),"Aborted wake setup erased a replacement speaker request");
                    start();done();
                    require(!service.report().getBoolean("bounded_cpu_wake_held"),"Replacement audio leaked a CPU hold");break;
                case "ambient_start_error":
                    SpeechRecognizer.onStart=()->{
                        SpeechRecognizer.events.onError(SpeechRecognizer.ERROR_NO_MATCH);
                        throw new IllegalStateException("Synthetic provider threw after a terminal callback");
                    };
                    Handler.advance(500);
                    require(Handler.waiting(400)&&!Handler.waiting(2000)&&SpeechRecognizer.destroys==1
                        &&service.report().getInt("ambient_recognizer_failures")==0,"Terminal error handled twice");break;
                case "foreground_start_terminal":
                    SpeechRecognizer.onStart=()->{
                        SpeechRecognizer.result("valid synthetic answer");
                        throw new IllegalStateException("Synthetic provider threw after a terminal callback");
                    };
                    queuedQuestion();start();done();
                    require(service.report().getBoolean("answer_pending_ack")&&SpeechRecognizer.destroys==1
                        &&!service.report().getBoolean("bounded_cpu_wake_held")&&!Handler.waiting(45000),
                        "Startup exception discarded a completed answer");break;
                case "foreground_setup_throws":
                    SpeechRecognizer.onInstall=()->{throw new IllegalStateException("Synthetic listener rejection");};
                    queuedQuestion();start();done();
                    require("failed".equals(service.report().getString("phase"))&&SpeechRecognizer.destroys==1
                        &&!service.report().getBoolean("bounded_cpu_wake_held")&&!Handler.waiting(45000),
                        "Foreground setup failure left a provider, deadline or CPU hold");break;
                case "foreground_setup_stop":
                    send(new Intent("TEST").putExtra("test_id","selftest-11111111-2222-3333-4444-555555555555"));Handler.flush();
                    SpeechRecognizer.onInstall=()->{
                        stop();
                        throw new IllegalStateException("Synthetic provider threw after Stop");
                    };
                    start();done();
                    require("interrupted".equals(service.report().getJSONObject("local_test_receipt").getString("phase"))
                        &&SpeechRecognizer.destroys==1&&!Handler.waiting(45000),"Provider failure overwrote owner Stop");break;
                case "ambient_setup_permission":
                    SpeechRecognizer.onInstall=()->service.syntheticPermission=-1;
                    Handler.advance(500);
                    require(SpeechRecognizer.starts==0&&SpeechRecognizer.destroys==1&&!Handler.waiting(20000)
                        &&!service.report().getBoolean("ambient_recognizer_active"),"Permission changed before provider admission");break;
                case "foreground_setup_permission":
                    SpeechRecognizer.onInstall=()->service.syntheticPermission=-1;
                    queuedQuestion();start();done();
                    require(SpeechRecognizer.starts==0&&SpeechRecognizer.destroys==1&&!Handler.waiting(45000)
                        &&!service.report().getBoolean("bounded_cpu_wake_held"),"Permission changed before foreground admission");break;
                case "foreground_setup_cleanup_stop":
                case "foreground_start_cleanup_stop":{
                    send(new Intent("TEST").putExtra("test_id","selftest-11111111-2222-3333-4444-555555555555"));Handler.flush();
                    Runnable unavailable=()->{throw new IllegalStateException("Synthetic unavailable provider");};
                    if(args[0].equals("foreground_start_cleanup_stop"))SpeechRecognizer.onStart=unavailable;
                    else SpeechRecognizer.onInstall=unavailable;
                    SpeechRecognizer.onDestroy=VoiceDialogueLifecycleTest::stop;
                    start();done();
                    require("interrupted".equals(service.report().getJSONObject("local_test_receipt").getString("phase"))
                        &&SpeechRecognizer.destroys==1&&!Handler.waiting(45000),"Provider cleanup overrode owner Stop");break;
                }
                case "ambient_setup_cleanup_throw":
                    SpeechRecognizer.onInstall=()->{throw new IllegalStateException("Synthetic unavailable provider");};
                    SpeechRecognizer.onDestroy=()->{throw new IllegalStateException("Synthetic provider teardown failed");};
                    Handler.advance(500);
                    require("ambient_retry".equals(service.report().getString("phase"))&&Handler.waiting(2000)
                        &&SpeechRecognizer.destroys==1&&!Handler.waiting(20000),"Provider cleanup aborted wake retry");break;
                default:throw new AssertionError("Unknown fixture");
            }
        }finally{service.onDestroy();Handler.flush();}
    }
}
