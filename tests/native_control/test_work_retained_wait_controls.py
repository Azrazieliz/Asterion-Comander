"""Exact scheduler wait types are reachable through Work owner controls."""
from pathlib import Path
import shutil
import subprocess
import pytest

JAVA=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"

def test_work_owner_controls_match_retained_scheduler_waits(tmp_path):
    javac,java=shutil.which("javac"),shutil.which("java")
    if not javac or not java:pytest.skip("JDK required")
    scheduler=(JAVA/"ControlCognitiveTasks.java").read_text()
    actual=scheduler[scheduler.index("    record OwnerTaskControls("):scheduler.index("    private static boolean uncertainInput(")]
    actual+=scheduler[scheduler.index("    private static boolean resourceSuspension("):scheduler.index("    // A real staged acquisition")]
    actual+=scheduler[scheduler.index("    private static boolean unstartedDependencyWait("):scheduler.index("    private boolean allDependenciesReturned(")]
    actual+=scheduler[scheduler.index("    private static boolean hasNativeCursor("):scheduler.index("    public final class Execution")]
    json=tmp_path/"org/json";json.mkdir(parents=True)
    (json/"JSONObject.java").write_text("""
package org.json;
public class JSONObject extends java.util.HashMap<String,Object>{
    public JSONObject put(String k,Object v){super.put(k,v);return this;}
    public Object opt(String k){return get(k);}
    public String optString(String k){return optString(k,"");}
    public String optString(String k,String fallback){return get(k) instanceof String s?s:fallback;}
    public boolean optBoolean(String k){return optBoolean(k,false);}
    public boolean optBoolean(String k,boolean fallback){return get(k) instanceof Boolean b?b:fallback;}
    public long optLong(String k,long fallback){return get(k) instanceof Number n?n.longValue():fallback;}
    public boolean has(String k){return containsKey(k);}
    public JSONObject optJSONObject(String k){return get(k) instanceof JSONObject j?j:null;}
    public JSONArray optJSONArray(String k){return get(k) instanceof JSONArray j?j:null;}
    public int length(){return size();}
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
    harness=tmp_path/"WorkWaitHost.java"
    harness.write_text("""
package com.asterion.control;
import org.json.*;
import java.util.*;
class WorkWaitHost{
    JSONObject task;Map<String,Object> active=new HashMap<>();
    JSONObject publicTask(JSONObject v){return v;}
    JSONObject requireTask(String id){return task;}
    JSONObject requestControl(String id,String action,OwnerControlReview scope)throws Exception{requireReviewedOwnerControl(id,action,scope);return task;}
    JSONObject resume(String id,OwnerControlReview scope)throws Exception{requireReviewedOwnerControl(id,"resume",scope);return task;}
    static boolean runnableContinuation(JSONObject task){return task.optBoolean("continuationPending")||task.optBoolean("cognitiveContinuationPending");}
"""+actual+"""
    static void expect(JSONObject task,boolean live,String primary,String requested,boolean cancel){
        if(!ownerTaskControls(task,live).equals(new OwnerTaskControls(primary,requested,cancel)))throw new AssertionError(task);
    }
    static void check(boolean value){if(!value)throw new AssertionError();}
    interface Check{void run()throws Exception;}
    static void reject(Check c)throws Exception{try{c.run();throw new AssertionError("Stale reviewed control admitted");}catch(SecurityException expected){}}
    static JSONObject row(String state){return new JSONObject().put("id","task").put("createdAt",9L).put("operation","cognition.program.run").put("status",state);}
    public static void main(String[] args)throws Exception{
        JSONObject cursor=new JSONObject().put("source","exact retained native work");
        JSONObject checkpoint=new JSONObject().put("nativeComputation",new JSONObject().put("checkpoint",cursor));
        JSONObject resource=row("blocked").put("blockKind","resource-admission").put("replaySafe",true).put("objectiveComplete",false).put("checkpoint",checkpoint)
            .put("result",new JSONObject().put("state","suspended").put("objectiveComplete",false).put("blockKind","resource-admission").put("continuationInTaskCheckpoint",true));
        expect(resource,false,"pause","",true);
        resource.put("status","paused").put("reason","owner_pause");expect(resource,false,"resume","",true);
        resource.put("checkpoint",new JSONObject());expect(resource,false,"","",true);
        resource.put("checkpoint",checkpoint).put("deletionPending",true);expect(resource,false,"","",false);resource.remove("deletionPending");
        resource.put("reason","reconciliation_required");expect(resource,false,"","",false);resource.put("reason","owner_pause");
        JSONObject dep=row("blocked").put("reason","dependency_unsatisfied").put("attempts",0).put("objectiveComplete",false)
            .put("dependencies",new JSONArray().put("original-parent")).put("blockedBy","original-parent").put("checkpoint",new JSONObject());
        expect(dep,false,"pause","",true);dep.put("status","paused").put("reason","owner_pause");expect(dep,false,"resume","",true);
        dep.put("attempts",1);expect(dep,false,"","",true);dep.put("attempts",0);
        dep.put("blockedBy","wrong parent");expect(dep,false,"","",true);
        JSONObject pending=row("running").put("requestedControl","pause");
        expect(pending,true,"resume","pause",true);expect(pending,false,"","pause",true);
        pending.put("requestedControl","cancel");expect(pending,true,"","cancel",false);
        expect(row("blocked").put("blockKind","independent-evidence").put("objectiveComplete",false),false,"","",true);
        WorkWaitHost h=new WorkWaitHost();h.task=resource;
        check(h.reviewedOwnerControl("task","resume",9L,"cognition.program.run")==resource);
        reject(()->h.reviewedOwnerControl("task","resume",10L,"cognition.program.run"));
        reject(()->h.reviewedOwnerControl("task","resume",9L,"cognition.other"));
        reject(()->h.reviewedOwnerControl("task","pause",9L,"cognition.program.run"));
        h.task=row("completed");reject(()->h.reviewedOwnerControl("task","cancel",9L,"cognition.program.run"));
        System.out.println("Exact retained resource/dependency owner controls and stale identity rejection passed");
    }
}
""")
    subprocess.run([javac,"-d",str(tmp_path),str(harness),*map(str,json.glob("*.java"))],check=True)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.WorkWaitHost"],check=True)
    activity=(JAVA/"ControlCognitionActivity.java").read_text()
    runtime=(JAVA/"ControlCognitionRuntime.java").read_text()
    assert "ControlCognitiveTasks.ownerTaskControls(task," in activity
    assert "runtime.reviewedTaskAction(id,action,createdAt,operation)" in activity
    assert "tasks.reviewedOwnerControl(id,action,createdAt,operation)" in runtime
    assert 'if(review!=null)requireReviewedOwnerControl(id,control,review);' in scheduler
    assert 'if(review!=null)requireReviewedOwnerControl(id,"resume",review);' in scheduler
    assert "if(resourceSuspension(task)){" in scheduler
