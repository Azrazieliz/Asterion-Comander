"""Exercise actual compact-host learned admission against inert owner/model fixtures.

The native candidate and source store are deliberately inert doubles: only the
production synchronous host checkpoint scope and quantum wrapper execute.
"""
from pathlib import Path
import shutil, subprocess
import pytest


def test_exact_host_native_dialogue_continuation(tmp_path):
    root=Path(__file__).resolve().parents[2]
    java=root/'android/app/src/main/java/com/asterion/control'
    host=(java/'ControlNativeCognition.java').read_text(encoding='utf-8')
    runtime=(java/'ControlCognitionRuntime.java').read_text(encoding='utf-8')
    javac,jvm=shutil.which('javac'),shutil.which('java')
    if not javac or not jvm:pytest.skip('JDK unavailable')
    def region(s,a,b):return s[s.index(a):s.index(b,s.index(a))]
    scope=region(host,'    private record CompactHostCheckpoint','    private static void retainExactCursorReference')
    wrapper=region(runtime,'    private JSONObject executeReviewedDialogueQuantum','    private long sharedDialogueReservation')
    assert 'if(ControlNativeCognition.initialHostInteraction(request))' in runtime
    assert 'ControlNativeCognition.authenticatedHostCheckpoint(request)' in runtime
    assert 'if(projectIntent!=null&&ControlNativeCognition.initialHostInteraction(quantum))' in runtime
    assert 'ordinaryDialogueLeases' not in runtime
    assert 'execution.checkpoint(envelope);execution.checkCancelled();return report;' in host
    assert 'previousNativeResult=resume==null?null:resume.result()' in host
    assert 'if(!initial||selected.get()!=null)throw unavailable;' in wrapper
    json=tmp_path/'org/json';json.mkdir(parents=True)
    (json/'JSONObject.java').write_text('''package org.json;
import java.util.*;import java.util.concurrent.*;
public class JSONObject extends LinkedHashMap<String,Object>{
 static final ConcurrentHashMap<String,JSONObject> encoded=new ConcurrentHashMap<>();
 public JSONObject(){} public JSONObject(String text){JSONObject prior=encoded.get(text);if(prior==null)throw new IllegalArgumentException();putAll(prior);}
 public JSONObject put(String k,Object v){super.put(k,v);return this;}
 public Object opt(String k){return get(k);} public boolean has(String k){return containsKey(k);}
 public JSONObject optJSONObject(String k){return get(k) instanceof JSONObject j?j:null;}
 public JSONObject getJSONObject(String k){return (JSONObject)get(k);} public String optString(String k){return get(k) instanceof String s?s:"";} public String getString(String k){return (String)get(k);}
 public long optLong(String k){return get(k) instanceof Number n?n.longValue():0;}
 public Iterator<String> keys(){return keySet().iterator();}
 @Override public String toString(){String id=UUID.randomUUID().toString();encoded.put(id,this);return id;}
}''',encoding='utf-8')
    (json/'JSONArray.java').write_text('''package org.json;public class JSONArray extends java.util.ArrayList<Object>{public JSONArray put(Object value){add(value);return this;}}''',encoding='utf-8')
    source=tmp_path/'Host.java'
    source.write_text('''package com.asterion.control;
import org.json.*;import java.util.*;import java.util.concurrent.atomic.*;import java.util.concurrent.locks.*;
class ControlNativeCognition{
 static final String SCHEMA="host";interface Kernel{JSONObject call(JSONObject request)throws Exception;}
 static JSONObject rehydrateSharedCheckpointResult(JSONObject q){return q;}
'''+scope+'''
 static JSONObject call(JSONObject state,JSONObject request,Kernel kernel)throws Exception{return callWithExactCursorCache(state,request,kernel);}
}
class ControlCognitiveTasks{static class Execution{void checkCancelled()throws InterruptedException{}}}
class ControlCognitionRuntime{
 final ReentrantLock dialogueModelQuantum=new ReentrantLock(true);
 final ThreadLocal<ControlCognitiveTasks.Execution> currentExecution=new ThreadLocal<>();
 final ThreadLocal<java.util.function.BooleanSupplier> conversationalCancellation=new ThreadLocal<>();
 JSONObject candidate;String resident="";int selections=0,steps=0,reopens=0;boolean insufficient;
 JSONObject currentOrdinaryDialogueModel(String project,String conversation){selections++;return candidate;}
 boolean reopenExactSharedDialogue(JSONObject selected,String project,String conversation,long memory)throws Exception{
    reopens++;if(insufficient)throw new ControlNativeCognition.DialogueResourcePause(selected.getString("checkpointSha256"),memory+1);resident=selected.getString("checkpointSha256");return true;}
 JSONObject cognitiveQuantum(JSONObject q){steps++;return q;}
 void checkedSharedDialogueSelection(JSONObject selected,String p,String c){if(!resident.equals(selected.opt("checkpointSha256")))throw new SecurityException("wrong exact live model");}
 static void retainSharedDialoguePin(JSONArray pins,JSONObject row){pins.put(row);}
'''+wrapper+'''
 JSONObject step(JSONObject q,boolean allow,AtomicReference<JSONObject> selected)throws Exception{return executeReviewedDialogueQuantum(q,"Project","Conversation",allow,selected,null);}
}
public class Host{
 static final String A="a".repeat(64),B="b".repeat(64),D="d".repeat(64),TOKEN="f".repeat(64);
 static JSONObject model(String p){return new JSONObject().put("checkpointSha256",p).put("actualReviewedDialogueTaskId",p+"task").put("actualReviewedDialogueResultDigest",p);}
 static JSONObject request(){return new JSONObject().put("operation","cognition.interact").put("requestId","r").put("objectiveId","o").put("sourceId","s").put("text","Original objective").put("grant",new JSONObject().put("memoryBytes",1024));}
 static JSONObject checkpoint(JSONObject learned){JSONObject value=new JSONObject();if(learned!=null)value.put("learnedDialogue",learned);return new JSONObject().put("digest",D).put("value",value);}
 static JSONObject cache(){return new JSONObject().put("localCursorReference",new JSONObject().put("schema","asterion.control.host-local-interaction-reference/1").put("requestId","r").put("objectiveId","o").put("sourceId","s").put("checkpointDigest",D).put("token",TOKEN).put("durableCheckpointRemainsAuthoritative",true));}
 static void check(boolean yes){if(!yes)throw new AssertionError();}
 public static void main(String[] args)throws Exception{
    var runtime=new ControlCognitionRuntime();var selected=new AtomicReference<JSONObject>();runtime.candidate=model(A);
    JSONObject first=runtime.step(request(),true,selected);
    check(first.getJSONObject("nativeConversationModel").getString("checkpointSha256").equals(A)&&runtime.selections==1&&runtime.steps==1);
    // Another project now offers/resides B. The compact wire must resume A,
    // not choose B or submit any newly bound input field.
    runtime.candidate=model(B);runtime.resident=B;selected.set(null);
    JSONObject original=request().put("checkpoint",checkpoint(model(A)));JSONObject state=cache();
    JSONObject compact=ControlNativeCognition.call(state,original,q->{
       check(!q.has("checkpoint")&&q.has("checkpointReference")&&!ControlNativeCognition.initialHostInteraction(q));
       check(ControlNativeCognition.authenticatedHostCheckpoint(q)==original.getJSONObject("checkpoint"));
       return runtime.step(q,true,selected);
    });
    check(compact.has("checkpointReference")&&!compact.has("nativeConversationModel")&&runtime.resident.equals(A)&&runtime.selections==1&&runtime.steps==2);
    try{ControlNativeCognition.authenticatedHostCheckpoint(compact);throw new AssertionError("expired host scope reopened");}catch(SecurityException expected){}
    try{ControlNativeCognition.call(cache(),original,q->{q.put("objectiveId","changed");return runtime.step(q,true,selected);});throw new AssertionError("changed compact objective");}catch(SecurityException expected){}
    // Actual native cache miss permits exact full cursor replay once, still A.
    var count=new AtomicInteger();ControlNativeCognition.call(cache(),original,q->{if(count.incrementAndGet()==1)throw new IllegalStateException("E_CURSOR_CACHE_MISS: exact volatile cursor absent");check(q.has("checkpoint")&&!ControlNativeCognition.initialHostInteraction(q));return runtime.step(q,true,selected);});check(count.get()==2&&runtime.selections==1);
    // A resumed turn that had no learner cannot acquire one mid-turn.
    selected.set(model(B));int before=runtime.reopens;runtime.step(request().put("checkpoint",checkpoint(null)),true,selected);check(selected.get()==null&&runtime.reopens==before&&runtime.selections==1);
    // Exact prior learner required; no reselect, no new native step on memory refusal.
    runtime.insufficient=true;int steps=runtime.steps;
    try{ControlNativeCognition.call(cache(),original,q->runtime.step(q,true,selected));throw new AssertionError("stale candidate executed");}
    catch(ControlNativeCognition.DialogueResourcePause refused){check(refused.modelPin.equals(A)&&refused.minimumMemoryBytes==1025&&runtime.steps==steps);JSONObject stopped=refused.stopped(original.getJSONObject("checkpoint"),true);check(Boolean.FALSE.equals(stopped.opt("objectiveComplete"))&&Boolean.TRUE.equals(stopped.opt("actualHostResourceStopOnly"))&&"resource-admission".equals(stopped.opt("blockKind")));}
    runtime.insufficient=false;
    try{runtime.step(original,false,selected);throw new AssertionError("revoked model admitted");}catch(InterruptedException expected){check(runtime.steps==steps);}
    selected.set(model(B));try{runtime.step(original,true,selected);throw new AssertionError("different retained model admitted");}catch(SecurityException expected){check(runtime.steps==steps);}
    System.out.println("Actual host compact/full source identity, original learned pin, exact cache-miss fallback, no mid-turn acquisition, resource stop and revocation passed");
 }
}
''',encoding='utf-8')
    subprocess.run([javac,'-source','17','-target','17','-d',str(tmp_path),str(json/'JSONObject.java'),str(json/'JSONArray.java'),str(source)],check=True)
    subprocess.run([jvm,'-cp',str(tmp_path),'com.asterion.control.Host'],check=True)
