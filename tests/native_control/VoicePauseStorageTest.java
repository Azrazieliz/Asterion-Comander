package com.asterion.control;

import android.content.Intent;
import android.os.Handler;
import android.speech.SpeechRecognizer;
import android.speech.tts.TextToSpeech;
import org.json.JSONObject;

/** Host-only wake pause, persistence failure and explicit recovery. No audio or storage. */
public final class VoicePauseStorageTest {
    private static final VoiceDialogueService service=new VoiceDialogueService();
    private static void require(boolean value,String reason){if(!value)throw new AssertionError(reason);}
    private static void send(String action){service.onStartCommand(new Intent(action),0,1);Handler.flush();}
    private static void play(){
        TextToSpeech.events.onStart(TextToSpeech.token);Handler.flush();
        TextToSpeech.events.onDone(TextToSpeech.token);Handler.flush();
    }
    private static JSONObject verifyWakeDisplay()throws Exception{
        JSONObject r=service.report(),wake=service.wakeDisplay();
        String[] keys={"enabled","wake_requested","wake_paused_by_owner","wake_pause_persistence_unconfirmed",
            "wake_blocked_for_permission","microphone_permission","always_listening_enabled",
            "ambient_recognizer_active","microphone_active"};
        require(wake.length()==keys.length,"Settings projection included unrelated data");
        for(String key:keys)require(wake.get(key) instanceof Boolean&&wake.get(key).equals(r.get(key)),
            "Settings projection disagrees with live evidence: "+key);
        return r;
    }
    private static void paused(boolean unsaved)throws Exception{
        JSONObject r=verifyWakeDisplay();
        require(r.getBoolean("enabled")&&r.getBoolean("wake_requested")&&r.getBoolean("wake_paused_by_owner")
            &&!r.getBoolean("always_listening_enabled")&&!r.getBoolean("ambient_recognizer_active")
            &&!r.getBoolean("background_cpu_wake_held")&&!Handler.waiting(20000)
            &&!Handler.waiting(250)&&!Handler.waiting(300)&&!Handler.waiting(400)&&!Handler.waiting(500)
            &&!Handler.waiting(600)&&!Handler.waiting(800)&&!Handler.waiting(1500),
            "Owner pause left ambient work, a refresh or a retry active");
        require(r.optBoolean("wake_pause_persistence_unconfirmed")==unsaved,
            "Wake status confused session suspension with a durable setting");
    }
    private static void failure(boolean pause,String mode)throws Exception{
        service.prefs.throwEdit=mode.endsWith("edit");
        service.prefs.throwCommit=mode.endsWith("throw");
        service.prefs.refuseCommit=!service.prefs.throwEdit&&!service.prefs.throwCommit;
        String warning="";
        try{service.setWakePausedFromOwner(pause);}
        catch(IllegalStateException unavailable){warning=unavailable.getMessage();}
        finally{service.prefs.throwEdit=false;service.prefs.throwCommit=false;service.prefs.refuseCommit=false;}
        paused(true);
        require(warning.contains("this session")&&warning.contains("could not be saved")&&!warning.contains("private "),
            "Missing transient pause warning or exposed provider diagnostic");
    }
    public static void main(String[] args)throws Exception{
        String mode=args[0];
        service.prefs.edit().putBoolean(VoiceDialogueService.MUSIC_SAFE_MIGRATION_PREF,true)
            .putBoolean(VoiceDialogueService.ALWAYS_ON_PREF,true).apply();
        service.onCreate();send("START");
        try{
            if(mode.startsWith("foreground_")){
                boolean speaker=mode.contains("speaker");
                if(speaker)service.sayOnly("before","en-US");
                else service.ask("question","en-US","foreground");
                Handler.flush();
                if(!speaker){play();SpeechRecognizer.events.onReadyForSpeech(null);}
                if(mode.contains("answer"))SpeechRecognizer.result("approved answer");
                failure(true,mode);
                require(SpeechRecognizer.cancels==0&&TextToSpeech.stops==0,
                    "Pausing wake cancelled a separate foreground exchange");
                if(speaker){
                    play();require("completed".equals(service.report().getJSONObject("playback_receipt").getString("phase")),
                        "Wake pause lost explicit playback");
                }else{
                    if(!mode.contains("answer"))SpeechRecognizer.result("approved answer");
                    require("approved answer".equals(service.report().getString("transcript")),
                        "Wake pause changed an unrelated foreground answer");
                    service.acknowledge("foreground");
                }
                paused(true);return;
            }
            if(!mode.equals("pending")){Handler.advance(500);SpeechRecognizer.events.onReadyForSpeech(null);}
            var old=SpeechRecognizer.events;
            if(mode.equals("retry"))old.onError(SpeechRecognizer.ERROR_NO_MATCH);
            if(mode.equals("followup"))SpeechRecognizer.result("Asterion");
            if(mode.equals("order"))service.prefs.onCommit=()->require(SpeechRecognizer.cancels==1
                &&SpeechRecognizer.destroys==1&&!Handler.waiting(20000)&&!Handler.waiting(90000),
                "Wake remained active while waiting for the preference write");
            if(mode.equals("permission"))service.syntheticPermission=-1;
            verifyWakeDisplay();
            if(mode.startsWith("resume_")){
                service.setWakePausedFromOwner(true);paused(false);failure(false,mode);
            }else if(mode.equals("order")||mode.equals("normal")){
                service.setWakePausedFromOwner(true);paused(false);return;
            }else failure(true,mode);
            int starts=SpeechRecognizer.starts;
            require(!Handler.waiting(90000)&&!service.report().getBoolean("microphone_active")
                &&SpeechRecognizer.destroys==starts,"A recognizer or wake timer survived Pause");
            if(old!=null){
                old.onReadyForSpeech(null);SpeechRecognizer.result("Asterion, obsolete request");old.onError(7);Handler.flush();
                require(SpeechRecognizer.starts==starts&&PendingVoiceStore.writes==0,
                    "An old wake callback escaped the owner pause");
            }
            if(mode.equals("permission")){
                int attempts=service.prefs.commitAttempts;
                try{service.setWakePausedFromOwner(false);throw new AssertionError("Denied microphone resumed wake");}
                catch(IllegalStateException denied){require(denied.getMessage().contains("microphone"),"Wrong permission error");}
                require(service.prefs.commitAttempts==attempts,"A denied resume changed preferences");
                service.syntheticPermission=0;paused(true);
            }
            send("START");paused(true);
            if(mode.startsWith("talk_")||mode.startsWith("test_")){
                send(mode.startsWith("talk_")?"TALK":"TEST");play();
                require(SpeechRecognizer.starts==starts+1,"Wake pause blocked a one-shot owner request");
                SpeechRecognizer.events.onError(SpeechRecognizer.ERROR_NO_MATCH);Handler.flush();paused(true);
            }
            if(!mode.startsWith("resume_")){
                service.setWakePausedFromOwner(true);paused(false);
                require(VoiceDialogueService.wakePaused(service),"A valid persistence retry did not save Pause");
            }
            service.setWakePausedFromOwner(false);int before=SpeechRecognizer.starts;Handler.advance(250);
            JSONObject active=service.report();
            require(SpeechRecognizer.starts==before+1&&active.getBoolean("ambient_recognizer_active")
                &&active.getBoolean("always_listening_enabled")&&!active.getBoolean("wake_paused_by_owner")
                &&!active.getBoolean("wake_pause_persistence_unconfirmed"),"Explicit valid resume did not restore wake once");
        }finally{
            service.onDestroy();Handler.flush();
            require(PendingVoiceStore.writes==0&&AssistantSession.INSTANCE.submissions==0,
                "No dispatch or stored samples are permitted in this fixture");
        }
    }
}
