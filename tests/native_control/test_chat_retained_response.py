"""Reopen an ordinary native response without replaying or losing exact source outputs."""
from pathlib import Path
import shutil
import subprocess
import pytest

JAVA=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"

def test_saved_response_identity_and_delivery(tmp_path):
    javac,java=shutil.which("javac"),shutil.which("java")
    if not javac or not java:pytest.skip("JDK required")
    runtime=(JAVA/"ControlCognitionRuntime.java").read_text()
    session=(JAVA/"AssistantSession.java").read_text()
    activity=(JAVA/"AssistantActivity.java").read_text()
    identity=runtime[runtime.index("    static boolean retainedConversationRequestMatches("):runtime.index("    void verifyRetainedConversationRequest(")]
    eligibility=session[session.index("    static boolean canRecoverNativeWork("):session.index("    void recoverNativeWork(")]
    recovery=session[session.index("    void recoverNativeWork("):session.index("    private boolean canOperate(")]
    json=tmp_path/"org/json";json.mkdir(parents=True)
    (json/"JSONObject.java").write_text("""
package org.json;
public class JSONObject extends java.util.HashMap<String,Object>{
    public JSONObject put(String k,Object v){super.put(k,v);return this;}
    public Object opt(String k){return get(k);}
    public JSONObject optJSONObject(String k){return get(k) instanceof JSONObject j?j:null;}
    public JSONArray optJSONArray(String k){return get(k) instanceof JSONArray j?j:null;}
    public boolean optBoolean(String k){return Boolean.TRUE.equals(get(k));}
}
""")
    (json/"JSONArray.java").write_text("""
package org.json;
public class JSONArray extends java.util.ArrayList<Object>{
    public JSONArray put(Object value){add(value);return this;}
    public int length(){return size();}
    public Object opt(int i){return i>=0&&i<size()?get(i):null;}
}
""")
    harness=tmp_path/"RetainedResponseHost.java"
    harness.write_text("""
package com.asterion.control;
import org.json.*;
import java.util.*;
class ControlNativeCognition {static final String OPERATION="cognition.interact";}
class AssistantConversation {
    final List<Message> messages=new ArrayList<>();boolean privateView;
    boolean privateWindows(){return privateView;}
    static class Message{
        String role,text,state,nativeTaskId="",sourceId="";Object reviewedSources;
        boolean visual,reviewedEvidence,captureComparison;
        Message(String role,String text,String state){this.role=role;this.text=text;this.state=state;}
    }
}
class RetainedResponseHost{
"""+identity+eligibility+"""
    static void check(boolean value){if(!value)throw new AssertionError();}
    public static void main(String[] args){
        String id="conversation-work:original",c="conversation-a",p="project-b",objective="Crée une application de synthèse.";
        JSONObject req=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("objectiveId",id).put("conversation_id",c).put("project",p).put("text",objective);
        JSONObject task=new JSONObject().put("id",id).put("request",req).put("conversationSources",new JSONArray().put(c));
        check(retainedConversationRequestMatches(task,id,c,p,objective));
        check(!retainedConversationRequestMatches(task,"different task",c,p,objective));
        check(!retainedConversationRequestMatches(task,id,"different conversation",p,objective));
        check(!retainedConversationRequestMatches(task,id,c,"moved project",objective));
        check(!retainedConversationRequestMatches(task,id,c,p,"edited objective"));
        req.put("objectiveId","different task");check(!retainedConversationRequestMatches(task,id,c,p,objective));req.put("objectiveId",id);
        req.put("operation","cognition.engineering.edit");check(!retainedConversationRequestMatches(task,id,c,p,objective));req.put("operation",ControlNativeCognition.OPERATION);
        task.put("conversationSources",new JSONArray());check(!retainedConversationRequestMatches(task,id,c,p,objective));
        task.put("conversationSources",new JSONArray().put(c)).put("deletionPending",true);check(!retainedConversationRequestMatches(task,id,c,p,objective));
        var owner=new AssistantConversation();
        var original=new AssistantConversation.Message("user",objective,"completed");
        var reply=new AssistantConversation.Message("assistant","","interrupted");reply.nativeTaskId=id;
        owner.messages.add(original);owner.messages.add(reply);
        check(canRecoverNativeWork(owner,reply));reply.state="suspended";check(canRecoverNativeWork(owner,reply));
        reply.state="cancelled";check(!canRecoverNativeWork(owner,reply));reply.state="interrupted";
        owner.privateView=true;check(!canRecoverNativeWork(owner,reply));owner.privateView=false;
        reply.reviewedEvidence=true;check(!canRecoverNativeWork(owner,reply));reply.reviewedEvidence=false;
        original.sourceId="retained source";check(!canRecoverNativeWork(owner,reply));original.sourceId="";
        owner.messages.add(new AssistantConversation.Message("user","changed request","completed"));
        check(!canRecoverNativeWork(owner,reply));
        System.out.println("Original retained task, exact multilingual objective and scope admission passed.");
    }
}
""")
    subprocess.run([javac,"-d",str(tmp_path),str(harness),*map(str,json.glob("*.java"))],check=True)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.RetainedResponseHost"],check=True)
    # Verify production callback uses the same objective-bound admission as a fresh response.
    assert recovery.count("verifyRetainedConversationRequest(taskId,owner.id,project,exact)")==2
    assert recovery.index("verifyRetainedConversationRequest(")<recovery.index("awaitConversation(")
    assert 'taskId.equals(result.opt("taskId"))' in recovery
    assert "AssistantNativeVisual.fromResult(result,exact)" in recovery
    assert "AssistantNativePublication.fromResult(result,exact)" in recovery
    assert "ControlCognitivePresentation.wholeProjectProposal(result,exact)" in recovery
    assert "response.nativeWholeProjectProposal=wholeProject;" in recovery
    assert "runtime.converse(" not in recovery and "runtime.submit(" not in recovery
    assert '"Check saved response"' in activity and '"Start new response"' in activity
