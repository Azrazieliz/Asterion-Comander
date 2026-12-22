"""Run the production per-runtime capture fence without creating a microphone."""
from pathlib import Path
import shutil
import subprocess
import pytest


def test_native_capture_epoch_is_bound_to_runtime(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("JDK is required")
    root=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"
    source=(root/"NativeVoiceMicrophone.java").read_text()
    capture=source[source.index("    final class TurnCapture"):source.index("    private static final class Session")]
    begin=source[source.index("    void begin(TurnCapture"):source.index("    boolean canBegin()")]
    path=tmp_path/"NativeVoiceMicrophone.java"
    path.write_text("""package com.asterion.control;
import java.util.concurrent.atomic.AtomicReference;
import java.util.function.BooleanSupplier;
class NativeVoiceRuntime {interface Capture{void stop(long epoch);}}
class NativeVoiceKernelEngine {static class ActiveBinding{}}
public class NativeVoiceMicrophone {
    final Object gate=new Object();
    static final AtomicReference<NativeVoiceMicrophone> DEVICE=new AtomicReference<>();
    boolean closed,uncertain;
    Session session;
    static final class Session {
        final TurnCapture capture;final long epoch;
        Session(TurnCapture capture,NativeVoiceRuntime runtime,long epoch,NativeVoiceKernelEngine.ActiveBinding binding,BooleanSupplier owner,boolean detectEnd){this.capture=capture;this.epoch=epoch;}
    }
    static class Worker{void execute(Runnable ignored){}}
    final Worker worker=new Worker();
    void run(Session ignored){}
    void stopLocked(Session s){if(session!=s)return;s.capture.retiredThrough=Math.max(s.capture.retiredThrough,s.epoch);session=null;DEVICE.compareAndSet(this,null);}
"""+capture+begin+"""
    static void check(boolean yes){if(!yes)throw new AssertionError();}
    void open(TurnCapture capture,long epoch){begin(capture,new NativeVoiceRuntime(),epoch,new NativeVoiceKernelEngine.ActiveBinding(),()->true,false);}
    void denied(TurnCapture capture,long epoch){
        try{open(capture,epoch);throw new AssertionError("Retired or duplicate epoch admitted");}
        catch(IllegalStateException|SecurityException expected){}
    }
    public static void main(String[] args){
        var m=new NativeVoiceMicrophone();
        var a=m.turnCapture();var b=m.turnCapture();
        m.open(a,1);a.stop(1);check(m.session==null);
        m.open(b,1);a.stop(1);check(m.session.capture==b);
        b.stop(1);check(m.session==null);
        m.denied(b,1);m.open(b,2);b.stop(1);check(m.session.epoch==2);
        b.stop(2);var never=m.turnCapture();never.stop(1);m.denied(never,1);
        m.open(never,2);check(m.session.capture==never);never.stop(2);
        var other=new NativeVoiceMicrophone();m.denied(other.turnCapture(),1);
    }
}
""",encoding="utf-8")
    subprocess.run([javac,"--release","17","-d",str(tmp_path),str(path)],check=True,timeout=30)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.NativeVoiceMicrophone"],check=True,timeout=10)
