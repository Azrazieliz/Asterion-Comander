package com.asterion.control;
import org.json.*;import java.nio.file.*;import java.io.*;import javax.crypto.KeyGenerator;
public final class PresenceInitiativeHarness{
 static JSONObject call(JSONObject q)throws Exception{
  Process p=new ProcessBuilder(System.getProperty("control.initiative.native")).start();
  try(var w=new BufferedWriter(new OutputStreamWriter(p.getOutputStream()));var r=new BufferedReader(new InputStreamReader(p.getInputStream()))){
   w.write(q.toString());w.newLine();w.flush();JSONObject reply=new JSONObject(r.readLine());if(!reply.getBoolean("ok"))throw new IllegalStateException(reply.toString());return reply.getJSONObject("result");
  }finally{p.destroy();}
 }
 static void check(boolean b,String why){if(!b)throw new AssertionError(why);}
 static JSONObject snapshot(ControlCognitiveStore store,JSONArray tasks)throws Exception{return store.snapshot().put("tasks",tasks).put("observed_at_ms",System.currentTimeMillis());}
 static void feedback(ControlCognitiveStore store,JSONObject task,String id,boolean opened,String scope)throws Exception{
  String project=ElysiumInitiative.project(task),original="source:"+id;JSONObject value=new JSONObject().put("taskId","previous-"+id).put("resultDigest",ControlCognitiveTasks.requestSha256(task.getJSONObject("result"))).put("project",project)
   .put("operation",task.getString("operation")).put("status",task.getString("status")).put("opened",opened);
  store.apply("source.put",new JSONObject().put("id",original).put("kind","conversation").put("conversation_id","initiative-test").put("project",project).put("text","Explicit independently supplied host-test review event"),scope);
  store.apply("world.observe",new JSONObject().put("id","backing:"+id).put("project",project).put("subject","Control").put("predicate","fixture_original_work_outcome").put("value","previous-"+id)
   .put("source_ids",new JSONArray().put(original)).put("epistemic","observation"),scope);
  store.apply("world.observe",new JSONObject().put("id","feedback:"+id).put("project",project).put("subject","Elysium").put("predicate","initiative_review_feedback").put("value",value)
   .put("record_ids",new JSONArray().put("backing:"+id)).put("epistemic","observation"),scope);
 }
 public static void main(String[] args)throws Exception{
  JSONObject actual=new JSONObject(Files.readString(Path.of(args[0])));JSONObject repo=actual.getJSONObject("actualRepositoryLane"),research=actual.getJSONObject("actualPublicResearchLane");
  check(repo.getInt("priority")==research.getInt("priority")&&research.getLong("updatedAt")>repo.getLong("updatedAt"),"independent exact result recency");
  JSONArray tasks=new JSONArray().put(repo).put(research);
  KeyGenerator gen=KeyGenerator.getInstance("AES");gen.init(256);var key=gen.generateKey();var dir=Files.createTempDirectory("initiative-evidence").toFile();var store=new ControlCognitiveStore(dir,key);
  var cold=ElysiumInitiative.selectAdaptive(snapshot(store,tasks),new JSONObject(),false,PresenceInitiativeHarness::call);check(cold!=null&&cold.id().equals(research.getString("id")),"cold actual source recency");
  String scope="conversation:initiative-test";
  // Explicit test-only historical owner choices, not actual owner preferences.
  feedback(store,repo,"repository-a",true,scope);feedback(store,repo,"repository-b",true,scope);feedback(store,research,"research-a",false,scope);feedback(store,research,"research-b",false,scope);
  store=new ControlCognitiveStore(dir,key);var warm=ElysiumInitiative.selectAdaptive(snapshot(store,tasks),new JSONObject(),false,PresenceInitiativeHarness::call);
  check(warm!=null&&warm.id().equals(repo.getString("id")),"learned choice from reopened exact review evidence");
  JSONObject high=new JSONObject(research.toString()).put("priority",research.getInt("priority")+10);
  var priority=ElysiumInitiative.selectAdaptive(snapshot(store,new JSONArray().put(repo).put(high)),new JSONObject(),false,PresenceInitiativeHarness::call);
  check(priority!=null&&priority.id().equals(research.getString("id")),"explicit owner priority retained");
  check(ElysiumInitiative.selectAdaptive(snapshot(store,tasks),new JSONObject(),true,PresenceInitiativeHarness::call)==null,"quiet presentation");
  var reviewed=new JSONObject().put(warm.id(),warm.digest());var next=ElysiumInitiative.selectAdaptive(snapshot(store,tasks),reviewed,false,PresenceInitiativeHarness::call);
  check(next!=null&&!next.id().equals(warm.id()),"exact reviewed outcome not repeated");
  store.deleteConversation("initiative-test");store=new ControlCognitiveStore(dir,key);var revoked=ElysiumInitiative.selectAdaptive(snapshot(store,tasks),new JSONObject(),false,PresenceInitiativeHarness::call);
  check(revoked!=null&&revoked.id().equals(cold.id()),"source withdrawal reverses learned selection");
  Files.writeString(Path.of(args[1]),new JSONObject().put("actualWorkOutcomeReceipts",2).put("actualNativeColdSelected",cold.id()).put("actualNativeWarmSelected",warm.id())
   .put("actualOwnerPriorityPreserved",true).put("actualEncryptedReopen",true).put("actualSourceWithdrawalReversedPreference",true).put("actualReviewedOutcomeNotRepeated",true).put("quietRefused",true).put("actualFixtureExplicitReviewEvents",4).put("actualOwnerPreferencesLearned",false).put("externalEffectsAuthorized",false).put("physicalAndroidExecution",false).toString(2));
 }
}
