"""Exercise the actual AssistantActivity Read aloud handlers with an inert provider.

The default surface asks before local experimental synthesis. Only the test
host injects a speaker, to verify the retained route without enabling it.
"""
import os
from pathlib import Path
import shutil
import subprocess

import pytest


SOURCE = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"


@pytest.fixture(scope="module")
def readback(tmp_path_factory):
    home = os.environ.get("ASTERION_JAVA_HOME", os.environ.get("JAVA_HOME", ""))
    java = str(Path(home) / "bin/java") if home else shutil.which("java")
    javac = str(Path(home) / "bin/javac") if home else shutil.which("javac")
    if not java or not javac or not all(Path(x).is_file() for x in (java, javac)):
        pytest.skip("Set ASTERION_JAVA_HOME for the offline answer playback host")
    activity = (SOURCE / "AssistantActivity.java").read_text(encoding="utf-8")
    methods = activity[activity.index("    private void answerAudioLabel("):
                       activity.index("    private void renderArtifactStatus(")]
    temp = tmp_path_factory.mktemp("answer-speech")
    host = temp / "AssistantActivity.java"
    host.write_text(BORDERS + methods + CASES, encoding="utf-8")
    sources = [SOURCE / (name + ".java") for name in
               ("AssistantAnswerSpeech", "VoiceTransportPolicy", "VoiceReplyPolicy", "NativeReadbackText")]
    subprocess.run([javac, "-d", str(temp), *map(str, sources), str(host)], check=True, timeout=60)
    return [java, "-cp", str(temp), "com.asterion.control.AssistantActivity"]


