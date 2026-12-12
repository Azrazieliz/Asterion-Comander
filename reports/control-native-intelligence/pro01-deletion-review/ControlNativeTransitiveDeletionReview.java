package com.asterion.control;
import org.json.*;import java.nio.file.*;import javax.crypto.spec.*;
public final class ControlNativeTransitiveDeletionReview {
 public static void main(String[] args)throws Exception{
  Path root=Files.createTempDirectory("native-transitive-review-");ControlCognitiveStore store=new ControlCognitiveStore(root.resolve("memory").toFile(),new SecretKeySpec(new byte[32],"AES"));
  String s="source:transitive-original",r="record:transitive-extract",secret="private-extracted-observation-863129";
  store.apply("source.put",new JSONObject().put("id",s).put("kind","conversation").put("project","Review").put("conversation_id","transitive-chat").put("text",secret),"conversation:transitive-chat");
  store.apply("memory.put",new JSONObject().put("id",r).put("project","Review").put("subject","Observation").put("predicate","extract").put("value",secret).put("source_ids",new JSONArray().put(s)),"conversation:transitive-chat");
  ControlCognitiveTasks.Handler h=(q,e)->ControlNativeCognition.runComputation(new JSONObject(q.toString()).put("requestId","transitive:"+e.attempt()),e,NativeControlKernel::callAuthenticatedContinuation).put("ok",true);
  try(ControlCognitiveTasks t=new ControlCognitiveTasks(root.resolve("work").toFile(),h,ControlNativeDeletionRaceReview.codec())){
   t.updateHealth(new JSONObject().put("observed_at_ms",System.currentTimeMillis()).put("available_memory_bytes",1L<<30).put("battery_percent",80).put("charging",true).put("thermal_status",0));t.setExecutionAvailable(true);
   JSONObject q=new JSONObject().put("operation","cognition.program.run").put("record_ids",new JSONArray().put(r)).put("project","Review").put("program",new JSONObject().put("schema","asterion.program/1").put("numericPolicy","strict-reference-v1").put("body",new JSONObject().put("op","const").put("value",secret)));
   JSONObject expanded=ControlNativeCognition.evidenceDependencies(store.metadataSnapshot(),q);
   t.submit(new JSONObject().put("id","derived-task").put("objective","Use an actual extracted observation").put("request",q).put("replaySafe",true).put("memoryBytes",32L<<20));ControlNativeDeletionRaceReview.await(t,"derived-task");
   JSONObject work=t.discardSource(s),memory=store.deleteSource(s);JSONObject task=t.task("derived-task");System.out.println(new JSONObject().put("actualNativeKernel",true).put("sourceRemoved",store.sourceSnapshot(s)==null).put("recordRemoved",!store.metadataSnapshot().getJSONObject("records").has(r)).put("knownTransitiveEvidence",expanded).put("taskDeletionReceipt",work).put("taskStatus",task.getString("status")).put("privateValueRetained",task.toString().contains(secret)).put("reviewRoot",root.toString()));
  }
 }
}