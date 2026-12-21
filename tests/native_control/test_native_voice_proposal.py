"""Execute the product's canonical voice dialogue binding with an inert Chat boundary."""
from pathlib import Path
import os, shutil, subprocess
import pytest

def test_voice_review_is_not_permission_playback_or_transport_failure(tmp_path):
    src=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"
    home=os.environ.get("ASTERION_JAVA_HOME",os.environ.get("JAVA_HOME",""))
    javac=str(Path(home)/"bin/javac") if home else shutil.which("javac")
    java=str(Path(home)/"bin/java") if home else shutil.which("java")
    if not java or not javac:pytest.skip("JDK required")
    s=(src/"NativeVoiceControl.java").read_text()
    canonical=s[s.index("    private static final class CanonicalDialogue"):s.rfind("}")]
    f=tmp_path/"VoiceReview.java";f.write_text("""package com.asterion.control;
class VoiceReview{
    static final class Context{}
    static final class Looper{static Object myLooper(){return null;}static Object getMainLooper(){return null;}}
    static final class VoiceNativeAssistant{
        interface Listener{void accepted();void completed(String text,boolean actionReviewRequired);void failed(String state);}
        static Listener callback;static int interrupts;
        boolean submit(Context c,String text,String language,Listener l){callback=l;l.accepted();return true;}
        void interrupt(){interrupts++;}
    }
"""+canonical+"""
    static void check(boolean yes){if(!yes)throw new AssertionError();}
    static final class Result implements NativeVoiceRuntime.Dialogue.Reply{
        int review;String failed,spoken;
        public void complete(String s){spoken=s;}public void failed(String s){failed=s;}public void reviewRequired(){review++;}
    }
    public static void main(String[] args){
        var chat=new CanonicalDialogue(new Context());var proposal=new Result();
        check(chat.submit(7,"create the report","en",proposal));var retired=VoiceNativeAssistant.callback;
        retired.completed("sensitive structured action text",true);retired.completed("late reply",false);
        check(proposal.review==1&&proposal.spoken==null&&proposal.failed==null);
        var newer=new Result();chat.submit(8,"explain","en",newer);retired.failed("late failure");
        VoiceNativeAssistant.callback.completed("Plain answer.",false);check("Plain answer.".equals(newer.spoken));
        var stopped=new Result();chat.submit(9,"another turn","en",stopped);var late=VoiceNativeAssistant.callback;
        chat.cancel(8);check(VoiceNativeAssistant.interrupts==0);chat.cancel(9);check(VoiceNativeAssistant.interrupts==1);
        late.completed("proposed action",true);check(stopped.review==0&&stopped.spoken==null&&stopped.failed==null);
    }
}""",encoding="utf-8")
    subprocess.run([javac,"--release","17","-d",str(tmp_path),*[str(src/(n+".java")) for n in
                   ("NativeVoiceRuntime","NativeVoicePlayback","VoiceReplyPolicy","NativeReadbackText")],str(f)],check=True,timeout=40)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.VoiceReview"],check=True,timeout=15)
