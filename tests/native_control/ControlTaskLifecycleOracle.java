package com.asterion.control;
import org.json.*;
import java.io.*;
import java.nio.charset.StandardCharsets;
import java.nio.file.*;
import java.util.Comparator;
import java.util.concurrent.atomic.AtomicInteger;

/** Original source behavior of Control's actual durable task implementation.
 * Each event sequence starts from a new isolated synthetic encrypted store.
 * No owner data, actual external effects or Android service is involved. */
public final class ControlTaskLifecycleOracle{
 static final String ID="original-source-lifecycle";
 static ControlCognitiveTasks open(Path dir,AtomicInteger executions)throws Exception{
  ControlCognitiveTasks t=new ControlCognitiveTasks(dir.toFile(),(req,execution)->new JSONObject()
   .put("ok",true).put("objectiveComplete",true).put("value",executions.incrementAndGet()),ControlCognitiveTasksTest.codec());
  t.setExecutionAvailable(false);
  return t;
 }
 static JSONObject sourceObservation(JSONObject row,int invocations)throws Exception{
  String status=row.getString("status");
  return new JSONObject().put("status",status).put("handlerInvocations",invocations)
   .put("hasStoredResult",row.optJSONObject("result")!=null)
   .put("ownerControlPending",!row.optString("requestedControl","").isEmpty());
 }
 static JSONArray trace(JSONArray events)throws Exception{
  Path dir=Files.createTempDirectory("control-original-task-oracle-");AtomicInteger executions=new AtomicInteger();ControlCognitiveTasks t=null;
  try{
   t=open(dir,executions);
   t.submit(new JSONObject().put("id",ID).put("objective","Isolated original task lifecycle evidence")
    .put("request",new JSONObject().put("operation","test.original.lifecycle")).put("replaySafe",true).put("memoryBytes",0));
   JSONArray outputs=new JSONArray();
   for(int i=0;i<events.length();i++){
    String event=events.getString(i);
    switch(event){
     case "pause"->t.pause(ID);
     case "resume"->t.resume(ID);
     case "cancel"->t.cancel(ID);
     case "run"->{t.setExecutionAvailable(true);ControlCognitiveTasksTest.awaitNoWorkers(t);t.setExecutionAvailable(false);}
     case "restart"->{t.close();t=open(dir,executions);}
     case "observe"->{/* read original state, no action */}
     default->throw new IllegalArgumentException("Unrepresented original event");
    }
    ControlCognitiveTasksTest.awaitNoWorkers(t);
    outputs.put(sourceObservation(t.task(ID),executions.get()));
   }
   return outputs;
  }finally{
   if(t!=null)t.close();
   try(var paths=Files.walk(dir)){for(Path p:paths.sorted(Comparator.reverseOrder()).toList())Files.deleteIfExists(p);}
  }
 }
 public static void main(String[] args)throws Exception{
  try(BufferedReader in=new BufferedReader(new InputStreamReader(System.in,StandardCharsets.UTF_8))){
   for(String line;(line=in.readLine())!=null;){
    try{System.out.println(new JSONObject().put("ok",true).put("outputs",trace(new JSONArray(line))).toString());}
    catch(Exception e){System.out.println(new JSONObject().put("ok",false).put("error",e.toString()).toString());}
    System.out.flush();
   }
  }
 }
}
