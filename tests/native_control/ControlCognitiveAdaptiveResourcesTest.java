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

/** Actual JNI resource failures, encrypted restart, physical recovery and no
 * replay of the completed prefix. Wall-clock watchdogs belong only to tests. */
public final class ControlCognitiveAdaptiveResourcesTest {
    private static int checks;
    private static void check(boolean value,String reason){checks++;if(!value)throw new AssertionError(reason);}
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
        long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(60);
        while(System.nanoTime()<end){JSONObject row=tasks.task(id);if(status.equals(row.optString("status"))&&!row.getBoolean("workerActive"))return row;Thread.sleep(5);}
        throw new AssertionError("Expected "+status+" but found "+tasks.task(id));
    }
    private static JSONObject constant(Object value)throws Exception{return new JSONObject().put("op","const").put("value",value);}
    private static JSONObject program(JSONObject body)throws Exception{return new JSONObject().put("schema","asterion.program/1").put("numericPolicy","strict-reference-v1").put("body",body);}
    private static JSONObject spec(String id,JSONObject request,long memory)throws Exception{return new JSONObject().put("id",id)
        .put("objective","Complete actual native "+id+" computation").put("request",request.put("memory_bytes",memory))
        .put("memoryBytes",memory).put("replaySafe",true).put("resources",new JSONArray().put("adaptive-resource:"+id));}
    private static ControlCognitiveTasks.Handler nativeHandler(AtomicInteger calls,AtomicReference<String> resumedFrom){
        return (request,execution)->ControlNativeCognition.runComputation(new JSONObject(request.toString()).put("requestId","adaptive:"+execution.taskId()+":"+execution.attempt()),execution,q->{
            calls.incrementAndGet();if(execution.attempt()>1&&q.optJSONObject("checkpoint")!=null)resumedFrom.compareAndSet(null,q.getJSONObject("checkpoint").toString());
            return NativeControlKernel.callAuthenticatedContinuation(q);
        }).put("ok",true);
    }
    private static JSONObject rangeRequest(String source)throws Exception{
        return new JSONObject().put("operation","cognition.program.run").put("input",JSONObject.NULL)
            .put("program",program(new JSONObject().put("op","range").put("start",constant(0)).put("end",constant(1024))))
            .put("objectiveId","adaptive-range").put("sourceDependencies",new JSONArray().put(source))
            .put("grant",new JSONObject().put("steps",10000).put("memoryBytes",65536).put("primitiveWork",100000));
    }
    private static void memoryRecovery(File directory)throws Exception{
        AtomicInteger calls=new AtomicInteger();AtomicReference<String> resumed=new AtomicReference<>();
        ControlCognitiveTasks.Handler handler=nativeHandler(calls,resumed);
        JSONObject request=rangeRequest("original-range");String envelope,nativePrefix;long partial;
        try(ControlCognitiveTasks first=new ControlCognitiveTasks(directory,handler,codec())){
            first.setAutomaticResourceRenewal(true);first.updateHealth(health(262144));first.setExecutionAvailable(true);
            first.submit(spec("range",request,262144));JSONObject blocked=await(first,"range","blocked");
            check("waiting-physical".equals(blocked.getJSONObject("automaticResources").getString("state")),"Actual memory pressure was not retained as an automatic waiting state");
            partial=blocked.getJSONObject("result").getJSONObject("receipt").getLong("totalSteps");check(partial>10,"No completed prefix was available to preserve");
            envelope=blocked.getJSONObject("checkpoint").toString();nativePrefix=blocked.getJSONObject("checkpoint").getJSONObject("nativeComputation").getJSONObject("checkpoint").toString();
            int before=calls.get();for(int i=0;i<3;i++)first.updateHealth(health(262144));
            check(calls.get()==before&&first.task("range").getJSONObject("checkpoint").toString().equals(envelope),"Physical denial retried a zero-progress quantum or changed the cursor");
        }
        try(ControlCognitiveTasks restored=new ControlCognitiveTasks(directory,handler,codec())){
            restored.setAutomaticResourceRenewal(true);restored.updateHealth(health(262144));restored.setExecutionAvailable(true);
            JSONObject waiting=await(restored,"range","blocked");check(waiting.getJSONObject("checkpoint").toString().equals(envelope),"Encrypted restart changed the actual retained computation");
            restored.updateHealth(health(1L<<30));JSONObject done=await(restored,"range","completed"),result=done.getJSONObject("result");
            check(done.getLong("resourceRenewals")>0&&done.getJSONObject("resourceRenewal").getBoolean("automatic"),"Physical recovery did not automatically renew the existing task");
            check(nativePrefix.equals(resumed.get()),"Adaptive recovery replayed or replaced the completed native prefix");
            check(done.getJSONObject("request").getJSONObject("program").toString().equals(request.getJSONObject("program").toString()),"Adaptive grant changed program semantics");
            JSONArray values=result.getJSONArray("result");check(values.length()==1024,"Adaptive range length");
            for(int i=0;i<values.length();i++)if(values.getInt(i)!=i)throw new AssertionError("Adaptive range element "+i);
            check(true,"All retained and new range values matched");
            JSONObject fresh=NativeControlKernel.call(new JSONObject(request.toString()).put("grant",new JSONObject().put("steps",10000).put("memoryBytes",8L<<20).put("primitiveWork",100000)));
            check(result.getJSONObject("receipt").getLong("totalSteps")==fresh.getJSONObject("receipt").getLong("totalSteps"),"Automatic renewal repeated completed native instructions");
            check(result.getJSONObject("receipt").getLong("totalSteps")>partial,"Retained native work did not advance");
        }
    }
    private static void primitiveEvidenceAndDeletion(File directory)throws Exception{
        AtomicInteger calls=new AtomicInteger();AtomicReference<String> resumed=new AtomicReference<>();
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,nativeHandler(calls,resumed),codec())){
            tasks.setAutomaticResourceRenewal(true);tasks.updateHealth(health(1L<<30));tasks.setExecutionAvailable(true);
            JSONObject p=program(new JSONObject().put("op","integer").put("operator","mul").put("args",new JSONArray().put(constant(70001)).put(constant(100003))));
            tasks.submit(spec("primitive",new JSONObject().put("operation","cognition.program.run").put("program",p).put("input",JSONObject.NULL)
                .put("grant",new JSONObject().put("steps",100).put("primitiveWork",1).put("memoryBytes",2L<<20)),8L<<20));
            JSONObject done=await(tasks,"primitive","completed"),result=done.getJSONObject("result");
            check(result.getLong("result")==70001L*100003L&&done.getLong("resourceRenewals")>0,"Actual primitive budget did not adaptively recover");
            JSONObject fresh=NativeControlKernel.call(new JSONObject().put("operation","cognition.program.run").put("program",p).put("input",JSONObject.NULL)
                .put("grant",new JSONObject().put("steps",100).put("primitiveWork",100000).put("memoryBytes",2L<<20)));
            check(result.getJSONObject("receipt").getLong("totalSteps")==fresh.getJSONObject("receipt").getLong("totalSteps"),"Adaptive primitive replayed operand execution");
            check(result.getJSONObject("receipt").getLong("totalNativeWork")==fresh.getJSONObject("receipt").getLong("totalNativeWork"),"Unsuccessful primitive attempts became proved native work");
            tasks.submit(spec("evidence",new JSONObject().put("operation","cognition.semantic.abduce").put("facts",new JSONArray()).put("rules",new JSONArray())
                .put("query",new JSONObject().put("predicate","qualified").put("arguments",new JSONArray().put("new-observation"))),8L<<20));
            JSONObject missing=await(tasks,"evidence","blocked");int before=calls.get();
            for(int i=0;i<3;i++)tasks.updateHealth(health(1L<<30));
            check(missing.getJSONObject("result").getString("state").equals("alternatives-enumerated")&&!missing.has("resourceRenewals")&&calls.get()==before,"Missing evidence was retried as a physical budget problem");
            tasks.updateHealth(health(262144));tasks.submit(spec("deleted",rangeRequest("removed-range-source"),262144));await(tasks,"deleted","blocked");
            tasks.discardSource("removed-range-source");before=calls.get();tasks.updateHealth(health(1L<<30));
            check(calls.get()==before,"Automatic resource recovery resumed source-deleted computation");
        }
    }
    private static void corpusResourceStops()throws Exception{
        String operation="cognition.language.learn";
        JSONObject memory=new JSONObject().put("state","suspended").put("suspension","induction-resource")
            .put("reason","memory").put("progress",new JSONObject().put("residentEstimateBytes",4000000));
        ControlNativeCognition.normalizeTypedResourceStop(operation,memory,2000000,50000000);
        check(memory.getJSONObject("blocker").getLong("minimumMemoryBytes")==4000000,"Native corpus resident minimum not retained");
        JSONObject exhausted=new JSONObject().put("state","suspended").put("suspension","selection-resource").put("reason","primitive-grant");
        ControlNativeCognition.normalizeTypedResourceStop(operation,exhausted,2000000,50000000);
        check(exhausted.getJSONObject("blocker").getLong("requestedPrimitiveWork")==75000000,"Corpus grant not based on actual primitive work");
        for(String reason:new String[]{"source-checkpoint","cancelled","work"}){
            JSONObject stop=new JSONObject().put("state","suspended").put("suspension",reason).put("reason",reason);
            ControlNativeCognition.normalizeTypedResourceStop(operation,stop,2000000,50000000);
            check(!stop.has("blocker"),"A source fence or cancellation became a resource proposal");
        }
        JSONObject fixed=new JSONObject().put("state","suspended").put("suspension","induction-resource").put("reason","primitive-grant")
            .put("policyBoundary",new JSONObject().put("renewableByPrimitiveGrant",false));
        ControlNativeCognition.normalizeTypedResourceStop(operation,fixed,2000000,50000000);
        check(!fixed.has("blocker"),"Fixed native boundary became a renewable grant");
    }
    private static void growingSearchResourceHeadroom(File directory)throws Exception{
        try(ControlCognitiveTasks work=new ControlCognitiveTasks(directory,(request,execution)->new JSONObject(),codec())){
            long old=16L<<20,minimum=old+4096;JSONObject grant=new JSONObject().put("memoryBytes",old),blocker=new JSONObject().put("kind","memory").put("minimumMemoryBytes",minimum);
            work.updateHealth(health(1L<<30));JSONObject decision=work.transientRenewal(grant,old*4,blocker);
            check("renew".equals(decision.opt("state"))&&decision.getJSONObject("renewal").getJSONObject("grant").getLong("memoryBytes")>=old*2&&decision.getLong("nativeMinimumMemoryBytes")==minimum,"Tiny native frontier growth repeatedly received only its minimum memory");
            work.updateHealth(health(80L<<20));JSONObject bounded=work.transientRenewal(grant,old*4,blocker);
            check("renew".equals(bounded.opt("state"))&&bounded.getJSONObject("renewal").getLong("memoryBytes")<= (80L<<20)&&bounded.getJSONObject("renewal").getJSONObject("grant").getLong("memoryBytes")>=minimum,"Renewal headroom overrode physical memory admission");
            work.updateHealth(health(60L<<20));check("waiting-physical".equals(work.transientRenewal(grant,old*4,blocker).opt("state")),"Renewal attempted a physically impossible memory grant");
        }
    }
    public static void main(String[] args)throws Exception{
        check(NativeControlKernel.available(),"Actual native shared library required");
        File directory=Files.createTempDirectory("control-adaptive-resources-").toFile();
        corpusResourceStops();growingSearchResourceHeadroom(new File(directory,"headroom"));memoryRecovery(new File(directory,"memory"));primitiveEvidenceAndDeletion(new File(directory,"other"));
        System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true)
            .put("automaticResourceRenewal",true).put("encryptedTaskReconstruction",true).put("androidDeviceExecuted",false));
    }
}
