"""Read-only exact bundle drill-down uses retained scheduler rows, not lanes fabricated by the view."""
from pathlib import Path
import shutil,subprocess
import pytest
JAVA=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"

def test_exact_retained_parallel_bundle_view(tmp_path):
    javac,java=shutil.which("javac"),shutil.which("java")
    if not javac or not java:pytest.skip("JDK required")
    js=tmp_path/"org/json";js.mkdir(parents=True)
    (js/"JSONObject.java").write_text('''package org.json;
public class JSONObject extends java.util.HashMap<String,Object>{
 public JSONObject put(String k,Object v){super.put(k,v);return this;}
 public Object opt(String k){return get(k);}
 public String optString(String k){return get(k) instanceof String s?s:"";}
 public String getString(String k){return (String)get(k);}
 public JSONObject getJSONObject(String k){return (JSONObject)get(k);}
 public JSONObject optJSONObject(String k){return get(k) instanceof JSONObject j?j:null;}
 public JSONArray optJSONArray(String k){return get(k) instanceof JSONArray j?j:null;}
 public boolean has(String k){return containsKey(k);}
}''')
    (js/"JSONArray.java").write_text('''package org.json;
 public class JSONArray extends java.util.ArrayList<Object>{
 public JSONArray put(Object value){add(value);return this;}
 public int length(){return size();}
 public JSONObject optJSONObject(int i){return get(i) instanceof JSONObject j?j:null;}
}''')
    visible=(JAVA/"ElysiumInitiative.java").read_text();visible=visible[visible.index("    static boolean visible("):visible.index("    private static boolean settled(")]
    h=tmp_path/"BundleViewHost.java";h.write_text('''package com.asterion.control;
import java.util.*;import java.nio.charset.StandardCharsets;import org.json.*;
class ElysiumInitiative{'''+visible+'''}
class NexusLibraryProtocol{static boolean sha(String p){return p!=null&&p.matches("[0-9a-f]{64}");}static String hash(byte[] b)throws Exception{return HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(b));}}
class BundleViewHost{
 static final String P="Project scope", B="a".repeat(64), O="One exact reviewed compound objective";
 static JSONObject row(String p,String b,String lane,String source,String status,boolean active)throws Exception{
   return new JSONObject().put("id","parallel-work:"+NexusLibraryProtocol.hash((b+"\\n"+lane).getBytes(StandardCharsets.UTF_8))).put("status",status).put("workerActive",active)
     .put("request",new JSONObject().put("project",p).put("parallelBundleDigest",b).put("parallelBundleOwnerAdmitted",true).put("parallelOriginalObjective",O).put("parallelLaneId",lane).put("parallelSourceSnapshotDigest",source));
 }
 static void check(boolean b){if(!b)throw new AssertionError();}
 public static void main(String[] args)throws Exception{
   var scope=ControlParallelBundleView.Scope.of(P,B);String a="1".repeat(64),b="2".repeat(64);
   JSONObject done=row(P,B,"L1",a,"completed",false),live=row(P,B,"L2",b,"running",true),pending=row(P,B,"L3",a,"queued",false),other=row("Different","f".repeat(64),"L4",a,"running",true),hidden=row(P,B,"L5",a,"running",true).put("deletionPending",true);
   JSONArray tasks=new JSONArray().put(done).put(live).put(pending).put(other).put(hidden);
   var v=ControlParallelBundleView.project(tasks,scope);check(v.rows().equals(List.of(1,2,0))&&v.active()==1&&v.settled()==1&&!v.actualOverlap()&&!v.retainedOverlap()&&v.objective().equals(O));
   pending.put("workerActive",true).put("status","running");v=ControlParallelBundleView.project(tasks,scope);check(v.active()==2&&v.actualOverlap());
   pending.getJSONObject("request").put("parallelSourceSnapshotDigest",b);v=ControlParallelBundleView.project(tasks,scope);check(v.active()==2&&!v.actualOverlap());
   done.put("actualParallelWorkerObservations",new JSONArray().put(new JSONObject()));check(ControlParallelBundleView.project(tasks,scope).retainedOverlap());
   hidden.put("id",live.opt("id"));check(ControlParallelBundleView.project(tasks,scope)==null);hidden.put("id","withdrawn");
   live.getJSONObject("request").put("parallelOriginalObjective","changed");check(ControlParallelBundleView.project(tasks,scope)==null);live.getJSONObject("request").put("parallelOriginalObjective",O);
   live.put("id","wrong");check(ControlParallelBundleView.project(tasks,scope)==null);
   check(ControlParallelBundleView.Scope.of("*",B)==null&&ControlParallelBundleView.Scope.of(P,"bad") == null);
   System.out.println("Exact bundle identity, current source scope, unique visible lane mapping and live/retained overlap passed");
 }
}''')
    subprocess.run([javac,"-d",str(tmp_path),str(h),str(JAVA/"ControlParallelBundleView.java"),*map(str,js.glob("*.java"))],check=True)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.BundleViewHost"],check=True)
    activity=(JAVA/"ControlCognitionActivity.java").read_text();flow=activity[activity.index('    private void openReviewedBundle('):activity.index('    private void renderFocusedWorker(')]
    assert 'ControlParallelBundleView.project(tasks,selected)' in flow and 'renderTask(index,tasks.optJSONObject(index))' in flow
    assert 'taskAction(' not in flow and 'submit(' not in flow
    assert '"Open all lanes of this objective"' in activity
    panel=(JAVA/"ControlParallelObjectivePanel.java").read_text()
    assert 'openBundle.accept(project,digest)' in panel and 'submitParallelReviewedObjective(' in panel
