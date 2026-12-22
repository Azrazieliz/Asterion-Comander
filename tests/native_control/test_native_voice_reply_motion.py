"""One exact opted-in native voice animation; device and provider are inert boundaries."""
from pathlib import Path
import shutil
import subprocess
import pytest


def test_native_voice_motion_is_single_turn_and_teardown_safe(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("JDK is required")
    root = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"
    src = (root / "NativeVoiceTurnPanel.java").read_text(encoding="utf-8")
    start = src[src.index("    private void start(NativeWakeGate"):src.index("    private boolean ownerVisible()")]
    continuation = src[src.index("    private void continueAfterPlayback("):src.index("    private void monitor()")]
    owner = src[src.index("    private final class OwnerTurn"):src.index("    private long epoch;")].replace("NativeVoiceTurnPanel.this","NativeVoiceReplyHost.this")
    changed = src[src.index("    private void recognized("):src.index("    @Override public void close()")]
    f = tmp_path / "NativeVoiceReplyHost.java"
    f.write_text(r"""package com.asterion.control;
class NativeVoiceReplyHost {
    final Object offeredClip=new Object(),owner=new Object();
    final NativeVoiceReplyMotion replyMotion=new NativeVoiceReplyMotion();
    static final class android{static final class view{static final class View{static final int GONE=8,VISIBLE=0;}}}
    static final class NativeWakeGate{String cue="cue";String command(String value){return value;}}
    static final class Control{
        boolean checked,enabled;int visibility;String text;
        boolean isChecked(){return checked;}void setChecked(boolean value){checked=value;}
        void setEnabled(boolean value){enabled=value;}void setText(String value){text=value;}
        void setVisibility(int value){visibility=value;}
    }
    final Control state=new Control(),animateReply=new Control(),wakeButton=new Control(),wakeWord=new Control(),
        start=new Control(),continuousStart=new Control(),heard=new Control(),finish=new Control(),stop=new Control(),review=new Control();
    static final class NativeVoiceKernelEngine{
        static final class ActiveBinding{String language(){return "en";}int rate(){return 16000;}int channels(){return 1;}}
        static ActiveBinding current;
        static ActiveBinding activeBinding(){return current;}
    }
    final NativeVoiceKernelEngine.ActiveBinding binding=new NativeVoiceKernelEngine.ActiveBinding();
    static final class AssistantConversation{}
    static final class AssistantSession{
        static final AssistantSession INSTANCE=new AssistantSession();
        AssistantConversation conversation=new AssistantConversation();
    }
    static final class VoiceReplyPolicy{static String language(String value){return "en";}}
    static final class VoiceLanguageSettings{static String locale(Object owner){return "en-US";}}
    static final class NativeVoiceMicrophone{
        static final class TurnCapture{}
        int opened;boolean canBegin(){return true;}
        TurnCapture turnCapture(){return new TurnCapture();}
        void begin(TurnCapture capture,NativeVoiceRuntime runtime,long epoch,NativeVoiceKernelEngine.ActiveBinding binding,java.util.function.BooleanSupplier owner,boolean wake){opened++;}
    }
    final NativeVoiceMicrophone microphone=new NativeVoiceMicrophone();
    NativeVoiceMicrophone.TurnCapture capture;
    final NativeVoiceContinuity continuity=new NativeVoiceContinuity();
    static final class NativeVoiceControl{
        static NativeVoiceRuntime accepted(Object owner,NativeVoiceKernelEngine.ActiveBinding b,NativeVoiceMicrophone.TurnCapture mic,NativeVoiceRuntime.Listener listener){return new NativeVoiceRuntime();}
        static NativeVoiceRuntime acceptedWake(Object owner,NativeVoiceKernelEngine.ActiveBinding b,NativeVoiceMicrophone.TurnCapture mic,NativeVoiceRuntime.Listener listener,NativeWakeGate wake){return new NativeVoiceRuntime();}
        static NativeVoiceRuntime acceptedContinuous(Object owner,NativeVoiceKernelEngine.ActiveBinding b,NativeVoiceMicrophone.TurnCapture mic,NativeVoiceRuntime.Listener listener,AssistantConversation target){return new NativeVoiceRuntime();}
    }
    static final class ElysiumOverlayService{
        static Object current;static int links,unlinks;
        static Object selectedReadbackClip(){return current;}
        static Runnable linkReadback(Object selection,NativeVoiceRuntime exact,long epoch){
            if(current!=selection||exact.turn!=epoch)return null;
            links++;return ()->{unlinks++;throw new RuntimeException("window gone");};
        }
    }
    static final class NativeVoiceRuntime{
        enum State{LISTENING,PROCESSING,SPEAKING,FAILED,STOPPED,INTERRUPTED}
        enum Input{OWNER_MICROPHONE}
        record Status(long epoch,State state,String reason,boolean microphoneActive,boolean microphoneStateUncertain){}
        interface Listener{void changed(Status status);void recognized(long turn,Recognition result);}
        record Recognition(boolean acquired,boolean finalSegment,String transcript){}
        int closes;long turn;
        void selectVoice(String id,boolean yes){}
        long beginInput(int rate,int channels,String lang,Input mode){return ++turn;}
        void close(){closes++;}
        void stop(){}
    }
    final Runnable monitor=()->{};
    final class Ui{
        java.util.ArrayDeque<Runnable> jobs=new java.util.ArrayDeque<>();
        void post(Runnable task){if(task!=monitor)jobs.add(task);}
        void removeCallbacks(Runnable task){jobs.remove(task);}
        void run(){while(!jobs.isEmpty())jobs.remove().run();}
    }
    final Ui ui=new Ui();
    static final class Query{
        java.util.ArrayDeque<Runnable> jobs=new java.util.ArrayDeque<>();
        void execute(Runnable task){jobs.add(task);}
        void run(){while(!jobs.isEmpty())jobs.remove().run();}
    }
    final Query query=new Query();
    NativeVoiceRuntime runtime;NativeWakeGate wake;OwnerTurn ownerTurn;long epoch;boolean closed,allowed=true;
    boolean voiceAllowed(){return allowed;}boolean ownerVisible(){return allowed;}void refreshBinding(){}
""" + owner + start + continuation + changed + r"""
    static void check(boolean yes){if(!yes)throw new AssertionError();}
    void speech(long turn){changed(new NativeVoiceRuntime.Status(turn,NativeVoiceRuntime.State.SPEAKING,"",false,false));}
    void stop(long turn){changed(new NativeVoiceRuntime.Status(turn,NativeVoiceRuntime.State.STOPPED,"owner_stop",false,false));}
    public static void main(String[] args){
        var h=new NativeVoiceReplyHost();ElysiumOverlayService.current=h.offeredClip;
        h.start(null);long plain=h.epoch;var old=h.ownerTurn;h.speech(plain);check(ElysiumOverlayService.links==0);h.stop(plain);
        h.animateReply.checked=true;h.start(new NativeWakeGate());long armed=h.epoch;var exact=h.runtime;
        check(plain==armed);
        old.changed(new NativeVoiceRuntime.Status(plain,NativeVoiceRuntime.State.SPEAKING,"old",false,false));
        old.recognized(plain,new NativeVoiceRuntime.Recognition(true,true,"old transcript"));
        check(ElysiumOverlayService.links==0&&h.heard.text.isEmpty());
        h.speech(armed);h.speech(armed);check(ElysiumOverlayService.links==1&&!h.animateReply.checked);
        old.changed(new NativeVoiceRuntime.Status(plain,NativeVoiceRuntime.State.STOPPED,"old",false,false));
        check(h.runtime==exact&&ElysiumOverlayService.unlinks==0);
        h.stop(armed);h.stop(armed);check(exact.closes==1&&ElysiumOverlayService.unlinks==1);
        h.animateReply.checked=true;ElysiumOverlayService.current=new Object();h.start(null);check(h.microphone.opened==2&&h.runtime==null);
        ElysiumOverlayService.current=h.offeredClip;h.animateReply.checked=true;h.start(null);
        ElysiumOverlayService.current=new Object();h.speech(h.epoch);check(h.state.text.contains("audio only")&&ElysiumOverlayService.links==1);
        ElysiumOverlayService.current=h.offeredClip;h.speech(h.epoch);check(ElysiumOverlayService.links==1);h.stop(h.epoch);
        check(ElysiumOverlayService.unlinks==1);
        // Continuous mode cannot use a second runtime, a stale binding or a
        // different conversation. Only a settled successful turn can rearm.
        NativeVoiceKernelEngine.current=h.binding;int before=h.microphone.opened;
        h.start(null,true);var continuous=h.runtime;long first=h.epoch;
        check(h.continuity.armed()&&h.microphone.opened==before+1);
        h.changed(new NativeVoiceRuntime.Status(first,NativeVoiceRuntime.State.STOPPED,"completed",false,false));
        check(h.continuity.waiting()&&h.runtime==continuous&&h.microphone.opened==before+1);
        h.query.run();check(h.microphone.opened==before+1);h.ui.run();
        check(h.runtime==continuous&&h.epoch==first+1&&h.microphone.opened==before+2);
        h.stopRequested();h.stop(h.epoch);check(h.runtime==null&&!h.continuity.armed());
        h.start(null,true);long next=h.epoch;int reserved=h.microphone.opened;
        h.changed(new NativeVoiceRuntime.Status(next,NativeVoiceRuntime.State.STOPPED,"completed",false,false));
        h.stopRequested();h.query.run();h.ui.run();check(h.runtime==null&&h.microphone.opened==reserved);
        h.start(null,true);reserved=h.microphone.opened;
        h.changed(new NativeVoiceRuntime.Status(h.epoch,NativeVoiceRuntime.State.STOPPED,"completed",false,false));
        NativeVoiceKernelEngine.current=new NativeVoiceKernelEngine.ActiveBinding();
        h.query.run();h.ui.run();check(h.runtime==null&&h.microphone.opened==reserved);
        NativeVoiceKernelEngine.current=h.binding;h.start(null,true);reserved=h.microphone.opened;
        h.changed(new NativeVoiceRuntime.Status(h.epoch,NativeVoiceRuntime.State.STOPPED,"completed",false,false));
        AssistantSession.INSTANCE.conversation=new AssistantConversation();
        h.query.run();h.ui.run();check(h.runtime==null&&h.microphone.opened==reserved);
    }
}""", encoding="utf-8")
    subprocess.run([javac,"-d",str(tmp_path),str(root / "NativeVoiceReplyMotion.java"),str(root / "NativeVoiceContinuity.java"),str(f)],check=True,timeout=30)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.NativeVoiceReplyHost"],check=True,timeout=15)
