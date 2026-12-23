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
    private static JSONObject atom(String predicate,String...arguments)throws Exception{return new JSONObject().put("predicate",predicate).put("arguments",new JSONArray(java.util.List.of(arguments))).put("negative",false);}
    private static JSONObject transition(String id,String source,String object)throws Exception{
        JSONObject available=atom("available",object);
        return new JSONObject().put("id",id).put("source",source).put("action",new JSONObject().put("activate",object))
            .put("before",new JSONArray().put(available)).put("after",new JSONArray().put(available).put(atom("use","control",object)));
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
        String one=retain(runtime,"transition-one","Original observed source usage transition."),two=retain(runtime,"transition-two","Original observed knowledge usage transition."),held=retain(runtime,"transition-held","Independent usage transition evidence.");
        JSONObject learn=new JSONObject().put("operation","cognition.plan.learn").put("project","Native trial")
            .put("observations",new JSONArray().put(transition("one",one,"source")).put(transition("two",two,"knowledge")))
            .put("validation",new JSONArray().put(transition("held",held,"new-tool"))).put("sourceDependencies",new JSONArray().put(one).put(two).put(held));
        String learnedId=runtime.submit(new JSONObject().put("objective","Learn observed project transition").put("request",learn));
        JSONObject learned=terminal(work,learnedId),learnedResult=learned.getJSONObject("result");
        check("generalized-and-validated-on-supplied-evidence".equals(learnedResult.opt("state"))&&learnedResult.getBoolean("allMatchingBindingsChecked"),"Native transition learning failed: "+learnedResult);
        String operatorDigest=ControlCognitiveTasks.requestSha256(learnedResult.getJSONObject("operator"));
        JSONArray conditions=new JSONArray().put(atom("available","nexus"));
        refused=false;try{runtime.submitTransitionTrial(learnedId,"0".repeat(64),"Use Nexus.","en",conditions);}catch(SecurityException expected){refused=true;}
        check(refused,"Changed transition candidate digest was admitted");
        String planId=runtime.submitTransitionTrial(learnedId,operatorDigest,"Use Nexus.","en",conditions);
        JSONObject planning=terminal(work,planId),plan=planning.getJSONObject("result");
        check("awaiting-action".equals(plan.opt("state"))&&plan.getJSONObject("answers").getBoolean("conditional")&&
            "source-conditional".equals(plan.getJSONObject("answers").opt("planningProjection")),"Retained transition did not produce an ordinary conditional plan: "+plan);
        check(plan.getJSONObject("plan").getJSONObject("verification").getBoolean("verified")&&!plan.getBoolean("objectiveComplete")&&
            !plan.getBoolean("externalEffectsAuthorized")&&plan.getBoolean("trialIsolated"),"Hypothetical plan acquired authority or lost isolation");
        JSONObject planRequest=planning.getJSONObject("request");check(!planRequest.has("operators"),"Original task specification contained untrusted transition bytes");
        refused=false;try{runtime.submit(new JSONObject().put("objective","Spoof transition selection").put("request",planRequest));}catch(SecurityException expected){refused=true;}
        check(refused,"Generic submission admitted host-owned retained transition pins");
        // A selected Work result can now supply the same transition to the
        // actual reviewed ordinary Chat, together with a separate condition.
        String resultDigest=ControlCognitiveTasks.requestSha256(learnedResult);
        ControlWorkEvidence.Admission reviewed=runtime.reviewedWork("Native trial","combined-transition-chat",learnedId,resultDigest);
        check("reviewed-transition-work".equals(reviewed.evidence().opt("kind"))&&reviewed.lease().current(),"Assessed transition was not available as an exact reviewed Work source");
        String conditionText="Owner-provided hypothetical availability of Nexus for this planning exercise.";
        String conditionRoot=retain(runtime,"transition-independent-context",conditionText);
        String conditionDigest=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(conditionText.getBytes(java.nio.charset.StandardCharsets.UTF_8)));
        JSONObject premise=new JSONObject().put("sourceRoot",conditionRoot).put("sourceRevision",conditionDigest).put("sourceSha256",conditionDigest)
            .put("kind","typed-observation").put("text",conditionText).put("facts",new JSONArray().put(new JSONObject().put("id","separate-context-condition")
                .put("atom",atom("available","nexus")).put("epistemic","hypothesis").put("sources",new JSONArray().put(conditionRoot))));
        JSONObject chat=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project","Native trial").put("conversation_id","combined-transition-chat")
            .put("objectiveId","combined-transition-objective").put("requestId","combined-transition-objective").put("language","en").put("text","Use Nexus.");
        JSONObject missing=runtime.converseReviewedEvidence(chat,null,new JSONArray().put(reviewed.evidence()),reviewed.lease()::current,false,()->false);
        JSONObject missingAnswers=missing.getJSONObject("answers"),gap=missingAnswers.getJSONObject("evidenceGap");
        String research=ControlCognitivePresentation.nativeResearchQuery(missing);
        check("planning-evidence-required".equals(missingAnswers.opt("status"))&&"available".equals(gap.getJSONObject("candidateObservation").opt("predicate"))&&
            "observe-precondition".equals(gap.getJSONObject("candidateObservationScope").opt("requirementKind"))&&research!=null&&research.toLowerCase(java.util.Locale.ROOT).contains("nexus")&&
            !missing.getBoolean("externalEffectsAuthorized")&&!missing.getBoolean("objectiveComplete"),"Actual failed planning did not formulate a source-specific research prerequisite: "+missing.opt("answers"));
        JSONObject forged=new JSONObject(missing.toString());
        forged.getJSONObject("answers").getJSONObject("evidenceGap").getJSONObject("candidateObservation").put("predicate","unrelated");
        check(ControlCognitivePresentation.nativeResearchQuery(forged)==null,"Unrelated planning requirement was accepted as an actual native research proposal");
        check(missing.getJSONObject("context").getJSONArray("reviewedTransitionPins").length()==1,"Native reviewed turn did not retain the exact transition Work identity");
        // Exercise the production history envelope with the actual retained
        // native context. Android Keystore/SQLite remain device-specific.
        JSONObject historyPins=new JSONObject().put("project",new JSONArray()).put("repositories",new JSONArray())
            .put("work",missing.getJSONObject("context").getJSONArray("reviewedTransitionPins")).put("backing",new JSONArray().put(one).put(two).put(held));
        JSONObject durable=ControlReviewedContinuation.create("Native trial","combined-transition-chat","delivered-reply",
            missing.getJSONObject("context"),historyPins,missing);
        check(durable!=null&&!durable.getJSONObject("body").getJSONObject("context").has("model")&&ControlReviewedContinuation.dependencies(durable).contains(one)&&
            ControlReviewedContinuation.dependencies(durable).contains(learnedId),"History continuation duplicated model bytes or omitted underlying source/Work dependency");
        JSONObject restored=ControlReviewedContinuation.validate(new JSONObject(durable.toString()),"Native trial","combined-transition-chat","delivered-reply");
        check(restored!=null&&research.equals(restored.opt("researchQuery")),"The actual native evidence gap lost its reviewed search terms during encrypted-history recovery");
        JSONObject tamperedSearch=new JSONObject(durable.toString());tamperedSearch.getJSONObject("body").put("researchQuery","unrelated search");
        check(ControlReviewedContinuation.validate(tamperedSearch,"Native trial","combined-transition-chat","delivered-reply")==null,"An altered search proposal escaped the exact history digest");
        JSONObject unrelatedSearch=ControlReviewedContinuation.create("Native trial","combined-transition-chat","delivered-reply",missing.getJSONObject("context"),historyPins,forged);
        check(unrelatedSearch!=null&&!unrelatedSearch.getJSONObject("body").has("researchQuery"),"A fabricated native gap became a durable research proposal");
        check(restored!=null&&ControlReviewedContinuation.validate(durable,"Native trial","another-conversation","delivered-reply")==null&&
            ControlReviewedContinuation.validate(durable,"Native trial","combined-transition-chat","edited-reply")==null,"Continuation escaped encrypted conversation or delivered reply scope");
        JSONObject visual=new JSONObject(missing.getJSONObject("context").toString());
        visual.getJSONArray("sourceDependencies").put("reviewed-image:ephemeral-frame");
        check(ControlReviewedContinuation.create("Native trial","combined-transition-chat","new-image-reply",visual,historyPins)==null,"Unretained image evidence was revived in durable history");
        JSONObject forgedTransition=new JSONObject(reviewed.evidence().toString());
        JSONObject alteredDescriptor=new JSONObject(forgedTransition.getString("text"));alteredDescriptor.getJSONObject("operator").put("id","substituted-operator");
        forgedTransition.put("text",alteredDescriptor.toString());
        refused=false;try{runtime.converseReviewedEvidence(chat,null,new JSONArray().put(forgedTransition),()->true,false,()->false);}catch(SecurityException expected){refused=true;}
        check(refused,"Host admitted a substituted operator under an existing Work identity");
        JSONObject combined=runtime.converseReviewedEvidence(new JSONObject(chat.toString()).put("objectiveId","combined-transition-resumed").put("requestId","combined-transition-resumed"),restored.getJSONObject("context"),
            new JSONArray().put(premise),()->true,true,()->false);
        JSONObject combinedPlan=combined.getJSONObject("plan");
        check("awaiting-action".equals(combined.opt("state"))&&combined.getJSONObject("answers").getBoolean("conditional")&&combinedPlan.getJSONObject("verification").getBoolean("verified")&&
            "source-conditional".equals(combined.getJSONObject("answers").opt("planningProjection")),"Actual reviewed Chat did not combine acquired transition with distinct source condition: "+combined.opt("state")+" / "+combined.opt("blocker"));
        JSONObject step=combinedPlan.getJSONArray("plan").getJSONObject(0);
        check("nexus".equals(step.getJSONObject("action").opt("activate"))&&step.getJSONArray("sources").toString().contains(reviewed.evidence().getString("sourceRoot"))&&
            !combined.getBoolean("externalEffectsAuthorized")&&!combined.getBoolean("objectiveComplete"),"Plan did not retain exact Work origin or remained falsely complete");
        refused=false;try{runtime.converseReviewedEvidence(new JSONObject(chat.toString()).put("conversation_id","another-conversation"),missing.getJSONObject("context"),new JSONArray().put(premise),()->true,false,()->false);}catch(SecurityException expected){refused=true;}
        check(refused,"Prior transition Work identity crossed conversation scope");
        JSONObject without=runtime.converseReviewedEvidence(new JSONObject(chat.toString()).put("objectiveId","without-transition").put("requestId","without-transition"),null,new JSONArray().put(premise),()->true,false,()->false);
        check(!"plan-proposal".equals(without.optJSONObject("answers")==null?"":without.getJSONObject("answers").opt("status")),"Chat invented a missing transition after it was not selected");
        // A separate explicitly observed fixture premise, not the desired
        // outcome. The acquired transition's effect itself is not a fact.
        String observedText="Owner-observed available Nexus in this isolated transition planning fixture.";
        String observedRoot=retain(runtime,"transition-observed-prerequisite",observedText);
        String observedDigest=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(observedText.getBytes(java.nio.charset.StandardCharsets.UTF_8)));
        JSONObject observedCondition=new JSONObject().put("sourceRoot",observedRoot).put("sourceRevision",observedDigest).put("sourceSha256",observedDigest)
            .put("kind","typed-observation").put("text",observedText).put("facts",new JSONArray().put(new JSONObject().put("id","owner-observed-transition-prerequisite")
                .put("atom",atom("available","nexus")).put("epistemic","observed").put("sources",new JSONArray().put(observedRoot))));
        JSONArray groundedEvidence=new JSONArray().put(reviewed.evidence()).put(observedCondition);
        JSONObject unknownGoalRequest=new JSONObject(chat.toString()).put("objectiveId","unknown-goal-original").put("requestId","unknown-goal-original")
            .put("language","fr").put("text","Utilise Nova.");
        JSONObject unknownGoal=runtime.converseReviewedEvidence(unknownGoalRequest,null,groundedEvidence,reviewed.lease()::current,false,()->false);
        JSONArray goalChoices=unknownGoal.getJSONObject("capabilityPlans").getJSONArray("pendingReferenceChoices");boolean possible=false;
        for(int i=0;i<goalChoices.length();i++){JSONObject choice=goalChoices.getJSONObject(i);
            possible|="nexus".equalsIgnoreCase(choice.optString("label"))&&"goal".equals(choice.opt("kind"));}
        check(possible&&!unknownGoal.optBoolean("objectiveComplete")&&!unknownGoal.optBoolean("externalEffectsAuthorized"),
            "The actual previously unobserved goal could not ground a possible reference from its acquired mechanism");
        JSONObject clarifiedGoal=runtime.converseReviewedEvidence(new JSONObject(unknownGoalRequest.toString()).put("objectiveId","unknown-goal-owner-clarified")
            .put("requestId","unknown-goal-owner-clarified").put("language","auto").put("text","Nexus"),
            unknownGoal.getJSONObject("context"),groundedEvidence,reviewed.lease()::current,false,()->false);
        check("owner-selected-contextual-goal/1".equals(clarifiedGoal.getJSONObject("meaning").opt("composition"))&&
            "awaiting-action".equals(clarifiedGoal.opt("state"))&&clarifiedGoal.getJSONObject("plan").getJSONObject("verification").getBoolean("verified")&&
            !clarifiedGoal.getBoolean("externalEffectsAuthorized")&&!clarifiedGoal.getJSONObject("grounding").getBoolean("worldEffectsExecuted"),
            "Actual native Chat did not replan the original clarified goal without authority");
        runtime.execute(new JSONObject().put("operation","source.delete").put("id",one));
        check(!reviewed.lease().current(),"Original transition source revocation left the Work planning lease active");
        check(ControlAssistantMemory.revokedReviewedContinuations.contains(one)&&ControlAssistantMemory.revokedReviewedContinuations.contains(learnedId),"Native source revocation did not notify encrypted history dependency owner");
        refused=false;try{runtime.converseReviewedEvidence(chat,combined.getJSONObject("context"),new JSONArray().put(premise),()->true,false,()->false);}catch(SecurityException expected){refused=true;}
        check(refused,"Removed transition source remained usable in ordinary Chat");
        refused=false;try{work.task(planId);}catch(IllegalArgumentException expected){refused=true;}check(refused,"Revoked transition evidence left the derived plan accessible");
        System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("actualNativeKernel",true)
            .put("androidDeviceExecuted",false).put("generalIntelligenceQualified",false));
    }
}
