"""Visual-first foreground opening reuses only a post-opening exact capture."""
from pathlib import Path
import os
import shutil
import subprocess
import tempfile
import unittest

SRC = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"


class VisualFirstContinuityTests(unittest.TestCase):
    def test_exact_capture_scope_and_real_post_open_publication_on_host(self):
        home = os.environ.get("ASTERION_JAVA_HOME") or os.environ.get("JAVA_HOME")
        javac = str(Path(home) / "bin/javac") if home else shutil.which("javac")
        java = str(Path(home) / "bin/java") if home else shutil.which("java")
        if not javac or not java:
            self.skipTest("JDK required")
        source = (SRC / "ElysiumScreenUnderstanding.java").read_text(encoding="utf-8")
        scope = source[source.index("record OpeningVisualScope("):source.index("static final class Lease implements AutoCloseable")]
        attach = source[source.index("boolean attachOpeningVisualObservation("):source.index("private boolean attachVisualObservation(CaptureService.Frame frame")]
        with tempfile.TemporaryDirectory() as output:
            host = Path(output)/"VisualFirstHost.java"
            host.write_text(r"""import java.util.function.BooleanSupplier;
                final class VisualFirstHost {
                    static final class android {static final class os{static final class SystemClock{static long elapsedRealtime(){return System.nanoTime()/1_000_000;}}}}
                    static final class PerformanceManager{static int captureIntervalMs(){return 30;}}
                    static final class ControlScreenContext{static final long FRESH_MS=2500;static final class Session{}}
                    static final class CaptureService{
                        record FrameData(long generation,long time){}
                        static final class Frame{final long generation,capturedElapsedMs;Frame(long gen,long time){generation=gen;capturedElapsedMs=time;}}
                        static volatile Frame frame;static volatile long session=5;static volatile ControlScreenContext.Session capture=new ControlScreenContext.Session();
                        static Frame currentFrame(long age){return frame;}
                        static long activeSession(){return session;}
                        static ControlScreenContext.Session observationSession(Frame f){return f==null||f.generation!=frame.generation?null:capture;}
                    }
                """+scope+r"""
                    static final class Lease {
                        final long foregroundOpened;boolean active=true;long attached=-1;
                        Lease(long opened){foregroundOpened=opened;}
                        boolean anchoredForeground(){return true;}boolean current(){return active;}
                        boolean attachVisualObservation(CaptureService.Frame frame,long session,ControlScreenContext.Session capture,BooleanSupplier cancelled){
                            if(cancelled.getAsBoolean()||session!=CaptureService.activeSession()||capture!=CaptureService.observationSession(frame))return false;
                            attached=frame.capturedElapsedMs;return true;
                        }
                    """+attach+r"""
                    }
                    static void check(boolean yes){if(!yes)throw new AssertionError();}
                    public static void main(String[] args)throws Exception {
                        long opened=android.os.SystemClock.elapsedRealtime();CaptureService.frame=new CaptureService.Frame(4,opened-50);
                        var original=OpeningVisualScope.current();check(original!=null);
                        var staticScreen=new Lease(opened);check(!staticScreen.attachOpeningVisualObservation(original,()->false));check(staticScreen.attached==-1);
                        var live=new Lease(opened);CaptureService.frame=new CaptureService.Frame(4,opened-50);
                        Thread later=new Thread(()->{try{Thread.sleep(40);}catch(Exception e){throw new AssertionError(e);}CaptureService.frame=new CaptureService.Frame(4,opened+20);});later.start();
                        check(live.attachOpeningVisualObservation(original,()->false));later.join();check(live.attached==opened+20);
                        CaptureService.frame=new CaptureService.Frame(4,opened+30);CaptureService.session=9;
                        check(!new Lease(opened).attachOpeningVisualObservation(original,()->false));
                        CaptureService.session=5;CaptureService.capture=new ControlScreenContext.Session();
                        check(!new Lease(opened).attachOpeningVisualObservation(original,()->false));
                        CaptureService.frame=new CaptureService.Frame(6,opened+40);var fresh=OpeningVisualScope.current();
                        check(!new Lease(opened).attachOpeningVisualObservation(original,()->false));
                        check(!new Lease(opened).attachOpeningVisualObservation(fresh,()->true));
                    }
                }
            """, encoding="utf-8")
            subprocess.run([javac,"-d",output,str(host)],check=True,timeout=30)
            subprocess.run([java,"-cp",output,"VisualFirstHost"],check=True,timeout=30)

    def test_visual_first_route_anchors_before_any_observation_and_keeps_scope(self):
        overlay=(SRC/"ElysiumOverlayService.java").read_text(encoding="utf-8")
        route=overlay[overlay.index("private void observeScreen()"):overlay.index("private void openCanonicalConversation()")]
        self.assertLess(route.index("ElysiumScreenUnderstanding.foregroundConversation"),route.index('runtime.execute(new JSONObject().put("operation","perception.screen.sample"))'))
        self.assertIn("exactOpening.session()!=openedCapture",route)
        self.assertIn('pixels.optLong("generation",-1)!=exactOpening.generation()',route)
        self.assertIn("foreground.attachOpeningVisualObservation(opening,retired)",route)
        self.assertIn("selectScreenUnderstanding(regions,ticket,scope,foreground,receipt)",route)
        self.assertIn("ElysiumScreenUnderstanding.capture(this,opening)",route)
        lease=(SRC/"ElysiumScreenUnderstanding.java").read_text(encoding="utf-8")
        current=lease[lease.index("boolean current(){",lease.index("boolean anchoredForeground()")):lease.index("boolean attachVisualObservation(BooleanSupplier cancelled)")]
        self.assertIn("if(hasVisualObservation()&&!visualCaptureCurrent())detachVisualObservation()",current)
        self.assertIn("return !closed&&foregroundOnly.getAsBoolean()",current)


if __name__ == "__main__":
    unittest.main()
