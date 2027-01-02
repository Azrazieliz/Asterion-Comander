"""Exact owner-selected ordinary exchange retention; no physical/device claim."""
from pathlib import Path
import os,shutil,subprocess,tempfile,unittest
SRC=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"
NATIVE=Path(__file__).resolve().parents[2]/"native/control-intelligence/src/cognition/workspace"

class ReverseHandoff(unittest.TestCase):
    def test_exact_roles_and_tamper_rejection(self):
        home=os.environ.get("ASTERION_JAVA_HOME") or os.environ.get("JAVA_HOME")
        javac=str(Path(home)/"bin/javac") if home else shutil.which("javac")
        java=str(Path(home)/"bin/java") if home else shutil.which("java")
        if not javac or not java:self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as output:
            dest=Path(output)
            (dest/"JSONObject.java").write_text("""package org.json; public class JSONObject {
                private final java.util.Map<String,Object> fields=new java.util.TreeMap<>();
                public JSONObject put(String k,Object v){fields.put(k,v);return this;}
                public Object opt(String k){return fields.get(k);}
                public String optString(String k){return fields.get(k) instanceof String s?s:"";}
            }""")
            (dest/"Host.java").write_text("""package com.asterion.control;
                import org.json.JSONObject;
                final class ControlReviewedEvidence {static String sha(String s)throws Exception{return java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(s.getBytes(java.nio.charset.StandardCharsets.UTF_8)));}}
                final class ControlObjectiveOutcome {static JSONObject restorePresentationSummary(JSONObject p,String text){return p!=null&&text.equals(p.opt("testText"))?p:null;}}
                final class AssistantCapabilities {static JSONObject proposal(String s){return "action".equals(s)?new JSONObject():null;}}
                public class Host{
                    static void require(boolean ok){if(!ok)throw new AssertionError();}
                    public static void main(String[] args)throws Exception{
                        JSONObject outcome=new JSONObject().put("testText","reply").put("meaningfulAnswerDelivered",true).put("objectiveComplete",true).put("verifiedExternalEffect",false).put("effectState","none");
                        var exchange=new ElysiumOrdinaryHandoff.Exchange("elysium-screen:550e8400-e29b-41d4-a716-446655440000","transient:"+"a".repeat(64),"question","reply",outcome,"b".repeat(64));
                        require(exchange.valid());JSONObject marker=exchange.stored("project","conversation","owner","assistant");
                        require(ElysiumOrdinaryHandoff.storedCurrent(marker,"project","conversation","owner","question","assistant","reply",outcome));
                        require(!ElysiumOrdinaryHandoff.storedCurrent(marker,"project","different","owner","question","assistant","reply",outcome));
                        require(!ElysiumOrdinaryHandoff.storedCurrent(marker,"project","conversation","owner","changed","assistant","reply",outcome));
                        require(!ElysiumOrdinaryHandoff.storedCurrent(marker,"project","conversation","owner","question","assistant","different",outcome));
                        marker.put("actualSensorWorkActionDataCopied",true);require(!ElysiumOrdinaryHandoff.storedCurrent(marker,"project","conversation","owner","question","assistant","reply",outcome));
                        var voice=new ElysiumOrdinaryHandoff.Exchange(exchange.foreground(),exchange.ownerSource(),exchange.ownerText(),exchange.replyText(),outcome,exchange.resultDigest(),ElysiumOrdinaryHandoff.VOICE);
                        JSONObject v=voice.stored("project","conversation","owner","assistant");
                        require(voice.voiceOrigin()&&ElysiumOrdinaryHandoff.VOICE.equals(ElysiumOrdinaryHandoff.storedOrigin(v))&&Boolean.FALSE.equals(v.opt("actualOrdinaryTypedExchangeOnly")));
                        require(Boolean.TRUE.equals(v.opt("actualOwnerConfirmedAcceptedTranscriptText"))&&Boolean.FALSE.equals(v.opt("actualRawAudioAcousticOrSpeakerEvidenceCopied")));
                        require(ElysiumOrdinaryHandoff.storedCurrent(v,"project","conversation","owner","question","assistant","reply",outcome));
                        v.put("actualOwnerConfirmedAcceptedTranscriptText",false);require(!ElysiumOrdinaryHandoff.storedCurrent(v,"project","conversation","owner","question","assistant","reply",outcome));
                        v=voice.stored("project","conversation","owner","assistant").put("actualOrdinaryTypedExchangeOnly",true);require(!ElysiumOrdinaryHandoff.storedCurrent(v,"project","conversation","owner","question","assistant","reply",outcome));
                        outcome.put("verifiedExternalEffect",true);require(!exchange.valid());
                    }
                }""")
            subprocess.run([javac,"-d",output,str(dest/"JSONObject.java"),str(dest/"Host.java"),str(SRC/"ElysiumOrdinaryHandoff.java")],check=True,timeout=30)
            subprocess.run([java,"-cp",output,"com.asterion.control.Host"],check=True,timeout=30)
    def test_actual_production_consumption(self):
        session=(SRC/"AssistantSession.java").read_text()
        self.assertIn("hasSelectedElysiumRetention",session)
        self.assertIn("evidence.retainedElysiumPassages(project,target.id,handoff",session)
        self.assertIn("||hasRetainedElysium||",session)
        memory=(SRC/"ControlAssistantMemory.java").read_text()
        self.assertIn("retainedElysiumPinsCurrent",memory)
        self.assertIn("ElysiumOrdinaryHandoff.storedCurrent",memory)
        self.assertIn("elysium_ordinary_handoff",memory)
        evidence=(SRC/"ControlReviewedEvidence.java").read_text()
        self.assertIn("owner?-4:-3",evidence)
        self.assertIn("actualPriorAssistantRoleNotOwnerStatement",evidence)
        self.assertIn("retainedElysiumPinsCurrent(app,retained)",evidence)
        self.assertIn("owner-confirmed voice-origin transcript",evidence)
        self.assertIn("actualOriginalElysiumInputOrigin",evidence)
        self.assertIn("elysium_voice_origin_text",memory)
        self.assertIn("actualHistoricalInputOrigin", (NATIVE/"evidence.rs").read_text())
        lease=(SRC/"ElysiumScreenUnderstanding.java").read_text()
        self.assertIn("exactCurrentVoiceTranscript(request)",lease)
        self.assertIn("actualAcceptedNativeRecognitionDispatch",lease)
        self.assertIn("!candidate.voiceOrigin()",lease)
        self.assertIn("voiceExchangePresented(exact)",(SRC/"ElysiumVisualVoiceSession.java").read_text())
        native=(NATIVE/"evidence.rs").read_text()
        self.assertIn("validate_retained_ordinary_elysium_lineage(&sources)?",native)
        self.assertIn("retained_ordinary_elysium_root(&reply,true",native)
        self.assertIn('if foreground||row.get("actualCanonicalHandoffMarkerSha256").is_some()',native)
        learned=(NATIVE/"learned_dialogue.rs").read_text()
        self.assertIn("s.evidence.canonical_assistant_statements()?",learned)

if __name__=="__main__":unittest.main()
