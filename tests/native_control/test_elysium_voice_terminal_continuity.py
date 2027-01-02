"""Foreground physical interruption and reviewed-dialogue failure boundaries."""
from pathlib import Path
import os,shutil,subprocess,tempfile,unittest
SRC=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"

class VoiceTerminalContinuity(unittest.TestCase):
    def test_real_route_failure_policy(self):
        text=(SRC/"ElysiumVisualVoiceSession.java").read_text()
        start=text.index("static boolean retainReviewedAfterRouteFailure(")
        end=text.index("/** An explicit change of the owner's input-language",start)
        method=text[start:end]
        home=os.environ.get("ASTERION_JAVA_HOME") or os.environ.get("JAVA_HOME")
        javac=str(Path(home)/"bin/javac") if home else shutil.which("javac")
        java=str(Path(home)/"bin/java") if home else shutil.which("java")
        if not javac or not java:self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as output:
            source=Path(output)/"Host.java"
            source.write_text("""package com.asterion.control;
                final class NativeVoiceRuntime {
                    enum State {FAILED,INTERRUPTED,STOPPED,PROCESSING,SPEAKING}
                    record Status(State state,boolean microphonePermission,boolean microphoneMuted,boolean microphoneActive,boolean microphoneStateUncertain,String reason){}
                }
                public class Host{
                """+method+"""
                static void require(boolean value){if(!value)throw new AssertionError();}
                static NativeVoiceRuntime.Status status(NativeVoiceRuntime.State state,String reason){return new NativeVoiceRuntime.Status(state,true,false,false,false,reason);}
                public static void main(String[] args){
                    var failed=NativeVoiceRuntime.State.FAILED;
                    require(retainReviewedAfterRouteFailure(status(failed,"native_synthesis_failed:E_DEVICE"),true));
                    require(retainReviewedAfterRouteFailure(status(failed,"native_dialogue_transport_unavailable"),true));
                    require(retainReviewedAfterRouteFailure(status(NativeVoiceRuntime.State.INTERRUPTED,"audio_device_changed"),true));
                    require(!retainReviewedAfterRouteFailure(status(failed,"native_synthesis_failed:E_DEVICE"),false));
                    require(!retainReviewedAfterRouteFailure(status(failed,"recognition_authority_retired:E_AUTHORITY"),true));
                    require(!retainReviewedAfterRouteFailure(status(failed,"native_dialogue_source_revoked"),true));
                    require(!retainReviewedAfterRouteFailure(status(NativeVoiceRuntime.State.STOPPED,"owner_stop"),true));
                    require(!retainReviewedAfterRouteFailure(new NativeVoiceRuntime.Status(failed,true,false,false,true,"capture_stop_failed"),true));
                    require(!retainReviewedAfterRouteFailure(new NativeVoiceRuntime.Status(failed,false,false,false,false,"permission_revoked"),true));
                    require(!retainReviewedAfterRouteFailure(new NativeVoiceRuntime.Status(failed,true,true,false,false,"microphone_muted"),true));
                    require(!retainReviewedAfterRouteFailure(new NativeVoiceRuntime.Status(failed,true,false,true,false,"native_synthesis_failed"),true));
                }
                }""")
            subprocess.run([javac,"-d",output,str(source)],check=True,timeout=30)
            subprocess.run([java,"-cp",output,"com.asterion.control.Host"],check=True,timeout=30)
    def test_actual_tap_remains_physical_stop_without_fabricated_source(self):
        text=(SRC/"ElysiumVisualVoiceSession.java").read_text()
        receipt=text[text.index("private long observeOwnerInterruption("):text.index("void interruptReplyAndContinue()")]
        self.assertIn("if(!lease.rememberOwnerInterruption(observed))",receipt)
        self.assertIn("lease.unmarkInterruptedVoiceInput(turn);return 0",receipt)
        interrupt=text[text.index("void interruptReplyAndContinue()"):text.index("boolean handoffToText()")]
        self.assertIn("boolean retained=observeOwnerInterruption(exact)==turn",interrupt)
        self.assertNotIn("if(turn==0)return",interrupt)
        self.assertIn("if(!retained)lease.unmarkInterruptedVoiceInput(turn)",interrupt)
        self.assertIn("exact.ownerInterruption(turn,true,true)",interrupt)
        self.assertIn("ownerInterruptionWithoutSourceEpoch=retained?0:turn",interrupt)
        status=text[text.index("private void onStatus("):text.index("static boolean retainReviewedAfterRouteFailure(")]
        self.assertIn("if(retainReviewedAfterRouteFailure(status,visible())){stopInternal(false)",status)
        self.assertIn("continuity.settled(",status)
        self.assertIn("continuity.claim(",status)
        self.assertIn("interruptedWithoutSource",status)
        self.assertIn("Exact previous delivery evidence was unavailable",status)
        self.assertIn("void stop(){try{stopInternal(true);}finally{retireReviewedLanguageCandidates();}}",text)
if __name__=="__main__":unittest.main()
