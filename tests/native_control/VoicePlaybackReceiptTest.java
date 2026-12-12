package com.asterion.control;

import android.content.Intent;
import android.os.Handler;
import android.os.SystemClock;
import android.speech.SpeechRecognizer;
import android.speech.tts.TextToSpeech;
import org.json.JSONObject;

/** Explicit playback proof is independent of later questions, wake and automatic speech. */
public final class VoicePlaybackReceiptTest {
    private static final VoiceDialogueService service=new VoiceDialogueService();
    private static final String TEXT="transient fixture phrase";
    private static String speech;
    private static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
    private static void send(String action){service.onStartCommand(new Intent(action),0,1);}
    private static void submit()throws Exception{
        speech=service.sayOnly(TEXT,"fr-FR").getString("speech_id");
    }
    private static void start(){
        Handler.flush();TextToSpeech.events.onStart(TextToSpeech.token);Handler.flush();
    }
    private static void done(){TextToSpeech.events.onDone(TextToSpeech.token);Handler.flush();}
    private static void dispatch()throws Exception{
        var method=VoiceDialogueService.class.getDeclaredMethod("dispatchNativeOwnerVoice");
        method.setAccessible(true);method.invoke(service);
    }
    private static JSONObject verify(String expected,boolean started,boolean finished)throws Exception{
        JSONObject r=service.report().getJSONObject("playback_receipt");
        require(speech.equals(r.getString("speech_id"))&&expected.equals(r.getString("phase"))
            &&"fr-FR".equals(r.getString("locale")),"Receipt attributed to the wrong turn or result");
        require(started==r.getBoolean("speaker_started")&&finished==r.getBoolean("speaker_finished"),
            "Speaker result not based on callbacks for this exact utterance");
        require(!r.toString().contains(TEXT)&&!r.has("transcript")&&!r.has("question"),
            "Playback receipt retained input text");
        require(speech.equals(r.getJSONObject("audio_timing").getString("exchange_id")),"Wrong timing exchange");
        return r;
    }
    private static void stopBoundary(String mode)throws Exception{
        boolean automatic=mode.startsWith("pending_"),test=mode.endsWith("_test");
        boolean timeout=mode.contains("_timeout_"),submitted=!mode.endsWith("_unsent");
        boolean began=submitted&&!mode.endsWith("_queued");
        if(automatic){
            // The newer readback does not own the earlier explicit receipt.
            submit();start();done();dispatch();
            AssistantSession.INSTANCE.complete("synthetic auto response");
        }else if(test)send("TEST");
        else submit();
        if(began)start();else if(submitted)Handler.flush();
        TextToSpeech.stopStatus=-1;TextToSpeech.throwOnStop=mode.endsWith("_throws");
        if(timeout)Handler.advance(90000);
        else if(mode.endsWith("_worker")){
            android.os.Looper.worker=true;
            try{VoiceDialogueService.stopFromOwnerApi(service);}
            finally{android.os.Looper.worker=false;}
        }else send("STOP");
        Handler.flush();
        if(submitted){if(!began)start();done();} // Stale callbacks cannot undo local retirement.
        JSONObject r=service.report();
        require(TextToSpeech.stops==1&&TextToSpeech.queued==(automatic?2:submitted?1:0)
            &&SpeechRecognizer.starts==0&&!Handler.waiting(90000)&&!r.getBoolean("bounded_cpu_wake_held")
            &&!r.getBoolean("speaker_active")&&!r.getBoolean("speaker_finished")&&!r.getBoolean("audio_interruptible"),
            "Audio outlived local cancellation or a late callback revived it");
        require((timeout?"failed":"stopping").equals(r.getString("phase"))
            &&r.getString("error").contains("not confirmed")==submitted&&!r.toString().contains("synthetic backend detail"),
            "Stop evidence is wrong for submitted="+submitted+": "+r.optString("error"));
        if(timeout)require(r.getString("error").contains("timed out"),"Stop warning hid the deadline");
        if(automatic){
            verify("completed",true,true);
            require("stop_unconfirmed".equals(r.getString("native_readback_status"))
                &&"native_response_completed".equals(r.getString("last_voice_dispatch"))
                &&AssistantSession.INSTANCE.submissions==1&&PendingVoiceStore.clears==1,
                "Automatic stop lost its warning or changed a completed request");
        }else if(test){
            JSONObject receipt=r.getJSONObject("local_test_receipt");
            require((timeout?"failed":"interrupted").equals(receipt.getString("phase"))
                &&receipt.getString("error").contains("not confirmed"),"Self-test stop warning lost");
        }else{
            JSONObject receipt=verify(timeout?"timed_out":submitted?"stop_unconfirmed":"interrupted",began,false);
            require(receipt.getString("error").contains("not confirmed")==submitted,"Playback stop warning lost");
            if(timeout)require(receipt.getJSONObject("audio_timing").getLong("elapsed_ms")==90000,
                "Terminal speaker timer was extended");
        }
    }
    private static void rejectInvisible(boolean ask)throws Exception{
        for(String text:new String[]{"", "  ", "\u00a0\u200b\u202f", "\u200e\u200f\u2060", "\u0001\u007f"}){
            try{
                if(ask)service.ask(text,"en-US","empty");
                else service.sayOnly(text,"en-US");
                throw new AssertionError("Invisible input was admitted for playback");
            }catch(IllegalArgumentException expected){}
        }
    }
    public static void main(String[] args)throws Exception{
        String mode=args[0];
        PendingVoiceStore.fixture=mode.startsWith("pending_");
        service.prefs.edit().putBoolean(VoiceDialogueService.MUSIC_SAFE_MIGRATION_PREF,true)
            .putBoolean(VoiceDialogueService.ALWAYS_ON_PREF,mode.startsWith("ambient_")).apply();
        service.onCreate();send("START");Handler.flush();
        try{
            if(mode.contains("boundary_")){stopBoundary(mode);return;}
            switch(mode){
                case "ambient_empty_question":
                case "ambient_empty_reply":
                    Handler.advance(500);
                    rejectInvisible(mode.endsWith("question"));
                    require(service.report().getBoolean("ambient_recognizer_active")&&SpeechRecognizer.destroys==0
                        &&TextToSpeech.queued==0&&!service.report().getBoolean("bounded_cpu_wake_held"),
                        "Rejected input disturbed the authorized wake turn");break;
                case "report_device_error":case "report_system_error":case "report_both_error":
                case "report_legacy":case "report_absent":{
                    send("TEST");Handler.flush();TextToSpeech.events.onError(TextToSpeech.token);Handler.flush();
                    String test=service.report().getJSONObject("local_test_receipt").toString();
                    submit();start();
                    boolean legacy=mode.equals("report_legacy"),absent=mode.equals("report_absent");
                    boolean device=mode.equals("report_device_error")||mode.equals("report_both_error");
                    boolean system=mode.equals("report_system_error")||mode.equals("report_both_error");
                    if(legacy)android.os.Build.VERSION.SDK_INT=30;
                    SpeechRecognizer.available=!absent;
                    SpeechRecognizer.deviceProbeFails=device||legacy;SpeechRecognizer.systemProbeFails=system;
                    JSONObject r=service.report();
                    require(r.has("on_device_recognition")&&r.has("android_system_recognition")
                        &&(device?r.isNull("on_device_recognition"):r.getBoolean("on_device_recognition")==(!absent&&!legacy))
                        &&(system?r.isNull("android_system_recognition"):!r.getBoolean("android_system_recognition")),
                        "Failed probe hid its peer or appeared to confirm an absent engine");
                    require(r.getBoolean("audio_interruptible")&&r.getBoolean("speaker_active")
                        &&!r.toString().contains("synthetic resource detail")&&!r.toString().contains("synthetic registry detail")
                        &&test.equals(r.getJSONObject("local_test_receipt").toString()),
                        "Readiness check changed speaker control or earlier test evidence");
                    verify("started",true,false);done();verify("completed",true,true);
                    SpeechRecognizer.deviceProbeFails=false;SpeechRecognizer.systemProbeFails=false;
                    SpeechRecognizer.available=true;
                    JSONObject recovered=service.report();
                    require(recovered.getBoolean("on_device_recognition")==!legacy&&!recovered.getBoolean("android_system_recognition")
                        &&SpeechRecognizer.starts==0&&TextToSpeech.queued==2,"A failed probe stuck or triggered an audio operation");
                    break;
                }
                case "playback_completed":{
                    submit();verify("queued",false,false);SystemClock.now+=7;start();verify("started",true,false);
                    SystemClock.now+=19;done();
                    JSONObject receipt=verify("completed",true,true);
                    require(receipt.getJSONObject("audio_timing").getLong("speaker_playback_ms")==19,
                        "Playback duration did not match callbacks");
                    receipt.put("phase","invented");SystemClock.now+=90;
                    require(verify("completed",true,true).getJSONObject("audio_timing").getLong("elapsed_ms")==26,
                        "Completed receipt mutated or kept accumulating time");break;
                }
                case "playback_empty_after_completion":
                    submit();start();done();rejectInvisible(false);verify("completed",true,true);break;
                case "playback_provider_error":
                    submit();start();TextToSpeech.events.onError(TextToSpeech.token);Handler.flush();done();
                    require(!verify("failed",true,false).getString("error").isBlank(),"Missing playback failure reason");break;
                case "playback_provider_stop":
                    submit();start();TextToSpeech.events.onStop(TextToSpeech.token,true);Handler.flush();done();
                    verify("stopped",true,false);break;
                case "playback_unconfirmed":
                    submit();Handler.flush();done();verify("unconfirmed",false,false);break;
                case "playback_interrupted_queue":
                    submit();service.interruptAudioFromOwner();Handler.flush();verify("interrupted",false,false);
                    require(TextToSpeech.queued==0,"Interrupted queued playback was submitted");break;
                case "playback_interrupted_active":
                    submit();start();service.interruptAudioFromOwner();done();verify("interrupted",true,false);
                    require(!service.report().getBoolean("audio_interruptible")
                        &&!service.report().getBoolean("bounded_cpu_wake_held"),"Interrupted speaker retained controls");break;
                case "playback_stop_before_handoff":
                    submit();TextToSpeech.stopStatus=-1;
                    service.interruptAudioFromOwner();Handler.flush();verify("interrupted",false,false);
                    require(TextToSpeech.queued==0,"Local cancellation unexpectedly reached Android");break;
                case "playback_stop_rejected":case "playback_stop_throws":case "playback_stop_queued":{
                    boolean started=!mode.equals("playback_stop_queued");
                    submit();if(started)start();else Handler.flush();
                    TextToSpeech.throwOnStop=mode.equals("playback_stop_throws");TextToSpeech.stopStatus=-1;
                    try{service.interruptAudioFromOwner();throw new AssertionError("Phone would report a successful speaker stop");}
                    catch(IllegalStateException refusal){
                        require(refusal.getMessage().contains("not confirmed"),"No actionable warning for the phone");
                    }
                    done(); // No later provider event may reverse local cancellation.
                    JSONObject receipt=verify("stop_unconfirmed",started,false),r=service.report();
                    require(receipt.getString("error").contains("not confirmed")&&r.getString("error").contains("not confirmed")
                        &&!r.toString().contains("synthetic backend detail")&&receipt.getJSONObject("audio_timing").getBoolean("interrupted")
                        &&TextToSpeech.stops==1&&SpeechRecognizer.starts==0&&!Handler.waiting(90000)
                        &&!r.getBoolean("bounded_cpu_wake_held")&&!r.getBoolean("audio_interruptible"),
                        "Unconfirmed speaker stop lost evidence, leaked a diagnostic or left local audio pending");break;
                }
                case "playback_session_stop":
                    submit();start();send("STOP");done();verify("interrupted",true,false);break;
                case "playback_timeout":
                    submit();start();Handler.advance(90000);done();verify("timed_out",true,false);break;
                case "ambient_playback_failed":
                    TextToSpeech.languageStatus=TextToSpeech.LANG_MISSING_DATA;submit();Handler.flush();
                    Handler.advance(800);require(service.report().getBoolean("ambient_recognizer_active"),"Wake did not resume");
                    require(!verify("failed",false,false).getString("error").isEmpty(),"Failure lost after wake");break;
                case "playback_followed_by_test":
                    submit();start();service.interruptAudioFromOwner();
                    send("TEST");Handler.flush();start();done();SpeechRecognizer.result("valid fixture");
                    verify("interrupted",true,false);
                    require("answered".equals(service.report().getJSONObject("local_test_receipt").getString("phase")),
                        "Speaker evidence replaced the test result");break;
                case "playback_replacement":{
                    submit();start();String old=TextToSpeech.token;
                    service.interruptAudioFromOwner();submit();Handler.flush();
                    TextToSpeech.events.onDone(old);Handler.flush();verify("queued",false,false);
                    start();done();verify("completed",true,true);break;
                }
                case "pending_automatic_after_manual":
                    submit();start();done();dispatch();AssistantSession.INSTANCE.complete("synthetic auto response");
                    Handler.flush();start();done();verify("completed",true,true);
                    require("completed".equals(service.report().getString("native_readback_status")),
                        "Manual and automatic readback evidence were conflated");break;
                case "pending_manual_interrupt":{
                    dispatch();submit();start();
                    require(service.report().getBoolean("audio_interruptible"),"Explicit playback became impossible to stop");
                    service.interruptAudioFromOwner();done();verify("interrupted",true,false);
                    require(PendingVoiceStore.claimed&&PendingVoiceStore.clears==0&&AssistantSession.INSTANCE.conversation.running()
                        &&AssistantSession.INSTANCE.cancels==0&&service.report().getBoolean("assistant_dispatch_active")
                        &&"native_submitted".equals(service.report().getString("last_voice_dispatch")),
                        "Audio-only interruption changed the unrelated native claim");
                    AssistantSession.INSTANCE.complete("native text survived");Handler.flush();
                    require(PendingVoiceStore.clears==1&&AssistantSession.INSTANCE.conversation.messages.size()==1
                        &&TextToSpeech.queued==1,"Audio-only stop cancelled or replayed native output");break;
                }
                case "pending_dispatch_after_start":{
                    submit();start();dispatch();
                    require(service.report().getBoolean("audio_interruptible")&&service.report().getBoolean("speaker_active"),
                        "Later native activation took away explicit speaker control");
                    service.interruptAudioFromOwner();done();verify("interrupted",true,false);
                    require(PendingVoiceStore.claimed&&AssistantSession.INSTANCE.conversation.running(),
                        "Interrupt cancelled a later submission");break;
                }
                case "pending_failed_cleanup":
                    dispatch();submit();start();PendingVoiceStore.blockClear=true;
                    AssistantSession.INSTANCE.complete("synthetic response");
                    require(PendingVoiceStore.claimed&&service.report().getBoolean("audio_interruptible")
                        &&"blocked_claim".equals(service.report().getString("native_readback_status")),
                        "Native claim error orphaned an unrelated speaker");
                    done();verify("completed",true,true);break;
                case "pending_quiet_after_explicit":
                    submit();start();done();dispatch();AssistantSession.INSTANCE.complete("synthetic auto response");
                    Handler.flush();start();service.presence.edit().putBoolean("quiet",true).apply();done();
                    verify("completed",true,true);
                    require("interrupted_quiet".equals(service.report().getString("native_readback_status")),
                        "Quiet interruption erased a completed explicit receipt");break;
                case "playback_followed_by_error":
                    submit();start();done();service.ask("synthetic question","en-US","other-question");Handler.flush();
                    TextToSpeech.events.onError(TextToSpeech.token);Handler.flush();verify("completed",true,true);break;
                case "playback_reject_invisible_while_active":
                    submit();start();rejectInvisible(true);rejectInvisible(false);verify("started",true,false);
                    done();verify("completed",true,true);break;
                case "pending_no_audio":
                    dispatch();
                    require(!service.report().getBoolean("audio_interruptible"),"Protected claim exposed as audio");
                    try{service.interruptAudioFromOwner();throw new AssertionError("Protected submission interrupted");}
                    catch(IllegalStateException expected){}
                    require(PendingVoiceStore.claimed&&AssistantSession.INSTANCE.conversation.running(),"Claim changed");break;
                default:throw new AssertionError("Unknown fixture");
            }
        }finally{service.onDestroy();Handler.flush();}
    }
}
