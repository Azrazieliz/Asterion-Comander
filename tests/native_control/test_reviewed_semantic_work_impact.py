"""Actual source-bound Work reassessment review and Attention projection."""
from pathlib import Path
import shutil
import subprocess
import pytest


def test_exact_work_correction_review(tmp_path):
    root=Path(__file__).resolve().parents[2]
    source=root/'android/app/src/main/java/com/asterion/control'
    activity=(source/'ControlCognitionActivity.java').read_text()
    assert 'index(row,status,ControlSemanticTaskImpact.requiresReview(task),projectOf(task))' in activity
    assert 'if(reassessment)membership|=Filter.ATTENTION.mask;' in activity
    assert 'ControlSemanticTaskImpact.review(runtime.snapshot(),taskId,marker)' in activity
    assert 'withSemanticReview(marker,review.getString("reviewDigest"))' in activity
    assert 'ControlAssistantPreferences.watchOwnerSettings(this,semanticReviewPreference)' in activity
    assert 'runtime.reviewedSharedWorkResult(taskId,selectedResult)' in activity
    assert 'rows.display(filter,scope,tasksVisible' in activity
    assert 'rows.nextLimit(filter,scope,shown)' in activity
    assert 'workProjectScope=selectedProject.apply(p);workFilter=choices[f];' in activity
    assert 'Project · "+origin' in activity
    javac,java=shutil.which('javac'),shutil.which('java')
    if not javac or not java:pytest.skip('JDK unavailable')
    json=tmp_path/'org/json';json.mkdir(parents=True)
    (json/'JSONObject.java').write_text('''package org.json;
import java.util.*;
public class JSONObject extends TreeMap<String,Object>{
 public JSONObject put(String k,Object v){super.put(k,v);return this;}
 public Object opt(String k){return get(k);} public boolean has(String k){return containsKey(k);}public boolean isNull(String k){return get(k)==null;}
 public String optString(String k){return optString(k,"");} public String optString(String k,String d){return get(k) instanceof String s?s:d;}
 public String getString(String k){return (String)get(k);} public JSONObject optJSONObject(String k){return get(k) instanceof JSONObject j?j:null;}
 public JSONArray optJSONArray(String k){return get(k) instanceof JSONArray j?j:null;}public JSONObject getJSONObject(String k){return (JSONObject)get(k);}public JSONArray getJSONArray(String k){return (JSONArray)get(k);}
 public long optLong(String k){return optLong(k,0);}public long optLong(String k,long d){return get(k) instanceof Number n?n.longValue():d;}
 public long getLong(String k){return ((Number)get(k)).longValue();}public int getInt(String k){return ((Number)get(k)).intValue();}
 public boolean optBoolean(String k,boolean d){return get(k) instanceof Boolean b?b:d;} public boolean getBoolean(String k){return (Boolean)get(k);}
 public Iterator<String> keys(){return keySet().iterator();}
}
''')
    (json/'JSONArray.java').write_text('''package org.json;import java.util.*;
public class JSONArray extends ArrayList<Object>{public JSONArray put(Object v){add(v);return this;}public int length(){return size();}public Object opt(int i){return i>=0&&i<size()?get(i):null;}public JSONObject optJSONObject(int i){return opt(i) instanceof JSONObject j?j:null;}public JSONObject getJSONObject(int i){return (JSONObject)get(i);}public int optInt(int i,int d){return opt(i) instanceof Number n?n.intValue():d;}}
''')
    host=tmp_path/'Host.java'
    region=activity[activity.index('    static final class WorkRows {'):activity.index('    /** Snapshot-local adjacency,')]
    host.write_text('''package com.asterion.control;
import java.util.*;import org.json.*;
class ControlReviewedEvidence{static String sha(String v)throws Exception{return HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(v.getBytes(java.nio.charset.StandardCharsets.UTF_8)));}}
class ControlCognitiveTasks{static String requestSha256(JSONObject o)throws Exception{return ControlReviewedEvidence.sha(o.toString());}}
class ControlNativeCognition{static final String SCHEMA="native",OPERATION="native.interact";static String sourceIdentity(JSONObject r){throw new UnsupportedOperationException();}}
class NexusLibraryProtocol{static boolean sha(String p){return p!=null&&p.matches("[a-f0-9]{64}");}}
class ElysiumInitiative{static boolean visible(JSONObject t){return t!=null&&!t.optBoolean("withheld",false)&&!t.optBoolean("deletionPending",false);}}
class ControlCognitionActivity{
 static boolean terminal(String status){return java.util.Set.of("completed","succeeded","failed","cancelled","canceled").contains(status);}
 static class WorkLinks{void locate(int row,JSONObject t){}static boolean published(JSONObject t){return ElysiumInitiative.visible(t);}}
''' + region + '''
}
class Host{
 public static void main(String[] args)throws Exception{
   ControlSemanticTaskImpactTest.main(args);
   var rows=new ControlCognitionActivity.WorkRows(4);rows.index(0,"completed",true);rows.index(1,"running",true);rows.index(2,"completed",false);rows.index(3,"blocked",false);
   var f=ControlCognitionActivity.WorkRows.Filter.ATTENTION;List<Integer> found=new ArrayList<>();rows.display(f,40,found::add);
   if(!found.equals(List.of(1,3,0))||rows.count(f)!=3||rows.count(ControlCognitionActivity.WorkRows.Filter.HISTORY)!=2||rows.count(ControlCognitionActivity.WorkRows.Filter.ACTIVE)!=1)throw new AssertionError("Changed Work missing or original status lost");
   var scoped=new ControlCognitionActivity.WorkRows(10);
   scoped.visit(0,"completed",new JSONObject().put("request",new JSONObject().put("project","Alpha")));
   scoped.visit(1,"running",new JSONObject().put("request",new JSONObject().put("project","Alpha")));
   scoped.visit(2,"running",new JSONObject().put("request",new JSONObject().put("project","Alpha")));
   scoped.visit(3,"running",new JSONObject().put("request",new JSONObject().put("project","Alpha Plus")));
   scoped.visit(4,"failed",new JSONObject().put("request",new JSONObject().put("project","Alpha")));
   scoped.visit(5,"queued",new JSONObject().put("request",new JSONObject()));
   scoped.visit(6,"completed",new JSONObject().put("withheld",true).put("request",new JSONObject().put("project","Private withheld")));
   scoped.visit(7,"completed",new JSONObject().put("request",new JSONObject().put("project","*")));
   scoped.visit(8,"queued",new JSONObject().put("request",new JSONObject().put("project","alpha")));
   scoped.visit(9,"completed",new JSONObject().put("project","Alpha")); // no original request: unscoped
   var all=ControlCognitionActivity.WorkRows.Filter.ALL;
   if(!scoped.projects().equals(List.of("Alpha","Alpha Plus","General","alpha"))||scoped.count(all)!=9||scoped.count(all,"Alpha")!=4||scoped.count(all,"General")!=1||scoped.count(all,"Private withheld")!=0||scoped.count(all,"*")!=0||scoped.count(all,"alpha")!=1)throw new AssertionError("Original published project identity/count");
   var projectRows=new ArrayList<Integer>();scoped.display(all,"Alpha",1,projectRows::add);
   if(!projectRows.equals(List.of(2,1))||scoped.nextLimit(all,"Alpha",2)!=4)throw new AssertionError("Scope-specific active pin and page limit");
   projectRows.clear();scoped.display(all,"Alpha",4,projectRows::add);if(!projectRows.equals(List.of(2,1,4,0)))throw new AssertionError("Scoped Work ordering");
   projectRows.clear();scoped.display(f,"Alpha",40,projectRows::add);if(!projectRows.equals(List.of(4)))throw new AssertionError("Scoped Work status overlap");
   projectRows.clear();scoped.display(all,"Alpha Plus",40,projectRows::add);if(!projectRows.equals(List.of(3)))throw new AssertionError("No fuzzy project matches");
   projectRows.clear();scoped.display(all,40,projectRows::add);if(!projectRows.containsAll(List.of(7,9))||projectRows.contains(6))throw new AssertionError("All Work retains unscoped but not withheld rows");
 }
}
''')
    subprocess.run([javac,'-source','17','-target','17','-d',str(tmp_path),str(host),str(json/'JSONObject.java'),str(json/'JSONArray.java'),str(source/'ControlSemanticTaskImpact.java'),str(source/'ControlTaskIdentity.java'),str(root/'tests/native_control/ControlSemanticTaskImpactTest.java')],check=True)
    subprocess.run([java,'-cp',str(tmp_path),'com.asterion.control.Host'],check=True)
