package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.file.Files;
import java.security.Security;
import java.util.concurrent.TimeUnit;

/** Actual application/source store/task encryption/Rust JNI path. Android
 * services and KeyStore are explicit host doubles, not device qualification. */
public final class ControlIntellectualAcquisitionJniTest {
    private static int checks;
    private static void check(boolean value,String reason){checks++;if(!value)throw new AssertionError(reason);}
    private interface Checked{void run()throws Exception;}
    private static void denied(Checked operation,String reason)throws Exception{
        boolean rejected=false;try{operation.run();}catch(IllegalArgumentException|IllegalStateException|SecurityException expected){rejected=true;}
        check(rejected,reason);
    }
    private static ControlCognitiveTasks tasks(ControlCognitionRuntime runtime)throws Exception{
        java.lang.reflect.Field field=ControlCognitionRuntime.class.getDeclaredField("tasks");field.setAccessible(true);return (ControlCognitiveTasks)field.get(runtime);
    }
    private static JSONObject phase(ControlCognitionRuntime runtime,String id,String phase)throws Exception{
        long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(60);
        while(System.nanoTime()<end){JSONObject row=tasks(runtime).task(id);
            if(!row.getBoolean("workerActive")&&"blocked".equals(row.optString("status"))&&phase.equals(row.optJSONObject("result")==null?"":row.getJSONObject("result").optString("phase")))return row;
            if("failed".equals(row.optString("status")))throw new AssertionError("Application acquisition failed: "+row);
            Thread.sleep(5);
        }throw new AssertionError("Actual acquisition did not reach "+phase+": "+tasks(runtime).task(id));
    }
    private static JSONObject source(String root,JSONObject body)throws Exception{
        return new JSONObject().put("sourceRoot",root).put("inputTypes",new JSONObject().put("/x","integer").put("/y","integer"))
            .put("program",new JSONObject().put("schema","asterion.program/1").put("numericPolicy","strict-reference-v1").put("body",body));
    }
    private static JSONObject input(String path)throws Exception{return new JSONObject().put("op","input").put("path",path);}
    private static JSONObject observation(String id,long x,long y,long output,String partition)throws Exception{
        return new JSONObject().put("id",id).put("sourceRoot","acquisition-fixture:"+id).put("input",new JSONObject().put("x",x).put("y",y))
            .put("output",output).put("partition",partition);
    }
    private static JSONObject advance(String action)throws Exception{return new JSONObject().put("action",action);}
    private static JSONObject request(JSONObject evidence)throws Exception{return new JSONObject().put("operation","work.acquire.advance").put("id","native-acquisition").put("advance",evidence);}
    private static void close(ControlCognitionRuntime runtime)throws Exception{
        runtime.detach();tasks(runtime).close();java.lang.reflect.Field singleton=ControlCognitionRuntime.class.getDeclaredField("instance");singleton.setAccessible(true);singleton.set(null,null);
    }
    public static void main(String[] args)throws Exception{
        check(NativeControlKernel.available(),"Actual native shared library unavailable");
        Security.addProvider(new ControlRuntimeNativeJniTest.TestProvider());
        Context context=new Context(Files.createTempDirectory("control-acquisition-jni-").toFile());
        ControlCognitionRuntime first=ControlCognitionRuntime.get(context);first.attach();
        JSONObject q=new JSONObject().put("operation","cognition.acquire.start").put("objectiveId","derive-input-relationship")
            .put("project","Acquisition fixture").put("conversation_id","acquisition-fixture-conversation")
            .put("corpus",new JSONArray().put(source("original:x",input("/x"))).put(source("original:y",input("/y"))))
            .put("observations",new JSONArray().put(observation("fit1",2,3,5,"fit")).put(observation("fit2",4,7,11,"fit")))
            .put("resultType","integer").put("memory_bytes",256L<<20).put("grant",new JSONObject().put("steps",31).put("memoryBytes",64L<<20));
        first.submit(new JSONObject().put("id","native-acquisition").put("objective","Acquire and independently assess a missing operational relation").put("request",q));
        JSONObject gap=phase(first,"native-acquisition","needs-evidence");
        check(!gap.getBoolean("objectiveComplete")&&gap.getJSONObject("result").getJSONObject("gap").getString("kind").equals("operational-construction-gap"),"Missing source was falsely completed");
        String oldCursor=gap.getJSONObject("checkpoint").toString();
        denied(()->first.execute(request(advance("sources").put("checkpoint",new JSONObject()))),"Public evidence replaced a private continuation");
        check(tasks(first).task("native-acquisition").getJSONObject("checkpoint").toString().equals(oldCursor),"Rejected injection mutated retained work");
        JSONObject addition=source("placeholder",new JSONObject().put("op","integer").put("operator","add").put("args",new JSONArray().put(input("/x")).put(input("/y"))));
        JSONObject retained=first.execute(new JSONObject().put("operation","source.acquire").put("content",addition.getJSONObject("program").toString())
            .put("project","Acquisition fixture").put("conversation_id","acquisition-fixture-conversation").put("title","Original sum procedure fixture").put("analyze_source",false));
        String sourceId=retained.getString("source_id");addition.put("sourceRoot",sourceId);
        first.execute(request(advance("sources").put("corpus",new JSONArray().put(addition))));
        JSONObject candidate=phase(first,"native-acquisition","awaiting-assessment");
        check(candidate.getLong("acquisitionTransitions")==1&&candidate.getJSONObject("request").getJSONObject("hostEvidenceDependencies").getJSONArray("source_ids").toString().contains(sourceId),"Fresh source did not receive the application's actual evidence closure");
        String candidateDigest=candidate.getJSONObject("result").getJSONObject("candidate").getString("programDigest");
        String frozenCursor=candidate.getJSONObject("checkpoint").getJSONObject("nativeComputation").getJSONObject("checkpoint").getString("digest");
        close(first);
        ControlCognitionRuntime restored=ControlCognitionRuntime.get(context);restored.attach();
        JSONObject recovered=phase(restored,"native-acquisition","awaiting-assessment");
        check(frozenCursor.equals(recovered.getJSONObject("checkpoint").getJSONObject("nativeComputation").getJSONObject("checkpoint").getString("digest")),"Application reconstruction changed the frozen candidate state");
        JSONArray independent=new JSONArray().put(observation("independent1",-11,4,-7,"evaluation")).put(observation("independent2",37,9,46,"evaluation"));
        restored.execute(request(advance("assess").put("cases",independent)));
        JSONObject assessed=phase(restored,"native-acquisition","assessed"),result=assessed.getJSONObject("result");
        check(result.getJSONObject("assessment").getBoolean("passed"),"Independent actual JNI assessment did not pass");
        check(result.getJSONObject("candidate").getString("programDigest").equals(candidateDigest),"Independent assessment changed the candidate being assessed");
        check(result.getBoolean("computationComplete")&&!result.getBoolean("objectiveComplete")&&!result.getBoolean("activationAuthorized"),"Finite assessment authorized a broader objective or source activation");
        denied(()->restored.execute(request(advance("observe").put("observations",new JSONArray().put(observation("independent1",-11,4,-7,"fit"))))),"Protected evaluation was fed back into construction");
        restored.execute(request(advance("reuse")));
        long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(60);JSONObject reused=null;
        while(System.nanoTime()<end){JSONObject row=tasks(restored).task("native-acquisition");
            if(!row.getBoolean("workerActive")&&row.optJSONObject("result")!=null&&"acquired".equals(row.getJSONObject("result").optString("state"))){reused=row;break;}
            if("failed".equals(row.optString("status")))throw new AssertionError(row);Thread.sleep(5);
        }
        check(reused!=null,"Independently checked procedure was not available to native source acquisition");
        check(reused.getJSONObject("result").getJSONObject("grammar").toString().contains(sourceId),"Reusable competence lost its original dependency");
        restored.execute(new JSONObject().put("operation","source.delete").put("id",sourceId));
        check(!restored.snapshot().toString().contains(candidateDigest),"Deleting the original source retained its constructed candidate or dependent result");
        close(restored);
        System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true).put("applicationRuntimeExecuted",true)
            .put("encryptedTaskReconstruction",true).put("platformServices","explicit host doubles").put("androidDeviceExecuted",false)
            .put("evidenceScope","attributed computational regression observations; no physical scientific measurement claim").put("generalIntelligenceQualified",false));
    }
}
