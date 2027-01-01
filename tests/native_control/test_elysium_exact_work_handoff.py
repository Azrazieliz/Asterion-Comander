"""Exact one-shot selected Work review handoff, with mocked host JSON and
elapsed clock. No device action or opening/reading claim beyond source wiring."""
from pathlib import Path
import os,shutil,subprocess,tempfile,unittest
SRC=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"

class ExactWorkHandoff(unittest.TestCase):
    def test_exact_row_rebind_one_owner_review_and_revocation(self):
        home=os.environ.get("ASTERION_JAVA_HOME") or os.environ.get("JAVA_HOME")
        javac=str(Path(home)/"bin/javac") if home else shutil.which("javac")
        java=str(Path(home)/"bin/java") if home else shutil.which("java")
        if not javac or not java:self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as output:
            dest=Path(output)
            text=(SRC/"ElysiumInitiative.java").read_text()
            record=text[text.index("record Proposal("):text.index("    private static Candidate candidate(")]
            files={
                "SystemClock.java":"""package android.os;public class SystemClock{public static long elapsedRealtime(){return System.nanoTime()/1000000;}}""",
                "JSONObject.java":"""package org.json;import java.util.*;public class JSONObject{
                    private final Map<String,Object> fields=new TreeMap<>();public JSONObject(){}public JSONObject(String s){}public JSONObject put(String k,Object v){fields.put(k,v);return this;}
                    public Object opt(String k){return fields.get(k);}public String optString(String k){return opt(k) instanceof String s?s:"";}public boolean has(String k){return fields.containsKey(k);}
                    public long optLong(String k,long fallback){return opt(k) instanceof Number n?n.longValue():fallback;}public JSONArray optJSONArray(String k){return opt(k) instanceof JSONArray a?a:null;}
                    public JSONObject optJSONObject(String k){return opt(k) instanceof JSONObject j?j:null;}public String toString(){return fields.toString();}
                }""",
                "JSONArray.java":"""package org.json;import java.util.*;public class JSONArray{private final List<JSONObject> rows=new ArrayList<>();public JSONArray put(JSONObject row){rows.add(row);return this;}public int length(){return rows.size();}public JSONObject optJSONObject(int i){return i>=0&&i<rows.size()?rows.get(i):null;}}""",
                "Host.java":"""package com.asterion.control;import org.json.*;import java.util.concurrent.atomic.AtomicBoolean;
                    final class ControlCognitiveTasks{static String requestSha256(JSONObject j)throws Exception{return java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(j.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8)));}}
                    final class ElysiumInitiative{
                        record Candidate(String title,JSONObject result){}
                        static boolean settled(JSONObject row){return row!=null&&"completed".equals(row.opt("status"));}
                        static Candidate candidate(int index,JSONObject row){return settled(row)?new Candidate(row.optString("title"),row.optJSONObject("result")):null;}
                        static boolean currentDependencyPath(JSONObject snapshot,String id,JSONObject linked){return Boolean.TRUE.equals(snapshot.opt("linkedCurrent"));}
                    """+record+"""}
                    public class Host{
                        static void require(boolean value){if(!value)throw new AssertionError();}
                        static JSONObject row(String id,JSONObject result){return new JSONObject().put("id",id).put("createdAt",1L).put("status","completed").put("title","exact").put("result",result);}
                        static JSONObject snapshot(JSONObject... rows){JSONArray a=new JSONArray();for(var r:rows)a.put(r);return new JSONObject().put("tasks",a).put("linkedCurrent",true);}
                        public static void main(String[] args)throws Exception{
                            JSONObject result=new JSONObject().put("answer","original"),a=row("a",result),b=row("b",new JSONObject().put("answer","other"));
                            var original=new ElysiumInitiative.Proposal(0,"a",1L,ControlCognitiveTasks.requestSha256(result),"exact","detail",new JSONObject().put("dependency","original"));
                            JSONObject fresh=snapshot(b,a);var moved=original.rebind(fresh);require(moved!=null&&moved.index()==1);
                            require(original.rebind(snapshot(a,a))==null);require(original.rebind(snapshot(row("a",new JSONObject().put("answer","changed"))))==null);
                            require(original.rebind(snapshot(a).put("linkedCurrent",false))==null);
                            AtomicBoolean owner=new AtomicBoolean(true);
                            var request=ElysiumInitiativeHandoff.open(original,owner::get);require(request!=null&&request.rebind(fresh)==null);
                            require(ElysiumInitiativeHandoff.claim("invalid")==null);require(ElysiumInitiativeHandoff.claim(request.id)==request);
                            require(ElysiumInitiativeHandoff.claim(request.id)==null);
                            var chosen=request.rebind(fresh);require(chosen!=null&&chosen.index()==1);
                            require(!request.presented(original,fresh));require(request.presented(chosen,fresh));
                            require(!request.presented(chosen,fresh)&&!request.current());
                            var withdrawn=ElysiumInitiativeHandoff.open(original,owner::get);require(ElysiumInitiativeHandoff.claim(withdrawn.id)==withdrawn);
                            owner.set(false);require(withdrawn.rebind(fresh)==null&&!withdrawn.presented(chosen,fresh));withdrawn.cancel();
                            require(ElysiumInitiativeHandoff.claim(withdrawn.id)==null);
                        }
                    }"""
            }
            for name,body in files.items():(dest/name).write_text(body)
            subprocess.run([javac,"-d",output,*[str(dest/name) for name in files],str(SRC/"ElysiumInitiativeHandoff.java")],check=True,timeout=30)
            subprocess.run([java,"-cp",output,"com.asterion.control.Host"],check=True,timeout=30)
    def test_exact_current_result_sheet_precedes_feedback(self):
        overlay=(SRC/"ElysiumOverlayService.java").read_text()
        section=overlay[overlay.index("private void settleInitiative("):overlay.index("private void refresh()")]
        self.assertIn("ElysiumInitiativeHandoff.open(selected",section)
        self.assertIn("putExtra(ElysiumInitiativeHandoff.EXTRA,handoff.id)",section)
        self.assertNotIn("openWorkspace()",section)
        self.assertNotIn("recordInitiativeFeedback(exact,true)",section)
        activity=(SRC/"ControlCognitionActivity.java").read_text()
        self.assertIn("ElysiumInitiativeHandoff.claim(id)",activity)
        self.assertIn("readEpoch<initiativeHandoffMinimumEpoch",activity)
        self.assertIn("!hasWindowFocus()",activity)
        self.assertIn("pending.rebind(fresh)",activity)
        self.assertIn("new WorkEvidence(exact.index()).withInitiative(exact)",activity)
        self.assertIn("pending.presented(exact,state)",activity)
        self.assertIn("initiativeHandoff=null;recordPresentedInitiative(exact,true)",activity)
        self.assertIn("dialog.setOnShowListener(ignored->displayed.accept(dialog))",activity)
        self.assertIn("retireInitiativeHandoff();",activity)
if __name__=="__main__":unittest.main()
