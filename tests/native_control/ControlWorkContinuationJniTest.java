package com.asterion.control;

import com.asterion.control.ControlCognitionActivity.TaskControls;
import org.json.JSONArray;
import org.json.JSONObject;

import java.io.File;
import java.nio.file.Files;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicReference;

import static com.asterion.control.ControlCognitiveTasksTest.*;

/** Exercise the Work card's actual selection policy against a JNI range
 * continuation. Host Android classes only; no Activity or device is started. */
public final class ControlWorkContinuationJniTest {
    private static int checks;
    private static void check(boolean value,String reason){checks++;if(!value)throw new AssertionError(reason);}
    private static String primary(JSONObject row){return TaskControls.from(row).primary();}
    private static JSONObject constant(int value)throws Exception{return new JSONObject().put("op","const").put("value",value);}
    public static void main(String[] args)throws Exception{
        check(NativeControlKernel.available(),"Missing host JNI library");
        File work=Files.createTempDirectory("work-native-controls-").toFile();
        CountDownLatch second=new CountDownLatch(1),release=new CountDownLatch(1);
        AtomicReference<String> resumedFrom=new AtomicReference<>();
        ControlCognitiveTasks.Handler handler=(request,execution)->{
            if(execution.attempt()==2){
                second.countDown();
                if(!release.await(10,TimeUnit.SECONDS))throw new AssertionError("Owner control barrier timed out");
                execution.checkCancelled();
            }
            return ControlNativeCognition.runComputation(request.put("requestId","controls:"+execution.attempt()),execution,q->{
                if(execution.attempt()>2)resumedFrom.compareAndSet(null,q.getJSONObject("checkpoint").toString());
                return NativeControlKernel.callAuthenticatedContinuation(q);
            }).put("ok",true);
        };
        JSONObject program=new JSONObject().put("schema","asterion.program/1").put("numericPolicy","strict-reference-v1")
            .put("body",new JSONObject().put("op","range").put("start",constant(0)).put("end",constant(32)));
        JSONObject request=new JSONObject().put("operation","cognition.program.run").put("program",program)
            .put("input",JSONObject.NULL).put("memory_bytes",8L<<20)
            .put("grant",new JSONObject().put("steps",8).put("memoryBytes",2L<<20).put("primitiveWork",100000));
        String cursor;
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(work,handler,codec())){
            tasks.updateHealth(health());tasks.setExecutionAvailable(true);
            tasks.submit(new JSONObject().put("id","range").put("objective","Compute range 0 to 31")
                .put("request",request).put("memoryBytes",8L<<20).put("replaySafe",true));
            try{
                check(second.await(10,TimeUnit.SECONDS),"No second worker turn: "+tasks.task("range").optString("reason"));
                JSONObject live=tasks.task("range");
                check(live.getBoolean("cognitiveContinuationPending")&&!live.getBoolean("objectiveComplete"),"No committed native slice");
                check("pause".equals(primary(live)),"Running native continuation lost Pause");
                tasks.pause("range");
                check("pause".equals(TaskControls.from(tasks.task("range")).requested()),"Unacknowledged pause hidden");
            }finally{release.countDown();}
            JSONObject paused=awaitState(tasks,"range","paused");
            check("resume".equals(primary(paused))&&!paused.has("completedAt"),"Paused native continuation lost Resume");
            cursor=paused.getJSONObject("checkpoint").getJSONObject("nativeComputation").getJSONObject("checkpoint").toString();
        }
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(work,handler,codec())){
            tasks.updateHealth(health().put("thermal_status",4));
            check("resume".equals(primary(tasks.task("range"))),"Reopened native continuation lost Resume");
            JSONObject queued=tasks.resume("range");
            check("queued".equals(queued.opt("status"))&&"pause".equals(primary(queued)),"Queued native continuation lost Pause");
            tasks.setExecutionAvailable(true);
            JSONObject hot=tasks.task("range");
            check("thermal_critical".equals(hot.opt("reason"))&&"pause".equals(primary(hot))&&hot.getInt("attempts")==2,
                "Admission stop bypassed or made owner pause inaccessible");
            tasks.updateHealth(health());
            JSONObject done=awaitState(tasks,"range","completed"),result=done.getJSONObject("result");
            check(cursor.equals(resumedFrom.get()),"Resume replayed work from the wrong cursor");
            JSONArray values=result.getJSONArray("result");
            check(values.length()==32,"Wrong result size");
            for(int i=0;i<32;i++)check(values.getInt(i)==i,"Incorrect resumed element "+i);
            check(primary(done).isEmpty()&&!TaskControls.from(done).cancel(),"Completed work offered another control");
            request.getJSONObject("grant").put("steps",10000);
            JSONObject fresh=NativeControlKernel.call(request);
            long steps=result.getJSONObject("receipt").getLong("totalSteps");
            check(steps==fresh.getJSONObject("receipt").getLong("totalSteps"),"Repeated native instructions across owner pause");
            System.out.println("WORK_CONTROLS_JNI_PASS checks="+checks+" turns="+done.getInt("attempts")+" nativeSteps="+steps+" device=false");
        }
    }
}
