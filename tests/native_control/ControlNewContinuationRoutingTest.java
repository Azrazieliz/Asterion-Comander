package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.file.Files;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;

/** Real encrypted scheduler and host adapter; typed kernel slices are doubles.
 * The native mechanisms have separate Rust tests. No cognition claim is made. */
public final class ControlNewContinuationRoutingTest {
    private static int assertions;
    private static void check(boolean value,String reason){assertions++;if(!value)throw new AssertionError(reason);}
    private static JSONObject waitFor(ControlCognitiveTasks tasks,String id,String status)throws Exception{
        long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(10);
        while(System.nanoTime()<end){
            JSONObject row=tasks.task(id);if(status.equals(row.optString("status"))&&!row.optBoolean("workerActive"))return row;
            Thread.sleep(5);
        }
        throw new AssertionError(tasks.task(id).toString());
    }
    private static void route(String operation,String next,String[] initialFields)throws Exception{
        AtomicInteger calls=new AtomicInteger();
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(Files.createTempDirectory("control-new-route-").toFile(),
            (request,execution)->ControlNativeCognition.runComputation(new JSONObject(request.toString())
                .put("requestId","host-owned:"+execution.attempt()),execution,q->{
                int call=calls.incrementAndGet();
                if(call==1){
                    check(operation.equals(q.getString("operation")),"Initial operation changed");
                    for(String key:initialFields)check(q.has(key),"Initial source evidence missing: "+key);
                    return new JSONObject().put("state","suspended").put("complete",false)
                        .put("checkpoint",new JSONObject().put("fixture","pinned-source").put("cursor",1));
                }
                check(call==2,"Completed input replayed");
                check(next.equals(q.getString("operation")),"Wrong continuation operation");
                check(q.getJSONObject("checkpoint").getInt("cursor")==1,"Exact cursor lost");
                for(String key:initialFields)check(!q.has(key),"Fresh source mixed into a retained transaction: "+key);
                check(q.getJSONObject("hostEvidenceDependencies").getJSONArray("sources").getString(0).equals("source:original"),
                    "Source deletion closure lost while stripping duplicated input");
                if(operation.equals("reasoning.analyze_binary"))check(q.getLong("workGrant")==7,"Binary work renewal not applied");
                return new JSONObject().put("state","analyzed").put("complete",true).put("objectiveComplete",true)
                    .put("checkpoint",new JSONObject().put("fixture","pinned-source").put("cursor",2));
            }).put("ok",true),ControlCognitiveTasksTest.codec())){
            tasks.setWorkerLimit(1);tasks.updateHealth(ControlCognitiveTasksTest.health());tasks.setExecutionAvailable(true);
            JSONObject request=new JSONObject().put("operation",operation).put("memory_bytes",8L<<20)
                .put("hostEvidenceDependencies",new JSONObject().put("sources",new JSONArray().put("source:original")))
                .put("grant",new JSONObject().put("work",7).put("memoryBytes",1L<<20));
            for(String key:initialFields)request.put(key,new JSONArray().put("source-owned-fixture"));
            tasks.submit(new JSONObject().put("id","route").put("objective","Exercise an exact typed continuation")
                .put("request",request).put("replaySafe",true).put("memoryBytes",8L<<20));
            JSONObject finished=waitFor(tasks,"route","completed");
            check(calls.get()==2,"Continuation did not execute exactly two synthetic slices");
            check(finished.getJSONObject("checkpoint").getJSONObject("nativeComputation")
                .getJSONObject("checkpoint").getInt("cursor")==2,"Final cursor was not durable");
        }
    }
    private static void rejectCallerCheckpoint()throws Exception{
        AtomicInteger calls=new AtomicInteger();
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(Files.createTempDirectory("control-caller-cp-").toFile(),
            (request,execution)->ControlNativeCognition.runComputation(request.put("requestId","trusted-host"),execution,q->{calls.incrementAndGet();return q;}),
            ControlCognitiveTasksTest.codec())){
            tasks.updateHealth(ControlCognitiveTasksTest.health());tasks.setExecutionAvailable(true);
            tasks.submit(new JSONObject().put("id","forged").put("objective","Reject borrowed continuation authority")
                .put("replaySafe",true).put("memoryBytes",1L<<20).put("request",new JSONObject()
                    .put("operation","reasoning.analyze_binary").put("checkpoint",new JSONObject().put("cursor",9))));
            waitFor(tasks,"forged","failed");check(calls.get()==0,"Caller continuation reached authenticated native boundary");
        }
    }
    public static void main(String[] args)throws Exception{
        route("cognition.engineering.repository.graph","cognition.engineering.repository.graph.resume",
            new String[]{"files","changes","links","traces","prior"});
        route("cognition.plan.replan","cognition.plan.replan",
            new String[]{"previousCheckpoint","observedState","observationSources","completedSteps","receipts","operators","removeSources","pendingOutcome"});
        route("reasoning.analyze_binary","reasoning.analyze_binary",new String[]{"objects"});
        rejectCallerCheckpoint();
        System.out.println("New native continuation routing assertions passed: "+assertions);
    }
}
