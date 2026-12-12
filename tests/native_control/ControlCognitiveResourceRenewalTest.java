package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import javax.crypto.Cipher;
import javax.crypto.spec.GCMParameterSpec;
import javax.crypto.spec.SecretKeySpec;
import java.io.File;
import java.nio.file.Files;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicReference;

/** Actual JNI, native partial values and encrypted worker state. No device claim. */
public final class ControlCognitiveResourceRenewalTest {
    private static int checks;
    private static final String SCHEMA="asterion.control.resource-renewal/1";
    private static void check(boolean value,String reason){checks++;if(!value)throw new AssertionError(reason);}
    private interface Checked{void run()throws Exception;}
    private static void denied(Checked operation,String reason)throws Exception{
        boolean rejected=false;try{operation.run();}catch(IllegalArgumentException|IllegalStateException expected){rejected=true;}check(rejected,reason);
    }
    private static ControlCognitiveTasks.Codec codec(){return new ControlCognitiveTasks.Codec(){
        final SecretKeySpec key=new SecretKeySpec(new byte[]{1,3,7,9,13,19,23,29,31,37,41,43,47,53,59,61},"AES");
        public byte[] seal(byte[] bytes)throws Exception{
            Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");cipher.init(Cipher.ENCRYPT_MODE,key);
            byte[] iv=cipher.getIV(),body=cipher.doFinal(bytes),out=new byte[iv.length+body.length];
            System.arraycopy(iv,0,out,0,iv.length);System.arraycopy(body,0,out,iv.length,body.length);return out;
        }
        public byte[] open(byte[] bytes)throws Exception{
            Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");cipher.init(Cipher.DECRYPT_MODE,key,new GCMParameterSpec(128,bytes,0,12));
            return cipher.doFinal(bytes,12,bytes.length-12);
        }
    };}
    private static JSONObject health(long memory)throws Exception{return new JSONObject().put("observed_at_ms",System.currentTimeMillis())
        .put("available_memory_bytes",memory).put("battery_percent",80).put("charging",true).put("thermal_status",0);}
    private static JSONObject await(ControlCognitiveTasks tasks,String id,String status)throws Exception{
        long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(30);
        while(System.nanoTime()<end){JSONObject row=tasks.task(id);if(status.equals(row.optString("status"))&&!row.getBoolean("workerActive"))return row;Thread.sleep(5);}
        throw new AssertionError("Expected "+status+" but found "+tasks.task(id));
    }
    private static JSONObject constant(Object value)throws Exception{return new JSONObject().put("op","const").put("value",value);}
    private static JSONObject program(JSONObject body)throws Exception{return new JSONObject().put("schema","asterion.program/1").put("numericPolicy","strict-reference-v1").put("body",body);}
    private static JSONObject renewal(JSONObject grant,long memory)throws Exception{
        JSONObject value=new JSONObject().put("schema",SCHEMA).put("grant",grant);if(memory>0)value.put("memoryBytes",memory);return value;
    }
    private static JSONObject spec(String id,JSONObject request,long memory)throws Exception{return new JSONObject().put("id",id)
        .put("objective","Preserve actual "+id+" work through renewed physical resources").put("request",request.put("memory_bytes",memory))
        .put("memoryBytes",memory).put("replaySafe",true).put("resources",new JSONArray().put("resource-renewal:"+id));}
    private static ControlCognitiveTasks.Handler nativeHandler(AtomicInteger calls,AtomicReference<String> resumedFrom){
        return (request,execution)->ControlNativeCognition.runComputation(new JSONObject(request.toString()).put("requestId","renewal:"+execution.taskId()+":"+execution.attempt()),execution,q->{
            calls.incrementAndGet();if(execution.attempt()>1&&q.optJSONObject("checkpoint")!=null)resumedFrom.compareAndSet(null,q.getJSONObject("checkpoint").toString());
            return NativeControlKernel.callAuthenticatedContinuation(q);
        }).put("ok",true);
    }
    private static void memoryAndDurableCursor(File directory)throws Exception{
        AtomicInteger calls=new AtomicInteger();AtomicReference<String> resumedFrom=new AtomicReference<>();
        ControlCognitiveTasks.Handler handler=nativeHandler(calls,resumedFrom);
        JSONObject source=program(new JSONObject().put("op","range").put("start",constant(0)).put("end",constant(1024)));
        JSONObject request=new JSONObject().put("operation","cognition.program.run").put("program",source).put("input",JSONObject.NULL)
            .put("objectiveId","renewable-range").put("sourceDependencies",new JSONArray().put("range-source"))
            .put("grant",new JSONObject().put("steps",10000).put("memoryBytes",65536).put("primitiveWork",100000));
        String exactEnvelope,exactNative;long partialSteps;
        try(ControlCognitiveTasks first=new ControlCognitiveTasks(directory,handler,codec())){
            first.updateHealth(health(1L<<30));first.setExecutionAvailable(true);first.submit(spec("memory",request,262144));
            JSONObject blocked=await(first,"memory","blocked"),result=blocked.getJSONObject("result");
            check(result.getString("blockKind").equals("resource-admission"),"Native memory exhaustion was not an explicit resource blocker");
            check(result.getJSONObject("blocker").getString("kind").equals("memory"),"Expected actual native retained-memory admission");
            partialSteps=result.getJSONObject("receipt").getLong("totalSteps");check(partialSteps>10,"No completed work existed to preserve");
            exactEnvelope=blocked.getJSONObject("checkpoint").toString();
            exactNative=blocked.getJSONObject("checkpoint").getJSONObject("nativeComputation").getJSONObject("checkpoint").toString();
            String untouched=blocked.toString();long revision=first.snapshot().getLong("revision");
            denied(()->first.renewResourceGrant("memory",renewal(new JSONObject().put("memoryBytes",-1),0)),"Negative physical grant was admitted");
            denied(()->first.renewResourceGrant("memory",renewal(new JSONObject().put("steps",10000),0)),"Identical grants restarted resource-blocked work");
            denied(()->first.renewResourceGrant("memory",renewal(new JSONObject().put("trusted",1),0)),"A permission field entered through physical grants");
            denied(()->first.renewResourceGrant("memory",renewal(new JSONObject().put("memoryBytes",8L<<20),0)),"Native memory exceeded its retained host reservation");
            denied(()->first.renewResourceGrant("memory",renewal(new JSONObject().put("memoryBytes",8L<<20),32L<<20)
                .put("checkpoint",new JSONObject().put("cursor",999))),"Caller replaced the authenticated continuation");
            check(first.snapshot().getLong("revision")==revision&&first.task("memory").toString().equals(untouched),"Rejected renewal changed durable evidence");
        }
        try(ControlCognitiveTasks restored=new ControlCognitiveTasks(directory,handler,codec())){
            restored.updateHealth(health(1L<<20));
            check(restored.task("memory").getJSONObject("checkpoint").toString().equals(exactEnvelope),"Encrypted reconstruction changed the partial native collection");
            JSONObject queued=restored.renewResourceGrant("memory",renewal(new JSONObject().put("memoryBytes",8L<<20),32L<<20));
            check(queued.getString("status").equals("queued"),"Renewal bypassed the absent host execution authority");
            check(queued.getJSONObject("checkpoint").toString().equals(exactEnvelope),"Renewal rebuilt or edited a native cursor");
            check(queued.getJSONObject("request").getJSONObject("program").toString().equals(source.toString())&&
                queued.getJSONObject("request").getString("objectiveId").equals("renewable-range")&&
                queued.getJSONObject("request").getJSONArray("sourceDependencies").getString(0).equals("range-source"),"Physical renewal changed computation identity or provenance");
            check(queued.getJSONObject("resourceRenewal").getJSONObject("previousResult").getJSONObject("receipt").getLong("totalSteps")==partialSteps,
                "Renewal discarded established progress evidence");
            int before=calls.get();restored.setExecutionAvailable(true);
            JSONObject unadmitted=restored.task("memory");
            check(unadmitted.getString("blockKind").equals("device_admission")&&unadmitted.getString("reason").equals("memory_pressure")&&calls.get()==before,
                "Renewed memory skipped actual scheduler admission");
            restored.updateHealth(health(1L<<30));JSONObject completed=await(restored,"memory","completed").getJSONObject("result");
            check(exactNative.equals(resumedFrom.get()),"Host resumed from a different native prefix");
            JSONArray values=completed.getJSONArray("result");check(values.length()==1024,"Renewal lost part of the actual range");
            for(int i=0;i<values.length();i++)if(values.getInt(i)!=i)throw new AssertionError("Retained range value changed at "+i);
            JSONObject fresh=NativeControlKernel.call(new JSONObject().put("operation","cognition.program.run").put("program",source).put("input",JSONObject.NULL)
                .put("grant",new JSONObject().put("steps",10000).put("memoryBytes",8L<<20).put("primitiveWork",100000)));
            check(completed.getJSONObject("receipt").getLong("totalSteps")==fresh.getJSONObject("receipt").getLong("totalSteps"),"Renewal replayed completed native instructions");
            denied(()->restored.renewResourceGrant("memory",renewal(new JSONObject().put("memoryBytes",16L<<20),64L<<20)),"Completed computation was restarted as resource work");
        }
    }
    private static void primitiveAndEvidenceBoundary(File directory)throws Exception{
        AtomicInteger calls=new AtomicInteger();AtomicReference<String> resumedFrom=new AtomicReference<>();
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,nativeHandler(calls,resumedFrom),codec())){
            tasks.updateHealth(health(1L<<30));tasks.setExecutionAvailable(true);
            JSONObject p=program(new JSONObject().put("op","integer").put("operator","mul").put("args",new JSONArray().put(constant(70001)).put(constant(100003))));
            tasks.submit(spec("primitive",new JSONObject().put("operation","cognition.program.run").put("program",p).put("input",JSONObject.NULL)
                .put("grant",new JSONObject().put("steps",100).put("primitiveWork",1).put("memoryBytes",2L<<20)),8L<<20));
            JSONObject blocked=await(tasks,"primitive","blocked");
            check(blocked.getJSONObject("result").getJSONObject("blocker").getString("kind").equals("primitive-grant"),"Expected an actual indivisible primitive work blocker");
            String exact=blocked.getJSONObject("checkpoint").getJSONObject("nativeComputation").getJSONObject("checkpoint").toString();
            tasks.renewResourceGrant("primitive",renewal(new JSONObject().put("primitiveWork",100000),0));
            JSONObject completed=await(tasks,"primitive","completed").getJSONObject("result");
            check(completed.getLong("result")==70001L*100003L&&exact.equals(resumedFrom.get()),"Primitive renewal changed result or replayed completed operands");
            JSONObject fresh=NativeControlKernel.call(new JSONObject().put("operation","cognition.program.run").put("program",p).put("input",JSONObject.NULL)
                .put("grant",new JSONObject().put("steps",100).put("primitiveWork",100000).put("memoryBytes",2L<<20)));
            check(completed.getJSONObject("receipt").getLong("totalSteps")==fresh.getJSONObject("receipt").getLong("totalSteps")&&
                completed.getJSONObject("receipt").getLong("totalNativeWork")==fresh.getJSONObject("receipt").getLong("totalNativeWork"),"Primitive renewal counted or repeated unproved work");
            tasks.submit(spec("evidence",new JSONObject().put("operation","cognition.semantic.abduce").put("facts",new JSONArray()).put("rules",new JSONArray())
                .put("query",new JSONObject().put("predicate","qualified").put("arguments",new JSONArray().put("new-observation"))),8L<<20));
            JSONObject unknown=await(tasks,"evidence","blocked");
            check(unknown.getJSONObject("result").getString("state").equals("alternatives-enumerated")&&!unknown.getJSONObject("result").getBoolean("objectiveComplete"),
                "Missing observations became a completed objective");
            String original=unknown.toString();int before=calls.get();
            denied(()->tasks.renewResourceGrant("evidence",renewal(new JSONObject().put("steps",1000),0)),"More computation reset a missing-evidence blocker");
            denied(()->tasks.renewResourceGrant("evidence",renewal(new JSONObject().put("steps",1000),0).put("blockKind","resource-admission")
                .put("objectiveComplete",false).put("state","suspended")),"Caller labels manufactured a renewable resource continuation");
            check(tasks.task("evidence").toString().equals(original)&&calls.get()==before,"Rejected evidence renewal changed proof state or executed again");
        }
    }
    public static void main(String[] args)throws Exception{
        check(NativeControlKernel.available(),"Actual native shared library is unavailable");
        File directory=Files.createTempDirectory("control-resource-renewal-").toFile();
        memoryAndDurableCursor(new File(directory,"memory"));primitiveAndEvidenceBoundary(new File(directory,"primitive"));
        System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true)
            .put("encryptedTaskReconstruction",true).put("resourceRenewalSchema",SCHEMA).put("androidDeviceExecuted",false));
    }
}
