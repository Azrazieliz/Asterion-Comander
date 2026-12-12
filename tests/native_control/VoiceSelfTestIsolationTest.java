package com.asterion.control;

import android.content.Intent;
import android.os.Handler;
import android.os.SystemClock;
import android.speech.SpeechRecognizer;
import android.speech.tts.TextToSpeech;
import org.json.JSONObject;

/** Phone TEST owns one receipt; ordinary questions and wake have their own lifetimes. */
public final class VoiceSelfTestIsolationTest {
    private static final VoiceDialogueService service=new VoiceDialogueService();
    private static final String TEST="selftest-11111111-2222-3333-4444-555555555555";
    private static final String NEXT="selftest-aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";
    private static final String ANSWER="synthetic test result";
    private static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
    private static void send(Intent intent){service.onStartCommand(intent,0,1);}
    private static void test(String id){send(new Intent("TEST").putExtra("test_id",id));}
    private static void play(){
        Handler.flush();TextToSpeech.events.onStart(TextToSpeech.token);Handler.flush();
        SystemClock.now+=10;TextToSpeech.events.onDone(TextToSpeech.token);Handler.flush();
    }
    private static JSONObject receipt()throws Exception{return service.report().getJSONObject("local_test_receipt");}
    private static String expect(String id,String phase)throws Exception{
        JSONObject r=receipt();
        require(id.equals(r.optString("id"))&&phase.equals(r.optString("phase")),"Wrong test identity or status");
        require(("answered".equals(phase)?ANSWER:"").equals(r.getString("transcript")),
            "Other turn's transcript in phone test receipt");
        return r.toString();
    }
    private static void unchanged(String saved)throws Exception{
        require(saved.equals(receipt().toString()),"An unrelated event rewrote terminal phone test evidence");
    }
    private static String finish(boolean denied)throws Exception{
        test(TEST);play();
        if(denied)service.syntheticPermission=-1;
        SpeechRecognizer.result(denied?"ignored after loss":ANSWER);
        require(!service.report().getBoolean("answer_pending_ack"),"Phone test leaked into pending answers");
        return expect(TEST,denied?"permission_required":"answered");
    }
    private static void rejectOrdinaryId(String prompt)throws Exception{
        int sent=TextToSpeech.queued;String id=service.report().getString("question_id");
        try{
            service.ask(prompt,"en-US",TEST);
            throw new AssertionError("Ordinary request accepted a phone test ID");
        }catch(IllegalArgumentException expected){}
        Handler.flush();
        require(sent==TextToSpeech.queued&&id.equals(service.report().getString("question_id")),
            "Rejected request changed the active turn");
    }
    public static void main(String[] args)throws Exception{
        String mode=args[0];
        service.prefs.edit().putBoolean(VoiceDialogueService.MUSIC_SAFE_MIGRATION_PREF,true)
            .putBoolean(VoiceDialogueService.ALWAYS_ON_PREF,mode.startsWith("ambient_")).apply();
        service.onCreate();send(new Intent("START"));
        if(!mode.startsWith("startup_"))Handler.flush();
        try{
            switch(mode){
                case "ordinary_before_test":
                    rejectOrdinaryId("ordinary question");
                    require(receipt().length()==0,"No explicit test was requested");break;
                case "ordinary_during_test":
                    test(TEST);Handler.flush();rejectOrdinaryId(VoiceReplyPolicy.testPrompt("en-US"));
                    play();SpeechRecognizer.result(ANSWER);expect(TEST,"answered");break;
                case "ordinary_after_playback":{
                    String saved=finish(false);service.sayOnly("ordinary reply","en-US");play();
                    rejectOrdinaryId("ordinary question");unchanged(saved);break;
                }
                case "ambient_ordinary_after_wake":{
                    String saved=finish(false);Handler.advance(1500);rejectOrdinaryId("ordinary question");
                    require(service.report().getBoolean("ambient_recognizer_active")
                        &&SpeechRecognizer.starts==2,"Rejected question preempted authorized wake");
                    unchanged(saved);break;
                }
                case "ordinary_ack_test":{
                    String saved=finish(false);
                    try{service.acknowledge(TEST);throw new AssertionError("Phone test accepted ordinary answer acknowledgement");}
                    catch(IllegalStateException expected){}
                    unchanged(saved);break;
                }
                case "ordinary_valid_prefix":{
                    String saved=finish(false);
                    String id="selftest-inventory";service.ask("ordinary","fr-FR",id);service.ask("ordinary","fr-FR",id);play();
                    SpeechRecognizer.result("ordinary result");
                    require(service.report().getBoolean("answer_pending_ack")&&TextToSpeech.queued==2,
                        "Ordinary answer auto-consumed or safe retry spoke twice");
                    service.acknowledge(id);unchanged(saved);break;
                }
                case "ordinary_loses_permission":{
                    String saved=finish(false);service.ask("ordinary","en-US","ordinary-question");play();
                    service.syntheticPermission=-1;SpeechRecognizer.result("ignored");
                    require("permission_required".equals(service.report().getString("phase"))
                        &&service.report().getString("transcript").isEmpty(),"Ordinary denied result was retained");
                    unchanged(saved);break;
                }
                case "answered_enable":case "permission_enable":{
                    String saved=finish(mode.startsWith("permission"));service.syntheticPermission=0;
                    MainActivity.syntheticForeground=new Object();
                    VoiceDialogueService.enableFromOwnerApi(service);
                    require("ambient_starting".equals(service.report().getString("phase")),"Wake was not explicitly enabled");
                    unchanged(saved);Handler.advance(250);unchanged(saved);
                    require(service.report().getBoolean("ambient_recognizer_active"),"Authorized wake failed to resume");break;
                }
                case "answered_talk_no_engine":case "permission_talk_no_engine":{
                    String saved=finish(mode.startsWith("permission"));service.syntheticPermission=0;
                    SpeechRecognizer.available=false;send(new Intent("TALK"));Handler.flush();
                    require("failed".equals(service.report().getString("phase"))&&TextToSpeech.queued==1,
                        "Unavailable Talk did not return its own error");unchanged(saved);break;
                }
                case "ambient_denied_after_answer":{
                    String saved=finish(false);service.syntheticPermission=-1;Handler.advance(1500);
                    require("permission_required".equals(service.report().getString("phase"))&&SpeechRecognizer.starts==1,
                        "Denied wake started a provider");unchanged(saved);break;
                }
                case "startup_busy_talk":
                    send(new Intent("TALK"));test(TEST);expect(TEST,"rejected");Handler.flush();
                    require(TextToSpeech.queued==1&&service.report().getBoolean("voice_control_active"),
                        "Rejected phone test disturbed pending Talk");expect(TEST,"rejected");break;
                case "startup_first_test":
                    test(TEST);test(NEXT);expect(TEST,"initializing");play();
                    SpeechRecognizer.result(ANSWER);expect(TEST,"answered");
                    require(TextToSpeech.queued==1,"Pending phone test was replaced");break;
                case "active_first_test":
                    test(TEST);play();test(NEXT);SpeechRecognizer.result(ANSWER);expect(TEST,"answered");
                    require(TextToSpeech.queued==1,"Live phone test was replaced");break;
                case "permission_new_test":{
                    String saved=finish(true);service.syntheticPermission=0;test(TEST);Handler.flush();unchanged(saved);
                    test(NEXT);play();SpeechRecognizer.result(ANSWER);expect(NEXT,"answered");
                    require(TextToSpeech.queued==2&&SpeechRecognizer.starts==2,"New phone test was not independent");break;
                }
                case "ordinary_answer_then_test":{
                    service.ask("ordinary","fr-FR","ordinary-question");play();SpeechRecognizer.result("ordinary answer");
                    test(TEST);String saved=expect(TEST,"rejected");JSONObject r=receipt();
                    require(!r.getBoolean("speaker_started")&&!r.getBoolean("speaker_finished")
                        &&!r.getJSONObject("audio_timing").getBoolean("observed")
                        &&service.report().getBoolean("answer_pending_ack"),"Rejected test inherited another answer");
                    service.acknowledge("ordinary-question");unchanged(saved);break;
                }
                default:throw new AssertionError("Unknown isolation fixture");
            }
            require(PendingVoiceStore.writes==0&&AssistantSession.INSTANCE.submissions==0,
                "Phone test or ordinary question reached assistant dispatch");
        }finally{service.onDestroy();Handler.flush();}
    }
}
