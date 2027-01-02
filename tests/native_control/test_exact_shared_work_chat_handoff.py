"""Owner-selected settled Work result follows the original conversation; no replay."""
from pathlib import Path
import shutil, subprocess
import pytest
JAVA=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"

def test_exact_shared_work_chat_handoff(tmp_path):
    javac,java=shutil.which("javac"),shutil.which("java")
    if not javac or not java:pytest.skip("JDK required")
    js=tmp_path/"org/json";js.mkdir(parents=True)
    (js/"JSONObject.java").write_text('''package org.json;
public class JSONObject extends java.util.HashMap<String,Object>{
 public JSONObject put(String k,Object v){super.put(k,v);return this;}
 public Object opt(String k){return get(k);}
 public String optString(String k,String d){return get(k) instanceof String s?s:d;}
 public String optString(String k){return optString(k,"");}
 public boolean optBoolean(String k){return Boolean.TRUE.equals(get(k));}
 public JSONObject optJSONObject(String k){return get(k) instanceof JSONObject j?j:null;}
 public JSONObject getJSONObject(String k){return (JSONObject)get(k);}
 public String getString(String k){return (String)get(k);}
 public JSONArray optJSONArray(String k){return get(k) instanceof JSONArray j?j:null;}
}''')
    (js/"JSONArray.java").write_text('''package org.json;
public class JSONArray extends java.util.ArrayList<Object>{
 public JSONArray put(Object value){add(value);return this;}
 public int length(){return size();}
 public String optString(int i){return get(i) instanceof String s?s:"";}
}''')
    runtime=(JAVA/"ControlCognitionRuntime.java").read_text()
    entry=runtime[runtime.index("    record SharedWorkAttachment("):runtime.index("    record AutomaticWorkSource(")]
    scope=runtime[runtime.index("    record WorkConversationScope("):runtime.index("    /** Reattach only to the same original ordinary request.")]
    host=tmp_path/"WorkChatHandoffHost.java"
    host.write_text('''package com.asterion.control;
import org.json.*;import java.util.*;
class NexusLibraryProtocol{static boolean sha(String s){return s!=null&&s.matches("[0-9a-f]{64}");}}
// Inert scheduler and existing evidence eligibility doubles; only the
// production navigation boundary and attachment merger are under test here.
class ControlCognitiveTasks{
 JSONObject row;boolean live=true,withdrawOnCheck;
 JSONObject task(String id){return row;}
 boolean reviewedResultCurrent(String id,String digest,String project,String conversation){
   boolean pass=live&&id.equals(row.opt("id"))&&digest.equals(row.opt("digest"))&&project.equals(row.getJSONObject("request").opt("project"))&&conversation.equals(row.getJSONObject("request").opt("conversation_id"));
   if(withdrawOnCheck)row.put("deletionPending",true);return pass;
 }
}
class ControlWorkEvidence{
 static JSONObject selection(JSONObject row,String project,String conversation){return row.optBoolean("reviewable")?new JSONObject().put("taskId",row.opt("id")).put("resultDigest",row.opt("digest")).put("name","Exact result"):null;}
}
class WorkChatHandoffHost{
 ControlCognitiveTasks tasks=new ControlCognitiveTasks();
'''+scope+entry+'''
 static void check(boolean b){if(!b)throw new AssertionError();}
 static void rejects(Runnable r){boolean b=false;try{r.run();}catch(RuntimeException e){b=true;}check(b);}
 SharedWorkAttachment get(String id,String pin){try{return reviewedSharedWorkResult(id,pin);}catch(Exception e){throw new IllegalStateException(e);}}
 public static void main(String[] args)throws Exception{
   String id="work:actual",pin="a".repeat(64),other="b".repeat(64),project="Project A",conversation="11111111-1111-1111-1111-111111111111";
   WorkChatHandoffHost h=new WorkChatHandoffHost();
   JSONObject request=new JSONObject().put("project",project).put("conversation_id",conversation);
   h.tasks.row=new JSONObject().put("id",id).put("digest",pin).put("reviewable",true).put("request",request).put("conversationSources",new JSONArray().put(conversation));
   SharedWorkAttachment exact=h.get(id,pin);check(exact.scope().project().equals(project)&&exact.scope().conversation().equals(conversation)&&exact.ref().resultDigest().equals(pin));
   rejects(()->h.get(id,other));rejects(()->h.get("wrong-task",pin));rejects(()->h.get(id,"invalid"));
   h.tasks.live=false;rejects(()->h.get(id,pin));h.tasks.live=true;
   h.tasks.row.put("reviewable",false);rejects(()->h.get(id,pin));h.tasks.row.put("reviewable",true);
   h.tasks.withdrawOnCheck=true;rejects(()->h.get(id,pin));h.tasks.withdrawOnCheck=false;h.tasks.row.put("deletionPending",false);
   h.tasks.row.put("conversationSources",new JSONArray());rejects(()->h.get(id,pin));h.tasks.row.put("conversationSources",new JSONArray().put(conversation));
   String file="22222222-2222-2222-2222-222222222222",capture="33333333-3333-3333-3333-333333333333";
   var prior=new AssistantProjectSelection(project,List.of(new AssistantProjectSelection.Ref(file,"original",other,7)),List.of(new AssistantProjectSelection.RepositoryRef("repo", "indexed",other)),List.of(new AssistantProjectSelection.WorkRef("prior", "prior",other,pin)),List.of(new AssistantProjectSelection.Ref(capture,"record",other,8)));
   var added=new AssistantProjectSelection(project,List.of(),List.of(),List.of(exact.ref()));var combined=AssistantProjectSelection.combine(prior,added);
   check(combined.refs.equals(prior.refs)&&combined.captures.equals(prior.captures)&&combined.repositories.equals(prior.repositories)&&combined.work.size()==2&&combined.work.containsAll(prior.work)&&combined.work.contains(exact.ref()));
   check(AssistantProjectSelection.combine(combined,added).work.size()==2);
   rejects(()->AssistantProjectSelection.combine(combined,new AssistantProjectSelection(project,List.of(),List.of(),List.of(new AssistantProjectSelection.WorkRef(id,"changed",other)))));
   rejects(()->AssistantProjectSelection.combine(combined,new AssistantProjectSelection("Other",List.of(),List.of(),List.of(exact.ref()))));
   System.out.println("Exact Work receipt scope, rejected stale/withdrawn/unreviewable identity, preserved draft attachments and conflict rejection passed");
 }
}''')
    subprocess.run([javac,"-d",str(tmp_path),str(host),str(JAVA/"AssistantProjectSelection.java"),str(JAVA/"ControlTaskIdentity.java"),*map(str,js.glob("*.java"))],check=True)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.WorkChatHandoffHost"],check=True)
    ui=(JAVA/"AssistantActivity.java").read_text();flow=ui[ui.index("    private void openSharedWorkConversation("):ui.index("    private void addLandingCharacter()")]
    assert 'setPositiveButton("Attach result"' in flow and 'AssistantProjectSelection.combine(prior,' in flow
    assert 'sharedWorkCurrent(review)' in flow and 'savedReviewedContinuation=priorContinuation' in flow
    assert 'send(' not in flow and 'submit(' not in flow and 'owner.replaceDraft(' not in flow
    work=(JAVA/"ControlCognitionActivity.java").read_text()
    assert '"Discuss result in Chat"' in work and 'runtime.reviewedSharedWorkResult(id,exactPin)' in work
