package com.asterion.control;

import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicReference;
import org.json.JSONArray;
import org.json.JSONObject;

/** Real JNI computation and existing encrypted task recovery. No Android app,
 * protected evaluator, device, sensor or production activation is exercised. */
public final class ControlDevelopmentJniTest {
    private static int checks;
    private static void check(boolean value,String reason){checks++;if(!value)throw new AssertionError(reason);}
    private static JSONObject object(String json){return new JSONObject(json);}
    private static JSONObject grant(int steps){return object("{\"memoryBytes\":16777216,\"primitiveWork\":1000000,\"executionSteps\":256}").put("steps",steps);}
    private static JSONObject input(int x,int y){return new JSONObject().put("x",x).put("y",y);}
    private static JSONObject contract(){return object("{\"inputTypes\":{\"/x\":\"integer\",\"/y\":\"integer\"},\"outputType\":\"integer\"}");}
    private static JSONObject program(JSONObject body){return new JSONObject().put("schema","asterion.program/1").put("numericPolicy","strict-reference-v1").put("body",body);}
    private static JSONObject mechanism(String id,JSONObject body){
        return mechanism(id,body,contract());
    }
    private static JSONObject mechanism(String id,JSONObject body,JSONObject types){
        try{return NativeControlKernel.call(new JSONObject().put("operation","cognition.development.mechanism.prepare")
            .put("id",id).put("program",program(body)).put("contract",types).put("sourceRoots",new JSONArray().put("development-host:source/"+id))).getJSONObject("mechanism");}
        catch(Exception failure){throw new AssertionError(failure);}
    }
    private static JSONObject row(String id,int x,int y,int output,String partition){return new JSONObject().put("id",id)
        .put("sourceRoot","development-host:"+partition+"/"+id).put("input",input(x,y)).put("output",output).put("partition",partition);}
    private static JSONObject await(ControlCognitiveTasks tasks,String id,String status)throws Exception{
        long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(40);
        while(System.nanoTime()<end){JSONObject task=tasks.task(id);
            if(status.equals(task.optString("status"))&&!task.optBoolean("workerActive"))return task;
            if("failed".equals(task.optString("status"))&&!status.equals("failed"))throw new AssertionError(task.toString());
            Thread.sleep(5);}
        throw new AssertionError("Development did not reach "+status+": "+tasks.task(id));
    }
    private static void admit(ControlCognitiveTasks tasks)throws Exception{
        tasks.setWorkerLimit(1);tasks.setAutomaticResourceRenewal(false);
        tasks.setMemoryEstimator(q->64L<<20);tasks.updateHealth(ControlCognitiveTasksTest.health());tasks.setExecutionAvailable(true);
    }
    private static JSONObject specification(String id,JSONObject request){return new JSONObject().put("id",id)
        .put("objective","Actual native development "+id).put("request",request.put("memory_bytes",64L<<20))
        .put("replaySafe",true).put("memoryBytes",64L<<20);}
    private static ControlCognitiveTasks.Handler handler(){return (request,execution)->{
        try{return ControlNativeCognition.runComputation(new JSONObject(request.toString()).put("requestId","development:"+execution.taskId()+":"+execution.attempt()),
            execution,NativeControlKernel::callAuthenticatedContinuation).put("ok",true);}
        catch(Exception failure){System.err.println("Development fixture task "+execution.taskId()+": "+failure);throw failure;}
    };}

