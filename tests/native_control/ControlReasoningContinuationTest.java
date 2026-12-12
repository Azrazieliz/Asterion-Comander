package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;

import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.security.MessageDigest;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicReference;

import static com.asterion.control.ControlCognitiveTasksTest.*;

/** Scheduler protocol tests. Synthetic typed slices, real workers, encrypted
 * task store and JVM restarts. Not a native kernel, phone or cognition claim. */
public final class ControlReasoningContinuationTest {
    private static final String OP="reasoning.deduce";
    private static final String INPUT="1".repeat(64),QUERY="2".repeat(64);
    private static final String REQUEST="{\"maximumWork\":15000,\"memory_bytes\":256,\"operation\":\"reasoning.deduce\",\"rounds\":1}";
    private static int checks;
    private static void check(boolean pass,String message){
        checks++;if(!pass)throw new AssertionError(message);
    }
    private static String hash(String text)throws Exception{
        byte[] bytes=MessageDigest.getInstance("SHA-256").digest(text.getBytes(StandardCharsets.UTF_8));
        StringBuilder out=new StringBuilder();for(byte b:bytes)out.append(String.format(java.util.Locale.ROOT,"%02x",b&255));return out.toString();
    }
    private static JSONObject specification(String id)throws Exception{
        return new JSONObject().put("id",id).put("request",new JSONObject(REQUEST))
            .put("replaySafe",true).put("objective","Finite clock proof").put("memoryBytes",256)
            .put("resources",new JSONArray().put("fixture:clock"));
    }
    private static JSONObject fixture(int count,boolean complete)throws Exception{
        JSONArray steps=new JSONArray();
        for(int i=1;i<=count;i++)steps.put(new JSONObject().put("id","tick-"+i)
            .put("rule","next-"+i).put("hypothetical",false)
            .put("atom",new JSONObject().put("predicate","time").put("args",new JSONArray().put(""+i)).put("negative",false))
            .put("premises",new JSONArray().put("tick-"+(i-1))).put("substitution",new JSONObject()));
        JSONObject kernel=new JSONObject().put("input_digest",INPUT).put("derivations",steps);
        JSONObject result=new JSONObject().put("ok",true).put("schema","asterion.control.grounded-reasoning/1")
            .put("status",complete?"complete":"checkpointed").put("checkpoint",complete?JSONObject.NULL:kernel)
            .put("verification",new JSONObject().put("proof_replayed",true).put("input_digest",INPUT).put("query_digest",QUERY))
            .put("derivations",steps).put("work_slice",new JSONObject().put("stop",complete?"fixed_point":"round_limit").put("round_incomplete",false))
            .put("rounds_this_slice",1).put("work_units",420);
        if(!complete)result.put("objectiveComplete",false).put("blockKind","reasoning_checkpoint").put("reason","reasoning_checkpointed");
        return result;
    }
    private static JSONObject envelope(ControlCognitiveTasks.Execution e,JSONObject result)throws Exception{
        return new JSONObject().put("schema","asterion.control.reasoning-continuation/1").put("taskId",e.taskId())
            .put("attempt",e.attempt()).put("operation",OP).put("requestSha256",hash(REQUEST)).put("queryDigest",QUERY)
            .put("completedWork",result.getJSONArray("derivations").length()).put("kernelCheckpoint",result.getJSONObject("checkpoint"));
    }
    private static JSONObject next(ControlCognitiveTasks.Execution e,int n)throws Exception{
        JSONObject partial=fixture(n,false);
        e.checkpoint(e.checkpoint().put("continuation",envelope(e,partial)));
        return partial;
    }
    private static JSONObject waitStopped(ControlCognitiveTasks tasks,String id)throws Exception{
        awaitNoWorkers(tasks);
        return tasks.task(id);
    }
    private static void start(ControlCognitiveTasks tasks)throws Exception{
        tasks.setWorkerLimit(1);tasks.updateHealth(health());tasks.setExecutionAvailable(true);
    }
    private static void noFalseCompletion(File directory)throws Exception{
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{
            JSONObject part=fixture(1,false);
            part.remove("objectiveComplete");part.remove("blockKind");part.remove("reason");return part;
        },codec())){
            start(tasks);tasks.submit(specification("unclaimed"));
            JSONObject row=waitStopped(tasks,"unclaimed");
            check("blocked".equals(row.getString("status"))&&!row.has("completedAt")&&row.optLong("attempts")==1,
                "Bare checkpoint incorrectly completed or requeued: "+row.optString("status"));
        }
    }
    private static void advancingSlices(File directory)throws Exception{
        AtomicInteger calls=new AtomicInteger();
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{
            int call=calls.incrementAndGet();
            JSONObject checkpoint=e.checkpoint();
            // The runtime records native start metadata on every attempt.
            e.checkpoint(checkpoint.put("operation",OP).put("last_started_at_ms",call));
            JSONObject prior=checkpoint.optJSONObject("continuation");
            int done=prior==null?0:prior.getInt("completedWork");
            if(call!=done+1||r.has("checkpoint")||r.getLong("memory_bytes")!=256||r.getLong("maximumWork")!=15000)
                throw new AssertionError("Original request changed or a slice replayed");
            return done<3?next(e,done+1):fixture(done,true);
        },codec())){
            start(tasks);tasks.submit(specification("progress"));
            JSONObject row=waitStopped(tasks,"progress");
            check(calls.get()==4&&"completed".equals(row.optString("status")),"Expected 3 durable steps and closure, got "+calls+" "+row.optString("status")+" "+row.optString("reason"));
            check(row.getJSONObject("result").getJSONArray("derivations").length()==3&&row.getLong("attempts")==4,"Final proof missing");
            check(!row.getJSONObject("checkpoint").has("continuation")&&row.optBoolean("objectiveComplete",true),"Stale continuation after completion");
        }
    }
    private static void frozenIdentity()throws Exception{
        JSONObject shuffled=new JSONObject().put("rounds",1).put("memory_bytes",256).put("maximumWork",15000).put("operation",OP);
        check(ControlCognitiveTasks.requestSha256(shuffled).equals(hash(REQUEST)),"Request identity was insertion-order dependent");
        JSONObject nested=new JSONObject().put("z",new JSONArray().put(new JSONObject().put("b",false).put("a",2))).put("a",JSONObject.NULL);
        check(ControlCognitiveTasks.requestSha256(nested).equals(hash("{\"a\":null,\"z\":[{\"a\":2,\"b\":false}]}")),"Nested key order or typed values changed");
        String before=ControlCognitiveTasks.requestSha256(nested);
        nested.getJSONArray("z").getJSONObject(0).put("a","2");
        check(!before.equals(ControlCognitiveTasks.requestSha256(nested)),"Number and string had identical request digests");
        JSONArray sequence=new JSONArray().put(1).put(2);
        String first=ControlCognitiveTasks.requestSha256(new JSONObject().put("v",sequence));
        check(!first.equals(ControlCognitiveTasks.requestSha256(new JSONObject().put("v",new JSONArray().put(2).put(1)))),"Array order lost");
    }
    private static void signalAndControl(File directory,String mode)throws Exception{
        CountDownLatch checkpointed=new CountDownLatch(1),release=new CountDownLatch(1);
        AtomicInteger calls=new AtomicInteger();
        ControlCognitiveTasks.Handler handler=(r,e)->{
            int call=calls.incrementAndGet();
            // The runtime's invocation ID and mutation of its local request
            // cannot change the identity of the originally submitted work.
            r.put("requestId","work:"+e.taskId()+":"+e.attempt());
            if(!e.requestSha256().equals(hash(REQUEST)))throw new AssertionError("Wrong immutable request");
            if(call==1){
                JSONObject part=next(e,1);
                checkpointed.countDown();
                if(!release.await(10,TimeUnit.SECONDS))throw new AssertionError("Control barrier");
                // Owner control can arrive even after the last handler check.
                return part;
            }
            if(!e.checkpoint().getJSONObject("continuation").getString("taskId").equals(mode))
                throw new AssertionError("Missing or crossed task identity");
            return fixture(1,true);
        };
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            start(tasks);tasks.submit(specification(mode));check(checkpointed.await(10,TimeUnit.SECONDS),"No fresh checkpoint");
            JSONObject live=tasks.task(mode);
            check(live.getBoolean("workerActive")&&!live.getBoolean("objectiveComplete")&&!live.has("completedAt"),"Premature progress completion");
            live.getJSONObject("checkpoint").getJSONObject("continuation").put("taskId","other");
            if(mode.equals("cancel")){tasks.pause(mode);tasks.cancel(mode);}
            else if(mode.equals("host"))tasks.setExecutionAvailable(false);
            else if(mode.equals("thermal"))tasks.updateHealth(health().put("thermal_status",4));
            else tasks.pause(mode);
            check(tasks.task(mode).getBoolean("workerActive"),"Stop request falsely acknowledged before return");
            release.countDown();
            String wanted=mode.equals("cancel")?"cancelled":mode.equals("thermal")?"blocked":"paused";
            JSONObject stopped=awaitState(tasks,mode,wanted);
            check(!stopped.getBoolean("workerActive")&&!stopped.has("completedAt")&&calls.get()==1,"Continuation slipped past requested stop");
            check(stopped.getJSONObject("checkpoint").getJSONObject("continuation").getString("taskId").equals(mode),"Detached snapshot changed state");
            if(mode.equals("thermal"))check("thermal_critical".equals(stopped.getString("reason")),"Missed readmission health gate");
        }finally{release.countDown();}
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            tasks.start();check(tasks.snapshot().getInt("running")==0&&calls.get()==1,"Reopening granted execution");
            start(tasks);
            if(mode.equals("cancel")){
                tasks.resume(mode);tasks.updateHealth(health());
                check(tasks.task(mode).getString("status").equals("cancelled")&&calls.get()==1,"Cancellation revived across restart");
            }else{
                if(mode.equals("pause")){
                    check("paused".equals(tasks.task(mode).getString("status"))&&calls.get()==1,"Host availability overrode owner pause");
                    tasks.resume(mode);
                }
                check(awaitState(tasks,mode,"completed").getLong("attempts")==2&&calls.get()==2,"Checkpoint was not resumed once");
            }
        }
    }
    private static void resourceAdmission(File directory)throws Exception{
        AtomicInteger estimates=new AtomicInteger(),calls=new AtomicInteger();
        AtomicReference<ControlCognitiveTasks.Execution> stale=new AtomicReference<>();
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{
            int n=calls.incrementAndGet();
            if(n==1){stale.set(e);JSONObject first=next(e,1);
                first.getJSONObject("work_slice").put("stop","resource_grant").put("round_incomplete",true);return first;}
            if(r.getLong("memory_bytes")!=256||r.getLong("maximumWork")!=15000||r.has("checkpoint"))
                throw new AssertionError("Scheduler expanded runtime authority");
            if(!e.requestSha256().equals(hash(REQUEST)))throw new AssertionError("Estimate mutated request identity");
            if(n==2)return next(e,2);
            return fixture(2,true);
        },codec())){
            tasks.setWorkerLimit(1);tasks.updateHealth(health().put("available_memory_bytes",300));
            tasks.setMemoryEstimator(augmented->{
                int size=augmented.getJSONObject("checkpoint").getJSONArray("derivations").length();
                augmented.put("memory_bytes",98765);augmented.getJSONObject("checkpoint").put("input_digest","bad");
                return estimates.incrementAndGet()==1?-1:256L+size*128;
            });
            tasks.setExecutionAvailable(true);tasks.submit(specification("admit"));
            JSONObject blocked=awaitState(tasks,"admit","blocked");
            check("memory_estimate_required".equals(blocked.getString("reason"))&&calls.get()==1,"Unknown augmented memory admitted");
            tasks.updateHealth(health().put("available_memory_bytes",300));
            check("memory_pressure".equals(tasks.task("admit").getString("reason"))&&calls.get()==1,"First readmission ignored larger estimate");
            tasks.pause("admit");check("paused".equals(tasks.task("admit").getString("status")),"Paused admission not durable");
            tasks.updateHealth(health().put("available_memory_bytes",400));tasks.resume("admit");
            blocked=awaitState(tasks,"admit","blocked");
            check(blocked.getLong("memoryBytes")==512&&calls.get()==2,"Second continuation escaped memory admission");
            check(blocked.getJSONObject("request").getLong("memory_bytes")==256,"Scheduler reservation overwrote grant");
            boolean denied=false;
            try{stale.get().checkpoint(new JSONObject());}catch(IllegalStateException expected){denied=true;}
            check(denied,"Stale worker overwrote later checkpoint");
            tasks.updateHealth(health().put("available_memory_bytes",700));
            check(awaitState(tasks,"admit","completed").getLong("attempts")==3&&calls.get()==3,"Admitted continuation failed");
        }
    }
    private static void refusal(File directory,String kind)throws Exception{
        AtomicInteger calls=new AtomicInteger();
        ControlCognitiveTasks.Handler handler=(r,e)->{
            int n=calls.incrementAndGet();
            if(n==1)return next(e,1);
            if(n>2)throw new AssertionError("Repeated a non-progress slice");
            if(kind.equals("terminal-no-proof"))return new JSONObject().put("ok",true);
            if(kind.equals("terminal-rewritten")){
                JSONObject result=fixture(1,true);result.getJSONArray("derivations").getJSONObject(0).put("rule","different");return result;
            }
            if(kind.equals("terminal-not-closed")){
                JSONObject result=fixture(1,true);result.getJSONObject("work_slice").put("stop","round_limit");return result;
            }
            if(kind.equals("new-result-only"))return fixture(2,false);
            if(kind.equals("dropped")){e.checkpoint(new JSONObject());return fixture(2,false);}
            if(kind.equals("explicit-stop"))return fixture(1,false).put("blockKind","reasoning_no_progress").put("reason","reasoning_no_progress");
            if(kind.equals("resource-stop"))return new JSONObject().put("ok",true).put("objectiveComplete",false)
                .put("blockKind","reasoning_resource").put("reason","needs_more_work");
            JSONObject result=fixture(kind.equals("repeat")?1:2,false),next=envelope(e,result);
            switch(kind){
                case "wrong-task": next.put("taskId","other");break;
                case "wrong-operation":next.put("operation","reasoning.counterfactual");break;
                case "wrong-request":next.put("requestSha256","d".repeat(64));break;
                case "wrong-query":next.put("queryDigest","c".repeat(64));break;
                case "wrong-schema":next.put("schema","asterion.control.reasoning-continuation/2");break;
                case "wrong-attempt":next.put("attempt",1);break;
                case "untyped-attempt":next.put("attempt","2");break;
                case "untyped-count":next.put("completedWork","2");break;
                case "inflated":next.put("completedWork",5000);break;
                case "new-input":next.getJSONObject("kernelCheckpoint").put("input_digest","a".repeat(64));break;
                case "changed-prefix":result.getJSONArray("derivations").getJSONObject(0).put("hypothetical",true);break;
                case "duplicate-id":result.getJSONArray("derivations").getJSONObject(1).put("id","tick-1");break;
                case "branch":next.getJSONObject("kernelCheckpoint").put("branch_digest","a".repeat(64));break;
            }
            e.checkpoint(e.checkpoint().put("continuation",next));
            switch(kind){
                case "not-replayed":result.getJSONObject("verification").put("proof_replayed",false);break;
                case "inconsistent-stop":result.getJSONObject("work_slice").put("round_incomplete",true);break;
                case "changed-return":result.getJSONObject("checkpoint").put("input_digest","a".repeat(64));break;
                case "missing-signal":result.remove("blockKind");result.remove("objectiveComplete");break;
                case "misreported-terminal":return fixture(2,true);
            }
            return result;
        };
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            start(tasks);tasks.submit(specification("reject"));
            JSONObject stopped=waitStopped(tasks,"reject");
            check("blocked".equals(stopped.optString("status"))&&!stopped.has("completedAt")&&calls.get()==2,
                kind+" caused retry or false success: "+stopped);
            check(!stopped.getBoolean("objectiveComplete")&&stopped.getJSONObject("checkpoint").has("continuation"),kind+" discarded the stored evidence");
            if(kind.equals("repeat")||kind.equals("explicit-stop"))check("reasoning_no_progress".equals(stopped.optString("blockKind")),"Zero work mislabeled");
            if(kind.equals("resource-stop"))check("reasoning_resource".equals(stopped.optString("blockKind")),"Grant blocker lost");
            tasks.pause("reject");tasks.resume("reject");tasks.setExecutionAvailable(false);start(tasks);
            check(calls.get()==2,"Restarted rejected input via owner controls: "+kind);
        }
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            start(tasks);check(calls.get()==2&&"blocked".equals(tasks.task("reject").optString("status")),"Restart replayed "+kind);
        }
    }
    private static void unsupportedAndUncertain(File directory)throws Exception{
        AtomicInteger calls=new AtomicInteger();
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{
            calls.incrementAndGet();
            if("branch".equals(e.taskId()))return fixture(1,false).put("blocked",true)
                .put("blockKind","reasoning_resume_unsupported").put("reason","counterfactual_resume_unsupported");
            return next(e,1);
        },codec())){
            start(tasks);
            JSONObject branch=specification("branch");
            branch.getJSONObject("request").put("operation","reasoning.counterfactual");
            tasks.submit(branch);
            JSONObject stopped=waitStopped(tasks,"branch");
            check("blocked".equals(stopped.getString("status"))&&"counterfactual_resume_unsupported".equals(stopped.getString("reason")),"Counterfactual continued without native support");
            check(stopped.getJSONObject("result").getJSONObject("checkpoint").has("derivations"),"Unsupported branch evidence lost");
            tasks.submit(specification("unsafe").put("replaySafe",false));
            stopped=waitStopped(tasks,"unsafe");
            check("reconciliation_required".equals(stopped.getString("reason"))&&calls.get()==2,"Unsafe handler auto-continued");
            tasks.pause("unsafe");tasks.resume("unsafe");tasks.updateHealth(health());
            check(calls.get()==2,"Control replayed an uncertain effect");
        }
    }
    private static void verifierLifetime(File directory,String mode)throws Exception{
        AtomicInteger calls=new AtomicInteger();
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{
            if(calls.incrementAndGet()==2&&mode.equals("receipt-authorized"))return fixture(1,true);
            throw new IllegalStateException("unknown_synthetic_outcome");
        },codec())){
            if(mode.startsWith("retention-")){
                tasks.submit(specification("review").put("conversationId","earlier")
                    .put("conversationSources",new JSONArray().put("target")).put("retentionAuthority","independent"));
                tasks.submit(specification("unrelated").put("conversationId","untouched").put("retentionAuthority","elsewhere"));
                AtomicInteger unrelated=new AtomicInteger();
                tasks.setRetentionVerifier((candidate,conversation)->{
                    if("unrelated".equals(candidate.opt("id"))){unrelated.incrementAndGet();return false;}
                    if(!conversation.equals("target")||!"independent".equals(candidate.opt("retentionAuthority")))return false;
                    if(mode.equals("retention-replaced")){
                        tasks.discardConversation("earlier");
                        tasks.submit(specification("review").put("conversationId","target").put("retentionAuthority","not-reviewed"));
                    }else if(mode.equals("retention-withdrawn"))tasks.setRetentionVerifier(null);
                    else if(mode.equals("retention-changed"))tasks.pause("review");
                    return true;
                });
                boolean stale=false;
                try{tasks.discardConversation("target");}catch(IllegalStateException changed){
                    stale="retention_state_changed".equals(changed.getMessage());
                }
                if(mode.equals("retention-scope")){
                    check(!stale&&unrelated.get()==0,"Unrelated objective unnecessarily appeared in the retention review");
                    check(tasks.task("review").optBoolean("retainedAfterConversationDeletion"),"Current independent grant lost");
                }else{
                    check(stale&&!tasks.task("review").has("retainedAfterConversationDeletion"),"Stale retention decision applied: "+mode);
                    if(mode.equals("retention-changed"))tasks.setRetentionVerifier(null);
                    JSONObject fresh=tasks.discardConversation("target");
                    check(fresh.getJSONArray("deletedTasks").length()==1&&fresh.getJSONArray("retained").length()==0,
                        "Fresh review inherited an older grant");
                }
                check(tasks.task("unrelated").getLong("attempts")==0&&calls.get()==0,"Retention review dispatched unrelated work");
                return;
            }
            start(tasks);
            tasks.submit(specification("review").put("conversationId","earlier").put("replaySafe",false));
            awaitState(tasks,"review","blocked");
            JSONObject receipt=new JSONObject().put("completed",!mode.equals("receipt-copy"))
                .put("evidence",new JSONObject().put("observation","original"));
            if(mode.equals("receipt-typed"))receipt.put("completed","true").put("safeToRetry","true");
            if(mode.equals("receipt-mixed"))receipt.put("completed","true").put("safeToRetry",true);
            if(mode.equals("receipt-authorized")||mode.equals("receipt-unauthorized"))receipt.put("completed",false).put("safeToRetry",true);
            tasks.setReceiptVerifier((r,x)->{
                if(mode.equals("receipt-copy")){
                    // A caller can reuse its mutable JSON after returning a
                    // snapshot. Even the verifier receives a separate copy.
                    receipt.put("completed",true).getJSONObject("evidence").put("observation","caller-changed");
                    x.put("completed",true).getJSONObject("evidence").put("observation","reviewer-changed");
                }else if(mode.equals("receipt-replaced")){
                    tasks.discardConversation("earlier");
                    tasks.submit(specification("review").put("conversationId","newer").put("replaySafe",false));
                    awaitState(tasks,"review","blocked");
                }else if(mode.equals("receipt-withdrawn"))tasks.setReceiptVerifier(null);
                else if(mode.equals("receipt-changed")&&!x.has("newer"))
                    tasks.reconcile("review",new JSONObject().put("completed",false).put("newer",true),false);
                return true;
            });
            boolean stale=false;
            try{tasks.reconcile("review",receipt,!mode.equals("receipt-unauthorized"));}catch(IllegalStateException changed){
                stale="reconciliation_state_changed".equals(changed.getMessage());
            }
            awaitNoWorkers(tasks);JSONObject row=tasks.task("review");
            if(mode.equals("receipt-authorized")){
                check(calls.get()==2&&"completed".equals(row.opt("status"))&&row.getLong("attempts")==2,
                    "Explicitly authorized and independently checked synthetic retry did not execute exactly once");
                return;
            }
            check("blocked".equals(row.opt("status"))&&"reconciliation_required".equals(row.opt("reason"))
                &&row.getLong("attempts")==1&&!row.has("completedAt")&&!row.has("result"),
                "Unverified completion or rerun: "+mode);
            if(mode.equals("receipt-copy")){
                JSONObject stored=row.getJSONObject("reconciliation");
                check(Boolean.FALSE.equals(stored.opt("completed"))&&"original".equals(stored.getJSONObject("evidence").opt("observation")),
                    "Stored a different receipt from the original verification input");
            }else if(mode.equals("receipt-changed"))
                check(stale&&row.getJSONObject("reconciliation").getBoolean("newer"),"A more recent review was overwritten");
            else if(mode.equals("receipt-withdrawn")||mode.equals("receipt-replaced"))
                check(stale&&!row.has("reconciliation"),"An expired verification was attached to new work");
            check(calls.get()==(mode.equals("receipt-replaced")?2:1),"Unexpected verification-side execution");
        }
    }
    // The retiring row exists only for a stop acknowledgement. A new task
    // must not acquire an edge that vanishes when the worker returns.
    private static void retiringDependency(File directory,boolean source)throws Exception{
        CountDownLatch started=new CountDownLatch(1),release=new CountDownLatch(1);
        AtomicInteger lateCalls=new AtomicInteger();
        ControlCognitiveTasks.Handler handler=(r,e)->{
            if(e.taskId().equals("retiring")){
                started.countDown();
                if(!release.await(10,TimeUnit.SECONDS))throw new AssertionError("Retirement barrier");
            }
            if(e.taskId().equals("late"))lateCalls.incrementAndGet();
            return fixture(1,true);
        };
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            start(tasks);tasks.submit(specification("survivor"));awaitState(tasks,"survivor","completed");
            JSONObject parent=specification("retiring");
            if(source)parent.getJSONObject("request").put("source_id","synthetic-source");
            else parent.put("conversationId","synthetic-conversation");
            tasks.submit(parent);
            try{
                check(started.await(10,TimeUnit.SECONDS),"No retiring worker");
                JSONObject receipt=source?tasks.discardSource("synthetic-source"):tasks.discardConversation("synthetic-conversation");
                check(receipt.getJSONArray("awaitingWorkers").length()==1&&!receipt.getBoolean("complete"),"Expected a pending acknowledgement");
                long before=tasks.snapshot().getLong("revision");boolean rejected=false;
                try{tasks.submit(specification("late").put("dependencies",new JSONArray().put("survivor").put("retiring")));}
                catch(IllegalArgumentException expected){rejected=true;}
                check(rejected&&tasks.snapshot().getLong("revision")==before,"Retiring owner admitted a late edge");
                tasks.submit(specification("unrelated").put("dependencies",new JSONArray().put("survivor")));
            }finally{release.countDown();}
            awaitNoWorkers(tasks);
            check(!tasks.storageBlocked()&&lateCalls.get()==0&&"completed".equals(tasks.task("unrelated").opt("status")),
                "Stop acknowledgement disabled unrelated work");
        }
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            check(tasks.snapshot().getInt("completed")==2&&tasks.snapshot().getJSONArray("tasks").length()==2,
                "Reopen did not retain both independent outcomes");
            start(tasks);tasks.submit(specification("retiring"));awaitState(tasks,"retiring","completed");awaitNoWorkers(tasks);
            check(lateCalls.get()==0&&!tasks.storageBlocked(),"Reused identity acquired the rejected edge");
        }
    }
    private static void legacyRetiringDependency(File directory)throws Exception{
        JSONObject parent=oldRow("retiring","revoked",true).put("status","running").put("deletionPending",true)
            .put("reason","conversation_deletion_waiting_worker").put("requestedControl","cancel").put("request",new JSONObject());
        parent.remove("result");parent.remove("completedAt");
        JSONObject direct=specification("direct").put("status","paused").put("reason","owner_pause").put("operation",OP)
            .put("dependencies",new JSONArray().put("retiring").put("survivor")).put("checkpoint",new JSONObject()).put("attempts",0);
        JSONObject leaf=specification("leaf").put("status","queued").put("operation",OP)
            .put("dependencies",new JSONArray().put("direct")).put("checkpoint",new JSONObject()).put("attempts",0);
        writeFixture(directory,new JSONArray().put(oldRow("survivor",OP,true)).put(parent).put(direct).put(leaf));
        AtomicInteger calls=new AtomicInteger();
        for(int pass=0;pass<2;pass++)try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{
            if(!e.taskId().equals("retiring"))calls.incrementAndGet();
            return fixture(1,true);
        },codec())){
            JSONObject row=tasks.task("direct");JSONArray retained=row.getJSONArray("dependencies");
            check("dependency_input_deleted".equals(row.opt("reason"))&&"blocked".equals(row.opt("status"))
                &&retained.length()==1&&"survivor".equals(retained.opt(0)),"Missing edge was not isolated from valid dependencies");
            start(tasks);tasks.resume("direct");
            if(pass==0){tasks.submit(specification("retiring"));awaitState(tasks,"retiring","completed");}
            awaitNoWorkers(tasks);
            check("dependency_unsatisfied".equals(tasks.task("leaf").opt("reason"))&&calls.get()==0&&!tasks.storageBlocked(),
                "Legacy edge released its descendants or stranded the store");
        }
        File unbound=new File(directory,"unbound");
        writeFixture(unbound,new JSONArray().put(leaf));boolean rejected=false;
        try(ControlCognitiveTasks ignored=new ControlCognitiveTasks(unbound,(r,e)->fixture(1,true),codec())){}
        catch(java.io.IOException expected){rejected="invalid_persistent_dependency_graph".equals(expected.getMessage());}
        check(rejected,"Ordinary missing parents were mistaken for verified retirements");
    }
    private static void interruptedDeletion(File directory,boolean replaySafe)throws Exception{
        JSONObject row=specification("holder").put("status","running").put("operation",OP).put("attempts",1)
            .put("replaySafe",replaySafe).put("dependencies",new JSONArray()).put("checkpoint",new JSONObject())
            .put("requestedControl","cancel").put("objectiveComplete",false)
            .put("blockKind","dependency_input_deleted").put("reason","dependency_deletion_waiting_worker");
        writeFixture(directory,new JSONArray().put(row));
        AtomicInteger calls=new AtomicInteger();
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{
            calls.incrementAndGet();return fixture(1,true);
        },codec())){
            start(tasks);awaitNoWorkers(tasks);
            JSONObject stopped=tasks.task("holder");
            check("blocked".equals(stopped.opt("status"))&&calls.get()==0&&stopped.getLong("attempts")==1,
                "Interrupted holder was retried after losing its input");
            if(!replaySafe){
                check("reconciliation_required".equals(stopped.opt("reason")),"Uncertain interrupted work lost reconciliation");
                tasks.setReceiptVerifier((r,x)->"checked".equals(x.opt("synthetic")));
                tasks.reconcile("holder",new JSONObject().put("synthetic","checked").put("completed",true),false);
            }
            check("dependency_input_deleted".equals(tasks.task("holder").opt("reason"))&&!tasks.task("holder").has("result"),
                "Acknowledging an interrupted outcome replaced a missing input");
        }
    }
    private static void deletedDependency(File directory,String mode)throws Exception{
        String marker="synthetic-erased-clock-648",id="independent-task",conversation="fixture-delete";
        boolean active=mode.equals("active")||mode.equals("uncertain");
        CountDownLatch entered=new CountDownLatch(1),release=new CountDownLatch(1);
        AtomicInteger children=new AtomicInteger(),cancelled=new AtomicInteger();
        ControlCognitiveTasks.Handler handler=(r,e)->{
            if(e.taskId().equals(marker)){
                if(mode.equals("resource"))return new JSONObject().put("ok",true).put("objectiveComplete",false)
                    .put("blockKind","reasoning_resource").put("private",marker);
                return fixture(1,true).put("private",marker);
            }
            children.incrementAndGet();
            if(e.dependencies().length()!=1)throw new AssertionError("Detached child granted work with no input");
            if(active){
                e.checkpoint(new JSONObject().put("private",marker));entered.countDown();
                if(!release.await(10,TimeUnit.SECONDS))throw new AssertionError("Worker release timeout");
                try{e.dependencies();}catch(InterruptedException stopped){cancelled.incrementAndGet();}
            }
            return fixture(1,true).put("private",marker);
        };
        if(mode.equals("legacy")){
            JSONObject copy=new JSONObject().put("id",marker).put("result",new JSONObject().put("private",marker));
            JSONObject old=specification(id).put("operation",OP).put("status","queued").put("attempts",0)
                .put("dependencies",new JSONArray()).put("retainedInputs",new JSONArray().put(copy))
                .put("checkpoint",new JSONObject().put("private",marker)).put("retentionAuthority","fixture-independent");
            writeFixture(directory,new JSONArray().put(old));
        }
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            if(!mode.equals("legacy")){
                tasks.setRetentionVerifier((row,c)->"fixture-independent".equals(row.opt("retentionAuthority")));
                JSONObject source=specification(marker).put("conversationId",conversation);
                if(mode.equals("approved"))source.put("retentionAuthority","fixture-independent");
                tasks.submit(source);
                tasks.submit(specification(id).put("dependencies",new JSONArray().put(marker))
                    .put("replaySafe",!mode.equals("uncertain")).put("retentionAuthority","fixture-independent"));
                if(mode.equals("paused"))tasks.pause(id);
                if(mode.equals("paused")||mode.equals("resource")||active)start(tasks);
                if(active)check(entered.await(10,TimeUnit.SECONDS),"No active child");else awaitNoWorkers(tasks);
                JSONObject receipt=tasks.discardConversation(conversation);
                if(mode.equals("approved")){
                    start(tasks);awaitState(tasks,id,"completed");
                    check(children.get()==1&&tasks.task(id).getJSONArray("dependencies").getString(0).equals(marker),
                        "Two independently authorized tasks lost their live edge");
                    return;
                }
                check(receipt.getJSONArray("deletedTasks").length()==1,"Independent task was removed");
                if(active){
                    check(!receipt.getBoolean("complete")&&id.equals(receipt.getJSONArray("awaitingWorkers").getString(0)),
                        "Active holder of the deleted input was not stopped");
                    check(!tasks.discardConversation(conversation).getBoolean("complete"),"Rechecking deletion acknowledged an active holder");
                    check(!tasks.snapshot().toString().contains(marker),"Active checkpoint still exposed a removed input");
                    release.countDown();awaitNoWorkers(tasks);
                    check(cancelled.get()==1&&tasks.discardConversation(conversation).getBoolean("complete"),
                        "Deleted dependency remained visible to its former worker");
                    if(mode.equals("uncertain")){
                        check("reconciliation_required".equals(tasks.task(id).opt("reason")),"Unknown effect reported settled");
                        tasks.setReceiptVerifier((r,x)->"checked".equals(x.opt("synthetic")));
                        tasks.reconcile(id,new JSONObject().put("synthetic","checked").put("safeToRetry",true),true);
                    }
                }
            }
            check(!tasks.snapshot().toString().contains(marker),"Deleted input or identity retained by child: "+mode);
            check("blocked".equals(tasks.task(id).opt("status"))&&"dependency_input_deleted".equals(tasks.task(id).opt("reason")),
                "Detached objective not explicitly blocked: "+mode);
            tasks.pause(id);tasks.resume(id);start(tasks);awaitNoWorkers(tasks);
            check(children.get()==(active?1:0)&&!tasks.task(id).has("result"),"Missing parent granted work or published a late result");
        }finally{release.countDown();}
        String sealed=new String(codec().open(Files.readAllBytes(new File(directory,"cognitive-tasks.sealed").toPath())),StandardCharsets.UTF_8);
        check(!sealed.contains(marker),"A deleted parent survived inside the materialized task store");
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            start(tasks);tasks.start();awaitNoWorkers(tasks);
            check(children.get()==(active?1:0)&&"blocked".equals(tasks.task(id).opt("status"))&&!tasks.task(id).has("retainedInputs"),
                "Restart replayed detached work or restored a deleted input");
            if(mode.equals("waiting")){
                tasks.submit(specification(marker));awaitState(tasks,marker,"completed");awaitNoWorkers(tasks);
                check(children.get()==0&&"blocked".equals(tasks.task(id).opt("status")),
                    "Reusing a removed ID silently supplied a different parent");
            }
        }
    }
    private static void dependencyOutcome(File directory,String mode)throws Exception{
        String root=mode.equals("namespace")?"failed:still-waiting":"clock";
        AtomicInteger dependents=new AtomicInteger();
        ControlCognitiveTasks.Handler handler=(r,e)->{
            if(!e.taskId().equals(root)){
                dependents.incrementAndGet();
                if(e.dependencies().length()!=1)throw new AssertionError("Missing complete dependency");
                return fixture(1,true);
            }
            if(mode.equals("failed")||mode.equals("uncertain"))throw new IllegalStateException("fixture_stopped");
            if(mode.equals("resource"))return new JSONObject().put("ok",true).put("objectiveComplete",false)
                .put("blocked",true).put("blockKind","reasoning_resource").put("reason","reasoning_resource_exhausted");
            return fixture(1,true);
        };
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            tasks.submit(specification(root).put("replaySafe",!mode.equals("uncertain")));
            tasks.submit(specification("middle").put("dependencies",new JSONArray().put(root)));
            tasks.submit(specification("leaf").put("dependencies",new JSONArray().put("middle")));
            if(mode.equals("namespace"))tasks.pause(root);
            if(mode.equals("cancelled"))tasks.cancel(root);
            long revision=tasks.snapshot().getLong("revision");
            start(tasks);awaitNoWorkers(tasks);
            if(mode.equals("cancelled"))check(tasks.snapshot().getLong("revision")==revision+1,
                "Stopped descendants were not persisted as one dependency transition");
            if(mode.equals("namespace")||mode.equals("uncertain")){
                check("queued".equals(tasks.task("middle").getString("status"))&&dependents.get()==0,
                    "An unresolved parent was mistaken for a permanent failure: "+mode);
                if(mode.equals("namespace"))tasks.resume(root);
                else{
                    tasks.setReceiptVerifier((r,receipt)->"checked".equals(receipt.opt("independent")));
                    tasks.reconcile(root,new JSONObject().put("completed",true).put("independent","checked"),false);
                }
                awaitState(tasks,"leaf","completed");
                check(dependents.get()==2&&tasks.task(root).getLong("attempts")==1,
                    "Resolving a temporary gate did not release each dependent exactly once");
                return;
            }
            for(String id:new String[]{"middle","leaf"}){
                JSONObject row=tasks.task(id);
                check("blocked".equals(row.opt("status"))&&"dependency_unsatisfied".equals(row.opt("reason"))
                    &&(id.equals("middle")?root:"middle").equals(row.opt("blockedBy")),
                    "Permanent dependency not propagated: "+mode+" "+id);
                check(row.getLong("attempts")==0&&!row.has("completedAt")&&!row.has("result"),"Invented dependent work");
                tasks.pause(id);tasks.resume(id);
            }
        }
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            start(tasks);tasks.start();awaitNoWorkers(tasks);
            check(dependents.get()==0&&"blocked".equals(tasks.task("leaf").opt("status"))
                &&tasks.snapshot().getInt("queued")==0,"A permanently stopped dependency returned to the runnable queue");
        }
    }
    private static void dependentsAndDeletion(File directory)throws Exception{
        CountDownLatch second=new CountDownLatch(1),release=new CountDownLatch(1);
        AtomicInteger dependents=new AtomicInteger();
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{
            if(e.taskId().equals("child")){
                dependents.incrementAndGet();
                JSONObject proof=e.dependencies().getJSONObject(0).getJSONObject("result");
                if(!"complete".equals(proof.optString("status")))throw new AssertionError("Released an incomplete dependency");
                return new JSONObject().put("ok",true);
            }
            if(e.attempt()==1)return next(e,1);
            second.countDown();if(!release.await(10,TimeUnit.SECONDS))throw new AssertionError("Continuation barrier");
            return fixture(1,true);
        },codec())){
            tasks.setWorkerLimit(2);tasks.updateHealth(health());
            tasks.submit(specification("source").put("conversationId","fixture-conversation"));
            JSONObject child=specification("child").put("dependencies",new JSONArray().put("source")).put("resources",new JSONArray());
            child.getJSONObject("request").put("operation","reasoning.compose");
            tasks.submit(child);tasks.setExecutionAvailable(true);
            check(second.await(10,TimeUnit.SECONDS),"No second invocation");
            check(dependents.get()==0&&!tasks.task("child").getBoolean("workerActive"),"Child consumed an intermediate result");
            release.countDown();awaitState(tasks,"child","completed");
            check(dependents.get()==1,"Child did not receive exactly one final result");
            check(tasks.discardConversation("fixture-conversation").getJSONArray("deletedTasks").length()==2,"Dependent or continuation escaped deletion");
        }finally{release.countDown();}
    }
    private static void crashChild(File directory)throws Exception{
        ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{
            next(e,1);Runtime.getRuntime().halt(75);return fixture(1,true);
        },codec());
        start(tasks);tasks.submit(specification("restart"));awaitNoWorkers(tasks);
        throw new AssertionError("Child did not exit immediately after the sealed checkpoint");
    }
    private static void crashRecovery(File directory)throws Exception{
        String java=new File(System.getProperty("java.home"),"bin/java").toString();
        Process child=new ProcessBuilder(java,"-cp",System.getProperty("java.class.path"),
            ControlReasoningContinuationTest.class.getName(),"crash",directory.toString()).redirectErrorStream(true).start();
        check(child.waitFor(15,TimeUnit.SECONDS)&&child.exitValue()==75,"Unexpected child checkpoint result");
        AtomicInteger calls=new AtomicInteger();
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{
            calls.incrementAndGet();
            JSONObject c=e.checkpoint().getJSONObject("continuation");
            if(c.getLong("attempt")!=1||e.attempt()!=2||c.getInt("completedWork")!=1||!e.requestSha256().equals(c.getString("requestSha256")))
                throw new AssertionError("Restart lost prior typed work");
            return fixture(1,true);
        },codec())){
            check(tasks.task("restart").getString("status").equals("queued")&&calls.get()==0,"Crash recovery started on open");
            start(tasks);JSONObject row=awaitState(tasks,"restart","completed");
            check(row.getLong("attempts")==2&&calls.get()==1,"Recovery duplicated prior slice");
        }
    }
    private static void discardOutage(File directory,String mode)throws Exception{
        String id="erased-ack-"+mode,source="fixture-parent",conversation="fixture-ack";
        boolean descendant=mode.equals("descendant")||mode.equals("independent");
        CountDownLatch entered=new CountDownLatch(1),release=new CountDownLatch(1);
        AtomicInteger calls=new AtomicInteger();
        java.util.concurrent.atomic.AtomicBoolean fail=new java.util.concurrent.atomic.AtomicBoolean();
        ControlCognitiveTasks.Codec original=codec();
        ControlCognitiveTasks.Codec faulty=new ControlCognitiveTasks.Codec(){
            public byte[] seal(byte[] bytes)throws Exception{
                if(fail.get())throw new java.io.IOException("synthetic_ack_outage");
                return original.seal(bytes);
            }
            public byte[] open(byte[] bytes)throws Exception{return original.open(bytes);}
        };
        ControlCognitiveTasks.Handler handler=(r,e)->{
            if(e.taskId().equals(source))return fixture(1,true);
            calls.incrementAndGet();entered.countDown();
            if(!release.await(10,TimeUnit.SECONDS))throw new AssertionError("Synthetic deletion wait timed out");
            return fixture(1,true).put("late","erased-late-output");
        };
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,faulty)){
            JSONObject row=specification(id);
            if(descendant){
                tasks.submit(specification(source).put("conversationId",conversation));
                row.put("dependencies",new JSONArray().put(source));
            }else row.put("conversationId",conversation);
            if(mode.equals("independent")){
                row.put("retentionAuthority","fixture-independent");
                tasks.setRetentionVerifier((candidate,c)->"fixture-independent".equals(candidate.opt("retentionAuthority")));
            }
            tasks.submit(row);start(tasks);check(entered.await(10,TimeUnit.SECONDS),"No pending holder");
            check(!tasks.discardConversation(conversation).getBoolean("complete"),"Deletion acknowledged before actual stop");
            fail.set(true);
            if(mode.equals("still-active")){
                boolean rejected=false;try{tasks.submit(specification("uncommitted"));}catch(java.io.IOException expected){rejected=true;}
                fail.set(false);tasks.retryPersistence();
                check(rejected&&tasks.task(id).getBoolean("workerActive")&&!tasks.discardConversation(conversation).getBoolean("complete"),
                    "Retry purged a tombstone before the active holder stopped");
            }
            release.countDown();awaitNoWorkers(tasks);
            if(!mode.equals("still-active")){
                long revision=tasks.snapshot().getLong("revision");
                check("durability_uncertain".equals(tasks.task(id).opt("reason")),"Failed acknowledgement was not visible");
                if(mode.equals("rollback")){
                    boolean rejected=false;try{tasks.retryPersistence();}catch(java.io.IOException expected){rejected=true;}
                    check(rejected&&revision==tasks.snapshot().getLong("revision")
                        &&"durability_uncertain".equals(tasks.task(id).opt("reason")),
                        "Repeated outage published an uncommitted disposition");
                }
                fail.set(false);tasks.retryPersistence();
            }
            if(mode.equals("independent")){
                check("dependency_input_deleted".equals(tasks.task(id).opt("reason"))&&!tasks.task(id).has("result"),
                    "Retry discarded separate authority or published a late output");
            }else check(tasks.snapshot().getJSONArray("tasks").length()==0,"Stopped tombstone survived a successful retry: "+mode);
            String content=new String(original.open(Files.readAllBytes(new File(directory,"cognitive-tasks.sealed").toPath())),StandardCharsets.UTF_8);
            check(!content.contains("erased-late-output")&&(mode.equals("independent")||!content.contains(id)),
                "Recovered materialized store retained a removed worker or result");
            check(tasks.discardConversation(conversation).getBoolean("complete"),"Deleted work never acknowledged on retry");
        }finally{release.countDown();}
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,original)){
            start(tasks);awaitNoWorkers(tasks);
            check(calls.get()==1&&tasks.snapshot().getJSONArray("tasks").length()==(mode.equals("independent")?1:0),
                "Restart changed a recovered deletion outcome");
        }
    }
    private static void failedCommit(File directory)throws Exception{
        AtomicInteger calls=new AtomicInteger();
        java.util.concurrent.atomic.AtomicBoolean fail=new java.util.concurrent.atomic.AtomicBoolean();
        ControlCognitiveTasks.Codec original=codec();
        ControlCognitiveTasks.Codec faulty=new ControlCognitiveTasks.Codec(){
            public byte[] seal(byte[] bytes)throws Exception{
                if(fail.get())throw new java.io.IOException("synthetic_store_outage");
                return original.seal(bytes);
            }
            public byte[] open(byte[] bytes)throws Exception{return original.open(bytes);}
        };
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{
            if(calls.incrementAndGet()==1){JSONObject p=next(e,1);fail.set(true);return p;}
            if(e.checkpoint().getJSONObject("continuation").getInt("completedWork")!=1)throw new AssertionError("Lost committed proof on retry");
            return fixture(1,true);
        },faulty)){
            start(tasks);tasks.submit(specification("outage"));JSONObject blocked=waitStopped(tasks,"outage");
            check("durability_uncertain".equals(blocked.optString("reason"))&&calls.get()==1&&!blocked.has("completedAt"),"Uncommitted handoff began a second invocation");
            boolean rejected=false;try{tasks.retryPersistence();}catch(java.io.IOException expected){rejected=true;}
            check(rejected&&"durability_uncertain".equals(tasks.task("outage").opt("reason"))&&calls.get()==1,
                "A second failed seal exposed the uncommitted continuation as runnable");
            fail.set(false);tasks.retryPersistence();
            check(awaitState(tasks,"outage","completed").getLong("attempts")==2&&calls.get()==2,"Storage retry duplicated work");
        }
    }
    /** A task turn is one grant to a real worker, not a sensor sample or elapsed time. */
    private static void fairness(File directory,boolean restart,boolean twoBusy)throws Exception{
        java.util.List<String> order=java.util.Collections.synchronizedList(new java.util.ArrayList<>());
        CountDownLatch second=new CountDownLatch(1),release=new CountDownLatch(1);
        ControlCognitiveTasks.Handler handler=(r,e)->{
            String id=e.taskId();order.add(id);
            if(id.equals("ordinary"))return new JSONObject().put("ok",true);
            JSONObject prior=e.checkpoint().optJSONObject("continuation");
            int done=prior==null?0:prior.getInt("completedWork");
            if(done==7)return fixture(done,true);
            JSONObject p=next(e,done+1);
            if(id.equals("interactive")&&done==1){
                second.countDown();if(!release.await(10,TimeUnit.SECONDS))throw new AssertionError("Aging barrier");
            }
            return p;
        };
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            tasks.setWorkerLimit(1);tasks.updateHealth(health().put("available_memory_bytes",256));
            JSONObject ordinary=specification("ordinary");
            ordinary.getJSONObject("request").put("operation","reasoning.compose");
            tasks.submit(ordinary.put("priority",30));
            // One memory slot plus one overlapping resource. An otherwise ready
            // waiter must age even when today's worker owns the entire slot.
            tasks.submit(specification("interactive").put("foreground",true));
            if(twoBusy)tasks.submit(specification("urgent").put("priority",70));
            tasks.setExecutionAvailable(true);
            check(second.await(10,TimeUnit.SECONDS),"No second foreground slice");
            for(int i=0;i<8;i++){tasks.updateHealth(health().put("available_memory_bytes",256));tasks.start();}
            check(order.equals(java.util.List.of("interactive","interactive")),"Telemetry consumed a turn or foreground lost initial priority: "+order);
            if(restart)tasks.setExecutionAvailable(false);
            release.countDown();
            if(restart){
                awaitState(tasks,"interactive","paused");awaitNoWorkers(tasks);
                check(order.size()==2,"Unavailable host granted another turn");
            }else{
                awaitState(tasks,"ordinary","completed");awaitState(tasks,"interactive","completed");
                if(twoBusy)awaitState(tasks,"urgent","completed");awaitNoWorkers(tasks);
            }
        }finally{release.countDown();}
        if(restart)try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            tasks.setWorkerLimit(1);tasks.updateHealth(health().put("available_memory_bytes",256));
            check(order.size()==2,"Recovered dispatch clock granted authority");
            tasks.setExecutionAvailable(true);awaitState(tasks,"ordinary","completed");awaitState(tasks,"interactive","completed");
            if(twoBusy)awaitState(tasks,"urgent","completed");awaitNoWorkers(tasks);
        }
        check(order.get(2).equals("interactive"),"Priority overridden before three real grants: "+order);
        int expected=twoBusy?4:3;
        check(order.indexOf("ordinary")==expected,"Older ready turn starved behind fresh continuations: "+order);
        if(twoBusy)check(order.indexOf("urgent")==3,"Equal ready turns lost explicit priority: "+order);
        check(java.util.Collections.frequency(order,"ordinary")==1&&java.util.Collections.frequency(order,"interactive")==8
            &&(!twoBusy||java.util.Collections.frequency(order,"urgent")==8),"Fairness dropped or duplicated work: "+order);
    }

    private static void writeFixture(File directory,JSONArray rows)throws Exception{
        if(!directory.isDirectory()&&!directory.mkdirs())throw new AssertionError("Fixture directory unavailable");
        JSONObject state=new JSONObject().put("schema","asterion.control.cognitive-tasks/1").put("revision",9)
            .put("tasks",rows).put("revokedConversations",new JSONArray());
        String content=state.toString();
        JSONObject wrapper=new JSONObject().put("content",content).put("sha256",hash(content));
        File file=new File(directory,"cognitive-tasks.sealed");
        Files.write(file.toPath(),codec().seal(wrapper.toString().getBytes(StandardCharsets.UTF_8)),java.nio.file.StandardOpenOption.CREATE_NEW);
    }
    private static JSONObject oldRow(String id,String op,boolean complete)throws Exception{
        JSONObject task=specification(id).put("status","completed").put("reason","computation_returned").put("operation",op)
            .put("dependencies",new JSONArray()).put("checkpoint",new JSONObject()).put("attempts",1)
            .put("createdAt",100).put("updatedAt",200).put("completedAt",200).put("requestedControl","");
        task.getJSONObject("request").put("operation",op);
        JSONObject report=fixture(1,complete);
        report.remove("objectiveComplete");report.remove("blockKind");report.remove("reason");
        return task.put("result",report);
    }
    private static void upgradeCompletion(File directory)throws Exception{
        JSONObject partial=new JSONObject().put("completed",true).put("objectiveComplete",false).put("blocked",true);
        JSONObject malformed=new JSONObject().put("ok",true).put("objectiveComplete","true");
        JSONObject waiting=specification("work").put("status","queued").put("operation",OP)
            .put("dependencies",new JSONArray().put("bad")).put("checkpoint",new JSONObject()).put("attempts",0);
        writeFixture(directory,new JSONArray()
            .put(oldRow("bad","fixture.observe",true).put("result",malformed))
            .put(oldRow("uncertain","fixture.observe",true).put("result",malformed).put("replaySafe",false))
            .put(oldRow("partial","fixture.observe",true).put("result",partial).put("reason","independently_reconciled")
                .put("replaySafe",false).put("reconciliation",partial))
            .put(oldRow("valid","fixture.observe",true).put("result",new JSONObject().put("ok",true))).put(waiting));
        AtomicInteger calls=new AtomicInteger();
        for(int pass=0;pass<2;pass++)try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{
            calls.incrementAndGet();return fixture(2,true);
        },codec())){
            for(String id:new String[]{"bad","partial","uncertain"}){
                JSONObject row=tasks.task(id);
                check("blocked".equals(row.opt("status"))&&!row.has("completedAt")&&row.optLong("computationReturnedAt")==200,
                    "Legacy return still reported as completion: "+row);
            }
            JSONObject rejected=tasks.task("bad").getJSONObject("result");
            check(Boolean.FALSE.equals(rejected.opt("objectiveComplete"))&&"true".equals(rejected.getJSONObject("legacyReturn").opt("objectiveComplete"))&&
                Boolean.FALSE.equals(tasks.task("partial").getJSONObject("reconciliation").opt("objectiveComplete")),
                "Upgrade erased the original malformed return or partial observation");
            check(tasks.snapshot().getInt("completed")==1&&tasks.task("valid").getLong("completedAt")==200,
                "Upgrade demoted a valid legacy computation");
            start(tasks);awaitNoWorkers(tasks);
            check(calls.get()==0&&"bad".equals(tasks.task("work").opt("blockedBy")),
                "Legacy unqualified objective replayed or released dependent work");
            check("reconciliation_required".equals(tasks.task("uncertain").opt("reason")),"Effect lost its independent review path");
            if(pass==1){
                tasks.setReceiptVerifier((r,x)->"observed".equals(x.opt("postcondition")));
                JSONObject row=tasks.reconcile("uncertain",new JSONObject().put("completed",true).put("postcondition","observed"),false);
                check("completed".equals(row.opt("status"))&&!Boolean.FALSE.equals(row.opt("objectiveComplete"))&&calls.get()==0,
                    "Independent observation could not settle a legacy uncertain effect without replay");
            }
        }
    }
    private static void upgrade(File directory)throws Exception{
        JSONObject waiting=specification("waiting").put("status","queued").put("operation",OP)
            .put("dependencies",new JSONArray().put("legacy")).put("checkpoint",new JSONObject()).put("attempts",0);
        writeFixture(directory,new JSONArray().put(oldRow("legacy",OP,false))
            .put(oldRow("legacy-branch","reasoning.counterfactual",false))
            .put(oldRow("closed",OP,true)).put(waiting));
        AtomicInteger calls=new AtomicInteger();
        for(int pass=0;pass<2;pass++)try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{
            calls.incrementAndGet();return fixture(2,true);
        },codec())){
            for(String id:new String[]{"legacy","legacy-branch"}){
                JSONObject row=tasks.task(id);
                check("blocked".equals(row.optString("status"))&&!row.has("completedAt")&&!row.optBoolean("objectiveComplete",true),
                    "Pre-upgrade checkpoint still counts as complete: "+id);
                check("legacy_reasoning_checkpoint_requires_review".equals(row.optString("reason"))&&row.optLong("computationReturnedAt")==200,
                    "Legacy report did not retain its actual return time");
                check(row.getJSONObject("result").getJSONObject("checkpoint").getJSONArray("derivations").length()==1,
                    "Historical evidence was erased");
            }
            check(tasks.snapshot().getInt("completed")==1&&tasks.task("closed").getLong("completedAt")==200,
                "Genuine completion was changed by upgrade");
            start(tasks);tasks.pause("legacy");tasks.resume("legacy");tasks.updateHealth(health());awaitNoWorkers(tasks);
            check(calls.get()==0&&"blocked".equals(tasks.task("waiting").getString("status"))
                &&"legacy".equals(tasks.task("waiting").opt("blockedBy")),"Historic partial replayed or released dependent");
        }
    }

    private static void crossedRestart(File directory)throws Exception{
        JSONObject row=oldRow("crossed",OP,false);
        JSONObject kernel=row.getJSONObject("result").getJSONObject("checkpoint");
        JSONObject continuation=new JSONObject().put("schema","asterion.control.reasoning-continuation/1")
            .put("operation",OP).put("taskId","crossed").put("attempt",1).put("completedWork",1)
            .put("requestSha256",hash(REQUEST)).put("queryDigest",QUERY).put("kernelCheckpoint",kernel);
        row.remove("completedAt");row.remove("result");
        row.put("status","running").put("continuationPending",true).put("objectiveComplete",false)
            .put("checkpoint",new JSONObject().put("continuation",continuation));
        row.getJSONObject("request").put("maximumWork",1000);
        writeFixture(directory,new JSONArray().put(row));
        AtomicInteger calls=new AtomicInteger();
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{calls.incrementAndGet();return fixture(1,true);},codec())){
            start(tasks);awaitNoWorkers(tasks);JSONObject state=tasks.task("crossed");
            check("blocked".equals(state.getString("status"))&&calls.get()==0&&!state.has("completedAt"),"Crossed grant was dispatched");
            check("reasoning_checkpoint_invalid".equals(state.optString("reason")),"Incorrect checkpoint blocker");
        }
    }
    /** Both 256-byte jobs fit alone; together they no longer fit after a
     * contraction. Existing stop requests remain real live reservations
     * until acknowledgement and cannot trigger repeated cascading stops. */
    private static void pressure(File directory,String mode)throws Exception{
        boolean unsafe=mode.equals("unsafe");
        boolean memory=mode.equals("memory")||unsafe;
        CountDownLatch live=new CountDownLatch(2),keep=new CountDownLatch(1),acknowledge=new CountDownLatch(1);
        AtomicInteger keeperCalls=new AtomicInteger(),proofCalls=new AtomicInteger();
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{
            if(e.taskId().equals("keeper")){
                keeperCalls.incrementAndGet();live.countDown();
                if(!keep.await(10,TimeUnit.SECONDS))throw new AssertionError("Keeper timed out");
                e.checkCancelled();return new JSONObject().put("ok",true);
            }
            if(proofCalls.incrementAndGet()==1){
                next(e,1);live.countDown();
                if(!acknowledge.await(10,TimeUnit.SECONDS))throw new AssertionError("Stop timed out");
                e.checkCancelled();
                throw new AssertionError("Pressure signal did not reach actual worker");
            }
            if(e.checkpoint().getJSONObject("continuation").getInt("completedWork")!=1||
                e.attempt()!=2||r.getLong("memory_bytes")!=256)throw new AssertionError("Wrong checkpoint or grant on resume");
            return fixture(1,true);
        },codec())){
            tasks.setWorkerLimit(2);tasks.updateHealth(health().put("available_memory_bytes",600));
            JSONObject fixed=specification("keeper").put("resources",new JSONArray()).put("foreground",!unsafe).put("replaySafe",!unsafe);
            fixed.getJSONObject("request").put("operation","reasoning.compose");
            tasks.submit(fixed);tasks.submit(specification("proof").put("foreground",unsafe));
            tasks.setExecutionAvailable(true);check(live.await(10,TimeUnit.SECONDS),"No concurrent admission");
            JSONObject contracted=health().put("available_memory_bytes",memory?400:600);
            if(mode.equals("thermal"))contracted.put("thermal_status",3);
            if(mode.equals("saver"))contracted.put("power_save",true);
            for(int i=0;i<3;i++){
                if(mode.equals("limit"))tasks.setWorkerLimit(1);else tasks.updateHealth(contracted);
                JSONObject retiring=tasks.task("proof"),survivor=tasks.task("keeper");
                check("suspend".equals(retiring.optString("requestedControl")),"Ignored aggregate "+mode+" contraction");
                check((memory?"memory_pressure":"worker_capacity").equals(retiring.optString("suspensionReason")),"Wrong suspension evidence: "+mode);
                check(survivor.optString("requestedControl").isEmpty()&&tasks.snapshot().getInt("running")==2,"Repeated health signal stopped the survivor or fabricated acknowledgement");
            }
            acknowledge.countDown();
            JSONObject waiting=awaitState(tasks,"proof",memory?"blocked":"queued");
            check(!waiting.getBoolean("workerActive")&&proofCalls.get()==1&&tasks.snapshot().getInt("running")==1,"Readmission preceded worker release");
            check(waiting.getJSONObject("checkpoint").getJSONObject("continuation").getInt("completedWork")==1,"Pressure lost a completed proof step");
            keep.countDown();awaitState(tasks,"keeper","completed");
            check(awaitState(tasks,"proof","completed").getLong("attempts")==2&&keeperCalls.get()==1&&proofCalls.get()==2,"Pressure recovery duplicated a worker");
        }finally{keep.countDown();acknowledge.countDown();}
    }
    /** Hold the worker between observing a stop and returning it to the
     * scheduler. A stale thrown pause must not override a newer owner action. */
    private static void supersededStop(File directory,String mode)throws Exception{
        CountDownLatch live=new CountDownLatch(1),notice=new CountDownLatch(1),observed=new CountDownLatch(1),ack=new CountDownLatch(1);
        AtomicInteger calls=new AtomicInteger();
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{
            if(calls.incrementAndGet()==1){
                next(e,1);live.countDown();
                if(!notice.await(10,TimeUnit.SECONDS))throw new AssertionError("Missing signal");
                try{e.checkCancelled();throw new AssertionError("Worker never saw the stop");}
                catch(InterruptedException stopped){
                    observed.countDown();
                    if(!ack.await(10,TimeUnit.SECONDS))throw new AssertionError("Missing acknowledgement");
                    throw stopped;
                }
            }
            if(e.checkpoint().getJSONObject("continuation").getInt("completedWork")!=1)throw new AssertionError("Lost committed work");
            return fixture(1,true);
        },codec())){
            start(tasks);tasks.submit(specification("race"));check(live.await(10,TimeUnit.SECONDS),"No committed checkpoint");
            if(mode.equals("toOwner"))tasks.setExecutionAvailable(false);else tasks.pause("race");
            notice.countDown();check(observed.await(10,TimeUnit.SECONDS),"Worker never saw initial request");
            switch(mode){
                case "toCancel":tasks.cancel("race");break;
                case "toOwner":tasks.pause("race");break;
                case "toResume":tasks.resume("race");break;
                case "toThermal":tasks.updateHealth(health().put("thermal_status",4));tasks.resume("race");break;
                case "toHost":tasks.setExecutionAvailable(false);tasks.resume("race");break;
                default:throw new AssertionError(mode);
            }
            JSONObject liveState=tasks.task("race");
            check(liveState.getBoolean("workerActive"),"Fabricated stop acknowledgement");
            if(mode.equals("toThermal")||mode.equals("toHost"))check("suspend".equals(liveState.optString("requestedControl")),
                "Owner resume overrode an independent host or device gate: "+mode);
            ack.countDown();JSONObject row=waitStopped(tasks,"race");
            switch(mode){
                case "toCancel":
                    check("cancelled".equals(row.optString("status")),"Older pause overrode cancellation");
                    tasks.resume("race");tasks.updateHealth(health());
                    check(calls.get()==1&&!row.has("completedAt"),"Cancellation allowed another attempt");return;
                case "toOwner":
                    check("checkpoint_paused".equals(row.optString("reason")),"Earlier host interruption overrode owner pause");
                    tasks.setExecutionAvailable(true);check(calls.get()==1&&"paused".equals(tasks.task("race").getString("status")),"Owner pause was not durable");
                    tasks.resume("race");break;
                case "toThermal":
                    check("thermal_critical".equals(row.optString("reason"))&&calls.get()==1,"Thermal lock lost");
                    tasks.updateHealth(health());break;
                case "toHost":
                    check("host_suspended".equals(row.optString("reason"))&&calls.get()==1,"Host availability gate lost");
                    tasks.setExecutionAvailable(true);break;
                default:check("completed".equals(row.optString("status")),"Older pause overrode an accepted owner resume");
            }
            check(awaitState(tasks,"race","completed").getLong("attempts")==2&&calls.get()==2,"Stale stop duplicated or lost the continuation");
        }finally{notice.countDown();ack.countDown();}
    }
    /** An estimate is a pure host calculation; a foreground worker holding
     * the same resource cannot prevent the waiter from ever becoming ready. */
    private static void estimateAndOwnership(File directory,String mode)throws Exception{
        java.util.List<String> order=java.util.Collections.synchronizedList(new java.util.ArrayList<>());
        java.util.concurrent.atomic.AtomicBoolean known=new java.util.concurrent.atomic.AtomicBoolean("known".equals(mode));
        CountDownLatch first=new CountDownLatch(1),release=new CountDownLatch(1);
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{
            order.add(e.taskId());
            if("ordinary".equals(e.taskId()))return new JSONObject().put("ok",true);
            if(e.attempt()==1){
                first.countDown();
                if(!release.await(10,TimeUnit.SECONDS))throw new AssertionError("Estimate barrier");
            }
            int done=(int)e.attempt()-1;
            return done<7?next(e,done+1):fixture(done,true);
        },codec())){
            tasks.setWorkerLimit(1);tasks.updateHealth(health().put("available_memory_bytes",256));
            tasks.setMemoryEstimator(r->{
                if(OP.equals(r.getString("operation")))return 256;
                r.put("operation","detached-estimate-copy");
                return known.get()?256:-1;
            });
            JSONObject pending=specification("ordinary");
            pending.remove("memoryBytes");pending.getJSONObject("request").put("operation","reasoning.compose");
            tasks.submit(pending);tasks.submit(specification("interactive").put("foreground",true));
            tasks.setExecutionAvailable(true);check(first.await(10,TimeUnit.SECONDS),"No foreground worker");
            if(mode.equals("delayed")){known.set(true);tasks.start();}
            JSONObject waiting=tasks.task("ordinary");
            check(!waiting.getBoolean("workerActive"),"Estimate granted conflicting ownership");
            check("reasoning.compose".equals(waiting.getJSONObject("request").getString("operation")),"Estimator could mutate original work");
            if(known.get())check(waiting.getBoolean("memoryKnown"),"Owner of busy resource prevented the "+mode+" estimate");
            else check("memory_estimate_required".equals(waiting.optString("reason")),"Unknown estimate hidden behind ownership");
            release.countDown();awaitState(tasks,"interactive","completed");
            if("missing".equals(mode)){
                check(!order.contains("ordinary")&&"blocked".equals(tasks.task("ordinary").optString("status")),"Unknown task ran under a guessed reservation");
                known.set(true);tasks.start();
            }
            awaitState(tasks,"ordinary","completed");awaitNoWorkers(tasks);
            int expected=mode.equals("known")?3:mode.equals("delayed")?4:8;
            check(order.indexOf("ordinary")==expected&&order.size()==9,"Unfair or duplicated estimated worker: "+order);
        }finally{release.countDown();}
    }
    /** Losing a trusted estimate invalidates the earlier, smaller reservation.
     * Pause/resume changes the displayed reason but cannot restore that grant. */
    private static void unknownAfterRestart(File directory)throws Exception{
        AtomicInteger calls=new AtomicInteger();
        ControlCognitiveTasks.Handler handler=(r,e)->{
            int call=calls.incrementAndGet();
            if(call==1)return next(e,1);
            if(call!=2||e.checkpoint().getJSONObject("continuation").getInt("completedWork")!=1)
                throw new AssertionError("Invalidated estimate lost the exact checkpoint");
            return fixture(1,true);
        };
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            tasks.setMemoryEstimator(augmented->-1);
            start(tasks);tasks.submit(specification("unknown"));
            check("memory_estimate_required".equals(awaitState(tasks,"unknown","blocked").getString("reason")),"Invalidated estimate not visible");
            tasks.pause("unknown");check("paused".equals(tasks.task("unknown").getString("status")),"Pause did not persist");
        }
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            start(tasks);tasks.resume("unknown");JSONObject row=waitStopped(tasks,"unknown");
            check("blocked".equals(row.getString("status"))&&calls.get()==1&&!row.optBoolean("memoryKnown",true),
                "Restart reused the invalidated smaller estimate");
            tasks.setMemoryEstimator(augmented->512);tasks.start();
            check(awaitState(tasks,"unknown","completed").getLong("memoryBytes")==512&&calls.get()==2,"Fresh estimate did not release a single resumed attempt");
        }
    }
    /** Cancellation and dependency reads belong to one worker invocation,
     * not the task ID for all time. Both probes use only a synthetic integer. */
    private static void retiredHandle(ControlCognitiveTasks.Execution old,String phase)throws Exception{
        boolean signal=false,dependencies=false,checkpoint=false,request=false;
        try{old.checkCancelled();}catch(InterruptedException stopped){signal=true;}
        try{old.dependencies();}catch(InterruptedException|IllegalStateException stopped){dependencies=true;}
        try{old.checkpoint();}catch(InterruptedException|IllegalStateException stopped){checkpoint=true;}
        try{old.requestSha256();}catch(InterruptedException|IllegalStateException stopped){request=true;}
        check(old.cancelled()&&signal&&dependencies&&checkpoint&&request,
            phase+" retired handle returned live="+(!old.cancelled())+" signalStopped="+signal+
            " dependencyStopped="+dependencies+" checkpointStopped="+checkpoint+" requestStopped="+request);
    }
    private static void workerIdentity(File directory)throws Exception{
        AtomicReference<ControlCognitiveTasks.Execution> first=new AtomicReference<>(),second=new AtomicReference<>();
        CountDownLatch resumed=new CountDownLatch(1),release=new CountDownLatch(1);
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{
            if(e.taskId().equals("seed"))return new JSONObject().put("ok",true).put("value",7);
            if(e.cancelled()||e.dependencies().getJSONObject(0).getJSONObject("result").getInt("value")!=7)
                throw new AssertionError("Current worker lost its dependency");
            e.checkCancelled();
            if(e.attempt()==1){first.set(e);return next(e,1);}
            second.set(e);resumed.countDown();
            if(!release.await(10,TimeUnit.SECONDS))throw new AssertionError("Retirement barrier");
            return fixture(1,true);
        },codec())){
            JSONObject seed=specification("seed");
            seed.getJSONObject("request").put("operation","reasoning.compose");
            tasks.submit(seed);tasks.submit(specification("consumer").put("dependencies",new JSONArray().put("seed")));
            start(tasks);check(resumed.await(10,TimeUnit.SECONDS),"No second worker to test attempt identity");
            check(!second.get().cancelled()&&second.get().attempt()==2&&first.get().attempt()==1,"Current handle not tied to distinct attempt");
            retiredHandle(first.get(),"resumed");
            release.countDown();awaitState(tasks,"consumer","completed");
            retiredHandle(first.get(),"old-complete");
            retiredHandle(second.get(),"current-complete");
        }finally{release.countDown();}
    }
    /** A submitted prefix may already be a fixed point. No additional work
     * is required in that case, but the worker still owes the exact prefix. */
    private static void seededClosure(File directory,String mode)throws Exception{
        JSONObject spec=specification("seeded"),seed=fixture(2,false).getJSONObject("checkpoint");
        if("foreign".equals(mode))seed.put("branch_digest","c".repeat(64));
        if("malformed".equals(mode))seed.put("derivations","not-a-list");
        spec.getJSONObject("request").put("checkpoint",seed);
        String expected=ControlCognitiveTasks.requestSha256(spec.getJSONObject("request"));
        AtomicInteger calls=new AtomicInteger();
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{
            calls.incrementAndGet();
            if(!expected.equals(e.requestSha256()))throw new AssertionError("Preseeded identity changed");
            JSONObject complete=fixture("missing".equals(mode)?1:2,true);
            if("changed".equals(mode))complete.getJSONArray("derivations").getJSONObject(0).put("hypothetical",true);
            if("rebound".equals(mode))complete.getJSONObject("verification").put("input_digest","e".repeat(64));
            if("duplicate".equals(mode))complete.getJSONArray("derivations").put(complete.getJSONArray("derivations").getJSONObject(1));
            return complete;
        },codec())){
            start(tasks);tasks.submit(spec);JSONObject task=waitStopped(tasks,"seeded");
            if(mode.equals("exact")){
                check("completed".equals(task.getString("status"))&&calls.get()==1,"Rejected an already closed, exact seed");
                check(task.getJSONObject("result").getJSONArray("derivations").length()==2,"Completion removed the supplied proof");
            }else{
                check("blocked".equals(task.getString("status"))&&!task.has("completedAt")&&"reasoning_checkpoint_invalid".equals(task.optString("reason")),
                    "Mismatched first-slice closure was accepted: "+mode);
                check(calls.get()==(("foreign".equals(mode)||"malformed".equals(mode))?0:1),"Preflight or no-retry rule failed: "+mode);
            }
            check(expected.equals(ControlCognitiveTasks.requestSha256(task.getJSONObject("request"))),"Seed was mutated in durable work");
        }
    }
    public static void main(String[] args)throws Exception{
        if(args.length==2&&args[0].equals("crash")){crashChild(new File(args[1]));return;}
        File base=Files.createTempDirectory("control-typed-scheduler-").toFile();
        for(String mode:new String[]{"retention-scope","retention-replaced","retention-withdrawn","retention-changed","receipt-copy",
            "receipt-replaced","receipt-withdrawn","receipt-changed","receipt-typed","receipt-mixed","receipt-authorized",
            "receipt-unauthorized"})verifierLifetime(new File(base,mode),mode);
        for(String mode:new String[]{"direct","descendant","rollback","still-active","independent"})
            discardOutage(new File(base,"discard-outage-"+mode),mode);
        retiringDependency(new File(base,"retire-chat"),false);
        retiringDependency(new File(base,"retire-source"),true);
        legacyRetiringDependency(new File(base,"retire-upgrade"));
        interruptedDeletion(new File(base,"lost-safe"),true);
        interruptedDeletion(new File(base,"lost-uncertain"),false);
        for(String mode:new String[]{"waiting","paused","resource","active","uncertain","legacy","approved"})
            deletedDependency(new File(base,"deleted-"+mode),mode);
        for(String mode:new String[]{"namespace","failed","cancelled","resource","uncertain"})
            dependencyOutcome(new File(base,"dependency-"+mode),mode);
        for(String mode:new String[]{"exact","missing","changed","rebound","duplicate","foreign","malformed"})
            seededClosure(new File(base,"seed-"+mode),mode);
        workerIdentity(new File(base,"worker-identity"));
        unknownAfterRestart(new File(base,"unknown-after-restart"));
        for(String mode:new String[]{"known","delayed","missing"})estimateAndOwnership(new File(base,"estimate-"+mode),mode);
        for(String mode:new String[]{"toCancel","toOwner","toResume","toThermal","toHost"})supersededStop(new File(base,"override-"+mode),mode);
        for(String mode:new String[]{"memory","thermal","saver","limit","unsafe"})pressure(new File(base,"pressure-"+mode),mode);
        fairness(new File(base,"fair"),false,false);
        fairness(new File(base,"restored-fair"),true,false);
        fairness(new File(base,"two-urgent"),false,true);
        upgrade(new File(base,"upgrade"));
        upgradeCompletion(new File(base,"upgrade-completion"));
        crossedRestart(new File(base,"crossed"));
        frozenIdentity();
        noFalseCompletion(new File(base,"unclaimed"));
        advancingSlices(new File(base,"progress"));
        for(String mode:new String[]{"pause","cancel","host","thermal"})signalAndControl(new File(base,mode),mode);
        resourceAdmission(new File(base,"admission"));
        for(String kind:new String[]{"terminal-no-proof","terminal-rewritten","terminal-not-closed","new-result-only",
            "dropped","explicit-stop","resource-stop","repeat","wrong-task","wrong-operation","wrong-request","wrong-query",
            "wrong-schema","wrong-attempt","untyped-attempt","untyped-count","inflated","new-input","changed-prefix",
            "duplicate-id","branch","not-replayed","inconsistent-stop","changed-return","missing-signal","misreported-terminal"})
            refusal(new File(base,"reject-"+kind),kind);
        unsupportedAndUncertain(new File(base,"unsupported"));
        dependentsAndDeletion(new File(base,"dependencies"));
        crashRecovery(new File(base,"crash"));
        failedCommit(new File(base,"outage"));
        System.out.println(checks+" scheduler continuation assertions passed; synthetic Horn reports, host only");
    }
}
