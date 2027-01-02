"""Actual scoped native reflection selection with a mocked native adapter,
exact source lineage and one-shot owner review. No native intelligence or
device perception/initiative qualification."""
from pathlib import Path
import os,shutil,subprocess,tempfile,unittest
SRC=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"

class ScopedReflection(unittest.TestCase):
    def test_scoped_actual_selector_and_review_ticket(self):
        home=os.environ.get("ASTERION_JAVA_HOME") or os.environ.get("JAVA_HOME")
        javac=str(Path(home)/"bin/javac") if home else shutil.which("javac")
        java=str(Path(home)/"bin/java") if home else shutil.which("java")
        if not javac or not java:self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as output:
            dest=Path(output)
            files={
            "SystemClock.java":"""package android.os; public class SystemClock{public static long now=0;public static long elapsedRealtime(){return now;}}""",
            "JSONObject.java":"""package org.json;import java.util.*;public class JSONObject{
                public static final Object NULL=new Object();private final Map<String,Object> fields=new TreeMap<>();
                public JSONObject put(String k,Object v){fields.put(k,v);return this;}public Object opt(String k){return fields.get(k);} public Object get(String k){return fields.get(k);}
                public boolean has(String k){return fields.containsKey(k);}public String optString(String k){return optString(k,"");}public String optString(String k,String d){return opt(k) instanceof String s?s:d;}
                public String getString(String k){return (String)fields.get(k);}public boolean optBoolean(String k,boolean d){return opt(k) instanceof Boolean b?b:d;}
                public long optLong(String k,long d){return opt(k) instanceof Number n?n.longValue():d;}public long optLong(String k){return optLong(k,0);}public long getLong(String k){return ((Number)fields.get(k)).longValue();}
                public JSONObject getJSONObject(String k){return (JSONObject)fields.get(k);}public JSONObject optJSONObject(String k){return opt(k) instanceof JSONObject j?j:null;}
                public JSONArray getJSONArray(String k){return (JSONArray)fields.get(k);}public JSONArray optJSONArray(String k){return opt(k) instanceof JSONArray j?j:null;}
                public Iterator<String> keys(){return fields.keySet().iterator();}public String toString(){return fields.toString();}
            }""",
            "JSONArray.java":"""package org.json;import java.util.*;public class JSONArray{
                private final List<Object> rows=new ArrayList<>();public JSONArray(){} public JSONArray(Collection<?> r){rows.addAll(r);}
                public JSONArray put(Object v){rows.add(v);return this;}public int length(){return rows.size();}
                public JSONObject getJSONObject(int i){return (JSONObject)rows.get(i);}public JSONObject optJSONObject(int i){return i>=0&&i<rows.size()&&rows.get(i) instanceof JSONObject j?j:null;}
                public String getString(int i){return (String)rows.get(i);}public String toString(){return rows.toString();}
            }""",
            "Host.java":"""package com.asterion.control;import org.json.*;import java.util.concurrent.atomic.AtomicBoolean;
                final class AssistantConversation{String project="p",id="c";boolean privateMode;boolean privateWindows(){return privateMode;}}
                final class AssistantSession{static final AssistantSession INSTANCE=new AssistantSession();AssistantConversation conversation=new AssistantConversation();boolean deletingConversation(){return false;}}
                final class ElysiumInitiative{static boolean visible(JSONObject row){return row!=null&&!Boolean.TRUE.equals(row.opt("deleted"));}static String project(JSONObject task){return task.getJSONObject("request").getString("project");}}
                final class ControlCognitiveTasks{static String requestSha256(JSONObject j)throws Exception{return java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(j.toString().getBytes()));}}
                public class Host{
                    static void require(boolean v){if(!v)throw new AssertionError();}
                    static JSONObject src(String p,String c){return new JSONObject().put("project",p).put("scope","conversation:"+c).put("conversation_id",c);}
                    static JSONObject record(String id,String p,String c,String source){return new JSONObject().put("id",id).put("project",p).put("scope","conversation:"+c).put("category","world").put("subject","subject").put("predicate","relation").put("epistemic","observed").put("value",id).put("created_ms",1L).put("supports",new JSONArray().put(new JSONObject().put("source_ids",new JSONArray().put(source))));}
                    static JSONObject task(String id,String p,String c){return new JSONObject().put("id",id).put("status","running").put("objective","goal").put("request",new JSONObject().put("project",p).put("conversation_id",c));}
                    public static void main(String[] args)throws Exception{
                        JSONObject records=new JSONObject().put("r1",record("r1","p","c","s")).put("r2",record("r2","p","c","s")).put("private",record("private","p","other","hidden")).put("otherproject",record("otherproject","q","c","other"));
                        JSONObject snapshot=new JSONObject().put("records",records).put("sources",new JSONObject().put("s",src("p","c")).put("hidden",src("p","other")).put("other",src("q","c"))).put("tasks",new JSONArray().put(task("goal","p","c")).put(task("hiddenGoal","p","other")));
                        var scope=ElysiumContextReflection.Scope.capture();
                        ElysiumContextReflection.Proposal proposal=ElysiumContextReflection.select(snapshot,new JSONArray(),false,request->{
                            JSONArray witnesses=request.getJSONArray("records"),goals=request.getJSONArray("goals");require(witnesses.length()==2&&goals.length()==1&&"goal".equals(goals.getJSONObject(0).getString("id")));
                            for(int i=0;i<witnesses.length();i++)require("conversation:c".equals(witnesses.getJSONObject(i).getString("scope")));
                            return new JSONObject().put("schema","asterion.control.shared-presence-reflection/1").put("externalEffectsAuthorized",false).put("sourceFactsChanged",false).put("proposal",new JSONObject().put("pairPin","exact").put("reviewOnly",true).put("question","Review this relation?").put("witnesses",witnesses).put("linkedGoal",goals.getJSONObject(0)));
                        },scope);
                        require(proposal!=null&&proposal.scopedCurrent(snapshot,scope));
                        require(proposal.evidence(snapshot).getJSONArray("records").length()==2);
                        AtomicBoolean owner=new AtomicBoolean(true);
                        var pending=ElysiumReflectionHandoff.open(proposal,scope,owner::get);require(pending!=null&&pending.exact(snapshot)==null);
                        require(ElysiumReflectionHandoff.claim(pending.id)==pending&&ElysiumReflectionHandoff.claim(pending.id)==null&&pending.exact(snapshot)==proposal);
                        require(pending.reviewed(proposal,snapshot)&&!pending.reviewed(proposal,snapshot));
                        pending=ElysiumReflectionHandoff.open(proposal,scope,owner::get);require(ElysiumReflectionHandoff.claim(pending.id)==pending);
                        records.getJSONObject("r1").put("value","changed");require(pending.exact(snapshot)==null&&!pending.reviewed(proposal,snapshot));pending.cancel();
                        records.getJSONObject("r1").put("value","r1");
                        pending=ElysiumReflectionHandoff.open(proposal,scope,owner::get);require(ElysiumReflectionHandoff.claim(pending.id)==pending);
                        AssistantSession.INSTANCE.conversation.id="other";require(!pending.current()&&pending.exact(snapshot)==null);pending.cancel();
                        AssistantSession.INSTANCE.conversation.id="c";
                        pending=ElysiumReflectionHandoff.open(proposal,scope,owner::get);owner.set(false);require(ElysiumReflectionHandoff.claim(pending.id)==null);
                    }
                }"""
            }
            for name,text in files.items():(dest/name).write_text(text)
            subprocess.run([javac,"-d",output,*[str(dest/name) for name in files],str(SRC/"ElysiumContextReflection.java"),str(SRC/"ElysiumReflectionHandoff.java")],check=True,timeout=30)
            subprocess.run([java,"-cp",output,"com.asterion.control.Host"],check=True,timeout=30)
    def test_generic_overlay_handoff_and_exact_secure_review(self):
        overlay=(SRC/"ElysiumOverlayService.java").read_text()
        self.assertIn("ElysiumContextReflection.select(snapshot,reviewed,false,runtime::selectPresenceReflection,scope)",overlay)
        self.assertIn("suggestion==null&&scope!=null&&scope.current()",overlay)
        self.assertIn("ControlAssistantPreferences.reuseHistory(this)",overlay)
        review=overlay[overlay.index("private void reviewReflectionCue()"):overlay.index("private void settleInitiative(")]
        self.assertIn("selected.scopedCurrent(runtime.snapshot(),scope)",review)
        self.assertIn("putExtra(ElysiumReflectionHandoff.EXTRA,handoff.id)",review)
        self.assertNotIn("selected.evidence(",review)
        self.assertNotIn("setMessage(",review)
        activity=(SRC/"ControlCognitionActivity.java").read_text()
        section=activity[activity.index("private void deliverReflectionHandoff("):activity.index("private ElysiumInitiative.Proposal initiative;")]
        self.assertIn("exact.evidence(fresh)",section)
        self.assertIn("FLAG_SECURE",section)
        self.assertIn("pending.reviewed(exact,fresh)",section)
        self.assertIn('putString("reflection_reviewed"',section)
        self.assertNotIn("submit(",section)
if __name__=="__main__":unittest.main()
