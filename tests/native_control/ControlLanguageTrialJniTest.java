package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.nio.file.Files;
import java.security.Security;
import java.util.concurrent.TimeUnit;

/** Actual retained native candidate, host-pinned isolated conversation trial,
 * and original evidence revocation. Not an external AI or phone test. */
public final class ControlLanguageTrialJniTest{
    private static int checks;
    private static void check(boolean value,String reason){checks++;if(!value)throw new AssertionError(reason);}
    private static ControlCognitiveTasks tasks(ControlCognitionRuntime runtime)throws Exception{
        var field=ControlCognitionRuntime.class.getDeclaredField("tasks");field.setAccessible(true);return(ControlCognitiveTasks)field.get(runtime);
    }
    private static JSONObject terminal(ControlCognitiveTasks work,String id)throws Exception{
        long until=System.nanoTime()+TimeUnit.SECONDS.toNanos(90);
        while(System.nanoTime()<until){
            JSONObject task=work.task(id);String status=task.optString("status");
            if("completed".equals(status)||"failed".equals(status)||("blocked".equals(status)&&task.has("result")))return task;
            Thread.sleep(10);
        }
        throw new AssertionError("Native model work did not settle: "+work.task(id).optString("status"));
    }
    private static String retain(ControlCognitionRuntime runtime,String name,String text)throws Exception{
        return runtime.execute(new JSONObject().put("operation","source.acquire").put("project","Native trial")
            .put("title",name).put("uri","fixture:"+name).put("retention","project").put("analyze_source",false)
            .put("content",text)).getString("source_id");
    }
    public static void main(String[] args)throws Exception{
        check(NativeControlKernel.available(),"Actual Rust JNI library is unavailable");
        Security.addProvider(new ControlRuntimeNativeJniTest.TestProvider());
        Context context=new Context(Files.createTempDirectory("native-language-trial-").toFile());
        ControlCognitionRuntime runtime=ControlCognitionRuntime.get(context);runtime.attach();
        String fit=retain(runtime,"fit","Original lexical review observation.");
        String independent=retain(runtime,"independent","Independent execution observation.");
        JSONObject seed=runtime.execute(new JSONObject().put("operation","cognition.language.bootstrap")).getJSONObject("model");
        JSONObject program=new JSONObject("{\"schema\":\"asterion.program/1\",\"numericPolicy\":\"strict-reference-v1\",\"body\":{\"op\":\"record\",\"fields\":{\"task\":{\"op\":\"const\",\"value\":\"review\"},\"item\":{\"op\":\"input\"}}}}");
        JSONObject lexical=new JSONObject().put("sourceWork","owner-fixture:lexical").put("sourceRoots",new JSONArray().put(fit))
            .put("text","Review").put("lexicalSpan",new JSONArray().put(0).put(6)).put("lexeme","fixture:review")
            .put("lemma","review").put("language","en").put("category","utterance").put("features",new JSONObject().put("language","en"));
        JSONObject ground=new JSONObject().put("operation","cognition.language.ground").put("project","Native trial").put("model",seed)
            .put("lexicalEvidence",new JSONArray().put(lexical)).put("candidates",new JSONArray().put(new JSONObject().put("program",program)))
            .put("sourceDependencies",new JSONArray().put(fit).put(independent))
            .put("observations",new JSONArray().put(new JSONObject().put("id","fit").put("sourceRoot",fit).put("partition","fit")
                .put("input","alpha").put("output",new JSONObject().put("task","review").put("item","alpha"))))
            .put("evaluation",new JSONArray().put(new JSONObject().put("id","evaluation").put("sourceRoot",independent).put("partition","evaluation")
                .put("input","beta").put("output",new JSONObject().put("task","review").put("item","beta"))))
            .put("grant",new JSONObject().put("steps",50000).put("executionSteps",50000).put("memoryBytes",128L<<20));
        String candidateId=runtime.submit(new JSONObject().put("objective","Observe native lexical operational evidence").put("request",ground));
        ControlCognitiveTasks work=tasks(runtime);JSONObject candidate=terminal(work,candidateId),result=candidate.getJSONObject("result");
        check("grounded-within-observations".equals(result.opt("state"))&&result.getJSONArray("supportedCandidateIndices").length()==1,
            "The native concept was not grounded within independent observations");
        JSONObject model=result.getJSONObject("model");String revision=model.getString("revision");
        boolean refused=false;try{runtime.submitLanguageTrial(candidateId,"0".repeat(64),"Control uses Knowledge.","en");}
        catch(SecurityException expected){refused=true;}
        check(refused,"A changed model revision was admitted");
        String trialId=runtime.submitLanguageTrial(candidateId,revision,"Control uses Knowledge.","en");
        JSONObject trial=terminal(work,trialId),answer=trial.getJSONObject("result"),request=trial.getJSONObject("request");
        check("completed".equals(trial.opt("status"))&&"Control uses Knowledge.".equals(answer.opt("answer")),"The retained trial did not produce the actual native answer");
        check(revision.equals(answer.getJSONObject("context").opt("modelRevision"))&&Boolean.FALSE.equals(answer.opt("candidateModelActivated"))&&
            Boolean.FALSE.equals(answer.opt("candidateModelChanged"))&&Boolean.TRUE.equals(answer.opt("trialIsolated")),"Trial substituted or activated a different model");
        JSONObject cursor=trial.getJSONObject("checkpoint").getJSONObject("nativeComputation");
        check(!request.has("model")&&!cursor.has("model")&&!cursor.getJSONObject("checkpoint").getJSONObject("value").has("model"),
            "The exact original model was copied into the trial's durable cursor");
        refused=false;try{runtime.submit(new JSONObject().put("objective","Spoof trial admission").put("request",request));}
        catch(SecurityException expected){refused=true;}
        check(refused,"Generic task submission admitted host-owned candidate pins");
        check(Boolean.FALSE.equals(answer.getJSONObject("grounding").opt("worldEffectsExecuted")),"An isolated trial acquired external execution authority");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",fit));
        refused=false;try{work.task(trialId);}catch(IllegalArgumentException expected){refused=true;}
        check(refused,"Revocation left a dependent model trial accessible");
        System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true)
            .put("androidDeviceExecuted",false).put("generalIntelligenceQualified",false));
    }
}