@pytest.mark.parametrize("case", [
    "default", "native_confirm", "native_with_clip", "native_clip_replaced", "native_clip_link_failed", "native_clip_teardown_failed", "native_plain_despite_clip", "native_stopped", "native_changed", "native_fences", "stable", "preview", "initial_network", "changed_network", "missing",
    "uninstalled", "locale", "identity", "provider_error", "stop_initial", "stop_install",
    "stop_final", "stop_speak", "conversation", "revision", "removed", "text", "destroyed",
    "language", "dictation", "pending", "voice_session", "superseded", "replaced_then_throw",
    "language_missing", "voice_refused", "listener_refused", "queue_refused", "queue_throws",
    "timeout_refused", "revision_at_queue", "manual_stop", "timeout",
])
def test_readback_handoff(readback, case):
    result = subprocess.run([*readback, case], capture_output=True, text=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr


BORDERS = r'''
package com.asterion.control;
import java.util.*;
import java.nio.charset.StandardCharsets;
public class AssistantActivity {
    static final class AssistantConversation {
        static final class Message {String state="completed",role="assistant",text;Message(String text){this.text=text;}}
        long revision=1;
        final List<Message> messages=new ArrayList<>();
    }
    static class Session {AssistantConversation conversation=new AssistantConversation();}
    static class VoiceDialogueService {
        static Object active;
        static boolean systemSpeechAllowed(AssistantActivity a){return false;}
    }
    static class VoiceLanguageSettings {
        static String locale(AssistantActivity a){return a.language;}
    }
    static class Dictation {Object value;Object active(){return value;}}
    static class TextView {
        String label="Read aloud";
        void setText(String s){label=s;}
        void setContentDescription(String ignored){}
    }
    static class Ui {
        final Set<Runnable> timers=new HashSet<>();
        boolean rejectTimer;
        boolean post(Runnable r){r.run();return true;}
        boolean postDelayed(Runnable r,long millis){return !rejectTimer&&timers.add(r);}
        void removeCallbacks(Runnable r){timers.remove(r);}
    }
    static class android {static class content {interface DialogInterface {}} static class speech {static class tts {
        static class Voice {
            String name="fixture";Locale locale=Locale.US;boolean network,missing;
            boolean isNetworkConnectionRequired(){return network;}
            Locale getLocale(){return locale;}
            String getName(){return name;}
            int getQuality(){return 400;}
            Set<String> getFeatures(){return missing?Set.of("missing"):Set.of();}
        }
        static abstract class UtteranceProgressListener {
            public abstract void onStart(String s);public abstract void onDone(String s);
            public abstract void onStop(String s,boolean b);public abstract void onError(String s);
            public abstract void onError(String s,int code);
        }
    }}}
    static class TextToSpeech {
        static final int SUCCESS=0,LANG_MISSING_DATA=-1,LANG_NOT_SUPPORTED=-2,QUEUE_FLUSH=0;
        static class Engine {static final String KEY_FEATURE_NOT_INSTALLED="missing";}
        android.speech.tts.Voice voice=new android.speech.tts.Voice();
        android.speech.tts.UtteranceProgressListener events;
        Runnable install=()->{},first=()->{},inspect=()->{},submit=()->{};
        String token;final List<String> queued=new ArrayList<>();
        int languageResult,voiceResult,listenerResult,queueResult,stops,stopResult;
        int setLanguage(Locale language){first.run();return languageResult;}
        Set<android.speech.tts.Voice> getVoices(){return Set.of(voice);}
        int setVoice(android.speech.tts.Voice v){voice=v;return voiceResult;}
        android.speech.tts.Voice getVoice(){inspect.run();return voice;}
        static int getMaxSpeechInputLength(){return 1000;}
        int setOnUtteranceProgressListener(android.speech.tts.UtteranceProgressListener l){
            events=l;Runnable r=install;install=()->{};r.run();return listenerResult;
        }
        int speak(String text,int mode,Object extras,String id){
            queued.add(text);token=id;submit.run();return queueResult;
        }
        int stop(){stops++;return stopResult;}
    }
    static class AlertDialog implements android.content.DialogInterface{
        interface Click{void run(AlertDialog d,int index);}
        interface Dismiss{void run(AlertDialog d);}
        Click click,neutral;Dismiss dismiss;
        void show(){}
        void confirm(){if(click!=null)click.run(this,1);}
        void dismiss(){if(dismiss!=null)dismiss.run(this);}
        void setOnDismissListener(Dismiss l){dismiss=l;}
        static class Builder{
            final AlertDialog dialog=new AlertDialog();Builder(AssistantActivity a){}
            Builder setTitle(String s){return this;}Builder setMessage(String s){return this;}
            Builder setNegativeButton(String s,Click l){return this;}
            Builder setPositiveButton(String s,Click l){dialog.click=l;return this;}
            Builder setNeutralButton(String text,Click action){dialog.neutral=action;return this;}
            AlertDialog create(){return dialog;}
        }
    }
    static class NativeVoiceRuntime {
        enum State{SPEAKING,FAILED,INTERRUPTED,STOPPED,PROCESSING}
        record Status(long epoch,State state,String reason){}
        record Recognition(){}
        interface Listener{void changed(Status status);void recognized(long n,Recognition result);}
        static String spoken="";private boolean allowed;
        void selectVoice(String id,boolean ok){allowed=ok&&"asterion.experimental.formant".equals(id);}
        long speak(String text,String language){if(!allowed)throw new AssertionError();spoken=text;return 1;}
        void close(){spoken="";}
    }
    static class NativeVoiceControl{
        static NativeVoiceRuntime readback(NativeVoiceRuntime.Listener listener){return new NativeVoiceRuntime();}
    }
    static final class ElysiumOverlayService{
        static Object selection;static int links,unlinks;static boolean refuse,throwOnUnlink;
        static Object selectedReadbackClip(){return selection;}
        static Runnable linkReadback(Object clip,NativeVoiceRuntime runtime,long epoch){
            if(clip!=selection||runtime==null||epoch!=1||refuse)return null;
            links++;return ()->{unlinks++;if(throwOnUnlink)throw new IllegalStateException("view closed");};
        }
    }
    Runnable unlinkReadbackClip;
    NativeVoiceRuntime nativeReadback;
    AlertDialog nativeReadbackConsent;
    final AssistantAnswerSpeech answerSpeech=new AssistantAnswerSpeech();
    final Ui audioUi=new Ui();final Dictation dictationAttempt=new Dictation();
    final Session session=new Session();
    TextView answerSpeechButton;Runnable answerSpeechTimeout;
    boolean alive=true,speechReady,dictationPermissionPending;
    String language="en-US",last="";TextToSpeech speech;
    void notice(String value){last=value;}
'''


CASES = r'''
    static void require(boolean ok,String message){if(!ok)throw new AssertionError(message);}
    void run(String mode){
        AssistantConversation owner=session.conversation;
        var first=new AssistantConversation.Message(mode.equals("preview")?"A".repeat(1400):"first");
        var second=new AssistantConversation.Message("second");
        owner.messages.add(first);owner.messages.add(second);
        TextView button=new TextView(),other=new TextView();
        if(mode.equals("default")||mode.startsWith("native_")){
            first.text="native_fences".equals(mode)?"Read this.\n```asterion_action\nsecret action\n```":"A local answer.";
            boolean withClip=mode.contains("clip");
            if(withClip)ElysiumOverlayService.selection=new Object();
            readAnswer(owner,first,button);
            require(speech==null&&!answerSpeech.active()&&nativeReadbackConsent!=null&&NativeVoiceRuntime.spoken.isEmpty(),
                    "No engine starts before explicit approval");
            AlertDialog prompt=nativeReadbackConsent;
            if(mode.equals("native_stopped"))stopAnswerSpeech();
            if(mode.equals("native_changed"))owner.revision++;
            if(withClip){
                require(prompt.neutral!=null,"only explicitly selected clip is offered");
                if(mode.equals("native_clip_replaced"))ElysiumOverlayService.selection=new Object();
                if(mode.equals("native_clip_link_failed"))ElysiumOverlayService.refuse=true;
                if(mode.equals("native_plain_despite_clip"))prompt.confirm();else prompt.neutral.run(prompt,0);
                if(mode.equals("native_with_clip")||mode.equals("native_plain_despite_clip")||mode.equals("native_clip_teardown_failed")){
                    require(answerSpeech.active()&&NativeVoiceRuntime.spoken.equals("A local answer."),"speech admitted");
                    int expected=mode.equals("native_plain_despite_clip")?0:1;
                    ElysiumOverlayService.throwOnUnlink=mode.equals("native_clip_teardown_failed");
                    require(ElysiumOverlayService.links==expected,"separate clip gesture and exact turn");
                    stopAnswerSpeech();stopAnswerSpeech();
                    require(ElysiumOverlayService.unlinks==expected&&NativeVoiceRuntime.spoken.isEmpty(),"unlink once and stop actual speech even when view disappears");
                }else require(!answerSpeech.active()&&NativeVoiceRuntime.spoken.isEmpty()&&ElysiumOverlayService.links==0,"selection change or link failure fences playback");
                return;
            }
            require(prompt.neutral==null,"no Character link offered without an appearance");
            if(mode.equals("default"))prompt.dismiss();else prompt.confirm();
            if(mode.equals("native_confirm")||mode.equals("native_fences")){
                require(NativeVoiceRuntime.spoken.equals(mode.equals("native_fences")?"Read this.":"A local answer."),"only approved prose");
                stopAnswerSpeech();require(!answerSpeech.active()&&NativeVoiceRuntime.spoken.isEmpty(),"stop actual native playback");
            }else require(!answerSpeech.active()&&NativeVoiceRuntime.spoken.isEmpty(),"dismissed or stale consent");
            return;
        }
        TextToSpeech engine=speech=new TextToSpeech();speechReady=true;
        if(mode.equals("initial_network"))engine.voice.network=true;
        if(mode.equals("stop_initial"))engine.first=this::stopAnswerSpeech;
        if(mode.equals("stop_speak"))engine.submit=this::stopAnswerSpeech;
        if(mode.equals("language_missing"))engine.languageResult=TextToSpeech.LANG_MISSING_DATA;
        if(mode.equals("voice_refused"))engine.voiceResult=-1;
        if(mode.equals("listener_refused"))engine.listenerResult=-1;
        if(mode.equals("queue_refused"))engine.queueResult=-1;
        if(mode.equals("queue_throws"))engine.submit=()->{throw new IllegalStateException("private provider detail");};
        if(mode.equals("timeout_refused"))audioUi.rejectTimer=true;
        if(mode.equals("revision_at_queue"))engine.submit=()->owner.revision++;
        engine.install=()->{
            switch(mode){
                case "changed_network":engine.voice.network=true;break;
                case "missing":engine.voice=null;break;
                case "uninstalled":engine.voice.missing=true;break;
                case "locale":engine.voice.locale=Locale.JAPAN;break;
                case "identity":engine.voice.name="different";break;
                case "provider_error":engine.inspect=()->{throw new IllegalStateException("private provider detail");};break;
                case "stop_install":stopAnswerSpeech();break;
                case "stop_final":engine.inspect=this::stopAnswerSpeech;break;
                case "conversation":session.conversation=new AssistantConversation();break;
                case "revision":owner.revision++;break;
                case "removed":owner.messages.remove(first);break;
                case "text":first.text="edited";break;
                case "destroyed":alive=false;break;
                case "language":language="ja-JP";break;
                case "dictation":dictationAttempt.value=new Object();break;
                case "pending":dictationPermissionPending=true;break;
                case "voice_session":VoiceDialogueService.active=new Object();break;
                case "superseded":case "replaced_then_throw":
                    readAnswer(owner,second,other);
                    if(mode.endsWith("throw"))throw new IllegalStateException("private provider detail");
            }
        };
        readAnswer(owner,first,button);
        require(!last.contains("private provider detail"),"Provider detail escaped");
        boolean replaced=mode.equals("superseded")||mode.equals("replaced_then_throw");
        if(replaced||mode.equals("stable")||mode.equals("preview")){
            String expected=replaced?"second":mode.equals("preview")?VoiceReplyPolicy.speech(first.text,false,"en-US"):"first";
            require(engine.queued.equals(List.of(expected))&&answerSpeech.current(engine.token)
                    &&answerSpeechButton==(replaced?other:button)&&audioUi.timers.size()==1,
                    "Fresh answer did not exclusively own the queue and timeout: "+engine.queued.size());
            engine.events.onStart(engine.token);engine.events.onDone(engine.token);
            require(last.contains("Finished reading"),"Valid playback did not finish");
        }else if(mode.equals("manual_stop")||mode.equals("timeout")){
            require(answerSpeech.active()&&engine.queued.size()==1,"Missing active answer");
            engine.stopResult=-1;
            if(mode.equals("manual_stop"))readAnswer(owner,first,button);else answerSpeechTimeout.run();
            require(engine.stops==1&&last.contains("stop")&&last.contains("requested"),
                    "Missing stop request or unsupported physical stop claim");
        }else if(mode.equals("stop_speak")||mode.startsWith("queue_")||mode.equals("timeout_refused")||mode.equals("revision_at_queue")){
            require(engine.queued.size()==1&&engine.stops==1,"Submission retirement must request exactly one stop");
            engine.events.onStart(engine.token);engine.events.onDone(engine.token);
            require(!last.startsWith("Starting")&&!last.startsWith("Reading")&&!last.startsWith("Finished"),
                    "A retired attempt announced playback");
        }else require(engine.queued.isEmpty(),"Stale or unauthorized answer reached provider: "+mode);
        require(!answerSpeech.active()&&audioUi.timers.isEmpty()&&answerSpeechButton==null
                &&button.label.equals("Read aloud")&&other.label.equals("Read aloud"),
                "Stale button, ownership or timeout after "+mode);
    }
    public static void main(String[] args){new AssistantActivity().run(args[0]);}
}
'''
