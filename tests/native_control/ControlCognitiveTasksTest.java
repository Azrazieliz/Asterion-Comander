package com.asterion.control;

import org.json.JSONArray;
import org.json.JSONObject;
import javax.crypto.Cipher;
import javax.crypto.spec.GCMParameterSpec;
import javax.crypto.spec.SecretKeySpec;
import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicReference;

/** Host execution regressions, deliberately not intelligence qualification. */
public final class ControlCognitiveTasksTest {
    private static int checks;
    private static void check(boolean value,String message){checks++;if(!value)throw new AssertionError(message);}
    private static JSONObject success(int number)throws Exception{return new JSONObject().put("ok",true).put("value",number);}
    private static JSONObject specification(String id,String operation,boolean safe,String... resources)throws Exception{
        return new JSONObject().put("id",id).put("objective","Actual "+id+" calculation")
            .put("request",new JSONObject().put("operation",operation).put("id",id))
            .put("replaySafe",safe).put("memoryBytes",0).put("resources",new JSONArray(resources));
    }
    static ControlCognitiveTasks.Codec codec(){return new ControlCognitiveTasks.Codec(){
        final SecretKeySpec key=new SecretKeySpec(new byte[]{1,4,9,16,25,36,49,64,81,100,121,12,43,76,111,12},"AES");
        public byte[] seal(byte[] plain)throws Exception{
            Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");cipher.init(Cipher.ENCRYPT_MODE,key);
            byte[] nonce=cipher.getIV(),body=cipher.doFinal(plain),result=new byte[nonce.length+body.length];
            System.arraycopy(nonce,0,result,0,nonce.length);System.arraycopy(body,0,result,nonce.length,body.length);return result;
        }
        public byte[] open(byte[] sealed)throws Exception{
            Cipher cipher=Cipher.getInstance("AES/GCM/NoPadding");cipher.init(Cipher.DECRYPT_MODE,key,new GCMParameterSpec(128,sealed,0,12));
            return cipher.doFinal(sealed,12,sealed.length-12);
        }
    };}
    static JSONObject health()throws Exception{return new JSONObject().put("observed_at_ms",System.currentTimeMillis()).put("battery_percent",70)
        .put("available_memory_bytes",1L<<30).put("thermal_status",0).put("charging",false);}
    static JSONObject awaitState(ControlCognitiveTasks tasks,String id,String target)throws Exception{
        long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(15);
        while(System.nanoTime()<end){JSONObject task=tasks.task(id);if(target.equals(task.optString("status")))return task;Thread.sleep(5);}
        throw new AssertionError("Expected "+id+" "+target+"; actual "+tasks.task(id));
    }
    static void awaitNoWorkers(ControlCognitiveTasks tasks)throws Exception{
        long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(15);
        while(System.nanoTime()<end){if(tasks.snapshot().getInt("running")==0)return;Thread.sleep(5);}
        throw new AssertionError("Workers did not reach actual stop");
    }
    private static void parallelDagAndOwnership(File directory)throws Exception{
        AtomicInteger active=new AtomicInteger(),maximum=new AtomicInteger(),alpha=new AtomicInteger();
        AtomicReference<Throwable> handlerFault=new AtomicReference<>();CountDownLatch entered=new CountDownLatch(2),release=new CountDownLatch(1);
        List<String> order=java.util.Collections.synchronizedList(new ArrayList<>());
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(request,execution)->{
            String id=request.getString("id");int running=active.incrementAndGet();maximum.accumulateAndGet(running,Math::max);
            try{
                if(id.equals("a")){if(alpha.incrementAndGet()!=1)throw new AssertionError("source ownership overlapped");}
                if(id.equals("c")&&alpha.get()!=0)throw new AssertionError("nested source lock overlapped");
                if(id.equals("a")||id.equals("b")){entered.countDown();if(!release.await(10,TimeUnit.SECONDS))throw new AssertionError("parallel admission timed out");}
                int value=id.equals("a")?13:id.equals("b")?29:7;
                if(id.equals("d")){JSONArray inputs=execution.dependencies();value=inputs.getJSONObject(0).getJSONObject("result").getInt("value")+inputs.getJSONObject(1).getJSONObject("result").getInt("value");}
                execution.checkpoint(new JSONObject().put("actualPartial",value));order.add(id);return success(value);
            }catch(Throwable failure){handlerFault.set(failure);throw failure;}
            finally{if(id.equals("a"))alpha.decrementAndGet();active.decrementAndGet();}
        },codec())){
            tasks.setWorkerLimit(2);tasks.updateHealth(health());
            tasks.submit(specification("a","reasoning.proof",true,"source:/alpha"));tasks.submit(specification("b","reasoning.linear",true,"source:/beta"));
            tasks.submit(specification("c","reasoning.repository",true,"source:/alpha/child"));
            tasks.submit(specification("d","reasoning.compose",true).put("dependencies",new JSONArray().put("a").put("b")));
            check(tasks.snapshot().getInt("running")==0,"Opening/submit must not acquire background execution authority");
            tasks.setExecutionAvailable(true);tasks.start();check(entered.await(10,TimeUnit.SECONDS),"Independent computations did not execute in parallel");
            check(tasks.snapshot().getInt("running")==2,"Actual two-worker state missing");
            check(!tasks.task("c").getBoolean("workerActive"),"Conflicting source worker admitted");check(!tasks.task("d").getBoolean("workerActive"),"Dependency ran before outcomes existed");
            release.countDown();JSONObject result=awaitState(tasks,"d","completed");awaitState(tasks,"c","completed");
            check(result.getJSONObject("result").getInt("value")==42,"Actual dependency result integration failed");
            check(order.indexOf("d")>order.indexOf("a")&&order.indexOf("d")>order.indexOf("b"),"DAG order violated");
            check(maximum.get()==2&&handlerFault.get()==null,"Real concurrency/ownership outcome incorrect");
            boolean rejected=false;try{tasks.submit(specification("bad","reasoning.proof",true).put("dependencies",new JSONArray().put("unknown")));}catch(IllegalArgumentException expected){rejected=true;}check(rejected,"Unknown dependency accepted");
            rejected=false;try{tasks.submit(specification("self","reasoning.proof",true).put("dependencies",new JSONArray().put("self")));}catch(IllegalArgumentException expected){rejected=true;}check(rejected,"Self-cycle accepted");
            JSONObject detached=tasks.snapshot();detached.getJSONArray("tasks").getJSONObject(0).put("status","forged");check(!tasks.task("a").getString("status").equals("forged"),"Snapshot let candidate forge persistent evidence");awaitNoWorkers(tasks);
        }
        byte[] ciphertext=Files.readAllBytes(new File(directory,"cognitive-tasks.sealed").toPath());check(!new String(ciphertext,StandardCharsets.ISO_8859_1).contains("Actual a calculation"),"Task objective stored in plaintext");
        try(ControlCognitiveTasks restored=new ControlCognitiveTasks(directory,(r,e)->success(999),codec())){
            check(restored.task("d").getJSONObject("result").getInt("value")==42,"Persistent evidence changed after restart");check(restored.snapshot().getInt("running")==0,"Completed tasks replayed");
        }
    }
    private static void checkpointPauseCancelAndLifecycle(File directory)throws Exception{
        AtomicInteger calls=new AtomicInteger();ControlCognitiveTasks.Handler handler=(request,execution)->{
            calls.incrementAndGet();int progress=execution.checkpoint().optInt("step",0);
            for(int step=progress;step<40;step++){Thread.sleep(5);execution.checkpoint(new JSONObject().put("step",step+1));}return success(40);
        };int saved;
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            tasks.setWorkerLimit(1);tasks.updateHealth(health());tasks.setExecutionAvailable(true);tasks.submit(specification("paused","reasoning.search",true));
            while(tasks.task("paused").getJSONObject("checkpoint").optInt("step",0)<3)Thread.sleep(5);
            tasks.pause("paused");JSONObject paused=awaitState(tasks,"paused","paused");saved=paused.getJSONObject("checkpoint").getInt("step");
            check(saved>=3&&saved<40,"Pause did not preserve actual computation checkpoint");check(!paused.getBoolean("workerActive"),"Pause claimed stopped before worker acknowledgement");
        }
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            check(tasks.task("paused").getJSONObject("checkpoint").getInt("step")==saved,"Checkpoint was lost across process lifecycle");
            tasks.updateHealth(health());tasks.setWorkerLimit(1);tasks.setExecutionAvailable(true);tasks.resume("paused");
            check(awaitState(tasks,"paused","completed").getJSONObject("result").getInt("value")==40,"Resumed computation failed");check(calls.get()==2,"Paused worker was duplicated");
            tasks.submit(specification("cancelled","reasoning.search",true));while(tasks.task("cancelled").getJSONObject("checkpoint").optInt("step",0)<2)Thread.sleep(5);
            tasks.cancel("cancelled");check(!awaitState(tasks,"cancelled","cancelled").getBoolean("workerActive"),"Cancelled worker still owned execution");
            tasks.submit(specification("lifecycle","reasoning.search",true));while(tasks.task("lifecycle").getJSONObject("checkpoint").optInt("step",0)<2)Thread.sleep(5);
            tasks.setExecutionAvailable(false);JSONObject suspended=awaitState(tasks,"lifecycle","paused");check(suspended.getString("reason").equals("host_suspended"),"Host interruption did not distinguish owner pause");
            tasks.setExecutionAvailable(true);awaitState(tasks,"lifecycle","completed");awaitNoWorkers(tasks);
            tasks.submit(specification("active-hot","reasoning.search",true));while(tasks.task("active-hot").getJSONObject("checkpoint").optInt("step",0)<2)Thread.sleep(5);
            tasks.updateHealth(health().put("thermal_status",4));check(awaitState(tasks,"active-hot","blocked").getString("reason").equals("thermal_critical"),"Active pure work ignored actual critical thermal change");
            check(!tasks.task("active-hot").getBoolean("workerActive"),"Thermal suspension claimed stop without worker acknowledgement");tasks.updateHealth(health());awaitState(tasks,"active-hot","completed");awaitNoWorkers(tasks);
        }
    }
    private static void deviceAdmission(File directory)throws Exception{
        AtomicInteger executions=new AtomicInteger();try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->success(executions.incrementAndGet()),codec())){
            tasks.setExecutionAvailable(true);tasks.updateHealth(health().put("thermal_status",4));tasks.submit(specification("hot","reasoning.search",true));
            check(tasks.task("hot").getString("status").equals("blocked")&&executions.get()==0,"Critical thermal computation admitted");tasks.updateHealth(health());awaitState(tasks,"hot","completed");
            tasks.updateHealth(health().put("battery_percent",7));tasks.submit(specification("battery","reasoning.search",true));check(tasks.task("battery").getString("reason").equals("battery_reserve"),"Background battery reserve not enforced");
            tasks.updateHealth(health().put("charging",true).put("battery_percent",7));awaitState(tasks,"battery","completed");
            tasks.updateHealth(health().put("available_memory_bytes",100));tasks.submit(specification("memory","reasoning.search",true).put("memoryBytes",200));check(tasks.task("memory").getString("reason").equals("memory_pressure"),"Memory overcommit admitted");
            tasks.updateHealth(health());awaitState(tasks,"memory","completed");awaitNoWorkers(tasks);
            ControlAttentionPolicy.Decision normal=ControlAttentionPolicy.assess(health(),new JSONObject(),0,0,4,System.currentTimeMillis());check(normal.effort.equals("ultra"),"Default reasoning quality was weakened");
            ControlAttentionPolicy.Decision trivial=ControlAttentionPolicy.assess(health(),new JSONObject().put("difficulty",0).put("uncertainty",0).put("consequence",0),0,0,4,System.currentTimeMillis());check(trivial.effort.equals("standard"),"Explicitly trivial work cannot reduce wasted effort");
            JSONObject unknown=specification("unknown-memory","reasoning.search",true);unknown.remove("memoryBytes");tasks.submit(unknown);check(tasks.task("unknown-memory").getString("reason").equals("memory_estimate_required"),"Unbounded unknown native allocation silently admitted");
            tasks.setMemoryEstimator(request->128L);tasks.updateHealth(health());awaitState(tasks,"unknown-memory","completed");check(tasks.task("unknown-memory").getLong("memoryBytes")==128,"Trusted memory reservation was not bound to admitted work");awaitNoWorkers(tasks);
        }
    }
    private static void conversationDeletion(File directory)throws Exception{
        String secret="exclusively-conversation-derived-sensitive-marker";
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->success(1),codec())){
            tasks.submit(specification("private","reasoning.proof",true).put("conversationId","delete-this-conversation").put("objective",secret));
            tasks.submit(specification("dependent","reasoning.compose",true).put("dependencies",new JSONArray().put("private")).put("objective",secret+"-derived"));
            tasks.submit(specification("separate","reasoning.proof",true).put("conversationId","delete-this-conversation").put("retentionAuthority","owner-objective-8"));
            tasks.submit(specification("forged-retention","reasoning.proof",true).put("conversationId","delete-this-conversation").put("retentionAuthority","candidate-self-report"));
            tasks.submit(specification("unrelated","reasoning.proof",true).put("conversationId","another-conversation"));tasks.setRetentionVerifier((task,conversation)->task.optString("retentionAuthority").equals("owner-objective-8"));
            JSONObject receipt=tasks.discardConversation("delete-this-conversation");check(receipt.getBoolean("complete")&&receipt.getBoolean("tombstoneCommitted"),"Deletion did not establish committed lifecycle boundary");
            check(receipt.getJSONArray("deletedTasks").length()==3,"Exclusive sources/dependents/forged retention not removed");check(receipt.getJSONArray("retained").length()==1,"Independent retention exception not explicit");check(tasks.snapshot().getJSONArray("tasks").length()==2,"Unrelated/independently retained task changed");
            boolean rejected=false;try{tasks.submit(specification("resurrection","reasoning.proof",true).put("request",new JSONObject().put("operation","reasoning.proof").put("conversation_id","delete-this-conversation")));}catch(IllegalArgumentException expected){rejected=true;}check(rejected,"Deleted conversation reintroduced by alternate request field");
        }
        String retained=new String(codec().open(Files.readAllBytes(new File(directory,"cognitive-tasks.sealed").toPath())),StandardCharsets.UTF_8);check(!retained.contains(secret),"Deleted private derived content remained in materialized task store");
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->success(1),codec())){
            check(tasks.snapshot().getJSONArray("tasks").length()==2,"Deleted tasks resurrected after reopen");boolean rejected=false;try{tasks.submit(specification("resurrection2","reasoning.proof",true).put("conversationId","delete-this-conversation"));}catch(IllegalArgumentException expected){rejected=true;}check(rejected,"Conversation tombstone was not durable");
        }
        File liveDirectory=new File(directory,"active");CountDownLatch started=new CountDownLatch(1),release=new CountDownLatch(1);
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(liveDirectory,(r,e)->{
            started.countDown();release.await(10,TimeUnit.SECONDS);e.checkpoint(new JSONObject().put("private",secret));return success(7).put("secret",secret);
        },codec())){
            tasks.updateHealth(health());tasks.setExecutionAvailable(true);tasks.submit(specification("active-private","reasoning.long",true).put("conversationId","active-conversation").put("objective",secret));check(started.await(10,TimeUnit.SECONDS),"Active deletion fixture did not start");
            JSONObject receipt=tasks.discardConversation("active-conversation");check(!receipt.getBoolean("complete")&&receipt.getJSONArray("awaitingWorkers").length()==1,"Deletion falsely claimed to erase unacknowledged running state");
            check(!tasks.snapshot().toString().contains(secret),"Pending deletion exposed stale private objective/checkpoint");release.countDown();awaitNoWorkers(tasks);check(tasks.snapshot().getJSONArray("tasks").length()==0,"Deleted task persisted/reintroduced its returned result");
        }
        retained=new String(codec().open(Files.readAllBytes(new File(liveDirectory,"cognitive-tasks.sealed").toPath())),StandardCharsets.UTF_8);check(!retained.contains(secret),"Late worker checkpoint resurrected deleted private data");
    }
    private static void uncertainEffects(File directory)throws Exception{
        AtomicInteger invocations=new AtomicInteger();try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->{
            invocations.incrementAndGet();e.checkpoint(new JSONObject().put("submission","outcome_unknown"));throw new java.io.IOException("Network broke after side effect");
        },codec())){
            tasks.setExecutionAvailable(true);tasks.updateHealth(health());tasks.submit(specification("transfer","host.transfer",false));JSONObject blocked=awaitState(tasks,"transfer","blocked");check(blocked.getString("reason").equals("reconciliation_required"),"Uncertain side effect treated as safe failure");
            for(JSONObject unchanged:new JSONObject[]{tasks.pause("transfer"),tasks.cancel("transfer"),tasks.resume("transfer")}){
                check(unchanged.getString("status").equals("blocked")&&unchanged.getString("reason").equals("reconciliation_required"),"Ordinary control replaced unresolved reconciliation");
                check(unchanged.getJSONObject("checkpoint").getString("submission").equals("outcome_unknown"),"Ordinary control lost checkpoint evidence");
            }
            Thread.sleep(20);check(invocations.get()==1,"Ordinary controls replayed uncertain effect");
            boolean rejected=false;try{tasks.reconcile("transfer",new JSONObject().put("completed",true),false);}catch(IllegalArgumentException expected){rejected=true;}check(rejected,"Candidate self-report replaced independent reconciliation authority");
            tasks.setReceiptVerifier((request,receipt)->receipt.optString("independentPostcondition").equals("checked-remote-object-42"));rejected=false;
            try{tasks.reconcile("transfer",new JSONObject().put("completed",true),false);}catch(IllegalArgumentException expected){rejected=true;}check(rejected,"Unverified receipt accepted");
            tasks.reconcile("transfer",new JSONObject().put("completed",true).put("independentPostcondition","checked-remote-object-42"),false);check(tasks.task("transfer").getString("status").equals("completed"),"Independent actual completion not integrated");awaitNoWorkers(tasks);
        }
    }
    private static void writerLeaseAndTamper(File directory)throws Exception{
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->success(1),codec())){
            tasks.submit(specification("secret","reasoning.proof",true));boolean rejected=false;
            try(ControlCognitiveTasks second=new ControlCognitiveTasks(directory,(r,e)->success(2),codec())){}catch(java.io.IOException expected){rejected=true;}check(rejected,"Two schedulers acquired same ownership ledger");
        }
        File state=new File(directory,"cognitive-tasks.sealed");byte[] content=Files.readAllBytes(state.toPath());content[content.length-4]^=1;Files.write(state.toPath(),content);
        boolean rejected=false;try(ControlCognitiveTasks ignored=new ControlCognitiveTasks(directory,(r,e)->success(2),codec())){}catch(Exception expected){rejected=true;}check(rejected,"Tampered task evidence accepted or silently replaced by fresh empty state");
    }
    private static void retainedLanguageModelAcrossUpgrade(File directory)throws Exception{
        SecretKeySpec key=new SecretKeySpec(new byte[32],"AES");
        ControlCognitiveStore store=new ControlCognitiveStore(directory,key);
        ControlNativeCognition adapter=new ControlNativeCognition(store);
        java.lang.reflect.Method prepare=ControlNativeCognition.class.getDeclaredMethod("prepare",JSONObject.class,ControlNativeCognition.Kernel.class);
        java.lang.reflect.Method publish=ControlNativeCognition.class.getDeclaredMethod("prepareContextPublication",JSONObject.class,JSONObject.class,JSONObject.class);
        prepare.setAccessible(true);publish.setAccessible(true);
        // This fixture exercises host identity and encrypted source retention,
        // not language inference or the quality of a native model.
        JSONObject oldModel=new JSONObject().put("revision","model-old").put("evidence",new JSONArray().put("grammar-root"))
            .put("sourceWorks",new JSONArray()).put("grammar",new JSONObject().put("testMarker","old-model"));
        JSONObject bootstrap=new JSONObject().put("model",oldModel).put("originalSources",new JSONArray())
            .put("annotationProducer","host-test");
        JSONObject first=new JSONObject().put("objectiveId","first").put("conversation_id","pinned-language")
            .put("project","General").put("text","first request").put("language","en").put("requestId","first");
        JSONObject prepared=(JSONObject)prepare.invoke(adapter,first,(ControlNativeCognition.Kernel)(input->bootstrap));
        String modelSource=prepared.getString("retainedLanguageModelSource");
        JSONObject context=new JSONObject().put("modelRevision","model-old").put("knowledge",new JSONObject())
            .put("selfModel",new JSONObject()).put("sourceDependencies",new JSONArray().put(prepared.getString("sourceId")).put("grammar-root"));
        JSONObject result=new JSONObject().put("context",context).put("state","completed");
        JSONObject publication=(JSONObject)publish.invoke(adapter,prepared,result,store.metadataSnapshot());
        store.apply("memory.put",publication,"conversation:pinned-language");
        JSONObject second=new JSONObject(first.toString()).put("objectiveId","second").put("requestId","second").put("text","second request");
        JSONObject continued=(JSONObject)prepare.invoke(new ControlNativeCognition(store),second,
            (ControlNativeCognition.Kernel)(input->{throw new AssertionError("Pinned language revision was replaced by bootstrap");}));
        check(modelSource.equals(continued.getString("retainedLanguageModelSource")),"Model source identity changed");
        check(oldModel.toString().equals(continued.getJSONObject("nativeRequest").getJSONObject("model").toString()),"Retained model bytes changed");
        check(continued.getString("modelRevision").equals("model-old"),"Conversation changed grammar revision");
        store.apply("source.delete",new JSONObject().put("id",modelSource),"device:control");
        java.lang.reflect.Method read=ControlNativeCognition.class.getDeclaredMethod("readPinnedModel",String.class,String.class,String.class,String.class);
        read.setAccessible(true);boolean revoked=false;
        try{read.invoke(adapter,modelSource,"model-old",prepared.getString("retainedLanguageModelDigest"),
            prepared.getString("retainedLanguageModelTextSha256"));}
        catch(java.lang.reflect.InvocationTargetException expected){revoked=expected.getCause() instanceof SecurityException;}
        check(revoked,"Deleted language model was silently reacquired from an old pin");
    }
    private static void liveAuthenticatedRootFence(File directory)throws Exception{
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->success(1),codec())){
            tasks.submit(specification("retained","reasoning.proof",true));
            File root=new File(directory,"cognitive-tasks.sealed");
            byte[] replacement="independently replaced root".getBytes(StandardCharsets.UTF_8);
            Files.write(root.toPath(),replacement);
            boolean rejected=false;
            try{tasks.submit(specification("new-task","reasoning.proof",true));}
            catch(java.io.IOException expected){rejected=true;}
            check(rejected,"Live root replacement was treated as a durable commit");
            check(java.util.Arrays.equals(replacement,Files.readAllBytes(root.toPath())),
                "Live replaced root was overwritten by a cached transaction");
            check(tasks.snapshot().getJSONArray("tasks").length()==1,
                "Non-durable task appeared in active scheduler after root replacement");
        }
    }
    private static void exactSealedCoordinates(File directory)throws Exception{
        Files.createDirectories(directory.toPath());
        File state=new File(directory,"cognitive-tasks.sealed");
        Object[][] malformed={{"revision","2"},{"revision",2.5},{"revision",-1},
            {"revision",new java.math.BigInteger("9223372036854775808")},
            {"dispatchTurn","1"},{"dispatchTurn",1.25},{"dispatchTurn",3}};
        for(Object[] fixture:malformed){
            JSONObject root=new JSONObject().put("schema","asterion.control.cognitive-tasks/1")
                .put("revision",2).put("dispatchTurn",1).put("tasks",new JSONArray())
                .put((String)fixture[0],fixture[1]);
            String body=root.toString();
            String sha=java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256")
                .digest(body.getBytes(StandardCharsets.UTF_8)));
            byte[] encrypted=codec().seal(new JSONObject().put("sha256",sha).put("content",body)
                .toString().getBytes(StandardCharsets.UTF_8));
            Files.write(state.toPath(),encrypted);
            boolean rejected=false;
            try(ControlCognitiveTasks ignored=new ControlCognitiveTasks(directory,(r,e)->success(1),codec())){}
            catch(java.io.IOException expected){rejected=true;}
            check(rejected,"Coercive authenticated scheduler coordinate accepted: "+fixture[0]);
            check(java.util.Arrays.equals(encrypted,Files.readAllBytes(state.toPath())),
                "Rejected authenticated journal replaced or rewritten");
        }
        Files.delete(state.toPath());
    }
    private static void durabilityFailure(File directory)throws Exception{
        java.util.concurrent.atomic.AtomicBoolean fail=new java.util.concurrent.atomic.AtomicBoolean();ControlCognitiveTasks.Codec original=codec();
        ControlCognitiveTasks.Codec failing=new ControlCognitiveTasks.Codec(){public byte[] seal(byte[] value)throws Exception{if(fail.get())throw new java.io.IOException("injected_storage_outage");return original.seal(value);}public byte[] open(byte[] value)throws Exception{return original.open(value);}};
        AtomicInteger calls=new AtomicInteger();CountDownLatch entered=new CountDownLatch(1),release=new CountDownLatch(1);
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(request,execution)->{calls.incrementAndGet();entered.countDown();release.await(10,TimeUnit.SECONDS);return success(12);},failing)){
            fail.set(true);boolean rejected=false;try{tasks.submit(specification("not-durable","reasoning.proof",true));}catch(java.io.IOException expected){rejected=true;}
            check(rejected&&tasks.snapshot().getJSONArray("tasks").length()==0,"Failed task transaction created runnable uncommitted task");check(!tasks.snapshot().getString("persistenceProblem").isEmpty(),"Storage failure hidden");
            fail.set(false);tasks.retryPersistence();tasks.updateHealth(health());tasks.setExecutionAvailable(true);tasks.submit(specification("completion-outage","reasoning.proof",true));check(entered.await(10,TimeUnit.SECONDS),"Durability fixture did not start");
            fail.set(true);release.countDown();awaitNoWorkers(tasks);check(tasks.task("completion-outage").getString("status").equals("blocked"),"Uncommitted completion reported success");
            fail.set(false);tasks.retryPersistence();awaitState(tasks,"completion-outage","completed");check(calls.get()==2,"Durability recovery did not recompute safe unknown outcome");awaitNoWorkers(tasks);
        }
    }
    private static void pressureDuringWriteOutage(File directory,String mode)throws Exception{
        ControlCognitiveTasks.Codec original=codec();
        java.util.concurrent.atomic.AtomicBoolean fail=new java.util.concurrent.atomic.AtomicBoolean();
        ControlCognitiveTasks.Codec fault=new ControlCognitiveTasks.Codec(){
            public byte[] open(byte[] value)throws Exception{return original.open(value);}
            public byte[] seal(byte[] value)throws Exception{
                if(fail.getAndSet(false))throw new java.io.SyncFailedException("temporary fixture outage");
                return original.seal(value);
            }
        };
        AtomicInteger calls=new AtomicInteger();
        ControlCognitiveTasks queue=new ControlCognitiveTasks(directory,(r,e)->success(calls.incrementAndGet()),fault);
        try(ControlCognitiveTasks tasks=queue){
            tasks.updateHealth(health());
            tasks.submit(specification("ordinary","memory.recall",true).put("memoryBytes",4096));
            tasks.submit(specification("held","memory.recall",true));tasks.pause("held");
            fail.set(true);boolean failed=false;
            try{tasks.setExecutionAvailable(true);}catch(java.io.SyncFailedException expected){failed=true;}
            check(failed&&tasks.transientWritePending()&&calls.get()==0,"No failed pre-dispatch transition");
            if(mode.equals("closed")){
                queue.close();boolean closed=false;
                try{queue.updateHealth(health());}catch(IllegalStateException expected){closed=true;}
                check(closed&&!queue.recoverTransientWrite()&&calls.get()==0,"A closed worker queue accepted telemetry or restarted");
                return;
            }
            long revision=tasks.snapshot().getLong("revision");
            JSONObject sample=health();String reason;
            switch(mode){
                case "memory":sample.put("available_memory_bytes",1024);reason="memory_pressure";break;
                case "battery":sample.put("battery_percent",8);reason="battery_reserve";break;
                default:sample.put("thermal_status",4);reason="thermal_critical";
                    if(mode.equals("stale"))sample.put("observed_at_ms",System.currentTimeMillis()-180000);
            }
            tasks.updateHealth(sample);
            sample.put("thermal_status",0).put("available_memory_bytes",1L<<30).put("battery_percent",80);
            tasks.updateHealth(null); // no new observation must not mean the device cooled
            boolean refused=false;
            try{tasks.submit(specification("during-outage","memory.recall",true));}catch(java.io.IOException expected){refused=true;}
            check(refused&&tasks.transientWritePending()&&tasks.snapshot().getLong("revision")==revision&&calls.get()==0,
                "Telemetry opened storage or changed the durable revision");
            check(tasks.recoverTransientWrite()&&!tasks.snapshot().getBoolean("executionAvailable")&&calls.get()==0,
                "Recovery bypassed host availability");
            tasks.setExecutionAvailable(true);
            JSONObject row=tasks.task("ordinary");
            check("blocked".equals(row.opt("status"))&&reason.equals(row.opt("reason"))&&row.getInt("attempts")==0
                &&!row.has("result")&&calls.get()==0,"Stale pre-outage admission dispatched ordinary work: "+mode);
            if(reason.equals("thermal_critical")){
                tasks.submit(specification("later","memory.recall",true));
                check(tasks.task("later").getInt("attempts")==0&&reason.equals(tasks.task("later").opt("reason")),
                    "Newly submitted work bypassed retained thermal pressure");
                tasks.cancel("later");
            }
            if(mode.equals("memory")){
                tasks.submit(specification("smaller","memory.recall",true).put("memoryBytes",128));
                awaitState(tasks,"smaller","completed");
                check(tasks.task("ordinary").getInt("attempts")==0&&calls.get()==1,"An unrelated small grant lifted memory pressure");
            }
            tasks.updateHealth(health());awaitState(tasks,"ordinary","completed");awaitNoWorkers(tasks);
            check(tasks.task("ordinary").getInt("attempts")==1&&"paused".equals(tasks.task("held").opt("status"))
                &&calls.get()==(mode.equals("memory")?2:1),"Cooling repeated work or overrode owner control");
        }
    }
    private static void incompleteObjectiveRetainsEvidence(File directory)throws Exception{
        AtomicInteger constructions=new AtomicInteger(),dependents=new AtomicInteger();
        ControlCognitiveTasks.Handler handler=(request,execution)->{
            if(request.getString("id").equals("requires-evidence")){
                constructions.incrementAndGet();execution.checkpoint(new JSONObject().put("stage","source_constructed"));
                return new JSONObject().put("ok",true).put("objectiveComplete",false).put("blocked",true)
                    .put("blockKind","independent_evidence").put("reason","A withheld source-domain observation is still required")
                    .put("competence_acquired",false).put("source","operational candidate source retained for further evidence")
                    .put("verification",new JSONObject().put("validation_passed",false).put("observed_counterexample",17));
            }
            dependents.incrementAndGet();return success(1);
        };
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            tasks.updateHealth(health());tasks.submit(specification("requires-evidence","competence.construct",false));
            tasks.submit(specification("dependent-objective","reasoning.compose",true).put("dependencies",new JSONArray().put("requires-evidence")));
            tasks.setExecutionAvailable(true);JSONObject blocked=awaitState(tasks,"requires-evidence","blocked");awaitNoWorkers(tasks);
            check(!blocked.getBoolean("objectiveComplete")&&blocked.getString("blockKind").equals("independent_evidence"),"Successful computation falsely completed an unqualified objective");
            check(blocked.getString("reason").equals("A withheld source-domain observation is still required"),"Actual independent-evidence blocker was lost");
            check(blocked.getJSONObject("result").getString("source").contains("operational candidate source")&&
                blocked.getJSONObject("result").getJSONObject("verification").getInt("observed_counterexample")==17,"Source/verification evidence lost when objective remained blocked");
            check(!blocked.has("completedAt")&&blocked.getLong("computationReturnedAt")>0,"Objective completion timestamp fabricated from a returned computation");
            tasks.pause("requires-evidence");tasks.resume("requires-evidence");tasks.setExecutionAvailable(false);tasks.setExecutionAvailable(true);tasks.updateHealth(health());tasks.start();
            check(constructions.get()==1&&dependents.get()==0,"Lifecycle, health or pause/resume retried missing evidence or released dependent work");
            check(tasks.task("requires-evidence").getString("status").equals("blocked"),"Evidence-dependent objective left its blocked state without new evidence");
        }
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            tasks.updateHealth(health());tasks.setExecutionAvailable(true);tasks.start();
            check(tasks.task("requires-evidence").getString("status").equals("blocked")&&constructions.get()==1&&dependents.get()==0,"Restart replayed an independently unqualified objective");
            check(tasks.task("requires-evidence").getJSONObject("result").getJSONObject("verification").getInt("observed_counterexample")==17,"Restart lost independent-evidence continuation checkpoint");
        }
    }
    private static void ordinaryCompletionEvidence(File directory)throws Exception{
        AtomicInteger children=new AtomicInteger(),attempts=new AtomicInteger();
        Object[] malformed={JSONObject.NULL,0,"true","false",new JSONObject(),new JSONArray()};
        ControlCognitiveTasks.Handler handler=(request,execution)->{
            String id=request.getString("id");
            if(id.startsWith("child-"))children.incrementAndGet();
            if(id.startsWith("bad-")){
                attempts.incrementAndGet();execution.checkpoint(new JSONObject().put("cursor",17));
                return success(1).put("objectiveComplete",malformed[Integer.parseInt(id.substring(4))]);
            }
            if(id.equals("contradiction"))return success(1).put("objectiveComplete",true).put("blocked",true);
            if(id.equals("coerced"))return success(1).put("ok","true");
            return success(2);
        };
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            tasks.setWorkerLimit(1);tasks.updateHealth(health());
            for(int i=0;i<malformed.length;i++){
                tasks.submit(specification("bad-"+i,"fixture.measure",true));
                tasks.submit(specification("child-"+i,"fixture.aggregate",true).put("dependencies",new JSONArray().put("bad-"+i)));
            }
            tasks.submit(specification("contradiction","fixture.measure",true));
            tasks.submit(specification("coerced","fixture.measure",true));
            tasks.setExecutionAvailable(true);awaitNoWorkers(tasks);
            check(!tasks.storageBlocked(),"Invalid objective flag was misclassified as a ledger outage");
            for(int i=0;i<malformed.length;i++){
                JSONObject row=tasks.task("bad-"+i);
                check("blocked".equals(row.opt("status"))&&"objective_completion_invalid".equals(row.opt("reason"))
                    &&Boolean.FALSE.equals(row.opt("objectiveComplete"))&&!row.has("completedAt"),"Invalid objective released work: "+row);
                JSONObject rejected=row.getJSONObject("result");
                check(Boolean.TRUE.equals(rejected.opt("hostRejectedResult"))&&Boolean.FALSE.equals(rejected.opt("objectiveComplete"))
                    &&Boolean.FALSE.equals(rejected.opt("ok"))&&!rejected.has("legacyReturn"),"Waiter received no conclusive rejection");
                check(row.getJSONObject("checkpoint").getInt("cursor")==17&&"dependency_unsatisfied".equals(tasks.task("child-"+i).opt("reason")),
                    "Malformed return lost checkpoint or dependency stop");
            }
            check("blocked".equals(tasks.task("contradiction").opt("status"))&&"failed".equals(tasks.task("coerced").opt("status")),
                "Contradictory claims or non-boolean success released work");
            tasks.submit(specification("unrelated","fixture.measure",true));
            check(awaitState(tasks,"unrelated","completed").getJSONObject("result").getInt("value")==2,"Bad return froze unrelated work");
        }
        try(ControlCognitiveTasks reopened=new ControlCognitiveTasks(directory,handler,codec())){
            reopened.updateHealth(health());reopened.setExecutionAvailable(true);awaitNoWorkers(reopened);
            check(attempts.get()==malformed.length&&children.get()==0&&!reopened.storageBlocked(),"Restart replayed malformed work or released its children");
        }
    }
    private static void partialReceipt(File directory)throws Exception{
        AtomicInteger attempts=new AtomicInteger(),children=new AtomicInteger();
        ControlCognitiveTasks.Handler handler=(request,execution)->{
            if("parent".equals(request.getString("id"))){attempts.incrementAndGet();return success(1).put("objectiveComplete",JSONObject.NULL);}
            children.incrementAndGet();return success(2);
        };
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            tasks.updateHealth(health());tasks.submit(specification("parent","fixture.observe",false));
            tasks.submit(specification("child","fixture.aggregate",true).put("dependencies",new JSONArray().put("parent")));
            tasks.setExecutionAvailable(true);awaitNoWorkers(tasks);
            check("reconciliation_required".equals(tasks.task("parent").opt("reason"))&&!tasks.storageBlocked(),"Uncertain effect was settled or froze the scheduler");
            tasks.setReceiptVerifier((r,x)->"observed".equals(x.opt("postcondition")));
            JSONObject receipt=new JSONObject().put("postcondition","observed").put("completed",true).put("safeToRetry",true).put("blocked",true);
            for(Object flag:new Object[]{JSONObject.NULL,"false",true}){
                JSONObject row=tasks.reconcile("parent",receipt.put("objectiveComplete",flag),true);
                check("reconciliation_required".equals(row.opt("reason"))&&!row.has("completedAt")&&attempts.get()==1,
                    "Invalid receipt permitted completion or retry: "+row);
            }
            JSONObject row=tasks.reconcile("parent",receipt.put("objectiveComplete",false),true);awaitNoWorkers(tasks);
            check("blocked".equals(row.opt("status"))&&Boolean.FALSE.equals(row.opt("objectiveComplete"))
                &&!row.has("completedAt")&&row.getLong("computationReturnedAt")>0,"Suboperation receipt completed an unresolved objective");
            receipt.put("objectiveComplete",true);
            check(Boolean.FALSE.equals(row.getJSONObject("result").opt("objectiveComplete"))&&"dependency_unsatisfied".equals(tasks.task("child").opt("reason")),
                "Suboperation receipt or dependent blocker lost");
            tasks.pause("parent");tasks.resume("parent");
        }
        try(ControlCognitiveTasks reopened=new ControlCognitiveTasks(directory,handler,codec())){
            reopened.updateHealth(health());reopened.setExecutionAvailable(true);awaitNoWorkers(reopened);
            check(attempts.get()==1&&children.get()==0&&"blocked".equals(reopened.task("parent").opt("status"))
                &&Boolean.FALSE.equals(reopened.task("parent").getJSONObject("result").opt("objectiveComplete")),
                "Restart replayed a settled suboperation or released its child");
        }
    }
    // Two urgent streams alternately finish. Ordering alone cannot help a
    // worker that needs both devices, or more memory than either leaves free.
    private static void fairDrain(File directory,String mode)throws Exception{
        boolean memory=mode.equals("memory")||mode.equals("memory-drop");
        CountDownLatch a=new CountDownLatch(1),b=new CountDownLatch(1),replacement=new CountDownLatch(1);
        CountDownLatch joint=new CountDownLatch(1),free=new CountDownLatch(1);
        ControlCognitiveTasks.Handler handler=(request,execution)->{
            CountDownLatch barrier=switch(execution.taskId()){
                case "A0"->a;case "B0"->b;case "A1"->replacement;case "joint"->joint;case "free"->free;default->null;
            };
            if(barrier!=null&&!barrier.await(10,TimeUnit.SECONDS))throw new AssertionError("Drain barrier "+execution.taskId());
            return success(1);
        };
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            try{
                tasks.setWorkerLimit(2);tasks.updateHealth(health().put("available_memory_bytes",100));
                for(String id:new String[]{"A0","B0"})tasks.submit(stream(id));
                JSONObject objective=specification("joint","fixture.aggregate",true,
                    memory?new String[0]:new String[]{"fixture:/A","fixture:/B"}).put("memoryBytes",memory?90:60);
                if(mode.equals("dependency")){
                    tasks.submit(specification("input","fixture.input",true));tasks.pause("input");
                    objective.put("dependencies",new JSONArray().put("input"));
                }
                tasks.submit(objective);tasks.setExecutionAvailable(true);
                tasks.submit(stream("A1"));a.countDown();awaitState(tasks,"A0","completed");
                check(tasks.task("A1").optLong("lastServedTurn")==3,"Initial foreground priority changed: "+mode);
                tasks.submit(stream("B1"));b.countDown();awaitState(tasks,"B0","completed");
                if(mode.equals("dependency")){
                    check(tasks.task("B1").getInt("attempts")==1&&!tasks.task("joint").has("readySinceTurn"),
                        "Unready dependency held a free slot");return;
                }
                check(tasks.task("joint").getLong("readySinceTurn")==0&&tasks.task("B1").getInt("attempts")==0,
                    "Refill stole the aged joint turn: "+mode);
                check(tasks.task("A1").getBoolean("workerActive")&&tasks.task("A1").optString("requestedControl").isEmpty(),
                    "Fairness requested interruption of a live worker");
                check(tasks.snapshot().getInt("running")==1,"Waiting work claimed a live slot: "+mode);
                switch(mode){
                    case "pause"->tasks.pause("joint");
                    case "cancel"->tasks.cancel("joint");
                    case "memory-drop"->tasks.updateHealth(health().put("available_memory_bytes",70));
                    case "reopen"->tasks.setExecutionAvailable(false);
                    case "idle","thermal"->{
                        if(mode.equals("idle"))tasks.setExecutionAvailable(false);
                        else tasks.updateHealth(health().put("thermal_status",4));
                        tasks.cancel("joint");
                        check(tasks.task("B1").getInt("attempts")==0&&tasks.snapshot().getInt("running")==1,
                            "Owner cancellation bypassed host/thermal gate: "+mode);
                        tasks.updateHealth(health().put("available_memory_bytes",100));tasks.setExecutionAvailable(true);
                    }
                    default->{
                        boolean batch=mode.equals("aggregate");
                        if(batch){tasks.setExecutionAvailable(false);tasks.setWorkerLimit(3);}
                        tasks.submit(specification("free","fixture.unrelated",true,"fixture:/C")
                            .put("memoryBytes",memory?10:batch?30:40).put("priority",10));
                        if(batch){
                            tasks.submit(specification("extra","fixture.other",true,"fixture:/D").put("memoryBytes",20));
                            tasks.setExecutionAvailable(true);
                            check(tasks.task("extra").getInt("attempts")==0,"Two small grants together consumed the protected headroom");
                            tasks.start();
                            check(tasks.task("extra").getInt("attempts")==0,"Rescheduling ignored active compatible memory");
                        }
                        check(tasks.task("free").getBoolean("workerActive")&&tasks.task("B1").getInt("attempts")==0,
                            "Joint turn held unrelated compatible work: "+mode);
                        replacement.countDown();awaitState(tasks,"A1","completed");
                        check(tasks.task("joint").getBoolean("workerActive")&&tasks.task("free").getBoolean("workerActive")
                            &&tasks.task("B1").getInt("attempts")==0,"Joint worker did not acquire its turn: "+mode);
                        joint.countDown();awaitState(tasks,"joint","completed");
                        if(batch)check(tasks.task("extra").getInt("attempts")==1,"Headroom was not released after the joint task");
                    }
                }
                check(tasks.task("B1").getInt("attempts")==("reopen".equals(mode)?0:1),"Incorrect refill after joint reservation: "+mode);
                if(!mode.equals("pair")&&!mode.equals("memory")&&!mode.equals("aggregate"))
                    check(tasks.task("joint").getInt("attempts")==0,"Ineligible waiter ran: "+mode);
            }finally{
                a.countDown();b.countDown();replacement.countDown();joint.countDown();free.countDown();awaitNoWorkers(tasks);
            }
        }
        if(mode.equals("reopen"))try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,handler,codec())){
            tasks.setWorkerLimit(2);tasks.updateHealth(health().put("available_memory_bytes",100));
            check(tasks.snapshot().getInt("running")==0&&tasks.task("joint").getLong("readySinceTurn")==0,
                "Reopen lost the dispatch age or started ungranted work");
            tasks.setExecutionAvailable(true);awaitNoWorkers(tasks);
            check(tasks.task("joint").getLong("lastServedTurn")==4&&tasks.task("B1").getLong("lastServedTurn")==5,
                "Restored joint task lost its earned turn");
        }
    }
    private static JSONObject stream(String id)throws Exception{
        return specification(id,"fixture.stream",false,"fixture:/"+id.substring(0,1)+"/source")
            .put("memoryBytes",20).put("foreground",true);
    }
    private static void crashDuringDeletion(File directory)throws Exception{
        String java=new File(System.getProperty("java.home"),"bin/java").toString();Process child=new ProcessBuilder(java,"-cp",System.getProperty("java.class.path"),ControlCognitiveTasksTest.class.getName(),"delete-crash",directory.toString()).redirectErrorStream(true).start();
        String report=new String(child.getInputStream().readAllBytes(),StandardCharsets.UTF_8);check(child.waitFor(10,TimeUnit.SECONDS)&&child.exitValue()==74,"Pending deletion crash fixture failed: "+report);AtomicInteger calls=new AtomicInteger();
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(request,execution)->success(calls.incrementAndGet()),codec())){
            tasks.updateHealth(health());tasks.setExecutionAvailable(true);check(tasks.snapshot().getJSONArray("tasks").length()==0&&calls.get()==0,"Crash resurrected pending deleted private task");
            boolean rejected=false;try{tasks.submit(specification("resurrection-after-crash","reasoning.proof",true).put("conversationId","pending-deleted"));}catch(IllegalArgumentException expected){rejected=true;}check(rejected,"Crash lost source revocation tombstone");
        }
    }
    private static void crashRecovery(File directory,String mode)throws Exception{
        String java=new File(System.getProperty("java.home"),"bin/java").toString();Process child=new ProcessBuilder(java,"-cp",System.getProperty("java.class.path"),ControlCognitiveTasksTest.class.getName(),"crash",directory.toString(),mode).redirectErrorStream(true).start();
        String report=new String(child.getInputStream().readAllBytes(),StandardCharsets.UTF_8);check(child.waitFor(10,TimeUnit.SECONDS)&&child.exitValue()==73,"Crash fixture failed: "+report);AtomicInteger restarted=new AtomicInteger();
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(request,execution)->{restarted.incrementAndGet();return success(execution.checkpoint().getInt("cursor"));},codec())){
            JSONObject task=tasks.task("crashed");if(mode.equals("safe")){
                check(task.getString("status").equals("queued"),"Replay-safe crash state did not recover durably");check(restarted.get()==0,"Recovered work started without host availability");tasks.updateHealth(health());tasks.setExecutionAvailable(true);
                check(awaitState(tasks,"crashed","completed").getJSONObject("result").getInt("value")==37,"Crash checkpoint did not reach resumed computation");check(restarted.get()==1,"Recovered computation duplicated");
            }else{check(task.getString("status").equals("blocked")&&task.getString("reason").equals("reconciliation_required"),"Unsafe crashed operation replayed");tasks.setExecutionAvailable(true);Thread.sleep(20);check(restarted.get()==0,"Availability replayed uncertain side effect");}awaitNoWorkers(tasks);
        }
    }
    private static void goalContinuationClaim(File directory)throws Exception{
        AtomicInteger parentRuns=new AtomicInteger(),childRuns=new AtomicInteger();
        ControlCognitiveTasks.Handler handler=(request,execution)->{
            if("goal-parent".equals(request.getString("id"))){parentRuns.incrementAndGet();
                return new JSONObject().put("ok",true).put("state","unresolved").put("objectiveComplete",false)
                    .put("blocked",true).put("blockKind","independent_evidence").put("reason","original objective needs another source");}
            childRuns.incrementAndGet();
            return new JSONObject().put("ok",true).put("state","unresolved").put("objectiveComplete",false)
                .put("blocked",true).put("blockKind","independent_evidence").put("reason","candidate not established");
        };
        String digest;
        try(ControlCognitiveTasks first=new ControlCognitiveTasks(directory,handler,codec())){
            first.updateHealth(health());first.setExecutionAvailable(true);
            first.submit(specification("goal-parent","cognition.language.acquire_repository",true));
            JSONObject parent=awaitState(first,"goal-parent","blocked");
            digest=ControlCognitiveTasks.requestSha256(parent.getJSONObject("result"));
            first.setExecutionAvailable(false);awaitNoWorkers(first);
            JSONObject spec=specification("goal-child","cognition.language.acquire_repository",true);
            spec.getJSONObject("request").put("reviewedGoalContinuationTaskId","goal-parent").put("reviewedGoalContinuationResultDigest",digest);
            first.submitReviewedGoalContinuation(spec,"goal-parent",digest);
            check("goal-child".equals(first.task("goal-parent").opt("reviewedGoalContinuationChild"))&&childRuns.get()==0,
                "The durable successor was not atomically linked to its settled parent");
        }
        try(ControlCognitiveTasks restored=new ControlCognitiveTasks(directory,handler,codec())){
            check("goal-child".equals(restored.task("goal-parent").opt("reviewedGoalContinuationChild"))&&
                "queued".equals(restored.task("goal-child").opt("status")),"Reopened Work lost the original goal's claimed successor");
            JSONObject duplicate=specification("duplicate-child","cognition.language.acquire_repository",true);
            duplicate.getJSONObject("request").put("reviewedGoalContinuationTaskId","goal-parent").put("reviewedGoalContinuationResultDigest",digest);
            boolean refused=false;try{restored.submitReviewedGoalContinuation(duplicate,"goal-parent",digest);}
            catch(SecurityException expected){refused=true;}
            check(refused,"Recovered goal parent admitted a duplicate successor");
            restored.updateHealth(health());restored.setExecutionAvailable(true);awaitState(restored,"goal-child","blocked");
            check(parentRuns.get()==1&&childRuns.get()==1,"Reopening replayed a settled original goal or ran duplicate successors");
        }
    }
    private static void nexusInvestigationAdmission(File directory)throws Exception{
        String id=java.util.UUID.randomUUID().toString();
        JSONObject request=specification(id,ControlRepositoryAcquisition.OBJECTIVE_REPAIR_OPERATION,true)
            .put("nexusInvestigationAdmission",id).put("conversationId","nexus-investigation-fixture");
        request.getJSONObject("request").put("ownerRepositoryPermission",true);
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->success(1),codec())){
            check(!tasks.nexusInvestigationAdmitted(id),"Unsubmitted approval was marked admitted");
            tasks.submit(request);
            check(tasks.nexusInvestigationAdmitted(id),"Exact approval insertion not retained");
        }
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->success(1),codec())){
            check(tasks.nexusInvestigationAdmitted(id)&&id.equals(tasks.task(id).getString("id")),"Restart lost exact admission");
            boolean duplicate=false;try{tasks.submit(request);}catch(IllegalArgumentException expected){duplicate=true;}
            check(duplicate,"Exact approval submitted twice after restart");
            check(tasks.discardConversation("nexus-investigation-fixture").getBoolean("complete"),"Fixture deletion did not settle");
        }
        try(ControlCognitiveTasks tasks=new ControlCognitiveTasks(directory,(r,e)->success(1),codec())){
            check(tasks.nexusInvestigationAdmitted(id)&&tasks.snapshot().getJSONArray("tasks").length()==0,"Deleted investigation lost its opaque admission or retained deleted data");
            boolean duplicate=false;try{tasks.submit(request);}catch(IllegalArgumentException expected){duplicate=true;}
            check(duplicate,"Deleted investigation was recreated from original approval");
        }
    }
    public static void main(String[] args)throws Exception{
        if(args.length>0&&args[0].equals("nexus-admission")){
            nexusInvestigationAdmission(Files.createTempDirectory("control-nexus-admission-").toFile());
            System.out.println(checks+" exact Nexus investigation admission assertions passed");return;
        }
        if(args.length>0&&args[0].equals("goal-claim")){
            goalContinuationClaim(Files.createTempDirectory("control-goal-claim-").toFile());
            System.out.println(checks+" durable goal continuation assertions passed; scheduler recovery only");
            return;
        }
        if(args.length>0&&args[0].equals("delete-crash")){
            CountDownLatch started=new CountDownLatch(1),block=new CountDownLatch(1);ControlCognitiveTasks tasks=new ControlCognitiveTasks(new File(args[1]),(request,execution)->{started.countDown();block.await();return success(1);},codec());
            tasks.updateHealth(health());tasks.setExecutionAvailable(true);tasks.submit(specification("delete-pending","reasoning.search",false).put("conversationId","pending-deleted"));
            if(!started.await(10,TimeUnit.SECONDS))throw new AssertionError("Deletion crash fixture worker did not start");JSONObject receipt=tasks.discardConversation("pending-deleted");if(receipt.getBoolean("complete"))throw new AssertionError("Unknown worker reported erased");Runtime.getRuntime().halt(74);return;
        }
        if(args.length>0&&args[0].equals("crash")){
            ControlCognitiveTasks tasks=new ControlCognitiveTasks(new File(args[1]),(request,execution)->{execution.checkpoint(new JSONObject().put("cursor",37));Runtime.getRuntime().halt(73);return success(0);},codec());
            tasks.updateHealth(health());tasks.setExecutionAvailable(true);tasks.submit(specification("crashed","reasoning.search",args[2].equals("safe")));Thread.sleep(10000);throw new AssertionError("Crash did not occur");
        }
        File base=Files.createTempDirectory("control-native-tasks-test-").toFile();parallelDagAndOwnership(new File(base,"parallel"));checkpointPauseCancelAndLifecycle(new File(base,"checkpoint"));deviceAdmission(new File(base,"health"));
        conversationDeletion(new File(base,"deletion"));uncertainEffects(new File(base,"effects"));writerLeaseAndTamper(new File(base,"tamper"));durabilityFailure(new File(base,"outage"));crashDuringDeletion(new File(base,"crash-deletion"));
        incompleteObjectiveRetainsEvidence(new File(base,"incomplete-objective"));
        goalContinuationClaim(new File(base,"goal-continuation"));
        nexusInvestigationAdmission(new File(base,"nexus-investigation"));
        for(String mode:new String[]{"thermal","stale","memory","battery","closed"})
            pressureDuringWriteOutage(new File(base,"pressure-outage-"+mode),mode);
        for(String mode:new String[]{"pair","memory","aggregate","pause","cancel","memory-drop","idle","thermal","dependency","reopen"})
            fairDrain(new File(base,"fair-drain-"+mode),mode);
        exactSealedCoordinates(new File(base,"exact-coordinates"));liveAuthenticatedRootFence(new File(base,"live-root"));retainedLanguageModelAcrossUpgrade(new File(base,"retained-language"));ordinaryCompletionEvidence(new File(base,"ordinary-completion"));partialReceipt(new File(base,"partial-receipt"));
        crashRecovery(new File(base,"crash-safe"),"safe");crashRecovery(new File(base,"crash-effect"),"unsafe");
        System.out.println(checks+" durable worker behavior assertions passed; actual parallel execution and crash recovery tested; no phone/intelligence qualification claimed");
    }
}
