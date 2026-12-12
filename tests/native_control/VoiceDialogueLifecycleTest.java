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
        create(args[0].equals("speaker_then_ambient")||args[0].equals("blank_ambient")||args[0].equals("wake_release_race"));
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
                default:throw new AssertionError("Unknown fixture");
            }
        }finally{service.onDestroy();Handler.flush();}
    }
}