    private static void exactEncryptedRecovery()throws Exception{
        File directory=Files.createTempDirectory("control-development-recovery-").toFile();
        CountDownLatch second=new CountDownLatch(1),release=new CountDownLatch(1);AtomicReference<String> resumed=new AtomicReference<>();
        JSONObject mechanism=mechanism("sum",object("{\"op\":\"integer\",\"operator\":\"add\",\"args\":[{\"op\":\"input\",\"path\":\"/x\"},{\"op\":\"input\",\"path\":\"/y\"}]}"));
        JSONObject request=new JSONObject().put("operation","cognition.development.mechanism.execute").put("mechanism",mechanism)
            .put("input",input(17,25)).put("grant",grant(1));String checkpoint;
        ControlCognitiveTasks.Handler controlled=(q,execution)->{
            if(execution.attempt()==2){second.countDown();if(!release.await(20,TimeUnit.SECONDS))throw new AssertionError("Pause barrier");execution.checkCancelled();}
            return ControlNativeCognition.runComputation(new JSONObject(q.toString()).put("requestId","recovery:"+execution.attempt()),execution,nativeRequest->{
                if(execution.attempt()>2)resumed.compareAndSet(null,nativeRequest.getJSONObject("checkpoint").toString());
                return NativeControlKernel.callAuthenticatedContinuation(nativeRequest);
            }).put("ok",true);
        };
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,controlled,ControlCognitiveTasksTest.codec())){
            admit(tasks);tasks.submit(specification("recover",request));
            try{check(second.await(20,TimeUnit.SECONDS),"No real second quantum");tasks.pause("recover");}finally{release.countDown();}
            JSONObject paused=await(tasks,"recover","paused");
            checkpoint=paused.getJSONObject("checkpoint").getJSONObject("nativeComputation").getJSONObject("checkpoint").toString();
            check(!paused.optBoolean("objectiveComplete"),"Paused computation became complete");
        }
        check(!new String(Files.readAllBytes(new File(directory,"cognitive-tasks.sealed").toPath()),StandardCharsets.ISO_8859_1)
            .contains("development-host:source/sum"),"Plaintext mechanism escaped existing encryption");
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,controlled,ControlCognitiveTasksTest.codec())){
            admit(tasks);tasks.resume("recover");JSONObject task=await(tasks,"recover","blocked"),result=task.getJSONObject("result");
            check(checkpoint.equals(resumed.get()),"Host recovery did not use exact authenticated cursor");
            check(result.getInt("result")==42,"Actual recovered computation was wrong");
            check(!result.getBoolean("activationAuthorized"),"Execution created activation authority");
            JSONObject direct=new JSONObject(request.toString()).put("grant",grant(100));
            JSONObject once=NativeControlKernel.call(direct);
            check(result.getJSONObject("receipt").getLong("nativeStepsTotal")==once.getJSONObject("receipt").getLong("nativeStepsTotal"),"Recovery repeated completed native instructions");
            check(ControlCognitivePresentation.render(result).contains("pinned mechanism"),"Real computation missing from presentation");
        }
    }

    private static void cumulativeTransitionsAndWithdrawal()throws Exception{
        JSONObject add=program(object("{\"op\":\"integer\",\"operator\":\"add\",\"args\":[{\"op\":\"input\",\"path\":\"/x\"},{\"op\":\"input\",\"path\":\"/y\"}]}"));
        JSONObject acquired=NativeControlKernel.call(new JSONObject().put("operation","cognition.engineering.acquire").put("start","integer")
            .put("corpus",new JSONArray().put(new JSONObject().put("sourceRoot","development-host:original-add").put("program",add).put("inputTypes",contract().getJSONObject("inputTypes")))));
        JSONObject request=new JSONObject().put("operation","cognition.development.discover").put("objectiveId","sum-from-observations")
            .put("grammar",acquired.getJSONObject("grammar")).put("contract",contract()).put("grant",grant(256))
            .put("observations",new JSONArray().put(row("a",2,3,5,"fit")).put(row("b",4,7,11,"fit")));
        File directory=Files.createTempDirectory("control-development-generations-").toFile();
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler(),ControlCognitiveTasksTest.codec())){
            admit(tasks);tasks.submit(specification("discovery",request));JSONObject found=await(tasks,"discovery","blocked");
            check(found.getJSONObject("result").getString("state").equals("candidate"),"Native discovery did not construct a candidate");
            for(String forbidden:new String[]{"checkpoint","grant","mechanism","activationAuthorized"}){
                boolean rejected=false;try{tasks.advanceDevelopment("discovery",new JSONObject().put("action","reuse").put(forbidden,new JSONObject()),new JSONObject());}
                catch(SecurityException expected){rejected=true;}check(rejected,"Transition admitted external "+forbidden);
            }
            String pin=found.getJSONObject("result").getJSONObject("candidate").getString("programDigest");
            tasks.advanceDevelopment("discovery",new JSONObject().put("action","reuse").put("candidateProgramDigest",pin),new JSONObject());
            JSONObject retained=await(tasks,"discovery","blocked");
            check(retained.getJSONObject("result").getJSONArray("retainedMechanisms").length()==1,"Actual discovery body was not retained for search");
            tasks.advanceDevelopment("discovery",new JSONObject().put("action","next").put("objectiveId","fresh-sum")
                .put("contract",contract()).put("observations",new JSONArray().put(row("new-a",9,3,12,"fit")).put(row("new-b",5,8,13,"fit"))),new JSONObject());
            JSONObject next=await(tasks,"discovery","blocked");
            check(next.getJSONObject("result").getLong("discoveryGeneration")==1,"Prior discovery was restarted rather than advanced");
            check(next.getJSONObject("developmentTransition").getBoolean("nativeContinuationUnchanged"),"Host replaced the retained state before native transition");
            check(!next.getJSONObject("developmentTransition").getBoolean("activationAuthorized"),"Task transition granted activation");
            tasks.discardSource("development-host:fit/a");
            check(!tasks.snapshot().toString().contains("sum-from-observations"),"Source withdrawal left ancestor discovery state");
        }
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler(),ControlCognitiveTasksTest.codec())){
            check(!tasks.snapshot().toString().contains("development-host:fit/a"),"Encrypted reopen resurrected revoked evidence");
            boolean rejected=false;try{tasks.submit(specification("resurrect",new JSONObject().put("operation","cognition.development.inspect")
                .put("trainingRoots",new JSONArray().put("development-host:fit/a"))));}catch(SecurityException expected){rejected=true;}
            check(rejected,"Training lineage bypassed durable revocation");
        }
    }

    private static void measuredQualityAndReview()throws Exception{
        JSONObject baseline=mechanism("baseline",object("{\"op\":\"input\",\"path\":\"/x\"}"));
        JSONObject successor=mechanism("candidate",object("{\"op\":\"if\",\"condition\":{\"op\":\"compare\",\"operator\":\"gt\",\"args\":[{\"op\":\"input\",\"path\":\"/x\"},{\"op\":\"const\",\"value\":0}]},\"then\":{\"op\":\"integer\",\"operator\":\"add\",\"args\":[{\"op\":\"input\",\"path\":\"/x\"},{\"op\":\"const\",\"value\":1}]},\"else\":{\"op\":\"input\",\"path\":\"/x\"}}"));
        JSONObject request=new JSONObject().put("operation","cognition.development.compare").put("baseline","baseline")
            .put("mechanisms",new JSONArray().put(baseline).put(successor)).put("grant",grant(16))
            .put("cases",new JSONArray().put(row("novel",2,0,3,"evaluation")).put(row("retained",-2,0,-2,"retention")))
            .put("qualityContract",object("{\"schema\":\"asterion.control.quality-contract/1\",\"capability\":\"conditional correction\",\"criteria\":[{\"id\":\"correct\",\"kind\":\"exact\",\"actualPointer\":\"\",\"expectedPointer\":\"\",\"hard\":true}]}"));
        request.getJSONObject("qualityContract").getJSONArray("criteria").put(object("{\"id\":\"residual\",\"kind\":\"numeric\",\"actualPointer\":\"\",\"expectedPointer\":\"\",\"absoluteTolerance\":0,\"hard\":false}"));
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(Files.createTempDirectory("control-development-quality-").toFile(),handler(),ControlCognitiveTasksTest.codec())){
            admit(tasks);tasks.submit(specification("comparison",request));JSONObject task=await(tasks,"comparison","blocked");
            int renewals=0;
            while(!task.getJSONObject("result").optBoolean("complete")&&renewals++<4){
                JSONObject result=task.getJSONObject("result"),blocker=result.getJSONObject("blocker");
                check("resource-admission".equals(result.optString("blockKind")),"Unresolved computation falsely completed");
                long wanted=blocker.optLong("requestedSteps",10000);check(wanted>16,"Missing actionable measurement work grant");
                tasks.renewResourceGrant("comparison",new JSONObject().put("schema","asterion.control.resource-renewal/1")
                    .put("grant",new JSONObject().put("steps",Math.max(10000,wanted))).put("memoryBytes",64L<<20));
                task=await(tasks,"comparison","blocked");
            }
            check(task.getJSONObject("result").getBoolean("complete"),"Frozen comparison did not finish");
            String presentation=ControlCognitivePresentation.render(task.getJSONObject("result"));
            check(presentation.contains("regressions")&&presentation.contains("No mechanism has been activated"),"Actual quality or activation boundary missing in UI");
            long steps=task.getJSONObject("result").getJSONObject("receipt").getLong("nativeStepsTotal");
            tasks.advanceDevelopment("comparison",new JSONObject().put("action","diagnose"),new JSONObject());
            JSONObject diagnosed=await(tasks,"comparison","blocked");
            check(diagnosed.getJSONObject("result").getJSONObject("receipt").getLong("nativeStepsTotal")==steps,"Diagnosis reexecuted frozen evidence");
            tasks.advanceDevelopment("comparison",new JSONObject().put("action","review").put("candidateId","candidate").put("currentBaseline",baseline),new JSONObject());
            JSONObject proposal=await(tasks,"comparison","blocked").getJSONObject("result").getJSONObject("proposal");
            check(proposal.getJSONObject("rollback").getJSONObject("retainedPredecessor").similar(baseline),"Review lost exact rollback computation");
            check(!proposal.getBoolean("activationAuthorized")&&proposal.getBoolean("independentQualificationRequired"),"Developmental comparison granted successor authority");
            check(tasks.task("comparison").getJSONObject("result").getBoolean("continuationInTaskCheckpoint"),"Retained review cursor was misreported as absent");
        }
    }
    private static void actualMatchedInteraction()throws Exception{
        JSONObject baseline=mechanism("linear",object("{\"op\":\"input\",\"path\":\"/x\"}"));
        JSONObject square=mechanism("square",object("{\"op\":\"integer\",\"operator\":\"mul\",\"args\":[{\"op\":\"input\",\"path\":\"/x\"},{\"op\":\"input\",\"path\":\"/x\"}]}"));
        JSONObject consumerTypes=object("{\"inputTypes\":{\"/mechanism\":\"integer\",\"/y\":\"integer\"},\"outputType\":\"integer\"}");
        JSONObject consumer=mechanism("retained-consumer",object("{\"op\":\"integer\",\"operator\":\"add\",\"args\":[{\"op\":\"input\",\"path\":\"/mechanism\"},{\"op\":\"input\",\"path\":\"/y\"}]}"),consumerTypes);
        JSONObject successor=mechanism("successor-consumer",object("{\"op\":\"integer\",\"operator\":\"add\",\"args\":[{\"op\":\"integer\",\"operator\":\"mul\",\"args\":[{\"op\":\"const\",\"value\":2},{\"op\":\"input\",\"path\":\"/mechanism\"}]},{\"op\":\"input\",\"path\":\"/y\"}]}"),consumerTypes);
        JSONObject request=new JSONObject().put("operation","cognition.development.interaction.compare").put("baseline","linear")
            .put("mechanisms",new JSONArray().put(baseline).put(square)).put("consumers",new JSONArray().put(consumer).put(successor))
            .put("baselineConsumer","retained-consumer").put("inputSlot","/mechanism").put("grant",grant(100000))
            .put("executionGrant",object("{\"memoryBytes\":4194304,\"executionSteps\":256,\"primitiveWork\":1000000}"))
            .put("cases",new JSONArray().put(row("pair-retention",0,0,0,"retention")).put(row("pair-novel",3,1,19,"evaluation")))
            .put("qualityContract",object("{\"schema\":\"asterion.control.quality-contract/1\",\"capability\":\"matched joint output\",\"criteria\":[{\"id\":\"correct\",\"kind\":\"exact\",\"actualPointer\":\"\",\"expectedPointer\":\"\",\"hard\":true}]}"));
        request.getJSONObject("qualityContract").getJSONArray("criteria").put(object("{\"id\":\"residual\",\"kind\":\"numeric\",\"actualPointer\":\"\",\"expectedPointer\":\"\",\"absoluteTolerance\":0,\"hard\":false}"));
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(Files.createTempDirectory("control-development-interaction-").toFile(),handler(),ControlCognitiveTasksTest.codec())){
            admit(tasks);tasks.submit(specification("matched",request));JSONObject task=await(tasks,"matched","blocked"),result=task.getJSONObject("result");
            for(int renewals=0;!result.optBoolean("complete")&&renewals<4;renewals++){
                JSONObject blocker=result.getJSONObject("blocker");long needed=blocker.getLong("requestedSteps");
                check(needed>100000&&"diagnostic-work".equals(blocker.getString("kind")),"Unexpected matched grant boundary");
                String scope=result.getString("scopeDigest");
                tasks.renewResourceGrant("matched",new JSONObject().put("schema","asterion.control.resource-renewal/1")
                    .put("grant",new JSONObject().put("steps",needed)).put("memoryBytes",64L<<20));
                task=await(tasks,"matched","blocked");result=task.getJSONObject("result");
                check(scope.equals(result.getString("scopeDigest")),"Summary grant changed the matched experiment");
            }
            check(result.getBoolean("complete"),"Matched host comparison was incomplete: "+result.optJSONObject("blocker"));
            check(task.getLong("attempts")>=2,"Every consumer was not advanced through durable Work quanta");
            JSONObject summary=result.getJSONObject("summary"),pair=summary.getJSONArray("combinations").getJSONObject(0);
            check(summary.getInt("cellsObserved")==4&&summary.getInt("cellsRequired")==4,"Host lost a required producer/consumer cell");
            check(pair.getBoolean("observedBenefitOnlyInJointPair")&&!pair.getBoolean("producerBenefitWithUnchangedConsumer"),"Joint gain was misattributed to producer alone");
            check(pair.getJSONArray("observations").getJSONObject(1).getJSONObject("actualOutputs").similar(object("{\"retained\":4,\"producerOnly\":10,\"consumerOnly\":7,\"joint\":19}")),"Actual native factorial outputs changed");
            check(ControlCognitivePresentation.render(result).contains("both components changed"),"Matched measurement missing from Work presentation");
            long steps=result.getJSONObject("receipt").getLong("nativeStepsTotal");
            tasks.advanceDevelopment("matched",new JSONObject().put("action","investigate-interaction"),new JSONObject());
            JSONObject repeated=await(tasks,"matched","blocked").getJSONObject("result");
            check(repeated.getJSONObject("receipt").getLong("nativeStepsTotal")==steps,"Host diagnostic action repeated completed factorial execution");
            check(!repeated.getBoolean("activationAuthorized"),"Matched development activated a mechanism");
        }
    }
    public static void main(String[] args)throws Exception{
        check(NativeControlKernel.available(),"Host JNI library missing");
        exactEncryptedRecovery();cumulativeTransitionsAndWithdrawal();measuredQualityAndReview();actualMatchedInteraction();
        System.out.println("DEVELOPMENT_JNI_PASS checks="+checks+" actualNative=true encryptedRecovery=true productionActivation=false device=false");
    }
}
