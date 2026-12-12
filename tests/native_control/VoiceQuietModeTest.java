package com.asterion.control;

import android.content.Intent;
import android.os.Handler;
import android.speech.SpeechRecognizer;
import android.speech.tts.TextToSpeech;
import org.json.JSONObject;

/** Synthetic native conversation, actual voice bridge and service. No live engine or storage. */
public final class VoiceQuietModeTest {
    private static final VoiceDialogueService service=new VoiceDialogueService();
    private static final AssistantSession chat=AssistantSession.INSTANCE;
    private static final String ANSWER="Synthetic answer.\n" + "\u0060\u0060\u0060asterion_action\nprivate-fixture\n\u0060\u0060\u0060";
    private static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
    private static void quiet(boolean value){service.presence.edit().putBoolean("quiet",value).apply();}
    private static void send(String action){service.onStartCommand(new Intent(action),0,1);}
    private static void create(boolean nativeReply,boolean quietMode)throws Exception{
        PendingVoiceStore.fixture=nativeReply;
        service.prefs.edit().putBoolean(VoiceDialogueService.MUSIC_SAFE_MIGRATION_PREF,true).apply();
        quiet(quietMode);service.onCreate();send("START");Handler.flush();
        if(nativeReply){
            // Drive the existing exact-claim callback on the simulated main thread.
            var dispatch=VoiceDialogueService.class.getDeclaredMethod("dispatchNativeOwnerVoice");
            dispatch.setAccessible(true);dispatch.invoke(service);
            require(chat.submissions==1&&chat.conversation.running(),"Synthetic conversation not admitted");
        }
    }
    private static void respond(){chat.complete(ANSWER);}
    private static void start(){TextToSpeech.events.onStart(TextToSpeech.token);Handler.flush();}
    private static void done(){TextToSpeech.events.onDone(TextToSpeech.token);Handler.flush();}
    private static void saved()throws Exception{
        require(chat.submissions==1&&chat.conversation.messages.size()==1
            &&ANSWER.equals(chat.conversation.messages.get(0).text)&&chat.cancels==0,
            "Quiet mode modified, cancelled or replayed the visible response");
        require(PendingVoiceStore.clears==1&&!PendingVoiceStore.claimed&&PendingVoiceStore.writes==0,
            "Quiet mode altered exact claim settlement");
        JSONObject r=service.report();
        require("native_response_completed".equals(r.getString("last_voice_dispatch"))
            &&r.getBoolean("native_response_review_required"),"Text completion or review evidence was lost");
    }
    private static void silenced(int accepted,boolean began)throws Exception{
        quiet(false);Handler.flush();
        JSONObject r=service.report();
        require(TextToSpeech.queued==accepted&&SpeechRecognizer.starts==0
            &&!r.getBoolean("speaker_active")&&!r.getBoolean("speaker_finished")
            &&!r.getBoolean("bounded_cpu_wake_held")&&!Handler.waiting(90000),
            "Automatic readback escaped quiet or retained its CPU/timeout");
        require(r.getBoolean("speaker_started")==began&&"ready".equals(r.getString("phase"))
            &&(began?"interrupted_quiet":"suppressed_quiet").equals(r.getString("native_readback_status")),
            "Quiet suppression was counted as failure, completion or hidden playback");
        saved();
    }
    public static void main(String[] args)throws Exception{
        String mode=args[0];
        if(mode.equals("quiet_preserves_wake"))
            service.prefs.edit().putBoolean(VoiceDialogueService.ALWAYS_ON_PREF,true).apply();
        create(!mode.startsWith("explicit_"),mode.equals("quiet_at_admission")||mode.startsWith("explicit_"));
        try{
            switch(mode){
                case "quiet_at_admission":
                    respond();Handler.flush();silenced(0,false);break;
                case "quiet_during_generation":
                    quiet(true);quiet(false);respond();Handler.flush();silenced(0,false);break;
                case "quiet_before_completion":
                    quiet(true);respond();Handler.flush();silenced(0,false);break;
                case "quiet_while_queued":
                    respond();quiet(true);silenced(0,false);break;
                case "quiet_during_provider_setup":
                    TextToSpeech.onInstall=()->service.presence.quietBeforeNotification(true);
                    respond();Handler.flush();silenced(0,false);break;
                case "quiet_after_queue":
                    respond();Handler.flush();quiet(true);start();done();
                    require(TextToSpeech.stops==1,"Queued provider not stopped");
                    silenced(1,false);break;
                case "quiet_while_active":
                    respond();Handler.flush();start();quiet(true);done();
                    require(TextToSpeech.stops==1,"Active automatic readback not stopped");
                    silenced(1,true);break;
                case "quiet_stop_unsent":
                    TextToSpeech.stopStatus=-1;respond();quiet(true);silenced(0,false);
                    require(service.report().getString("error").isEmpty(),"An unsent turn requires no Android stop");break;
                case "quiet_stop_queued":case "quiet_stop_active":
                case "quiet_stop_throws":case "quiet_stop_before_notification":{
                    boolean began=!mode.endsWith("queued");
                    respond();Handler.flush();if(began)start();
                    TextToSpeech.stopStatus=-1;TextToSpeech.throwOnStop=mode.endsWith("throws");
                    if(mode.endsWith("notification"))service.presence.quietBeforeNotification(true);
                    else quiet(true);
                    if(!began)start();
                    done();quiet(false);Handler.flush();
                    JSONObject r=service.report();
                    require(TextToSpeech.stops==1&&TextToSpeech.queued==1&&SpeechRecognizer.starts==0
                        &&!r.getBoolean("speaker_active")&&!r.getBoolean("speaker_finished")
                        &&r.getBoolean("speaker_started")==began&&!r.getBoolean("bounded_cpu_wake_held")
                        &&!Handler.waiting(90000),"Quiet did not retire the local turn exactly once");
                    require("stop_unconfirmed".equals(r.getString("native_readback_status"))
                        &&r.getString("error").contains("not confirmed")&&!r.toString().contains("synthetic backend detail"),
                        "Quiet misreported Android stop rejection as "+r.getString("native_readback_status"));
                    saved();break;
                }
                case "quiet_then_explicit":
                    respond();quiet(true);service.sayOnly("manual","en-US");Handler.flush();
                    require(TextToSpeech.queued==1&&"manual".equals(service.report().getString("question")),
                        "Stale automatic utterance replaced explicit playback");
                    start();done();saved();break;
                case "quiet_overlap":
                    service.sayOnly("manual","en-US");Handler.flush();start();quiet(true);respond();Handler.flush();
                    require(TextToSpeech.queued==1&&TextToSpeech.stops==0&&service.report().getBoolean("speaker_active"),
                        "Automatic response replaced explicit playback");
                    done();saved();break;
                case "native_ordinary":
                    respond();Handler.flush();start();done();
                    require(TextToSpeech.queued==1&&service.report().getBoolean("speaker_finished")
                        &&"completed".equals(service.report().getString("native_readback_status"))
                        &&!service.report().getString("question").contains("private-fixture"),
                        "Normal native readback lost or spoke an action block");
                    saved();break;
                case "native_interrupted":
                    respond();Handler.flush();start();service.interruptAudioFromOwner();quiet(true);quiet(false);done();
                    require(TextToSpeech.queued==1&&!service.report().getBoolean("speaker_finished")
                        &&"interrupted".equals(service.report().getString("native_readback_status")),
                        "Stale quiet preference overwrote owner interruption");saved();break;
                case "native_interrupt_refused":case "native_test_interrupt_refused":
                case "explicit_talk_interrupt_refused":case "explicit_question_interrupt_refused":{
                    boolean test=mode.contains("_test_"),talk=mode.contains("_talk_");
                    if(mode.startsWith("native_")){
                        respond();Handler.flush();start();
                        if(test){done();send("TEST");Handler.flush();start();}
                    }else{
                        if(talk)send("TALK");else service.ask("synthetic question","en-US");
                        Handler.flush();if(!talk)start();
                    }
                    TextToSpeech.stopStatus=-1;TextToSpeech.throwOnStop=test;
                    try{service.interruptAudioFromOwner();throw new AssertionError("Rejected speaker stop reported success");}
                    catch(IllegalStateException warning){require(warning.getMessage().contains("not confirmed"),"Missing stop warning");}
                    done();
                    JSONObject r=service.report();
                    require(r.getString("error").contains("not confirmed")&&"interrupted".equals(r.getString("phase"))
                        &&!r.getBoolean("audio_interruptible")&&!r.getBoolean("bounded_cpu_wake_held")
                        &&r.getJSONObject("playback_receipt").length()==0&&!Handler.waiting(90000)
                        &&SpeechRecognizer.starts==0&&TextToSpeech.stops==1,"Unconfirmed stop leaked work or fabricated a manual receipt");
                    if(mode.startsWith("native_")){
                        saved();
                        require((test?"completed":"stop_unconfirmed").equals(r.getString("native_readback_status")),
                            "The wrong readback received the stop result");
                    }else require((talk?"audio_interrupted_by_owner":"not_started").equals(r.getString("last_voice_dispatch")),
                        "Question interruption invented an owner command");
                    if(test)require("interrupted".equals(r.getJSONObject("local_test_receipt").getString("phase"))
                        &&r.getJSONObject("local_test_receipt").getString("error").contains("not confirmed"),
                        "Phone test lost its stop warning");
                    break;
                }
                case "native_stop":
                    respond();send("STOP");quiet(true);quiet(false);Handler.flush();
                    require(TextToSpeech.queued==0&&!service.report().getBoolean("enabled")
                        &&!service.report().getBoolean("bounded_cpu_wake_held"),"Quiet callback revived a stopped service");break;
                case "native_cleanup_failure":
                    quiet(true);PendingVoiceStore.blockClear=true;respond();Handler.flush();
                    require("failed".equals(service.report().getString("phase"))&&PendingVoiceStore.claimed
                        &&TextToSpeech.queued==0&&chat.conversation.messages.size()==1,"Quiet bypassed claim review");
                    require("blocked_claim".equals(service.report().getString("native_readback_status"))
                        &&service.report().getBoolean("native_response_review_required"),"Cleanup failure hid review evidence");break;
                case "native_timeout":
                    respond();android.os.SystemClock.now+=90000;Handler.flush();quiet(true);
                    require("timed_out".equals(service.report().getString("native_readback_status"))&&TextToSpeech.queued==0
                        &&!service.report().getBoolean("bounded_cpu_wake_held"),"Expired readback counted as manual interruption");
                    saved();break;
                case "native_style_status_rate":case "native_style_status_pitch":{
                    TextToSpeech.refusedStyle=mode.endsWith("rate")?"rate":"pitch";
                    respond();Handler.flush();JSONObject r=service.report();
                    require(TextToSpeech.queued==0&&SpeechRecognizer.starts==0
                        &&"failed".equals(r.getString("native_readback_status"))
                        &&r.getString("error").contains(TextToSpeech.refusedStyle)
                        &&!r.getBoolean("bounded_cpu_wake_held")&&!Handler.waiting(90000)
                        &&r.getJSONObject("playback_receipt").length()==0,
                        "Rejected automatic style was queued or misattributed");
                    saved();break;
                }
                case "native_unavailable":
                    TextToSpeech.languageStatus=TextToSpeech.LANG_MISSING_DATA;respond();Handler.flush();
                    require(TextToSpeech.queued==0&&"failed".equals(service.report().getString("native_readback_status"))
                        &&!service.report().getBoolean("speaker_finished"),"Unavailable playback reported successful");
                    saved();break;
                case "native_unrelated_pref":
                    respond();service.prefs.edit().putBoolean("quiet",true).apply();
                    service.presence.edit().putBoolean("visible",false).apply();
                    Handler.flush();start();done();
                    require(TextToSpeech.queued==1&&"completed".equals(service.report().getString("native_readback_status")),
                        "Unrelated setting overrode native audio");saved();break;
                case "native_no_review":
                    quiet(true);chat.complete("ordinary reply");Handler.flush();
                    require(!service.report().getBoolean("native_response_review_required")&&TextToSpeech.queued==0
                        &&"ordinary reply".equals(chat.conversation.messages.get(0).text),"Quiet invented review or erased text");break;
                case "quiet_preserves_wake":
                    quiet(true);respond();Handler.flush();
                    require(VoiceDialogueService.wakeRequested(service)&&!service.report().getBoolean("wake_paused_by_owner")
                        &&service.report().getBoolean("always_listening_enabled")&&TextToSpeech.queued==0&&SpeechRecognizer.starts==0,
                        "Quiet mode changed wake permission or activated the microphone");saved();break;
                case "native_explicit_overlap":
                    service.sayOnly("manual","en-US");Handler.flush();start();respond();Handler.flush();
                    require(TextToSpeech.queued==1&&TextToSpeech.stops==0&&service.report().getBoolean("speaker_active")
                        &&"suppressed_foreground".equals(service.report().getString("native_readback_status")),
                        "Automatic readback preempted the explicit speaker");done();saved();break;
                case "explicit_playback":
                    service.sayOnly("manual","fr-FR");Handler.flush();start();quiet(false);quiet(true);done();
                    require(TextToSpeech.queued==1&&TextToSpeech.stops==0&&service.report().getBoolean("speaker_finished")
                        &&SpeechRecognizer.starts==0,"Quiet blocked explicit speaker playback");break;
                case "explicit_talk":case "explicit_test":
                    send(mode.equals("explicit_talk")?"TALK":"TEST");Handler.flush();start();quiet(false);quiet(true);done();
                    require(TextToSpeech.queued==1&&TextToSpeech.stops==0&&SpeechRecognizer.starts==1,
                        "Quiet blocked an explicit Talk or speaker test");
                    if(mode.equals("explicit_test")){
                        SpeechRecognizer.result("valid fixture");
                        require("answered".equals(service.report().getJSONObject("local_test_receipt").getString("phase")),
                            "Quiet corrupted the explicit test receipt");
                    }
                    break;
                default:throw new AssertionError("Unknown fixture");
            }
        }finally{
            service.onDestroy();Handler.flush();
            require(service.presence.listeners()==0,"Quiet observer leaked after service shutdown");
        }
    }
}
