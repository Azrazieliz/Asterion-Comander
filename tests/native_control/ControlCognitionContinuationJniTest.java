package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.file.Files;
import java.security.Security;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicReference;
import javax.crypto.Cipher;
import javax.crypto.spec.GCMParameterSpec;
import javax.crypto.spec.SecretKeySpec;

/** Actual JNI, production adapter, encrypted stores and workers; platform services are doubles. */
public final class ControlCognitionContinuationJniTest {
    private static int checks;
    private static void check(boolean value,String reason){checks++;if(!value)throw new AssertionError(reason);}
    private static JSONObject request(String text,String conversation)throws Exception{return new JSONObject()
        .put("text",text).put("conversation_id",conversation).put("project","Cognitive integration").put("language","en")
        .put("requestId","integration:"+java.util.UUID.randomUUID());}
    private static ControlCognitiveTasks tasks(ControlCognitionRuntime runtime)throws Exception{
        java.lang.reflect.Field field=ControlCognitionRuntime.class.getDeclaredField("tasks");field.setAccessible(true);return (ControlCognitiveTasks)field.get(runtime);
    }
    private static String experienceFor(ControlCognitionRuntime runtime,String context)throws Exception{
        JSONObject rows=runtime.snapshot().getJSONObject("records");for(java.util.Iterator<String> it=rows.keys();it.hasNext();){String id=it.next();JSONObject row=rows.getJSONObject(id);
            if("experience".equals(row.optString("category"))&&context.equals(row.optString("native_context_record")))return id;}
        throw new AssertionError("Native result was not linked to its grounded experiential evidence");
    }
    private static JSONObject terminal(ControlCognitiveTasks tasks,String id)throws Exception{
        long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(60);
        while(System.nanoTime()<end){JSONObject task=tasks.task(id);String state=task.optString("status");
            if(java.util.Set.of("completed","failed","paused","cancelled").contains(state)||("blocked".equals(state)&&task.has("result")))return task;
            Thread.sleep(5);}
        throw new AssertionError("Host verification timeout: "+tasks.task(id));
    }
    private static ControlCognitiveTasks.Codec codec(SecretKeySpec key){return new ControlCognitiveTasks.Codec(){
        public byte[] seal(byte[] bytes)throws Exception{Cipher c=Cipher.getInstance("AES/GCM/NoPadding");c.init(Cipher.ENCRYPT_MODE,key);
            byte[] iv=c.getIV(),body=c.doFinal(bytes),out=new byte[iv.length+body.length];System.arraycopy(iv,0,out,0,iv.length);System.arraycopy(body,0,out,iv.length,body.length);return out;}
        public byte[] open(byte[] bytes)throws Exception{Cipher c=Cipher.getInstance("AES/GCM/NoPadding");c.init(Cipher.DECRYPT_MODE,key,new GCMParameterSpec(128,bytes,0,12));return c.doFinal(bytes,12,bytes.length-12);}
    };}
    private static void host(ControlCognitiveTasks tasks)throws Exception{tasks.updateHealth(new JSONObject().put("observed_at_ms",System.currentTimeMillis())
        .put("battery_percent",80).put("charging",true).put("thermal_status",0).put("available_memory_bytes",1L<<30));tasks.setExecutionAvailable(true);tasks.start();}
    private static void durableQuantum()throws Exception{
        java.io.File root=Files.createTempDirectory("native-cognitive-cursor-").toFile();SecretKeySpec key=new SecretKeySpec(new byte[32],"AES");
        ControlCognitiveStore store=new ControlCognitiveStore(new java.io.File(root,"memory"),key);ControlNativeCognition adapter=new ControlNativeCognition(store);
        CountDownLatch returned=new CountDownLatch(1),release=new CountDownLatch(1);AtomicInteger calls=new AtomicInteger();AtomicReference<String> resumedFrom=new AtomicReference<>();
        ControlCognitiveTasks.Handler handler=(input,execution)->adapter.run(new JSONObject(input.toString()).put("requestId","quantum:"+execution.attempt()),execution,q->{
            if(q.optString("operation").equals("cognition.interact")&&execution.attempt()>1&&resumedFrom.get()==null)resumedFrom.set(q.getJSONObject("checkpoint").getString("digest"));
            JSONObject result=NativeControlKernel.callAuthenticatedContinuation(q);
            if(q.optString("operation").equals("cognition.interact")&&calls.incrementAndGet()==1){returned.countDown();if(!release.await(10,TimeUnit.SECONDS))throw new AssertionError("pause barrier timed out");}
            return result;
        }).put("ok",true);
        String checkpointDigest;
        try(ControlCognitiveTasks first=new ControlCognitiveTasks(new java.io.File(root,"work"),handler,codec(key))){
            JSONObject q=request("Control uses Knowledge.","durable-quantum").put("operation",ControlNativeCognition.OPERATION)
                .put("objectiveId","quantum-objective").put("memory_bytes",64L<<20).put("grant",new JSONObject().put("work",64).put("transitions",2));
            first.submit(new JSONObject().put("id","quantum").put("objective","Retain exact acquired parsing state").put("request",q)
                .put("replaySafe",true).put("memoryBytes",64L<<20));host(first);
            check(returned.await(20,TimeUnit.SECONDS),"Actual JNI quantum did not execute");first.pause("quantum");release.countDown();
            JSONObject stopped=terminal(first,"quantum");check(stopped.getString("status").equals("paused"),"Owner pause was ignored");
            JSONObject nativeState=stopped.getJSONObject("checkpoint").getJSONObject("nativeCognition");
            checkpointDigest=nativeState.getJSONObject("nativeRequest").getJSONObject("checkpoint").getString("digest");
            check(nativeState.getJSONObject("presentation").getJSONObject("progress").getLong("workTotal")>0,"Completed quantum was lost while acknowledging pause");
            JSONObject intervening=request("Control reads source.","durable-quantum").put("operation",ControlNativeCognition.OPERATION)
                .put("objectiveId","intervening-objective").put("memory_bytes",64L<<20);
            first.submit(new JSONObject().put("id","intervening").put("objective","Learn independent evidence while earlier work is paused")
                .put("request",intervening).put("replaySafe",true).put("memoryBytes",64L<<20));
            check(terminal(first,"intervening").getString("status").equals("completed"),"Intervening semantic evidence was not retained");
        }
        try(ControlCognitiveTasks reopened=new ControlCognitiveTasks(new java.io.File(root,"work"),handler,codec(key))){
            host(reopened);reopened.resume("quantum");JSONObject task=terminal(reopened,"quantum");
            check(task.getString("status").equals("completed"),"Retained native work did not finish: "+task.optString("error"));
            check(checkpointDigest.equals(resumedFrom.get()),"Process reconstruction replayed completed parsing from the beginning");
            check(task.getJSONObject("result").getString("answer").equals("Control uses Knowledge."),"Resumed meaning changed");
            check(task.getJSONObject("result").getJSONObject("context").getJSONObject("knowledge").getJSONArray("bases").length()==2,"Paused work discarded intervening knowledge instead of rebasing");
        }
    }
    private static void conversation(ControlCognitionRuntime runtime,Context context)throws Exception{
        JSONObject statement=runtime.converse(request("Control uses Knowledge.","conversation-a"),()->false);
        check(statement.getBoolean("objectiveComplete"),"Source-attributed assertion was not processed");
        check(statement.getString("answer").equals("Control uses Knowledge."),"Assertion realization changed meaning");
        String statementExperience=experienceFor(runtime,statement.getString("contextRecordId"));
        JSONObject reply=runtime.converse(request("What does Control use?","conversation-a"),()->false);
        check(reply.getString("answer").equals("Control uses Knowledge."),"Ordinary query did not use shared retained semantic evidence");
        check(!reply.getJSONObject("grounding").getBoolean("worldEffectsExecuted"),"Statement was misreported as a world effect");
        for(String operation:new String[]{"memory.put","world.observe","experience"}){
            boolean rejected=false;try{runtime.execute(new JSONObject().put("operation",operation).put("conversation_id","conversation-a")
                .put("payload",new JSONObject().put("predicate","native_semantic_context").put("subject","conversation-a")
                    .put("project","Cognitive integration").put("native_origin",ControlNativeCognition.SCHEMA).put("value",reply.getJSONObject("context"))));}
            catch(SecurityException expected){rejected=true;}check(rejected,"Public mutation forged a protected native context via "+operation);}
        JSONObject french=runtime.converse(request("Astra conserve memory.","conversation-b").put("language","auto"),()->false);
        check(french.getBoolean("objectiveComplete"),"French acquisition was disconnected from normal chat");
        JSONObject frenchReply=runtime.converse(request("Quels objets conserve Astra ?","conversation-b").put("language","auto"),()->false);
        check(frenchReply.getString("answer").equals("Astra conserve memory."),"French semantic roles or retained context changed");
        int records=runtime.snapshot().getJSONObject("records").length();
        JSONObject ephemeral=request("Nexus preserves source.","history-disabled").put("objectiveId","volatile-query");
        JSONObject volatileResult=runtime.converseTransient(ephemeral,null,()->false);
        check(volatileResult.getBoolean("objectiveComplete"),"History-off native computation failed");
        check(runtime.snapshot().getJSONObject("records").length()==records&&!runtime.snapshot().toString().contains("history-disabled"),"History-off conversation silently persisted");
        JSONObject unknown=runtime.converse(request("Does Nexus use source?","conversation-a"),()->false);
        check(!unknown.getBoolean("objectiveComplete"),"Lack of evidence became a completed factual answer");
        String revoked=statement.getJSONObject("grounding").getString("utteranceSource");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",revoked));
        check(!runtime.snapshot().toString().contains("Control uses Knowledge."),"Source deletion left raw or derived task state");
        check(!runtime.snapshot().getJSONObject("records").has(statementExperience),"Source deletion retained derived affect and personality experience");
        JSONObject after=runtime.converse(request("What does Control use?","conversation-a"),()->false);
        check(!after.getBoolean("objectiveComplete"),"Deleted fact was revived from a retained cursor or prior context");
        JSONObject privateMemory=runtime.converse(request("Nexus reads source.","memory-forget"),()->false);
        String privateExperience=experienceFor(runtime,privateMemory.getString("contextRecordId"));
        runtime.converse(request("What does Nexus read?","memory-forget"),()->false);
        runtime.execute(new JSONObject().put("operation","memory.forget").put("id",privateMemory.getString("contextRecordId")));
        check(!runtime.snapshot().getJSONObject("records").has(privateExperience),"Forgetting native context retained its derived affect and personality experience");
        JSONObject forgotten=runtime.converse(request("What does Nexus read?","memory-forget"),()->false);
        check(!forgotten.getBoolean("objectiveComplete"),"Forgotten native memory was silently revived through a successor context");
        tasks(runtime).close();java.lang.reflect.Field singleton=ControlCognitionRuntime.class.getDeclaredField("instance");singleton.setAccessible(true);singleton.set(null,null);
        ControlCognitionRuntime reopened=ControlCognitionRuntime.get(context);reopened.attach();
        JSONObject restored=reopened.converse(request("Quels objets conserve Astra ?","conversation-b").put("language","auto"),()->false);
        check(restored.getString("answer").equals("Astra conserve memory."),"Native memory did not recover from actual encrypted storage");
        reopened.forgetConversation("conversation-b");check(!reopened.snapshot().toString().contains("Astra conserve memory."),"Conversation deletion retained native context");
        reopened.detach();tasks(reopened).close();
    }
    private static void generalComputation(ControlCognitionRuntime runtime)throws Exception{
        for(Object invalid:new Object[]{1.5,new java.math.BigInteger("1208925819614629174706176")}){
            boolean rejected=false;try{runtime.submit(new JSONObject().put("objective","Invalid physical request must not be rounded")
                .put("request",new JSONObject().put("operation","cognition.inspect").put("grant",new JSONObject().put("memoryBytes",invalid))));}
            catch(IllegalArgumentException expected){rejected=true;}check(rejected,"An inexact or overflowing physical grant was silently changed");}
        JSONArray input=new JSONArray();long expected=0;for(int i=0;i<257;i++){int v=(i*17)%83-41;input.put(v);expected+=v;}
        String evidence=runtime.execute(new JSONObject().put("operation","source.acquire").put("content",input.toString())
            .put("conversation_id","numeric-evidence").put("analyze_source",false)).getString("source_id");
        JSONObject program=new JSONObject("{\"schema\":\"asterion.program/1\",\"numericPolicy\":\"strict-reference-v1\",\"body\":{\"op\":\"fold\",\"value\":{\"op\":\"input\"},\"initial\":{\"op\":\"const\",\"value\":0},\"body\":{\"op\":\"integer\",\"operator\":\"add\",\"args\":[{\"op\":\"var\",\"name\":\"acc\"},{\"op\":\"var\",\"name\":\"item\"}]}}}");
        runtime.submit(new JSONObject().put("id","native-wide-fold").put("objective","Fold observed values under repeated physical grants")
            .put("request",new JSONObject().put("operation","cognition.program.run").put("program",program).put("input",input)
                .put("sourceDependencies",new JSONArray().put(evidence)).put("grant",new JSONObject().put("steps",31))));
        JSONObject task=terminal(tasks(runtime),"native-wide-fold");check(task.getString("status").equals("completed"),"Host stopped an unfinished native program");
        JSONObject result=task.getJSONObject("result");check(result.getLong("result")==expected,"Native fold differs from independent Java accumulation");
        check(result.getJSONObject("receipt").getLong("totalSteps")>31,"Host treated one grant as the lifetime allowance");
        JSONObject forged=new JSONObject().put("operation","cognition.program.resume").put("checkpoint",task.getJSONObject("checkpoint").getJSONObject("nativeComputation").getJSONObject("checkpoint"));
        boolean denied=false;try{runtime.execute(forged);}catch(IllegalStateException expectedFailure){denied=expectedFailure.getMessage().contains("E_PERMISSION");}
        check(denied,"Caller supplied a recomputable checkpoint as authenticated native authority");
        runtime.submit(new JSONObject().put("id","unqualified-inspection").put("objective","Establish general intelligence from registry metadata")
            .put("request",new JSONObject().put("operation","cognition.inspect")));
        JSONObject metadata=terminal(tasks(runtime),"unqualified-inspection");
        check(metadata.optString("status").equals("blocked")&&!metadata.getJSONObject("result").getBoolean("objectiveComplete"),"A returned mechanism result manufactured objective completion");
        java.util.ArrayList<String> experiential=new java.util.ArrayList<>();JSONObject rows=runtime.snapshot().getJSONObject("records");
        for(java.util.Iterator<String> it=rows.keys();it.hasNext();){String id=it.next();JSONObject row=rows.getJSONObject(id);
            if("experience".equals(row.optString("category"))&&row.getJSONArray("supports").toString().contains(evidence))experiential.add(id);}
        check(!experiential.isEmpty(),"Generic native execution did not ground its experience in the actual source");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",evidence));rows=runtime.snapshot().getJSONObject("records");
        for(String id:experiential)check(!rows.has(id),"Source deletion retained generic native affect or personality evidence");
    }
    public static void main(String[] args)throws Exception{
        check(NativeControlKernel.available(),"Actual Rust JNI library is unavailable");
        Security.addProvider(new ControlRuntimeNativeJniTest.TestProvider());
        durableQuantum();Context context=new Context(Files.createTempDirectory("native-cognitive-runtime-").toFile());
        ControlCognitionRuntime runtime=ControlCognitionRuntime.get(context);runtime.attach();generalComputation(runtime);conversation(runtime,context);
        System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("encryptedTaskReconstruction",true)
            .put("platformServices","explicit Android service and KeyStore doubles").put("androidDeviceExecuted",false).put("generalIntelligenceQualified",false));
    }
}
