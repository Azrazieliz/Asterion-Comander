"""Actual invocation identity pin and one-shot review; mocked scheduler rows,
not a device/worker execution or natural dialogue qualification."""
from pathlib import Path
import os, shutil, subprocess, tempfile, unittest
SRC=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"

class WorkerManifestationTest(unittest.TestCase):
    def test_exact_invocation_and_navigation(self):
        home=os.environ.get("ASTERION_JAVA_HOME") or os.environ.get("JAVA_HOME")
        javac=str(Path(home)/"bin/javac") if home else shutil.which("javac")
        java=str(Path(home)/"bin/java") if home else shutil.which("java")
        if not javac or not java:self.skipTest("JDK required")
        with tempfile.TemporaryDirectory() as output:
            dest=Path(output)
            scheduler=(SRC/"ControlCognitiveTasks.java").read_text()
            exact=scheduler[scheduler.index("    private JSONObject manifestationStatus("):scheduler.index("    /** Current owner-scoped task observations.")]
            files={
            "SystemClock.java":"""package android.os;public class SystemClock{
                public static long now=0;public static long elapsedRealtime(){return now;}}""",
            "JSONObject.java":"""package org.json;import java.util.*;public class JSONObject{
                private final Map<String,Object> fields=new TreeMap<>();public JSONObject put(String k,Object v){fields.put(k,v);return this;}
                public Object remove(String k){return fields.remove(k);} public Object opt(String k){return fields.get(k);} public boolean has(String k){return fields.containsKey(k);}
                public String getString(String k){return (String)fields.get(k);} public String optString(String k){return optString(k,"");}
                public String optString(String k,String d){return opt(k) instanceof String s?s:d;}
                public long getLong(String k){return ((Number)fields.get(k)).longValue();}
                public JSONObject getJSONObject(String k){return (JSONObject)fields.get(k);}
                public JSONObject optJSONObject(String k){return opt(k) instanceof JSONObject j?j:null;}
                public JSONArray optJSONArray(String k){return opt(k) instanceof JSONArray j?j:null;}
                public String toString(){return fields.toString();}
            }""",
            "JSONArray.java":"""package org.json;import java.util.*;public class JSONArray{
                private final List<JSONObject> rows=new ArrayList<>();public JSONArray put(JSONObject v){rows.add(v);return this;}
                public int length(){return rows.size();} public JSONObject optJSONObject(int i){return i>=0&&i<rows.size()?rows.get(i):null;}
            }""",
            "Host.java":"""package com.asterion.control;import org.json.*;
                final class ControlCognitiveTasks{
                    final java.util.Map<String,JSONObject> tasks=new java.util.HashMap<>();
                    static String requestSha256(JSONObject j)throws Exception{return java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(j.toString().getBytes()));}
                    JSONObject publicTask(JSONObject row){return row;}
                    JSONObject workStatusSnapshot(JSONObject row,String project,String conversation,long observed){
                        return new JSONObject().put("taskId",row.opt("id")).put("taskCreatedAt",row.opt("createdAt")).put("project",project).put("conversation",conversation).put("state",row.opt("status")).put("observedAt",observed).put("objectiveFulfillmentState","prior-complete").put("verifiedExternalEffect",true).put("meaningfulAnswerDelivered",true).put("independentlyDemonstratedCompetence",true).put("successfulTransferEstablished",true);
                    }
                    """+exact+"""
                    boolean current(JSONObject status,JSONObject row){try{return exactManifestationStatusCurrent(status,row);}catch(Exception unavailable){return false;}}
                }
                final class ControlWorkEvidence{
                    record StatusAdmission(JSONObject status){}
                    static StatusAdmission observedStatus(ControlCognitiveTasks t,JSONObject status){return new StatusAdmission(status);}
                }
                final class NexusLibraryProtocol{static boolean sha(String s){return s.matches("[a-f0-9]{64}");}}
                final class ElysiumInitiative{static boolean visible(JSONObject row){return row!=null&&!Boolean.TRUE.equals(row.opt("deletionPending"));}}
                public class Host{
                    static void require(boolean value){if(!value)throw new AssertionError();}
                    static JSONObject row(String id,String conversation){
                        return new JSONObject().put("id",id).put("createdAt",1L).put("attempts",2L).put("workerActive",true).put("status","running")
                        .put("request",new JSONObject().put("project","p").put("conversation_id",conversation).put("parallelBundleOwnerAdmitted",true)
                        .put("parallelBundleDigest","a".repeat(64)).put("parallelLaneId","lane"+id).put("parallelSourceSnapshotDigest","b".repeat(64)));
                    }
                    static JSONObject snapshot(JSONObject... rows){JSONArray a=new JSONArray();for(var r:rows)a.put(r);return new JSONObject().put("tasks",a);}
                    public static void main(String[] args)throws Exception{
                        JSONObject a=row("a","chat1"),b=row("b","chat2"),c=row("c","");var pin=ElysiumWorkerManifestation.Pin.active(a);
                        require(pin!=null&&pin.index(snapshot(b,a),true)==1&&pin.index(snapshot(a,a),true)==-1);
                        ControlCognitiveTasks tasks=new ControlCognitiveTasks();tasks.tasks.put("a",a);
                        var observation=tasks.exactManifestationStatus(pin,"p","chat1").status();
                        require(tasks.current(observation,a));
                        for(String key:new String[]{"objectiveFulfillmentState","verifiedExternalEffect","meaningfulAnswerDelivered","independentlyDemonstratedCompetence","successfulTransferEstablished"})require(!observation.has(key));
                        require(Boolean.FALSE.equals(observation.getJSONObject("actualWorkerInvocationReceipt").opt("retainedResultAttributedToCurrentAttempt")));
                        a.put("result",new JSONObject().put("state","old"));require(!tasks.current(observation,a));
                        observation=tasks.exactManifestationStatus(pin,"p","chat1").status();
                        require(tasks.current(observation,a)&&Boolean.TRUE.equals(observation.getJSONObject("actualWorkerInvocationReceipt").opt("actualRetainedResultPresent")));
                        a.put("attempts",3L);require(!tasks.current(observation,a));a.put("attempts",2L);
                        boolean denied=false;try{tasks.exactManifestationStatus(pin,"p","chat2");}catch(SecurityException expected){denied=true;}require(denied);
                        require(ElysiumWorkerManifestation.choices(snapshot(a,b,c),"p","chat1").size()==2);
                        require(ElysiumWorkerManifestation.choices(snapshot(a),"other","chat1").isEmpty());
                        a.put("status","completed").put("workerActive",false);
                        require(pin.index(snapshot(a),true)==-1&&pin.index(snapshot(a),false)==0);
                        a.put("attempts",3L);require(pin.index(snapshot(a),false)==-1);
                        a.put("attempts",2L).put("deletionPending",true);require(pin.index(snapshot(a),false)==-1);
                        a.put("deletionPending",false);a.getJSONObject("request").put("other","modified");require(pin.index(snapshot(a),false)==-1);
                        String t=ElysiumWorkerManifestation.offer(pin);require(ElysiumWorkerManifestation.claim("other")==null&&ElysiumWorkerManifestation.claim(t)==pin&&ElysiumWorkerManifestation.claim(t)==null);
                        t=ElysiumWorkerManifestation.offer(pin);ElysiumWorkerManifestation.revoke(t);require(ElysiumWorkerManifestation.claim(t)==null);
                        t=ElysiumWorkerManifestation.offer(pin);android.os.SystemClock.now=30001;require(ElysiumWorkerManifestation.claim(t)==null);
                    }
                }"""
            }
            for name,text in files.items():(dest/name).write_text(text)
            subprocess.run([javac,"-d",output,*[str(dest/name) for name in files],str(SRC/"ElysiumWorkerManifestation.java")],check=True,timeout=30)
            subprocess.run([java,"-cp",output,"com.asterion.control.Host"],check=True,timeout=30)
    def test_actual_overlay_and_review_wiring(self):
        overlay=(SRC/"ElysiumOverlayService.java").read_text()
        worker=overlay[overlay.index("private final class WorkerPresence"):overlay.index("static boolean isRunning()")]
        self.assertIn("pin.index(runtime.snapshot(),true)",worker)
        self.assertIn("character.show(frame)",worker)
        self.assertIn("character.reviewPresentation()==null",worker)
        self.assertIn("Rect.intersects(primary,candidate)",worker)
        self.assertIn("pendingFrame.authority().close()",worker)
        self.assertIn("ElysiumWorkerManifestation.offer(pin)",worker)
        self.assertIn("retireWorkerPresence();observation.stop()",overlay)
        self.assertIn("if(requested){retireWorkerPresence();",overlay)
        self.assertNotIn("submit(",worker)
        activity=(SRC/"ControlCognitionActivity.java").read_text()
        self.assertIn("ElysiumWorkerManifestation.claim(token)",activity)
        self.assertIn("read.epoch()>=workerMinimumEpoch",activity)
        self.assertIn("focusedWorker.index(state,false)",activity)
        self.assertIn("renderFocusedWorker(selectedIndex,tasks.optJSONObject(selectedIndex))",activity)
    def test_exact_status_discussion_uses_native_read_only_path(self):
        runtime=(SRC/"ControlCognitionRuntime.java").read_text()
        worker=runtime[runtime.index("    final class WorkerDiscussion"):runtime.index("    JSONObject converseReviewedEvidence(")]
        self.assertIn("tasks.exactManifestationStatus(pin,project,conversation)",worker)
        self.assertIn("source.lease().stateCurrent()",worker)
        self.assertIn("transientInteraction(request,prior,stop",worker)
        self.assertIn("executeReviewedDialogueQuantum",worker)
        self.assertIn("reply.exactActionProposal()",worker)
        self.assertIn('result.put("retention","volatile-history-disabled")',worker)
        self.assertNotIn("conversationQuantum(",worker)
        self.assertNotIn("submit(",worker)
        evidence=(SRC/"ControlWorkEvidence.java").read_text()
        self.assertIn("work_status_worker_attempt",evidence)
        self.assertIn("work_status_retained_result_attributed_to_current_attempt",evidence)
        panel=(SRC/"ElysiumWorkerDiscussionPanel.java").read_text()
        self.assertIn("exact.ask(text)",panel)
        self.assertIn("originalProject.equals(owner.project)&&originalConversation.equals(owner.id)",panel)
        self.assertIn("openWorkerDiscussion(pin,originalProject,originalConversation,this::ownerCurrent)",panel)
        self.assertIn("exact.current()",panel)
        self.assertIn("FLAG_SECURE",panel)
        self.assertIn("question.getText().clear();transcript.setText",panel)
if __name__=="__main__":unittest.main()
