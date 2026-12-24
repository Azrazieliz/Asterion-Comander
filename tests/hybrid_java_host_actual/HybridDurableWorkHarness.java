package com.asterion.control;
import org.json.*;
import java.nio.file.*;
import java.io.File;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;
public final class HybridDurableWorkHarness {
 static final android.content.Context APP=new android.content.Context();
 static JSONObject plan(JSONObject context)throws Exception{
  JSONObject q=new JSONObject().put("operation","cognition.interact").put("text","Run hybrid workflow budget in Work").put("sourceId","utterance:fixture-durable-owner").put("language","en").put("objectiveAnalysisAuthorized",true)
   .put("grant",new JSONObject().put("memoryBytes",768L<<20).put("work",50000).put("transitions",20));
  for(String field:new String[]{"knowledge","discourse","nativeLearning","selfModel"})if(context.has(field))q.put(field,context.get(field));
  for(int i=0;i<100;i++){JSONObject result=HybridHostHarness.call(q);if(!"suspended".equals(result.optString("state"))&&!"in_progress".equals(result.optString("state")))return result;q=new JSONObject().put("operation","cognition.interact").put("checkpoint",result.getJSONObject("checkpoint")).put("grant",q.getJSONObject("grant"));}
  throw new IllegalStateException("native background plan not attained");
 }
 static JSONObject await(ControlCognitiveTasks tasks,String id,String status)throws Exception{
  long until=System.nanoTime()+TimeUnit.SECONDS.toNanos(100);
  while(System.nanoTime()<until){JSONObject task=tasks.task(id);if(status.equals(task.optString("status")))return task;if("failed".equals(task.optString("status")))throw new AssertionError("actual Work failed "+task.optString("reason"));tasks.updateHealth(ControlCognitiveTasksTest.health().put("available_memory_bytes",2L<<30));Thread.sleep(100);}
  throw new AssertionError("Work state not attained "+status+": "+tasks.task(id).optString("reason"));
 }
 public static void main(String[] args)throws Exception{
  JSONObject fixture=new JSONObject(Files.readString(Path.of(args[0]))),context=fixture.getJSONObject("actualNativeRunResult").getJSONObject("context");
  HybridHostHarness.restart();JSONObject plan=plan(context);if(!"awaiting-action".equals(plan.opt("state"))||!"hybrid-workflow-background".equals(plan.getJSONObject("plan").opt("kind")))throw new AssertionError("actual native owner Work plan absent");
  JSONObject owner=new JSONObject().put("text","Run hybrid workflow budget in Work").put("project","General").put("conversation_id","fixture-durable-chat");
  JSONObject request=ControlHybridWork.prepare(APP,owner,plan).put("memory_bytes",512L<<20).put("grant",new JSONObject().put("memoryBytes",128L<<20).put("work",23).put("steps",23));
  File directory=Files.createTempDirectory("actual-hybrid-encrypted-work-").toFile();CountDownLatch reached=new CountDownLatch(1),release=new CountDownLatch(1);AtomicBoolean pauseBarrier=new AtomicBoolean(true);
  ControlCognitiveTasks.Handler handler=(r,e)->{
   JSONObject saved=e.checkpoint().optJSONObject("nativeComputation");JSONObject cp=saved==null?null:saved.optJSONObject("checkpoint");
   if(cp!=null&&cp.optJSONObject("admittedRead")!=null&&pauseBarrier.compareAndSet(true,false)){reached.countDown();if(!release.await(20,TimeUnit.SECONDS))throw new AssertionError("owner pause barrier");e.checkCancelled();}
   return ControlNativeCognition.runComputation(r.put("requestId","work:"+e.attempt()),e,q->ControlHybridWork.quantum(APP,q,HybridHostHarness::call)).put("ok",true);
  };
  JSONObject saved,paused;
  try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,ControlCognitiveTasksTest.codec())){
   tasks.setWorkerLimit(1);tasks.updateHealth(ControlCognitiveTasksTest.health().put("available_memory_bytes",2L<<30));tasks.setExecutionAvailable(true);tasks.start();
   tasks.submit(new JSONObject().put("id","hybrid").put("objective","Actual autonomous hybrid Work").put("request",request).put("memoryBytes",512L<<20).put("replaySafe",true));
   try{if(!reached.await(45,TimeUnit.SECONDS))throw new AssertionError("actual persisted read barrier not reached "+tasks.task("hybrid").optString("reason"));tasks.pause("hybrid");}finally{release.countDown();}
   paused=await(tasks,"hybrid","paused");saved=paused.getJSONObject("checkpoint").getJSONObject("nativeComputation").getJSONObject("checkpoint");
   if(saved.optJSONObject("admittedRead")==null||ControlIntegrationServices.reads!=1)throw new AssertionError("actual read was not durably stored before native admission");
  }
  byte[] sealed=Files.readAllBytes(new File(directory,"cognitive-tasks.sealed").toPath());if(new String(sealed,java.nio.charset.StandardCharsets.ISO_8859_1).contains("payloadJson"))throw new AssertionError("actual receipt persisted in plaintext");
  HybridHostHarness.restart();JSONObject result;int attempts;
  try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,ControlCognitiveTasksTest.codec())){
   tasks.updateHealth(ControlCognitiveTasksTest.health().put("available_memory_bytes",2L<<30));JSONObject restored=tasks.task("hybrid").getJSONObject("checkpoint").getJSONObject("nativeComputation").getJSONObject("checkpoint");
   if(!ControlCognitiveTasks.requestSha256(saved).equals(ControlCognitiveTasks.requestSha256(restored)))throw new AssertionError("actual encrypted work cursor changed");
   // A changed pairing cannot re-authorize retained work or re-read.
   ControlIntegrationServices.pairing="e".repeat(64);boolean revoked=false;
   try{ControlHybridWork.quantum(APP,new JSONObject(request.toString()).put("checkpoint",restored),HybridHostHarness::call);}catch(SecurityException expected){revoked=true;}
   if(!revoked||ControlIntegrationServices.reads!=1)throw new AssertionError("changed pairing accepted");
   ControlIntegrationServices.pairing="f".repeat(64);
   tasks.resume("hybrid");tasks.setExecutionAvailable(true);tasks.start();
   JSONObject completed=await(tasks,"hybrid","completed");result=completed.getJSONObject("result");attempts=completed.getInt("attempts");
  }
  if(!result.optBoolean("objectiveComplete")||ControlIntegrationServices.reads!=2||result.getJSONObject("execution").getJSONObject("outputs").getJSONObject("list-budget").getJSONArray("items").length()!=22)throw new AssertionError("actual Work result incomplete or repeated read");
  JSONObject report=new JSONObject().put("actualNativeOwnerWorkPlan",true).put("actualProductionJavaWorkWrapper",true).put("actualEncryptedWorkScheduler",true).put("actualPersistedReadBeforeAdmission",saved.getJSONObject("admittedRead"))
   .put("actualRestartRecoveredExactCursor",true).put("actualReadCount",ControlIntegrationServices.reads).put("actualSchedulerAttempts",attempts).put("changedPairingRejected",true).put("execution",result.getJSONObject("execution")).put("physicalAndroidExecution",false).put("externalEffectsAuthorized",false);
  Files.writeString(Path.of(args[1]),report.toString(2));HybridHostHarness.nativeWrite.close();HybridHostHarness.nativeProcess.waitFor();ControlIntegrationServices.close();System.out.println("verified actual encrypted scheduler paused and reopened after paired receipt commit, only missing reads executed and native Work completed");
 }
}
