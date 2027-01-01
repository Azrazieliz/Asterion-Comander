"""Saved ordinary generated source is an exact task reference, not another source store."""
from pathlib import Path
import shutil
import subprocess
import pytest

JAVA=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"

def test_retained_generated_source_receipt_preserves_exact_delivery(tmp_path):
    javac,java=shutil.which("javac"),shutil.which("java")
    if not javac or not java:pytest.skip("JDK required")
    json=tmp_path/"org/json";json.mkdir(parents=True)
    (json/"JSONObject.java").write_text("""
package org.json;
public class JSONObject extends java.util.TreeMap<String,Object>{
    public JSONObject put(String k,Object v){super.put(k,v);return this;}
    public Object opt(String k){return get(k);}
    public JSONArray optJSONArray(String k){return get(k) instanceof JSONArray j?j:null;}
    public String optString(String k){return get(k) instanceof String s?s:"";}
}
""")
    (json/"JSONArray.java").write_text("""
package org.json;
public class JSONArray extends java.util.ArrayList<Object>{
    public JSONArray put(Object value){add(value);return this;}
    public int length(){return size();}
}
""")
    harness=tmp_path/"RetainedGeneratedSourceHost.java"
    harness.write_text("""
package com.asterion.control;
import org.json.*;
import java.util.*;
import java.nio.charset.StandardCharsets;
class ControlCognitiveTasks{
    static String requestSha256(JSONObject value)throws Exception{return AssistantConversation.exactLanguageTextSha(value.toString());}
}
class AssistantConversation{
    final List<Message> messages=new ArrayList<>();String project="actual project",id="conversation";boolean privateView;
    boolean privateWindows(){return privateView;}
    static String exactLanguageTextSha(String value)throws Exception{return HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(value.getBytes(StandardCharsets.UTF_8)));}
    static class Message{
        String role,text,state,id,nativeTaskId="",sourceId="";Object reviewedSources;boolean visual,reviewedEvidence,captureComparison;
        Message(String id,String role,String text,String state){this.id=id;this.role=role;this.text=text;this.state=state;}
    }
}
class RetainedGeneratedSourceHost{
    static void check(boolean value){if(!value)throw new AssertionError();}
    public static void main(String[] args)throws Exception{
        var q=new AssistantConversation.Message("q","user","Implémente un projet.", "completed");
        var r=new AssistantConversation.Message("r","assistant","Two exact source candidates were produced.","unresolved");r.nativeTaskId="conversation-work:original";
        var owner=new AssistantConversation();owner.messages.add(q);owner.messages.add(r);
        JSONObject proposal=new JSONObject().put("reviewedGeneratedSourceAlternatives",new JSONArray().put(new JSONObject().put("source","original native source α")).put(new JSONObject().put("source","distinct candidate β")));
        JSONObject result=new JSONObject().put("taskId",r.nativeTaskId).put("taskState","blocked").put("answer","Original answer");
        var pins=AssistantRetainedGeneratedSource.digests(result,proposal,r.nativeTaskId);
        JSONObject receipt=AssistantRetainedGeneratedSource.bind(owner,q,r,pins);
        check(receipt!=null&&AssistantRetainedGeneratedSource.current(receipt,owner,q,r));
        check(!receipt.toString().contains("original native source")&&!receipt.toString().contains(q.text));
        check(AssistantRetainedGeneratedSource.exactPortfolio(receipt,result,proposal));
        check(!AssistantRetainedGeneratedSource.exactPortfolio(receipt,result,new JSONObject().put("reviewedGeneratedSourceAlternatives",new JSONArray().put("changed"))));
        check(!AssistantRetainedGeneratedSource.exactPortfolio(receipt,result.put("answer","changed"),proposal));result.put("answer","Original answer");
        check(AssistantRetainedGeneratedSource.digests(result,proposal,"another task")==null);
        check(AssistantRetainedGeneratedSource.digests(result,new JSONObject(),r.nativeTaskId)==null);
        owner.project="other project";check(!AssistantRetainedGeneratedSource.current(receipt,owner,q,r));owner.project="actual project";
        owner.id="fork";check(!AssistantRetainedGeneratedSource.current(receipt,owner,q,r));owner.id="conversation";
        q.text="different input";check(!AssistantRetainedGeneratedSource.current(receipt,owner,q,r));q.text="Implémente un projet.";
        r.text="different reply";check(!AssistantRetainedGeneratedSource.current(receipt,owner,q,r));r.text="Two exact source candidates were produced.";
        r.state="interrupted";check(!AssistantRetainedGeneratedSource.current(receipt,owner,q,r));r.state="unresolved";
        owner.privateView=true;check(!AssistantRetainedGeneratedSource.current(receipt,owner,q,r));owner.privateView=false;
        q.sourceId="another source";check(!AssistantRetainedGeneratedSource.current(receipt,owner,q,r));q.sourceId="";
        r.nativeTaskId="changed task";check(!AssistantRetainedGeneratedSource.current(receipt,owner,q,r));
        System.out.println("Exact settled artifact reference, original task/conversation/project, immutable objective/reply and portfolio passed");
    }
}
""")
    subprocess.run([javac,"-d",str(tmp_path),str(JAVA/"AssistantRetainedGeneratedSource.java"),str(harness),*map(str,json.glob("*.java"))],check=True)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.RetainedGeneratedSourceHost"],check=True)
    memory=(JAVA/"ControlAssistantMemory.java").read_text()
    assert 'entry.put("retained_generated_source",m.retainedGeneratedSource);' in memory
    assert 'loaded.retainedGeneratedSource=generated;' in memory
    assert 'if(conversation.privateWindows()||!ControlAssistantPreferences.saveHistory(context))return;' in memory
    runtime=(JAVA/"ControlCognitionRuntime.java").read_text()
    reopen=runtime[runtime.index("    JSONObject reopenRetainedGeneratedSource("):runtime.index("    public JSONObject awaitConversation(")]
    assert "tasks.reviewedResultCurrent(" in reopen and "retainedConversationRequestMatches(" in reopen
    assert "AssistantRetainedGeneratedSource.exactPortfolio(receipt,delivered,proposal)" in reopen
    assert "taskAction(" not in reopen and "awaitConversation(" not in reopen and "submit(" not in reopen
    session=(JAVA/"AssistantSession.java").read_text()
    assert "AssistantRetainedGeneratedSource.bind(target,source,response,generatedPins)" in session
    assert "AssistantRetainedGeneratedSource.bind(owner,original,response,generatedPins)" in session
    activity=(JAVA/"AssistantActivity.java").read_text()
    assert '"Review saved generated source"' in activity and "reopenRetainedGeneratedSource(" in activity
    assert "currentChatGeneratedChoice(owner,original,reply,pin)" in activity
