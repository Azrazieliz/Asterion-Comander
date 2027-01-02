"""Owner-enabled same-consent contextual preview admission. Host policy and
source wiring only; no pixel capture, semantic performance or device claim."""
from pathlib import Path
import os, shutil, subprocess, tempfile, unittest
SRC=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"

class ContextualPreviewTurn(unittest.TestCase):
    def test_actual_admission_policy(self):
        home=os.environ.get("ASTERION_JAVA_HOME") or os.environ.get("JAVA_HOME")
        javac=str(Path(home)/"bin/javac") if home else shutil.which("javac")
        java=str(Path(home)/"bin/java") if home else shutil.which("java")
        if not javac or not java:self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as output:
            host=Path(output)/"Host.java"
            host.write_text("""package com.asterion.control;
                public class Host{
                    static void require(boolean value){if(!value)throw new AssertionError();}
                    public static void main(String[] args){
                        var e=ElysiumContextualPreviewTurn.Endpoint.NEWER;
                        require(ElysiumContextualPreviewTurn.requested(true,true,false,false,false));
                        require(!ElysiumContextualPreviewTurn.requested(false,true,false,false,false));
                        require(!ElysiumContextualPreviewTurn.requested(true,false,false,false,false));
                        require(!ElysiumContextualPreviewTurn.requested(true,true,true,false,false));
                        require(!ElysiumContextualPreviewTurn.requested(true,true,false,true,false));
                        require(!ElysiumContextualPreviewTurn.requested(true,true,false,false,true));
                        require(ElysiumContextualPreviewTurn.select(true,false,false,200,100,150)==e);
                        require(ElysiumContextualPreviewTurn.select(true,true,true,200,100,150)==e);
                        require(ElysiumContextualPreviewTurn.select(true,true,false,200,100,150)==ElysiumContextualPreviewTurn.Endpoint.UNAVAILABLE);
                        require(ElysiumContextualPreviewTurn.select(false,false,false,200,100,150)==ElysiumContextualPreviewTurn.Endpoint.UNAVAILABLE);
                        require(ElysiumContextualPreviewTurn.select(true,false,false,100,100,-1)==ElysiumContextualPreviewTurn.Endpoint.FROZEN_REUSE);
                        require(ElysiumContextualPreviewTurn.select(true,false,false,150,100,150)==ElysiumContextualPreviewTurn.Endpoint.REVIEWED_REUSE);
                        require(ElysiumContextualPreviewTurn.select(true,false,false,120,100,150)==ElysiumContextualPreviewTurn.Endpoint.UNAVAILABLE);
                    }
                }""")
            subprocess.run([javac,"-d",output,str(host),str(SRC/"ElysiumContextualPreviewTurn.java")],check=True,timeout=30)
            subprocess.run([java,"-cp",output,"com.asterion.control.Host"],check=True,timeout=30)
    def test_existing_source_only_and_exact_turn_receipt(self):
        lease=(SRC/"ElysiumScreenUnderstanding.java").read_text()
        section=lease[lease.index("private boolean contextualEndpointCurrent("):lease.index("private PendingComparison compareCurrent(")]
        self.assertIn("CaptureService.activeSession()!=captureSession",section)
        self.assertIn("CaptureService.observationSession(frame)==capture",section)
        self.assertIn("frame.capturedElapsedMs>=pcm.openedElapsedMs()",section)
        self.assertIn("frame.capturedElapsedMs<=pcm.closedElapsedMs()",section)
        self.assertIn("pcm==null?CaptureService.currentFrame(ControlScreenContext.FRESH_MS):window==null?null:window.last()",section)
        self.assertIn("Arrays.equals(lastReviewedEndpoint,endpoint.jpeg)",section)
        self.assertIn("admitPreviewComparison(compareCurrent(question,cancelled,endpoint,pcm,true),cancelled)",section)
        self.assertIn('if(root==null)enrich(question,cancelled)',section)
        self.assertIn('if(!included)contextualReview.put("actualCurrentEndpointReviewed",false)',lease)
        self.assertIn("contextualPreviewTurns=false;cancelActiveTurn()",lease)
        self.assertIn('actualLiveObservationScopeRequested",hasVisualObservation()&&(latestRequested||trackingObjective(question))',lease)
        overlay=(SRC/"ElysiumOverlayService.java").read_text()
        self.assertEqual(overlay.count("Observe current published screen on ordinary turns"),2)
        self.assertIn('result.optJSONObject("actualContextualTurnPreviewReview")',overlay)
        self.assertIn('contextualReview.optBoolean("actualCurrentEndpointReviewed")',overlay)
        voice=(SRC/"ElysiumVisualVoiceSession.java").read_text()
        self.assertIn("contextualPreviewNote(result)",voice)
if __name__=="__main__":unittest.main()
