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
    private static void styleRoundTrip(double rate,double pitch,boolean configure)throws Exception{
        if(configure)service.configureVoiceSettings(new JSONObject().put("rate",rate).put("pitch",pitch));
        JSONObject wire=new JSONObject(service.voiceSettings().toString());
        JSONObject status=new JSONObject(service.report().toString());
        try{service.configureVoiceSettings(wire);}
        catch(IllegalArgumentException invalid){
            throw new AssertionError("Voice service rejected its own rate="+wire.getDouble("rate")+
                " pitch="+wire.getDouble("pitch"),invalid);
        }
        require(wire.getDouble("rate")==rate&&wire.getDouble("pitch")==pitch
            &&status.getDouble("speech_rate")==rate&&status.getDouble("speech_pitch")==pitch,
            "Reported voice settings differ from requested decimals: "+wire.getDouble("rate")+", "+wire.getDouble("pitch"));
        require(TextToSpeech.queued==0&&SpeechRecognizer.starts==0,"Settings access started audio");
    }
    private static void rejectedStyle(String mode)throws Exception{
        styleRoundTrip(0.93,1.07,true);
        int changes=TextToSpeech.styleChanges;
        JSONObject request=new JSONObject().put("rate",1).put("pitch",1);
        switch(mode){
            case "style_reject_empty":request=new JSONObject();break;
            case "style_reject_missing_rate":request.remove("rate");break;
            case "style_reject_missing_pitch":request.remove("pitch");break;
            case "style_reject_null":request.put("rate",JSONObject.NULL);break;
            case "style_reject_boolean":request.put("pitch",true);break;
            case "style_reject_text":request.put("rate","invalid");break;
            case "style_reject_numeric_string":request.put("pitch","1.05");break;
            case "style_reject_object":request.put("rate",new JSONObject());break;
            case "style_reject_low":request.put("rate",0.849999999);break;
            case "style_reject_high":request.put("pitch",1.100000001);break;
            default:throw new AssertionError("Unexpected voice preference fixture");
        }
        boolean rejected=false;
        try{service.configureVoiceSettings(request);}catch(IllegalArgumentException expected){rejected=true;}
        JSONObject after=service.voiceSettings();
        require(after.getDouble("rate")==0.93&&after.getDouble("pitch")==1.07
            &&service.prefs.getFloat("rate",0)==0.93f&&service.prefs.getFloat("pitch",0)==1.07f,
            "Invalid pair overwrote owner style: "+after.getDouble("rate")+", "+after.getDouble("pitch"));
        require(rejected&&TextToSpeech.styleChanges==changes,"Invalid pair was accepted or reached the speaker");
    }
    private static void styleGate(String mode)throws Exception{
        boolean pending=mode.startsWith("style_gate_pending_"),destroyed=false;
        service.prefs.edit().putBoolean(VoiceDialogueService.MUSIC_SAFE_MIGRATION_PREF,true)
            .putFloat("rate",0.93f).putFloat("pitch",1.07f).apply();
        service.onCreate();send(new Intent("START"));
        try{
            if(!pending)Handler.flush();
            switch(mode){
                case "style_gate_pending_talk":send(new Intent("TALK"));break;
                case "style_gate_pending_test":send(new Intent("TEST"));break;
                case "style_gate_stop":stop();break;
                case "style_gate_worker_stop":
                    android.os.Looper.worker=true;
                    try{VoiceDialogueService.stopFromOwnerApi(service);}
                    finally{android.os.Looper.worker=false;}
                    break;
                case "style_gate_destroyed":service.onDestroy();destroyed=true;break;
                case "style_gate_speaking":queuedQuestion();break;
                case "style_gate_listening":queuedQuestion();start();done();break;
                case "style_gate_processing":queuedQuestion();start();done();SpeechRecognizer.events.onEndOfSpeech();break;
                default:throw new AssertionError("Unexpected voice settings gate");
            }
            JSONObject before=service.report();
            require(before.getBoolean("foreground_audio_waiting_for_speaker")==pending,"Unexpected startup state");
            if(mode.contains("stop")||destroyed)require(!before.getBoolean("enabled"),"Stop did not take effect");
            else if(!pending)require(mode.endsWith(before.getString("phase")),"Missing in-flight audio fixture");
            int changes=TextToSpeech.styleChanges;
            boolean rejected=false;
            try{service.configureVoiceSettings(new JSONObject().put("rate",1).put("pitch",1));}
            catch(IllegalStateException expected){rejected=true;}
            JSONObject after=service.report();
            require(after.getDouble("speech_rate")==0.93&&after.getDouble("speech_pitch")==1.07
                &&service.prefs.getFloat("rate",0)==0.93f&&service.prefs.getFloat("pitch",0)==1.07f,
                "Late style request overwrote settings while "+before.getString("phase"));
            require(rejected&&TextToSpeech.styleChanges==changes&&before.getString("phase").equals(after.getString("phase")),
                "Out-of-turn style request reached the speaker or replaced the current turn");
            if(pending){
                Handler.flush();
                require(TextToSpeech.queued==1&&!service.report().getBoolean("foreground_audio_waiting_for_speaker"),
                    "Rejecting settings lost the previously admitted Talk or Test");
            }
        }finally{if(!destroyed)service.onDestroy();Handler.flush();}
    }
    private static void savedStyle(String mode)throws Exception{
        service.prefs.edit().putBoolean(VoiceDialogueService.MUSIC_SAFE_MIGRATION_PREF,true).apply();
        service.onCreate();send(new Intent("START"));
        try{
            if(!mode.endsWith("initializing"))Handler.flush();
            if(mode.endsWith("after_playback")){
                service.sayOnly("before","en-US");Handler.flush();start();done();
                require(TextToSpeech.queuedRate==0.96f&&TextToSpeech.queuedPitch==1f,"Wrong prior pair");
            }
            int before=TextToSpeech.styleChanges,queued=TextToSpeech.queued;
            if(mode.endsWith("idle"))TextToSpeech.rejectStyle="rate";
            if(mode.endsWith("initializing"))TextToSpeech.rejectStyle="pitch";
            JSONObject saved;
            try{saved=service.configureVoiceSettings(new JSONObject().put("rate",0.93).put("pitch",1.07));}
            catch(IllegalStateException unavailable){
                throw new AssertionError("Idle speaker failed a preference update after rate="
                    +service.prefs.getFloat("rate",0)+" pitch="+service.prefs.getFloat("pitch",0));
            }
            require(saved.getBoolean("ok")&&saved.getDouble("rate")==0.93&&saved.getDouble("pitch")==1.07
                &&service.prefs.getFloat("rate",0)==0.93f&&service.prefs.getFloat("pitch",0)==1.07f,
                "Saved reply differs from stored pair");
            Handler.flush();TextToSpeech.rejectStyle="";
            require(TextToSpeech.styleChanges==before,"A settings update reached the speaker outside playback");
            if(mode.endsWith("retry")){
                TextToSpeech.rejectStyle="pitch";
                service.sayOnly("failed setup","en-US");Handler.flush();
                require(TextToSpeech.queued==queued&&"failed".equals(service.report().getString("phase")),
                    "Playback setup failure reached the queue or reported completion");
                before=TextToSpeech.styleChanges;TextToSpeech.rejectStyle="";
            }
            service.sayOnly("after","en-US");
            boolean cancel=mode.endsWith("stop");
            if(cancel)stop();
            Handler.flush();
            require(TextToSpeech.styleChanges==before+(cancel?0:2)&&TextToSpeech.queued==queued+(cancel?0:1)
                &&SpeechRecognizer.starts==0,"Speaker configured outside the admitted queue");
            if(!cancel){
                require(TextToSpeech.queuedRate==0.93f&&TextToSpeech.queuedPitch==1.07f,"Queue did not receive saved pair");
                start();done();
            }
        }finally{service.onDestroy();Handler.flush();}
    }
    private static void styleWrite(String mode)throws Exception{
        service.configureVoiceSettings(new JSONObject().put("rate",0.93).put("pitch",1.07));
        service.sayOnly("before","en-US");Handler.flush();start();done();
        String previous=service.report().getJSONObject("playback_receipt").toString();
        int changes=TextToSpeech.styleChanges;
        String fault=mode.substring("style_write_".length());
        boolean normal="normal".equals(fault);
        service.prefs.throwEdit="edit".equals(fault);service.prefs.rejectStyleWrite=fault;
        if("receipt".equals(fault))service.prefs.unreadable=VoiceDialogueService.SYSTEM_SPEECH_PREF;
        JSONObject candidate=new JSONObject().put("rate",1.12).put("pitch",0.97);
        JSONObject reply=null;String failure=null;
        try{reply=service.configureVoiceSettings(candidate);}
        catch(IllegalStateException unavailable){failure=unavailable.getMessage();}
        finally{service.prefs.throwEdit=false;service.prefs.rejectStyleWrite="";service.prefs.unreadable="";}
        JSONObject status=service.report(),settings=service.voiceSettings();
        require(TextToSpeech.styleChanges==changes&&TextToSpeech.queued==1
            &&previous.equals(status.getJSONObject("playback_receipt").toString()),
            "Settings touched the speaker or replaced the last playback receipt");
        double rate=normal?1.12:0.93,pitch=normal?0.97:1.07;
        service.sayOnly("after","en-US");Handler.flush();
        require(TextToSpeech.queued==2&&TextToSpeech.queuedRate==(float)rate&&TextToSpeech.queuedPitch==(float)pitch,
            "The next utterance used an unaccepted pair: "+TextToSpeech.queuedRate+", "+TextToSpeech.queuedPitch);
        start();done();
        require(settings.getDouble("rate")==rate&&settings.getDouble("pitch")==pitch
            &&status.getDouble("speech_rate")==rate&&status.getDouble("speech_pitch")==pitch
            &&service.prefs.getFloat("rate",0)==(float)rate&&service.prefs.getFloat("pitch",0)==(float)pitch,
            "Runtime settings, report and preference view diverged");
        if(normal)require(reply!=null&&reply.getBoolean("ok")&&reply.getDouble("rate")==rate
            &&reply.getDouble("pitch")==pitch,"Receipt did not confirm the requested pair");
        else{
            require(reply==null&&failure!=null&&failure.contains("Voice settings")&&!failure.contains("private"),
                "Failed settings edit reported success or exposed a storage diagnostic");
            JSONObject retry=service.configureVoiceSettings(candidate);
            require(retry.getDouble("rate")==1.12&&retry.getDouble("pitch")==0.97,"Retry did not save both fields");
            service.sayOnly("retry","en-US");Handler.flush();
            require(TextToSpeech.queued==3&&TextToSpeech.queuedRate==1.12f&&TextToSpeech.queuedPitch==0.97f,
                "A successful retry did not reach subsequent playback");
            start();done();
        }
        require(SpeechRecognizer.starts==0,"Speaker settings started recognition");
    }
    private static void refusedStyle(String mode)throws Exception{
        service.sayOnly("before","en-US");Handler.flush();start();done();
        String previous=service.report().getJSONObject("playback_receipt").toString();
        service.configureVoiceSettings(new JSONObject().put("rate",0.93).put("pitch",1.07));
        String field=mode.endsWith("rate")?"rate":"pitch";
        TextToSpeech.refusedStyle=field;
        if(mode.contains("_say_"))service.sayOnly("current","en-US");
        else if(mode.contains("_ask_"))queuedQuestion();
        else send(new Intent(mode.contains("_talk_")?"TALK":"TEST"));
        Handler.flush();
        JSONObject status=service.report();
        require(TextToSpeech.queued==1,"Provider refused "+field+" but queued a mismatched pair: "
            +TextToSpeech.queuedRate+", "+TextToSpeech.queuedPitch);
        require("failed".equals(status.getString("phase"))&&status.getString("error").contains(field)
            &&!status.getBoolean("speaker_started")&&!status.getBoolean("speaker_finished")
            &&!status.getBoolean("bounded_cpu_wake_held")&&!Handler.waiting(90000)&&SpeechRecognizer.starts==0,
            "Provider refusal lost failure evidence or opened listening");
        JSONObject playback=status.getJSONObject("playback_receipt");
        if(mode.contains("_say_")){
            require("failed".equals(playback.getString("phase"))&&playback.getString("error").contains(field)
                &&playback.getString("speech_id").equals(status.getString("question_id")),"Wrong playback receipt");
        }else require(previous.equals(playback.toString()),"Other turn overwrote the prior explicit receipt");
        if(mode.contains("_test_")){
            JSONObject test=status.getJSONObject("local_test_receipt");
            require("failed".equals(test.getString("phase"))&&test.getString("error").contains(field)
                &&test.getString("id").equals(status.getString("question_id")),"Wrong self-test receipt");
        }
        require(status.getDouble("speech_rate")==0.93&&status.getDouble("speech_pitch")==1.07
            &&service.prefs.getFloat("rate",0)==0.93f&&service.prefs.getFloat("pitch",0)==1.07f,
            "Provider refusal rewrote the owner's preferences");
        TextToSpeech.refusedStyle="";
        service.sayOnly("retry","en-US");Handler.flush();start();done();
        require(TextToSpeech.queued==2&&TextToSpeech.queuedRate==0.93f&&TextToSpeech.queuedPitch==1.07f
            &&"completed".equals(service.report().getJSONObject("playback_receipt").getString("phase"))
            &&SpeechRecognizer.starts==0,"A valid retry did not reapply the complete saved pair");
    }
    private static void voiceHandoff(String mode)throws Exception{
        // The provider initially exposes an installed offline voice. Change
        // only synthetic provider state during callback installation.
        String fault=mode.substring(mode.lastIndexOf('_')+1);
        TextToSpeech.onInstall=()->{
            switch(fault){
                case "network":Voice.network=true;break;
                case "missing":TextToSpeech.voiceMissing=true;break;
                case "uninstalled":Voice.absent=true;break;
                case "locale":Voice.replacementLocale=java.util.Locale.JAPAN;break;
                case "identity":Voice.suffix="-other";break;
                case "unavailable":TextToSpeech.onVoiceRead=()->{
                    throw new IllegalStateException("private provider detail");
                };break;
                case "stop":TextToSpeech.onVoiceRead=VoiceDialogueLifecycleTest::stop;break;
                case "deadline":TextToSpeech.onVoiceRead=()->android.os.SystemClock.now+=90000;break;
                case "stable":break;
                default:throw new AssertionError("Unexpected provider fixture");
            }
        };
        boolean explicit=mode.startsWith("handoff_say_");
        if(explicit)service.sayOnly("fixture","en-US");
        else if(mode.startsWith("handoff_ask_"))queuedQuestion();
        else send(new Intent(mode.startsWith("handoff_test_")?"TEST":"TALK"));
        Handler.flush();
        JSONObject r=service.report();
        if(fault.equals("stable")){
            require(TextToSpeech.queued==1&&r.getBoolean("high_quality_offline_voice"),"Valid local voice rejected");
            start();done();
            require(service.report().getBoolean("speaker_finished")&&SpeechRecognizer.starts==0,
                "Local voice did not complete normally");return;
        }
        require(TextToSpeech.queued==0&&SpeechRecognizer.starts==0,
            "Provider changed before handoff; queued="+TextToSpeech.queued+" recognition="+SpeechRecognizer.starts);
        require(!r.getBoolean("bounded_cpu_wake_held")&&!Handler.waiting(90000)&&!r.getBoolean("speaker_finished")
            &&!r.getBoolean("system_speech_explicitly_allowed")&&!r.toString().contains("private provider detail"),
            "Failed handoff retained work, changed consent or exposed provider diagnostics");
        if(fault.equals("stop")){
            require(!r.getBoolean("enabled")&&"interrupted".equals(r.getJSONObject("playback_receipt").getString("phase")),
                "Late provider result overrode owner Stop");return;
        }
        require("failed".equals(r.getString("phase"))&&!r.getBoolean("applied_voice_confirmed")
            &&!r.getBoolean("high_quality_offline_voice"),"Stale voice was still presented as confirmed");
        if(explicit)require((fault.equals("deadline")?"timed_out":"failed").equals(
            r.getJSONObject("playback_receipt").getString("phase")),"Wrong terminal playback receipt");
        else require(r.getJSONObject("playback_receipt").length()==0,"Other audio minted an explicit receipt");
        if(mode.startsWith("handoff_test_"))require("failed".equals(r.getJSONObject("local_test_receipt").getString("phase")),
            "Unverified speaker passed a self-test");
        TextToSpeech.onInstall=()->{};TextToSpeech.onVoiceRead=()->{};TextToSpeech.voiceMissing=false;
        Voice.network=false;Voice.absent=false;Voice.replacementLocale=null;Voice.suffix="";
        service.sayOnly("next","en-US");Handler.flush();
        require(TextToSpeech.queued==1&&service.report().getBoolean("high_quality_offline_voice"),
            "Corrected local voice could not start a fresh turn");
        start();done();
        require(service.report().getBoolean("speaker_finished")&&SpeechRecognizer.starts==0,"Local retry failed");
    }
    private static void systemProbe(String mode)throws Exception{
        // Test preferences and package inventory only. The system recognizer
        // factory in this fixture always throws if anything tries to use it.
        boolean consent=!mode.endsWith("denied");
        service.prefs.edit().putBoolean(VoiceDialogueService.SYSTEM_SPEECH_PREF,consent).apply();
        SpeechRecognizer.systemAvailable=true;
        SpeechRecognizer.deviceProbeFails=mode.endsWith("unknown");
        SpeechRecognizer.available=mode.endsWith("local");
        SpeechRecognizer.systemProbeFails=mode.endsWith("registry")||mode.endsWith("local");
        if(SpeechRecognizer.available){
            queuedQuestion();start();done();
            require(SpeechRecognizer.starts==1,"Unknown system inventory blocked a local provider");
            SpeechRecognizer.events.onError(SpeechRecognizer.ERROR_LANGUAGE_UNAVAILABLE);Handler.flush();
            require("failed".equals(service.report().getString("phase"))&&SpeechRecognizer.starts==1,
                "Unverified fallback reopened recognition");
        }else{
            boolean rejected=false;
            try{queuedQuestion();}
            catch(IllegalStateException unavailable){
                rejected=true;
                require(unavailable.getMessage().contains("could not be verified")==consent,
                    "Provider absence, denial, and inventory failure must remain distinct");
            }
            require(rejected&&TextToSpeech.queued==0&&SpeechRecognizer.starts==0,"Unknown inventory enabled fallback");
        }
        JSONObject status=service.report();
        require(!status.getBoolean("bounded_cpu_wake_held")&&status.getBoolean("system_speech_explicitly_allowed")==consent,
            "An inventory check rewrote consent or left resources held");
    }
    private static void preflightProbe(String mode)throws Exception{
        boolean offline=mode.endsWith("device");
        SpeechRecognizer.deviceProbeFails=offline;SpeechRecognizer.systemProbeFails=mode.endsWith("system");
        if(mode.startsWith("probe_test_")){
            send(new Intent("TEST"));Handler.flush();
        }else{
            try{queuedQuestion();}
            catch(IllegalStateException rejected){
                require(offline&&rejected.getMessage().contains("could not be verified")
                    &&TextToSpeech.queued==0&&!service.report().getBoolean("bounded_cpu_wake_held"),
                    "Admission exposed inventory details, discarded an offline provider or leaked work");
                return;
            }
            require(!offline,"Unverified provider passed question admission");
        }
        require(TextToSpeech.queued==1,"Authorized speaker test or unrelated offline provider was blocked");
        start();done();
        JSONObject status=service.report();
        require(!status.toString().contains("synthetic resource detail")&&!status.toString().contains("synthetic registry detail"),
            "A provider failure exposed diagnostics");
        if(offline){
            JSONObject test=status.getJSONObject("local_test_receipt");
            require("failed".equals(test.getString("phase"))&&test.getBoolean("speaker_finished")
                &&test.getString("error").contains("could not be verified")&&SpeechRecognizer.starts==0
                &&!status.getBoolean("bounded_cpu_wake_held"),"Unverified recognition lost the separate speaker result");
        }else require(SpeechRecognizer.starts==1&&"on_device".equals(status.getString("recognizer_backend")),
            "An unrelated probe blocked a verified offline recognizer");
    }
    private static void probeFailure(String mode)throws Exception{
        boolean wake=mode.startsWith("ambient_"),offline=mode.endsWith("device"),system=mode.endsWith("system");
        boolean terminal=mode.startsWith("probe_error_");
        if(!wake){queuedQuestion();start();if(terminal)done();}
        SpeechRecognizer.deviceProbeFails=offline;SpeechRecognizer.systemProbeFails=system;
        if(wake)Handler.advance(500);
        else if(terminal)SpeechRecognizer.events.onError(SpeechRecognizer.ERROR_LANGUAGE_UNAVAILABLE);
        else done();
        JSONObject status=service.report();
        require(!status.toString().contains("synthetic resource detail")&&!status.toString().contains("synthetic registry detail")
            &&status.isNull("on_device_recognition")==offline&&status.isNull("android_system_recognition")==system,
            "A query failure became a negative result or exposed provider details");
        if(terminal){
            require("failed".equals(status.getString("phase"))&&SpeechRecognizer.starts==1
                &&!status.getBoolean("bounded_cpu_wake_held")&&!Handler.waiting(45000),
                "A failed fallback lookup left the prior turn running");return;
        }
        if(offline){
            require(status.getString("error").contains("could not be verified")&&SpeechRecognizer.starts==0
                &&!status.getBoolean("microphone_active")&&!status.getBoolean("ambient_recognizer_active")
                &&!Handler.waiting(20000)&&!Handler.waiting(45000)&&!status.getBoolean("bounded_cpu_wake_held"),
                "Unknown inventory started a recognizer or left pending work");
            if(wake){
                require("ambient_retry".equals(status.getString("phase"))&&Handler.waiting(30000)&&status.getBoolean("wake_requested"),
                    "Wake failed to preserve the saved choice and a bounded retry");
                SpeechRecognizer.deviceProbeFails=false;Handler.advance(30000);
            }else{
                require("failed".equals(status.getString("phase"))&&status.getBoolean("speaker_finished"),
                    "The speaker result disappeared after the recognizer inventory failed");
                SpeechRecognizer.deviceProbeFails=false;
                service.ask("retry","fr-FR","retry");Handler.flush();start();done();
            }
            status=service.report();
        }
        require(SpeechRecognizer.starts==1&&"on_device".equals(status.getString("recognizer_backend"))
            &&"listening".equals(status.getString("phase"))&&!status.getBoolean("system_speech_explicitly_allowed"),
            "A failed independent inventory blocked available offline speech or switched provider");
    }
    private static void stopStorage(String mode)throws Exception{
        Handler.advance(500);SpeechRecognizer.events.onReadyForSpeech(null);
        require(service.report().getBoolean("microphone_active"),"Missing initial wake fixture");
        boolean notice=mode.contains("_notice_"),worker=mode.contains("_worker_");
        boolean hold=mode.endsWith("hold_throw")||mode.endsWith("both_throw");
        boolean wake=mode.endsWith("wake_throw")||mode.endsWith("both_throw");
        boolean review=mode.endsWith("review_throw");
        boolean saved=!hold&&!wake&&!mode.endsWith("_refused");
        int commits=service.prefs.commitAttempts;
        PendingVoiceStore.claimed=true;PendingVoiceStore.throwHold=hold;PendingVoiceStore.throwReview=review;
        PendingVoiceStore.refuseHold=mode.endsWith("hold_refused");
        service.prefs.throwCommit=wake;service.prefs.refuseCommit=mode.endsWith("wake_refused");
        if(mode.endsWith("migration_throw"))service.prefs.unreadable=VoiceDialogueService.MUSIC_SAFE_MIGRATION_PREF;
        JSONObject receipt=null;
        android.os.Looper.worker=worker;
        try{
            if(notice)require(service.onStartCommand(new Intent("STOP"),0,2)==android.app.Service.START_NOT_STICKY,
                "Notification Stop requested restart");
            else receipt=VoiceDialogueService.stopFromOwnerApi(service);
        }catch(RuntimeException storage){
            throw new AssertionError("Storage escaped Stop: hold attempts="+PendingVoiceStore.holdAttempts+
                ", wake commits="+(service.prefs.commitAttempts-commits)+", service stops="+(service.stopRequests+service.selfStops));
        }finally{
            android.os.Looper.worker=false;service.prefs.unreadable="";service.prefs.throwCommit=false;
            PendingVoiceStore.throwHold=false;PendingVoiceStore.throwReview=false;
        }
        if(worker)SpeechRecognizer.result("Asterion, stale turn");
        Handler.flush();SpeechRecognizer.result("Asterion, late turn");Handler.flush();
        JSONObject status=service.report();
        require(service.stopRequests==(notice?0:1)&&service.selfStops==(notice?1:0)
            &&PendingVoiceStore.holdAttempts==1&&service.prefs.commitAttempts==commits+1,
            "One failed save prevented the independent hold, wake save or Android stop request");
        require(!status.getBoolean("enabled")&&!status.getBoolean("microphone_active")
            &&!status.getBoolean("ambient_recognizer_active")&&!status.getBoolean("background_cpu_wake_held")
            &&!Handler.waiting(90000)&&!Handler.waiting(20000)&&SpeechRecognizer.cancels==1&&SpeechRecognizer.destroys==1
            &&SpeechRecognizer.starts==1&&PendingVoiceStore.claimed&&PendingVoiceStore.writes==0&&PendingVoiceStore.clears==0,
            "Stop revived wake, retained a late transcript or consumed an existing review claim");
        if(!wake&&!mode.endsWith("wake_refused"))require(!VoiceDialogueService.wakeRequested(service),
            "An independent hold failure left the wake preference enabled");
        if(!notice)require(receipt.getBoolean("stop_requested")&&receipt.getBoolean("was_running")
            &&receipt.getBoolean("ok")==saved&&receipt.getBoolean("stop_preferences_saved")==saved
            &&receipt.has("retained_voice_requires_review")
            &&(review?receipt.isNull("retained_voice_requires_review"):receipt.getBoolean("retained_voice_requires_review"))
            &&!receipt.toString().contains("private "),"Stop receipt confused persistence, review and cancellation");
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
    private static void requirePermissionSuspended()throws Exception{
        JSONObject r=service.report();
        require(!r.getBoolean("background_cpu_wake_held")&&!Handler.waiting(90000),
            "Permission loss left an indefinitely refreshing CPU hold");
        require(!r.getBoolean("ambient_recognizer_active")&&!r.getBoolean("always_listening_enabled")&&!Handler.waiting(20000)
            &&"permission_required".equals(r.getString("phase")),"Wake was not suspended after permission loss");
        require(r.getBoolean("wake_requested")&&!r.getBoolean("wake_paused_by_owner")&&VoiceDialogueService.wakeRequested(service),
            "Permission suspension changed the owner's saved wake decision");
    }
    public static void main(String[] args)throws Exception{
        if(args[0].startsWith("style_save_")){savedStyle(args[0]);return;}
        if(args[0].startsWith("style_gate_")){styleGate(args[0]);return;}
        create(args[0].startsWith("ambient_")||args[0].equals("speaker_then_ambient")||args[0].equals("blank_ambient")||args[0].equals("wake_release_race"));
        try{
            if(args[0].startsWith("style_reject_")){rejectedStyle(args[0]);return;}
            if(args[0].startsWith("style_write_")){styleWrite(args[0]);return;}
            if(args[0].startsWith("style_status_")){refusedStyle(args[0]);return;}
            if(args[0].startsWith("handoff_")){voiceHandoff(args[0]);return;}
            if(args[0].startsWith("ambient_owner_stop_")){stopStorage(args[0]);return;}
            if(args[0].startsWith("probe_system_")){systemProbe(args[0]);return;}
            if(args[0].startsWith("probe_before_")||args[0].startsWith("probe_test_")){preflightProbe(args[0]);return;}
            if(args[0].startsWith("ambient_probe_")||args[0].startsWith("probe_")){probeFailure(args[0]);return;}
            switch(args[0]){
                case "style_default":styleRoundTrip(0.96,1.0,false);break;
                case "style_low":styleRoundTrip(0.85,0.90,true);break;
                case "style_high":styleRoundTrip(1.15,1.10,true);break;
                case "style_custom":styleRoundTrip(0.93,1.07,true);break;
                case "style_neutral":styleRoundTrip(1.0,1.0,true);break;
                case "style_integer_pair":
                    service.configureVoiceSettings(new JSONObject().put("rate",1).put("pitch",1));
                    styleRoundTrip(1,1,false);break;
                case "style_bounds":
                    for(double[] pair:new double[][]{{0.849999999,1},{1.150000001,1},{1,0.899999999},{1,1.100000001}}){
                        try{service.configureVoiceSettings(new JSONObject().put("rate",pair[0]).put("pitch",pair[1]));
                            throw new AssertionError("Settings validation rounded an invalid request into range");}
                        catch(IllegalArgumentException expected){}
                    }
                    break;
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
                case "offline_name_null":case "offline_name_blank":case "offline_name_empty":{
                    String name=switch(args[0]){
                        case "offline_name_null"->null;
                        case "offline_name_blank"->" \t\u3000";
                        default->"";
                    };
                    Voice invalid=new Voice(java.util.Locale.FRANCE){
                        @Override public String getName(){return name;}
                        @Override public int getQuality(){return QUALITY_HIGH+100;}
                    };
                    Voice usable=new Voice(java.util.Locale.FRANCE){
                        @Override public String getName(){return "named-offline-fr";}
                    };
                    TextToSpeech.inventory=java.util.Set.of(invalid,usable);
                    queuedQuestion();JSONObject status=service.report();
                    require(TextToSpeech.queued==1&&"named-offline-fr".equals(status.getString("voice"))
                        &&status.getBoolean("high_quality_offline_voice")&&SpeechRecognizer.starts==0,
                        "Unselectable inventory entry blocked the named offline voice");
                    start();done();
                    require(SpeechRecognizer.starts==1,"Question did not advance after the admitted voice finished");
                    break;
                }
                case "playback_shutdown_failure":{
                    queuedQuestion();start();
                    TextToSpeech.throwOnShutdown=true;
                    service.onDestroy();Handler.flush();done();
                    require(VoiceDialogueService.active==null&&TextToSpeech.stops==1&&TextToSpeech.shutdowns==1
                        &&SpeechRecognizer.starts==0,"Failed provider cleanup revived a stopped session");
                    break;
                }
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
                case "ambient_permission_before_start":
                    service.syntheticPermission=-1;
                    Handler.advance(500);
                    requirePermissionSuspended();
                    require(SpeechRecognizer.starts==0,"Revoked idle wake started a provider");break;
                case "ambient_permission_on_refresh":
                    service.syntheticPermission=-1;
                    Handler.advance(90000);
                    require(!service.report().getBoolean("background_cpu_wake_held")&&!Handler.waiting(90000),
                        "Permission loss renewed the ambient CPU hold");
                    require(SpeechRecognizer.starts==0,"Revoked wake refresh started a provider");break;
                case "ambient_permission_during_setup":
                    SpeechRecognizer.onInstall=()->service.syntheticPermission=-1;
                    Handler.advance(500);
                    requirePermissionSuspended();
                    require(SpeechRecognizer.starts==0&&SpeechRecognizer.destroys==1&&!Handler.waiting(2000),
                        "Denied registration was retried without permission");break;
                case "ambient_permission_error":
                    Handler.advance(500);service.syntheticPermission=-1;
                    SpeechRecognizer.events.onError(SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS);
                    requirePermissionSuspended();
                    require(SpeechRecognizer.destroys==1&&!Handler.waiting(1200),"Denied provider was retried");break;
                case "ambient_permission_after_result":
                    Handler.advance(500);service.syntheticPermission=-1;
                    SpeechRecognizer.result("Asterion, synthetic fixture");
                    require(PendingVoiceStore.writes==0&&service.report().getInt("recognized_wake_count")==0,
                        "Result after permission loss reached wake dispatch");
                    requirePermissionSuspended();break;
                case "ambient_permission_late_ready":
                    Handler.advance(500);service.syntheticPermission=-1;
                    SpeechRecognizer.events.onReadyForSpeech(null);
                    requirePermissionSuspended();
                    require(!service.report().getBoolean("microphone_active")&&SpeechRecognizer.destroys==1,
                        "Late ready callback reopened a denied microphone");break;
                case "ambient_permission_test_receipt":{
                    send(new Intent("TEST").putExtra("test_id","selftest-11111111-2222-3333-4444-555555555555"));Handler.flush();
                    start();done();SpeechRecognizer.result("valid fixture");service.syntheticPermission=-1;
                    Handler.advance(1500);
                    JSONObject receipt=service.report().getJSONObject("local_test_receipt");
                    require("answered".equals(receipt.getString("phase"))&&"valid fixture".equals(receipt.getString("transcript")),
                        "Wake permission loss overwrote the prior completed self-test receipt");
                    requirePermissionSuspended();break;
                }
                case "ambient_permission_manual_resume":
                    service.syntheticPermission=-1;
                    Handler.advance(500);
                    requirePermissionSuspended();
                    service.syntheticPermission=0;
                    service.setWakePausedFromOwner(false);
                    Handler.advance(250);
                    require(SpeechRecognizer.starts==1&&service.report().getBoolean("background_cpu_wake_held")
                        &&service.report().getBoolean("ambient_recognizer_active")&&Handler.waiting(90000),
                        "Explicit permission-restored resume failed");break;
                case "foreground_permission_after_result":
                    queuedQuestion();start();done();service.syntheticPermission=-1;
                    SpeechRecognizer.result("late synthetic answer");
                    require("permission_required".equals(service.report().getString("phase"))
                        &&!service.report().getBoolean("answer_pending_ack")&&service.report().getString("transcript").isEmpty()
                        &&!service.report().getBoolean("bounded_cpu_wake_held"),"Revoked result accepted as a completed answer");break;
                case "foreground_permission_on_test_setup":
                    send(new Intent("TEST").putExtra("test_id","selftest-11111111-2222-3333-4444-555555555555"));Handler.flush();
                    SpeechRecognizer.onInstall=()->service.syntheticPermission=-1;
                    start();done();
                    require("permission_required".equals(service.report().getJSONObject("local_test_receipt").getString("phase"))
                        &&SpeechRecognizer.starts==0&&SpeechRecognizer.destroys==1,
                        "Denied test setup reported a general speech failure");break;
                case "ambient_permission_talk":
                case "ambient_permission_test":{
                    service.syntheticPermission=-1;Handler.advance(500);service.syntheticPermission=0;
                    send(new Intent(args[0].equals("ambient_permission_talk")?"TALK":"TEST"));Handler.flush();
                    // Both the speaker deadline and wake refresh use 90s.
                    // Complete the speaker first, leaving only foreground audio.
                    require(TextToSpeech.queued==1,"Foreground request did not reach speaker");
                    start();done();
                    require(SpeechRecognizer.starts==1&&Handler.waiting(45000)&&!Handler.waiting(90000)
                        &&!service.report().getBoolean("background_cpu_wake_held")
                        &&!service.report().getBoolean("always_listening_enabled"),
                        "One explicit foreground action silently rearmed suspended wake");break;
                }
                case "ambient_permission_provider_refused":
                    Handler.advance(500);
                    SpeechRecognizer.events.onError(SpeechRecognizer.ERROR_INSUFFICIENT_PERMISSIONS);
                    requirePermissionSuspended();
                    require(service.report().getBoolean("microphone_permission")&&service.report().getBoolean("wake_blocked_for_permission"),
                        "Provider rejection was confused with the OS permission state");break;
                case "ambient_permission_on_deadline":
                    Handler.advance(500);service.syntheticPermission=-1;
                    Handler.advance(20000);
                    requirePermissionSuspended();
                    require(SpeechRecognizer.destroys==1&&!Handler.waiting(2000),"No authorization for another timer retry");break;
                case "ambient_permission_held_answer":
                    completedQuestion();service.syntheticPermission=-1;
                    Handler.advance(90000);
                    require(service.report().getBoolean("answer_pending_ack")&&"test answer".equals(service.report().getString("transcript"))
                        &&!service.report().getBoolean("background_cpu_wake_held"),"Wake suspension erased a completed answer");break;
                case "ambient_permission_separate_playback":
                    // Wake refresh and speaker timeout are both 90s. Start the
                    // speaker 1ms later so this tests a valid, unrelated turn.
                    android.os.SystemClock.now++;
                    service.sayOnly("fixture","fr-FR");Handler.flush();start();service.syntheticPermission=-1;
                    Handler.advance(90000);
                    require(service.report().getJSONObject("audio_timing").getLong("elapsed_ms")==89999,
                        "Wrong timer selected for CPU refresh");
                    require(service.report().getBoolean("speaker_active")&&!service.report().getBoolean("background_cpu_wake_held"),
                        "Wake suspension interrupted a speaker-only turn");
                    done();
                    require(service.report().getBoolean("speaker_finished")&&!Handler.waiting(800),"Speaker turn rearmed denied wake");break;
                case "ambient_previous_test_engine_missing":{
                    send(new Intent("TEST").putExtra("test_id","selftest-11111111-2222-3333-4444-555555555555"));Handler.flush();
                    start();done();SpeechRecognizer.result("valid fixture");SpeechRecognizer.available=false;
                    Handler.advance(1500);
                    JSONObject r=service.report();
                    require("answered".equals(r.getJSONObject("local_test_receipt").getString("phase"))
                        &&"ambient_retry".equals(r.getString("phase"))&&!r.getBoolean("speaker_finished")
                        &&!r.getBoolean("locale_recognition_observed"),"Unavailable wake pack reused a completed foreground receipt");break;
                }
                case "foreground_permission_cleanup_result":
                    queuedQuestion();start();done();
                    SpeechRecognizer.onDestroy=()->service.syntheticPermission=-1;
                    SpeechRecognizer.result("late synthetic answer");
                    require("permission_required".equals(service.report().getString("phase"))
                        &&!service.report().getBoolean("answer_pending_ack"),"Permission changed during final callback cleanup");break;
                case "foreground_permission_cleanup_stop":
                    queuedQuestion();start();done();SpeechRecognizer.onDestroy=VoiceDialogueLifecycleTest::stop;
                    SpeechRecognizer.result("late synthetic answer");
                    require(!service.report().getBoolean("answer_pending_ack")&&service.report().getString("transcript").isEmpty(),
                        "Stop during provider cleanup admitted a result");break;
                case "foreground_permission_cleanup_error":
                    send(new Intent("TEST").putExtra("test_id","selftest-11111111-2222-3333-4444-555555555555"));Handler.flush();
                    start();done();SpeechRecognizer.onDestroy=VoiceDialogueLifecycleTest::stop;
                    SpeechRecognizer.events.onError(SpeechRecognizer.ERROR_NO_MATCH);
                    require("interrupted".equals(service.report().getJSONObject("local_test_receipt").getString("phase")),
                        "Stale error replaced Stop during cleanup");break;
                case "ambient_permission_cleanup_result":
                    Handler.advance(500);SpeechRecognizer.onDestroy=()->service.syntheticPermission=-1;
                    SpeechRecognizer.result("Asterion, synthetic fixture");
                    require(PendingVoiceStore.writes==0,"Wake result retained after permission changed during cleanup");
                    requirePermissionSuspended();break;
                case "ambient_permission_throw":
                    SpeechRecognizer.onInstall=()->{
                        service.syntheticPermission=-1;
                        throw new SecurityException("Synthetic revoked registration");
                    };
                    Handler.advance(500);
                    requirePermissionSuspended();
                    require(SpeechRecognizer.starts==0&&SpeechRecognizer.destroys==1&&!Handler.waiting(2000),
                        "Registration exception hid permission loss");break;
                case "deadline_queue_admission":
                    service.ask("fixture","en-US","delayed");
                    require(Handler.waiting(90000)&&TextToSpeech.queued==0,"Speaker window missing at request admission");break;
                case "deadline_queue_expired":{
                    service.ask("fixture","en-US","delayed");
                    android.os.SystemClock.now+=90000;Handler.flush();
                    JSONObject r=service.report();
                    require(TextToSpeech.queued==0&&"failed".equals(r.getString("phase"))&&!r.getBoolean("bounded_cpu_wake_held")
                        &&r.getJSONObject("audio_timing").getLong("elapsed_ms")==90000&&!Handler.waiting(90000),
                        "Expired queued question reached speaker or leaked hold");
                    service.ask("fixture","en-US","replacement");Handler.flush();start();done();
                    require(TextToSpeech.queued==1&&SpeechRecognizer.starts==1,"Expiry blocked a valid replacement");break;
                }
                case "deadline_reply_expired":
                    service.sayOnly("fixture","fr-FR");
                    android.os.SystemClock.now+=120000;Handler.flush();
                    require(TextToSpeech.queued==0&&"failed".equals(service.report().getString("phase"))
                        &&SpeechRecognizer.starts==0&&!service.report().getBoolean("bounded_cpu_wake_held"),
                        "Stale queued response started after a long silent interval");break;
                case "deadline_speaker_setup":
                    TextToSpeech.onInstall=()->android.os.SystemClock.now+=90000;
                    queuedQuestion();
                    require(TextToSpeech.queued==0&&!service.report().getBoolean("bounded_cpu_wake_held"),
                        "Provider setup reset the speaker budget");break;
                case "deadline_late_completion":
                    service.ask("fixture","en-US","delayed");
                    android.os.SystemClock.now+=89999;Handler.flush();start();
                    require(TextToSpeech.queued==1&&service.report().getJSONObject("audio_timing").getLong("speaker_start_ms")==89999,
                        "In-window queue time not measured");
                    android.os.SystemClock.now++;done();
                    require(SpeechRecognizer.starts==0&&!service.report().getBoolean("speaker_finished")
                        &&!service.report().getBoolean("bounded_cpu_wake_held"),"Late completion opened the microphone");break;
                case "deadline_valid_edges":{
                    service.ask("fixture","en-US","delayed");
                    android.os.SystemClock.now+=89997;Handler.flush();start();
                    android.os.SystemClock.now+=2;done();
                    android.os.SystemClock.now+=44999;SpeechRecognizer.result("valid synthetic answer");
                    JSONObject r=service.report(),timing=r.getJSONObject("audio_timing");
                    require(r.getBoolean("answer_pending_ack")&&r.getBoolean("speaker_finished")&&!r.getBoolean("bounded_cpu_wake_held")
                        &&timing.getLong("speaker_start_ms")==89997&&timing.getLong("speaker_playback_ms")==2
                        &&timing.getLong("final_recognition_ms")==134998,"Correct per-stage elapsed times rejected");break;
                }
                case "deadline_queued_microphone":
                    service.beginOwnerVoiceControl("nl-NL");
                    android.os.SystemClock.now+=45000;Handler.flush();
                    require(SpeechRecognizer.starts==0&&"failed".equals(service.report().getString("phase"))
                        &&!service.report().getBoolean("bounded_cpu_wake_held"),"Delayed microphone request started after expiration");break;
                case "deadline_recognizer_setup":
                    SpeechRecognizer.onInstall=()->android.os.SystemClock.now+=45000;
                    queuedQuestion();start();done();
                    require(SpeechRecognizer.starts==0&&SpeechRecognizer.destroys==1&&!Handler.waiting(45000)
                        &&!service.report().getBoolean("bounded_cpu_wake_held"),"Delayed provider setup reopened a stale microphone");break;
                case "deadline_late_answer":
                    queuedQuestion();start();done();
                    android.os.SystemClock.now+=45000;SpeechRecognizer.result("expired synthetic answer");
                    require("failed".equals(service.report().getString("phase"))&&!service.report().getBoolean("answer_pending_ack")
                        &&service.report().getString("transcript").isEmpty()&&SpeechRecognizer.destroys==1,
                        "Expired answer accepted before a delayed timeout callback");break;
                case "deadline_late_command":
                    service.beginOwnerVoiceControl("nl-NL");Handler.flush();
                    android.os.SystemClock.now+=45000;SpeechRecognizer.result("expired synthetic command");
                    require(PendingVoiceStore.writes==0&&!service.report().getBoolean("voice_request_awaiting_send"),
                        "Expired owner command reached storage");break;
                case "ambient_deadline_late_wake":
                    Handler.advance(500);
                    android.os.SystemClock.now+=20000;SpeechRecognizer.result("Asterion, stale fixture");
                    require(PendingVoiceStore.writes==0&&service.report().getInt("recognized_wake_count")==0
                        &&Handler.waiting(2000)&&!Handler.waiting(20000),"Expired wake reached dispatch or orphaned the retry");break;
                case "ambient_deadline_stale_setup":
                    SpeechRecognizer.onInstall=()->android.os.SystemClock.now+=20000;
                    Handler.advance(500);
                    require(SpeechRecognizer.starts==0&&SpeechRecognizer.destroys==1&&Handler.waiting(2000)
                        &&!Handler.waiting(20000),"Wake provider started outside its admitted window");break;
                case "deadline_cancel_replacement":
                    service.ask("fixture","en-US","cancel");
                    android.os.SystemClock.now+=89999;service.interruptAudioFromOwner();
                    service.ask("fixture","en-US","replacement");android.os.SystemClock.now++;Handler.flush();
                    require(TextToSpeech.queued==1&&"replacement".equals(service.report().getString("question_id"))
                        &&Handler.waiting(90000),"Old timeout retired a newer speaker turn");break;
                case "ambient_deadline_shared_boundary":
                    service.sayOnly("fixture","fr-FR");Handler.flush();start();service.syntheticPermission=-1;
                    Handler.advance(90000);done();
                    require(!service.report().getBoolean("speaker_finished")&&!service.report().getBoolean("background_cpu_wake_held")
                        &&"failed".equals(service.report().getString("phase"))&&!Handler.waiting(800),
                        "A simultaneous CPU refresh extended the speaker window");break;
                case "deadline_timer_first":
                    service.ask("fixture","en-US","delayed");
                    require(Handler.waiting(90000),"No timer while the speaker request is queued");
                    Handler.advance(90000);
                    require("failed".equals(service.report().getString("phase"))&&TextToSpeech.queued==0
                        &&!service.report().getBoolean("bounded_cpu_wake_held"),"Queued speaker survived timer-first ordering");break;
                case "deadline_mic_timer_first":
                    service.beginOwnerVoiceControl("nl-NL");
                    require(Handler.waiting(45000),"No timer while the microphone request is queued");
                    Handler.advance(45000);
                    require("failed".equals(service.report().getString("phase"))&&SpeechRecognizer.starts==0
                        &&!service.report().getBoolean("bounded_cpu_wake_held"),"Queued microphone survived timer-first ordering");break;
                default:throw new AssertionError("Unknown fixture");
            }
        }finally{service.onDestroy();Handler.flush();}
    }
}
