package com.asterion.control;
import org.json.*;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.*;
import javax.crypto.spec.SecretKeySpec;
public final class ParallelObjectiveDurableHarness {
 static final String PROJECT="Parallel source fixture";
 static JSONObject call(String binary,JSONObject q)throws Exception{
  Process p=new ProcessBuilder(binary,"--host-continuation").start();
  try(var writer=new BufferedWriter(new OutputStreamWriter(p.getOutputStream()));var reader=new BufferedReader(new InputStreamReader(p.getInputStream()))){
   JSONObject request=new JSONObject(q.toString());for(int i=0;i<1000;i++){writer.write(request.toString());writer.newLine();writer.flush();String line=reader.readLine();if(line==null)throw new IOException("actual native response missing");JSONObject response=new JSONObject(line);if(!response.getBoolean("ok"))throw new IllegalStateException(response.optString("error"));JSONObject result=response.getJSONObject("result");if(!"suspended".equals(result.optString("state"))||result.optJSONObject("checkpoint")==null)return result.put("ok",true);request.put("checkpoint",result.getJSONObject("checkpoint"));}
   throw new IllegalStateException("actual native source Work did not settle");
  }finally{p.destroy();}
 }
 static JSONObject plan(String binary,JSONObject q)throws Exception{
  Process p=new ProcessBuilder(binary).start();try(var writer=new BufferedWriter(new OutputStreamWriter(p.getOutputStream()));var reader=new BufferedReader(new InputStreamReader(p.getInputStream()))){writer.write(q.toString());writer.newLine();writer.flush();JSONObject reply=new JSONObject(reader.readLine());if(!reply.getBoolean("ok"))throw new IllegalStateException(reply.optString("error"));return reply.getJSONObject("result");}finally{p.destroy();}
 }
 static ControlRepositoryAcquisition.Selection original(ControlCognitiveStore store,String id,String path,String source)throws Exception{
  store.apply("source.put",new JSONObject().put("id",id).put("kind","project").put("project",PROJECT).put("revision","fixture-original-r1").put("text",source),"project:"+PROJECT);
  JSONObject snapshot=store.sourceSnapshot(id);return new ControlRepositoryAcquisition.Selection(id,snapshot.getString("revision"),snapshot.getString("sha256"),path,"");
 }
 static JSONObject await(ControlCognitiveTasks tasks,String id)throws Exception{
  long until=System.nanoTime()+TimeUnit.SECONDS.toNanos(180);
  while(System.nanoTime()<until){JSONObject t=tasks.task(id);if(Set.of("completed","failed","blocked","cancelled").contains(t.optString("status"))&&!t.optBoolean("workerActive"))return t;Thread.sleep(30);}throw new AssertionError("actual Work not settled");
 }
 static JSONObject spec(String id,JSONObject request,String resource)throws Exception{return new JSONObject().put("id",id).put("objective",id).put("request",request).put("resources",new JSONArray().put(resource)).put("memoryBytes",128L<<20).put("replaySafe",true);}
 public static void main(String[] args)throws Exception{
  File directory=Files.createTempDirectory("parallel-objective-durable-").toFile();String kernel=System.getProperty("control.kernel"),supervisor=System.getProperty("control.supervisor");
  AtomicReference<ControlCognitiveTasks> reference=new AtomicReference<>();CountDownLatch entered=new CountDownLatch(2);AtomicInteger handlers=new AtomicInteger(),peak=new AtomicInteger();JSONObject plan,first,second;String bundle;
  ControlCognitiveStore store=new ControlCognitiveStore(new File(directory,"source"),new SecretKeySpec(new byte[16],"AES"));
  try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(new File(directory,"work"),(request,execution)->{
      JSONObject actual=new JSONObject(request.toString());if(ControlRepositoryAcquisition.retained(actual))actual.put("snapshot",ControlRepositoryAcquisition.hydrate(reference.get(),store,actual));
      actual.put("grant",new JSONObject().put("memoryBytes",768L<<20).put("work",50000).put("steps",1000000).put("primitiveWork",1000000));
      boolean lane=actual.optBoolean("parallelBundleOwnerAdmitted");if(lane){int n=handlers.incrementAndGet();peak.accumulateAndGet(n,Math::max);entered.countDown();if(!entered.await(45,TimeUnit.SECONDS))throw new AssertionError("independent Work handlers did not enter");}
      try{return call(kernel,actual);}finally{if(lane)handlers.decrementAndGet();}
   },ControlCognitiveTasksTest.codec())){
   reference.set(tasks);tasks.setWorkerLimit(2);tasks.updateHealth(ControlCognitiveTasksTest.health().put("available_memory_bytes",4L<<30));tasks.setExecutionAvailable(true);tasks.start();
   var alpha=original(store,"alpha-original","Alpha.java","class Alpha { public static int total(int value){ return value+1; } }");var test1=original(store,"alpha-fit","AlphaFit.java","import static org.junit.jupiter.api.Assertions.assertEquals; class AlphaFit { @org.junit.jupiter.api.Test void t(){assertEquals(3, Alpha.total(2));}}");var test2=original(store,"alpha-held","AlphaHeld.java","import static org.junit.jupiter.api.Assertions.assertEquals; class AlphaHeld { @org.junit.jupiter.api.Test void t(){assertEquals(6, Alpha.total(5));}}");
   var beta=original(store,"beta-original","Beta.java","class Beta { public static boolean can_assign(int value,int limit){return value<=limit;} }");
   tasks.submit(spec("alpha-index",ControlRepositoryAcquisition.request(store,PROJECT,"Alpha","fixture-original-r1",List.of(alpha,test1,test2)),"alpha-index"));tasks.submit(spec("beta-index",ControlRepositoryAcquisition.request(store,PROJECT,"Beta","fixture-original-r1",List.of(beta)),"beta-index"));
   JSONObject a=await(tasks,"alpha-index"),b=await(tasks,"beta-index");JSONObject sa=ControlRepositoryEvidence.selection(a,PROJECT),sb=ControlRepositoryEvidence.selection(b,PROJECT);if(sa==null||sb==null)throw new AssertionError("actual source indexes unavailable "+a.optString("status")+" "+b.optString("status"));
   sa.put("project",PROJECT).put("alias","Alpha");sb.put("project",PROJECT).put("alias","Beta");
   String original="Investigate the inventory total behavior in Alpha. Construct a task assignment mechanism with can_assign and limit in Beta.";
   plan=plan(supervisor,new JSONObject().put("operation","cognition.integration.parallel_objective.plan").put("sourceRoot","owner-reviewed-parallel:actual-fixture").put("objective",original).put("descriptors",ControlReviewedLocalWork.descriptors()).put("sources",new JSONArray().put(sa).put(sb)).put("grant",new JSONObject().put("memoryBytes",768L<<20)));
   if(!"review-required".equals(plan.opt("state")))throw new AssertionError(plan.toString());
   bundle=plan.getString("digest");JSONArray lanes=plan.getJSONObject("body").getJSONArray("lanes");if(lanes.length()!=2||plan.getJSONObject("body").getJSONArray("candidateFrontiers").getJSONArray(0).length()!=2)throw new AssertionError("actual plan did not establish independent scopes");
   for(int i=0;i<lanes.length();i++){JSONObject lane=lanes.getJSONObject(i),scope=lane.getJSONObject("sourceScope");JSONObject request=ControlReviewedLocalWork.request(lane.getJSONObject("plan"),tasks,store,scope.getString("taskId"),scope.getString("snapshotDigest"))
      .put("parallelBundleOwnerAdmitted",true).put("parallelBundleDigest",bundle).put("parallelLaneId",lane.getString("id")).put("parallelSourceSnapshotDigest",scope.getString("snapshotDigest")).put("parallelCapability",lane.getString("capability"));
      tasks.submit(spec(lane.getString("id"),request,lane.getString("actualHostResourceScope")));}
   first=await(tasks,"lane1");second=await(tasks,"lane2");if(peak.get()!=2)throw new AssertionError("actual independent handler overlap absent");
   for(JSONObject lane:new JSONObject[]{first,second}){JSONArray witnesses=lane.optJSONArray("actualParallelWorkerObservations");if(witnesses==null||witnesses.length()<1||witnesses.getJSONObject(0).optLong("actualOverlapNanos")<=0||witnesses.getJSONObject(0).optBoolean("cpuSimultaneityEstablished"))throw new AssertionError("actual durable overlap absent");}
   if(!first.has("result")||!second.has("result"))throw new AssertionError("actual native worker results absent");
  }
  try(ControlCognitiveTasks restored=new ControlCognitiveTasks(new File(directory,"work"),(r,e)->{throw new AssertionError("already settled lanes replayed");},ControlCognitiveTasksTest.codec())){
    if(!ControlCognitiveTasks.requestSha256(new JSONObject().put("observations",first.getJSONArray("actualParallelWorkerObservations"))).equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("observations",restored.task("lane1").getJSONArray("actualParallelWorkerObservations")))))throw new AssertionError("durable overlap lost");
  }
  JSONObject result=new JSONObject().put("actualNativeSupervisorPlan",plan).put("actualPeakConcurrentHandlerInvocations",peak.get()).put("actualDurableOverlapReopened",true).put("actualFirstLane",first).put("actualSecondLane",second).put("physicalAndroidExecution",false).put("cpuSimultaneityEstablished",false).put("externalEffectsAuthorized",false);
  Files.writeString(Path.of(args[0]),result.toString(2));System.out.println("actual native multi-clause plan -> exact retained source prepared requests -> independent actual native Work handlers -> durable encrypted overlap witnesses");
 }
}
