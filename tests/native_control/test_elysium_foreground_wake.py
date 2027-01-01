"""Local wake admission and exact foreground continuation; no physical ASR claim."""
from pathlib import Path
import os
import shutil
import subprocess
import tempfile
import unittest

SRC = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"


class ForegroundWakeTests(unittest.TestCase):
    def test_exact_native_wake_match_and_one_authorized_successor_on_host(self):
        home = os.environ.get("ASTERION_JAVA_HOME") or os.environ.get("JAVA_HOME")
        javac = str(Path(home) / "bin/javac") if home else shutil.which("javac")
        java = str(Path(home) / "bin/java") if home else shutil.which("java")
        if not javac or not java:
            self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as output:
            dest = Path(output)
            stub = dest / "NativeVoiceRuntime.java"
            stub.write_text("""package com.asterion.control; final class NativeVoiceRuntime {
                interface Dialogue { interface Reply { void failed(String reason); }
                    boolean submit(long turn,String text,String language,Reply reply); void cancel(long turn); }
            }""", encoding="utf-8")
            harness = dest / "ForegroundWakeHost.java"
            harness.write_text(r"""package com.asterion.control;
                final class ForegroundWakeHost {
                    static void check(boolean yes){if(!yes)throw new AssertionError();}
                    public static void main(String[] args){
                        var gate=new NativeWakeGate("Elysium");
                        var unrelated=gate.foreground("I was discussing Elysium yesterday");
                        check(!unrelated.matched()&&!unrelated.cueOnly()&&unrelated.exactRequest()==null);
                        var partial=gate.foreground(null);check(!partial.matched()&&partial.exactRequest()==null);
                        var cue=gate.foreground("Hey, Elysium!");
                        check(cue.matched()&&cue.cueOnly()&&cue.exactRequest()==null);
                        String exact="Elysium, explique pourquoi cette décision change tout.";
                        var command=gate.foreground(exact);
                        check(command.matched()&&!command.cueOnly()&&command.exactRequest().equals(exact));
                        check(!gate.foreground("Elysium's voice is distinct").matched());
                        var lease=new Object();var binding=new Object();var continuity=new NativeVoiceContinuity();
                        continuity.arm(lease,binding);long successor=continuity.settled(cue.cueOnly(),true,true);
                        check(successor>0&&continuity.claim(successor,lease,binding,true));
                        check(!continuity.claim(successor,lease,binding,true));
                        continuity.stop();continuity.arm(lease,binding);
                        check(continuity.settled(cue.cueOnly(),false,true)==0); // teardown uncertain
                        continuity.arm(lease,binding);check(continuity.settled(cue.cueOnly(),true,false)==0);
                        continuity.arm(lease,binding);long stale=continuity.settled(true,true,true);continuity.stop();
                        check(!continuity.claim(stale,lease,binding,true));
                        continuity.arm(lease,binding);check(continuity.settled(unrelated.matched(),true,true)==0);
                    }
                }""", encoding="utf-8")
            subprocess.run([javac, "-d", output, str(stub), str(harness), str(SRC / "NativeWakeGate.java"), str(SRC / "NativeVoiceContinuity.java")], check=True, timeout=30)
            subprocess.run([java, "-cp", output, "com.asterion.control.ForegroundWakeHost"], check=True, timeout=30)

    def test_wake_gate_precedes_native_dialogue_and_blocks_ambient_learning(self):
        source = (SRC / "ElysiumVisualVoiceSession.java").read_text(encoding="utf-8")
        listener = source[source.index("public boolean wantsProvisionalHypotheses()"):source.index("},new NativeVoiceRuntime.Dialogue()")]
        self.assertIn("return wakeGate==null", listener)
        self.assertIn("result.acquired()&&result.finalSegment()?result.transcript():null", listener)
        self.assertLess(listener.index("if(cue!=null)"), listener.index("lease.recordUntranscribedAcousticObservation"))
        self.assertIn("view.heard(!match.matched()?\"\"", listener)
        dispatch = source[source.index("@Override public boolean submit(long turn,String text,String language,Reply reply)"):source.index("@Override public void cancel(long turn)")]
        self.assertLess(dispatch.index("if(cue!=null)"), dispatch.index("lease.prepareVoiceInput(text,actualPcm"))
        self.assertIn("text=match.exactRequest()", dispatch)
        self.assertIn('reply.failed("wake_not_matched")', dispatch)
        self.assertIn('wakeOnlyEpoch=turn;reply.failed("wake_cue_only")', dispatch)
        self.assertIn("capture.retireSourceReceipt()", dispatch)
        lifecycle = source[source.index("private void onStatus("):source.index("private void rebindSelectedInputLanguage()")]
        self.assertIn("if(wakeGate!=null)", lifecycle)
        self.assertIn("||retryAcoustics||wakeOnly", lifecycle)
        self.assertIn("!status.microphoneActive()&&!status.microphoneStateUncertain()&&microphone.canBegin(),visible()", lifecycle)
        self.assertIn("continuity.claim(ticket,lease,binding,visible()&&microphone.canBegin())", lifecycle)
        stop = source[source.index("private void stopInternal("):source.index("@Override public void close()")]
        self.assertIn("wakeGate=null;wakeOnlyEpoch=0", stop)
        self.assertIn("continuity.stop()", stop)
        overlay = (SRC / "ElysiumOverlayService.java").read_text(encoding="utf-8")
        self.assertIn("armWake.setOnClickListener(v->session.startWake(wakePhrase.getText().toString()))", overlay)


if __name__ == "__main__":
    unittest.main()
