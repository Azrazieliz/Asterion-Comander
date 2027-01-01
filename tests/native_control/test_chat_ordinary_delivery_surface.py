"""Actual outcome dimensions admit a conversational surface without inventing success."""
from pathlib import Path
import shutil
import subprocess
import pytest

JAVA=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"

def test_ordinary_native_surface_and_host_diagnostic_separation(tmp_path):
    javac,java=shutil.which("javac"),shutil.which("java")
    if not javac or not java:pytest.skip("JDK required")
    outcome=(JAVA/"ControlObjectiveOutcome.java").read_text()
    presentation=(JAVA/"ControlCognitivePresentation.java").read_text()
    conversation=(JAVA/"AssistantConversation.java").read_text()
    session=(JAVA/"AssistantSession.java").read_text()
    activity=(JAVA/"AssistantActivity.java").read_text()
    voice=(JAVA/"VoiceNativeAssistant.java").read_text()
    view=outcome[outcome.index("    record View("):outcome.index("    private static View missing(")]
    communicator=outcome[outcome.index("    static boolean communicativeSurface("):outcome.index("    static String presentationLabel(")]
    reply=presentation[presentation.index("    record Reply("):presentation.index("    private static boolean fixedProfile(")]
    methods=conversation[conversation.index("        boolean nativeCommunicative()"):conversation.index("        // A reviewed-source research proposal",conversation.index("        boolean nativeCommunicative()"))]
    json=tmp_path/"org/json";json.mkdir(parents=True)
    (json/"JSONObject.java").write_text("""
package org.json;
public class JSONObject extends java.util.HashMap<String,Object>{
    public JSONObject put(String k,Object v){super.put(k,v);return this;}
    public Object opt(String k){return get(k);}
    public String optString(String k){return get(k) instanceof String s?s:"";}
}
""")
    harness=tmp_path/"OrdinarySurfaceHost.java"
    harness.write_text("""
package com.asterion.control;
import org.json.*;
class ControlObjectiveOutcome{
"""+view+communicator+"""
    // Inert fixture for the existing encrypted display-summary validation:
    // only the exact matching displayed text admits its supplied dimensions.
    static JSONObject restorePresentationSummary(JSONObject summary,String displayed){
        return summary!=null&&displayed.equals(summary.opt("fixtureExactText"))?summary:null;
    }
}
class ControlCognitivePresentation{
"""+reply+"""
}
class OrdinarySurfaceHost{
    static class Message{
        String role="assistant",state="unresolved",text="A native response.",nativeActionProposalDigest="";
        JSONObject nativeOutcomePresentation;
"""+methods+"""
    }
    static void check(boolean value){if(!value)throw new AssertionError();}
    static ControlObjectiveOutcome.View outcome(String process,String answer,String fulfillment,String effect,boolean meaningful,boolean valid){
        return new ControlObjectiveOutcome.View(true,valid,process,answer,fulfillment,effect,"unqualified",
            meaningful,false,false,false,false,false,1,0,"");
    }
    static JSONObject summary(String text,String process,String answer,String fulfillment,String effect,boolean meaningful){
        return new JSONObject().put("fixtureExactText",text).put("processingState",process).put("answerState",answer).put("fulfillmentState",fulfillment)
            .put("effectState",effect).put("meaningfulAnswerDelivered",meaningful);
    }
    public static void main(String[] args){
        var m=new Message();
        var raw=new ControlCognitivePresentation.Reply(m.text,"unresolved",outcome("answered","partial","unresolved","none",false,true),false);
        check(raw.communicative()&&!raw.meaningful()&&!raw.objectiveComplete()&&"unresolved".equals(raw.state()));
        m.nativeOutcomePresentation=summary(m.text,"answered","partial","unresolved","none",false);check(m.nativeCommunicative()&&m.readableResponse());
        m.text="modified display";check(!m.readableResponse());m.text="A native response.";
        m.nativeActionProposalDigest="proposal";check(!m.readableResponse());m.nativeActionProposalDigest="";
        m.state="cancelled";check(!m.readableResponse());m.state="unresolved";
        m.nativeOutcomePresentation=summary(m.text,"answered","none","unresolved","none",false);check(!m.readableResponse());
        m.nativeOutcomePresentation=summary(m.text,"unresolved","partial","awaiting-action","planned",false);check(!m.readableResponse());
        m.nativeOutcomePresentation=summary(m.text,"suspended","partial","in-progress","none",true);check(!m.readableResponse());
        m.nativeOutcomePresentation=summary(m.text,"deleted","partial","deleted","none",true);check(!m.readableResponse());
        m.nativeOutcomePresentation=summary(m.text,"unresolved","partial","partial","none",true);check(m.readableResponse());
        m.role="user";check(!m.readableResponse());
        check(!new ControlCognitivePresentation.Reply("unverified","unresolved",outcome("answered","partial","unresolved","none",false,false),false).communicative());
        check(!new ControlCognitivePresentation.Reply("review","unresolved",outcome("answered","partial","unresolved","none",false,true),true).communicative());
        check(!raw.forDelivery(true).communicative()&&!raw.forDelivery(true).objectiveComplete());
        System.out.println("Settled exact ordinary surface is independently readable without objective fulfillment");
    }
}
""")
    subprocess.run([javac,"-d",str(tmp_path),str(harness),str(json/"JSONObject.java")],check=True)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.OrdinarySurfaceHost"],check=True)
    ordinary=session[session.index("                String exact=admittedPrompt.strip();"):session.index("            }catch(Exception|LinkageError failure){",session.index("                String exact=admittedPrompt.strip();"))]
    assert 'if("unresolved".equals(reply.state())&&!reply.communicative()&&!request.isCancelled())' in ordinary
    assert "target.update(generation,shown.text(),shown.state())" in ordinary
    assert "response.nativeReferenceHypothesis=priorReferenceNote.strip();" in ordinary
    assert "response.nativeDeliveryWarning=" in ordinary
    assert "shown.communicative()&&response.text.equals(nativeSpeechText)" in ordinary
    assert "nativeDeliveryWarning" not in (JAVA/"ControlConversationAntecedents.java").read_text()
    assert "Host delivery notice: " in activity and '"Host reference hypotheses — not applied"' in activity
    assert "toast(" not in communicator
    assert "last.readableResponse()" in voice and "done.completed(speech,false,last.nativeResponseLanguage,expression,objectiveFulfilled)" in voice
    memory=(JAVA/"ControlAssistantMemory.java").read_text()
    assert 'entry.put("native_delivery_warning",m.nativeDeliveryWarning)' in memory
    assert 'entry.put("native_reference_hypothesis",m.nativeReferenceHypothesis)' in memory
