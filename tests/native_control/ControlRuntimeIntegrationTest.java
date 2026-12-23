package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.File;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.file.Files;
import java.security.Key;
import java.security.KeyStoreSpi;
import java.security.Provider;
import java.security.SecureRandom;
import java.security.Security;
import java.security.cert.Certificate;
import java.security.spec.AlgorithmParameterSpec;
import java.util.Collections;
import java.util.Date;
import java.util.Enumeration;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.TimeUnit;
import javax.crypto.KeyGeneratorSpi;
import javax.crypto.SecretKey;
import javax.crypto.spec.SecretKeySpec;

/** Host-only orchestration: real runtime, encrypted cognition and workers;
 * explicit platform/native doubles. No AndroidKeyStore, native intelligence
 * or device-interface qualification is implied. */
public final class ControlRuntimeIntegrationTest {
    private static int checks;
    private static final Map<String,Key> KEYS=new ConcurrentHashMap<>();
    private static void check(boolean value,String reason){checks++;if(!value)throw new AssertionError(reason);}
    public static final class TestProvider extends Provider{
        public TestProvider(){super("AndroidKeyStore","1.0","Host test double; no Android qualification");put("KeyStore.AndroidKeyStore",TestKeys.class.getName());put("KeyGenerator.AES",TestGenerator.class.getName());}
    }
    public static final class TestKeys extends KeyStoreSpi{
        public Key engineGetKey(String alias,char[] password){return KEYS.get(alias);}public Certificate[] engineGetCertificateChain(String alias){return null;}
        public Certificate engineGetCertificate(String alias){return null;}public Date engineGetCreationDate(String alias){return new Date(0);}
        public void engineSetKeyEntry(String alias,Key key,char[] password,Certificate[] chain){KEYS.put(alias,key);}
        public void engineSetKeyEntry(String alias,byte[] key,Certificate[] chain){throw new UnsupportedOperationException();}
        public void engineSetCertificateEntry(String alias,Certificate cert){throw new UnsupportedOperationException();}public void engineDeleteEntry(String alias){KEYS.remove(alias);}
        public Enumeration<String> engineAliases(){return Collections.enumeration(KEYS.keySet());}public boolean engineContainsAlias(String alias){return KEYS.containsKey(alias);}
        public int engineSize(){return KEYS.size();}public boolean engineIsKeyEntry(String alias){return KEYS.containsKey(alias);}public boolean engineIsCertificateEntry(String alias){return false;}
        public String engineGetCertificateAlias(Certificate cert){return null;}public void engineStore(OutputStream stream,char[] password){}public void engineLoad(InputStream stream,char[] password){}
    }
    public static final class TestGenerator extends KeyGeneratorSpi{
        String alias;SecureRandom random=new SecureRandom();protected void engineInit(SecureRandom random){this.random=random;}protected void engineInit(int size,SecureRandom random){this.random=random;}
        protected void engineInit(AlgorithmParameterSpec parameters,SecureRandom random){alias=((android.security.keystore.KeyGenParameterSpec)parameters).alias;}
        protected SecretKey engineGenerateKey(){byte[] bytes=new byte[32];random.nextBytes(bytes);SecretKey key=new SecretKeySpec(bytes,"AES");KEYS.put(alias,key);return key;}
    }
    static JSONObject specification(String id,String operation)throws Exception{return new JSONObject().put("id",id).put("objective","Orchestrate "+id).put("request",new JSONObject().put("operation",operation));}
    static JSONObject task(ControlCognitionRuntime runtime,String id)throws Exception{
        JSONArray tasks=runtime.snapshot().getJSONArray("tasks");for(int i=0;i<tasks.length();i++)if(tasks.getJSONObject(i).getString("id").equals(id))return tasks.getJSONObject(i);return null;
    }
    private static JSONObject awaitState(ControlCognitionRuntime runtime,String id,String target)throws Exception{
        long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(15);while(System.nanoTime()<end){JSONObject task=task(runtime,id);if(task!=null&&target.equals(task.optString("status")))return task;Thread.sleep(5);}
        throw new AssertionError("Expected "+id+" "+target+", observed "+task(runtime,id));
    }
    // Synthetic JNI responses mirror grounded-reasoning/1. Neither the digests
    // nor the rule replay are evidence from a running native kernel.
    private static final String INPUT="a".repeat(64),QUERY="b".repeat(64);
    private static JSONObject atom(String name)throws Exception{
        return new JSONObject().put("predicate",name).put("args",new JSONArray()).put("negative",false);
    }
    static JSONObject reasoning(String id)throws Exception{
        JSONObject spec=specification(id,id.startsWith("counter")?"reasoning.counterfactual":"reasoning.deduce");
        JSONObject fact=new JSONObject().put("id","f").put("atom",atom("start"))
            .put("source",new JSONObject().put("kind","observation").put("id","fixture"));
        JSONArray rules=new JSONArray();
        for(int i=1;i<=2;i++)rules.put(new JSONObject().put("id","r"+i)
            .put("if",new JSONArray().put(atom(i==1?"start":"ready"))).put("then",atom(i==1?"ready":"done")));
        spec.getJSONObject("request").put("project",id).put("requestId","original:"+id)
            .put("rounds",id.equals("zero")?0:1).put("maximumWork",65000).put("facts",new JSONArray().put(fact))
            .put("rules",rules).put("queries",new JSONArray().put(atom("done")));
        return spec;
    }
    static final class Slices implements NativeControlKernel.ReasoningFixture{
        final java.util.List<JSONObject> calls=new java.util.concurrent.CopyOnWriteArrayList<>();
        final java.util.concurrent.CountDownLatch entering=new java.util.concurrent.CountDownLatch(1),release=new java.util.concurrent.CountDownLatch(1);
        public JSONObject slice(JSONObject request)throws Exception{
            calls.add(request);
            String project=request.getString("project");
            JSONObject prior=request.optJSONObject("checkpoint");
            int n=prior==null?0:prior.getJSONArray("derivations").length();
            if(calls.size()>5)throw new AssertionError("Unbounded replay");
            if(project.equals("pause:slice")&&calls.size()==2){
                entering.countDown();if(!release.await(10,TimeUnit.SECONDS))throw new AssertionError("Pause timed out");
            }
            if(project.equals("resource")&&n>0)throw new IllegalStateException("E_RESOURCE: grounded reasoning work grant exhausted");
            if(project.equals("rejected")&&n>0)throw new IllegalStateException("E_CHECKPOINT: facts or rules changed");
            boolean closed=n==2;
            int count=project.equals("zero")?0:project.equals("stalled")&&n>0?n:Math.min(2,n+1);
            JSONArray steps=new JSONArray();
            for(int i=1;i<=count;i++)steps.put(new JSONObject().put("id","derived:"+i).put("atom",atom(i==1?"ready":"done"))
                .put("rule","r"+i).put("premises",new JSONArray().put(i==1?"f":"derived:1"))
                .put("substitution",new JSONObject()).put("hypothetical",false));
            if(project.equals("diverged")&&n>0)steps.getJSONObject(0).put("id","changed:1");
            if(project.equals("final-prefix")&&closed)steps.getJSONObject(0).put("hypothetical",true);
            JSONObject verification=new JSONObject().put("proof_replayed",true).put("nodes",1+count).put("input_digest",INPUT)
                .put("query_digest",project.equals("query-changed")&&n>0?"c".repeat(64):QUERY)
                .put("assumptions_are_explicit",true).put("closed_world_assumption",false);
            if(project.equals("unverified"))verification.put("proof_replayed","true");
            JSONObject checkpoint=new JSONObject().put("input_digest",project.equals("mismatch")?"0".repeat(64):INPUT)
                .put("derivations",new JSONArray(steps.toString()));
            boolean limited=project.equals("resource");
            JSONObject report=new JSONObject().put("schema","asterion.control.grounded-reasoning/1")
                .put("status",closed?"complete":"checkpointed").put("checkpoint",closed?JSONObject.NULL:checkpoint)
                .put("facts",request.getJSONArray("facts")).put("rules",request.getJSONArray("rules"))
                .put("rounds_this_slice",count==0||limited?0:1).put("work_units",20)
                .put("work_slice",new JSONObject().put("stop",closed?"fixed_point":limited?"resource_grant":"round_limit")
                    .put("round_incomplete",limited).put("join_attempts",count))
                .put("verification",verification).put("derivations",steps)
                .put("queries",new JSONArray().put(new JSONObject().put("query",atom("done")).put("status",count==2?"supported":"unknown")
                    .put("support",count==2?new JSONArray().put(new JSONObject().put("proof","derived:2").put("hypothetical",false)):JSONObject.NULL)
                    .put("opposition",JSONObject.NULL)));
            if(project.startsWith("counter")){
                report.put("counterfactual",new JSONObject().put("isolated",true).put("base_modified",false));
                if(!project.equals("counter-missing")){
                    String branch=project.equals("counter-changed")&&n>0?"d".repeat(64):"e".repeat(64);
                    verification.put("branch_digest",branch);checkpoint.put("branch_digest",branch);
                }
            }
            if(project.equals("final-stop")&&closed)report.getJSONObject("work_slice").put("round_incomplete",true);
            if(project.equals("final-typed")&&closed)report.put("objectiveComplete","true");
            if(project.equals("shape"))checkpoint.getJSONArray("derivations").getJSONObject(0).put("rule","wrong");
            return report;
        }
    }
    static int successCount(ControlCognitionRuntime runtime,String project)throws Exception{
        JSONObject records=runtime.snapshot().getJSONObject("records");int successes=0;
        for(java.util.Iterator<String> it=records.keys();it.hasNext();){
            JSONObject row=records.getJSONObject(it.next());
            if(!project.equals(row.optString("project"))||!"experience".equals(row.optString("category")))continue;
            if(row.optBoolean("objective_completion_observed")||row.getJSONObject("appraisal").getDouble("progress")>0)successes++;
        }
        return successes;
    }
    private static void callerGrants(ControlCognitionRuntime runtime)throws Exception{
        for(long limit:new long[]{262144,Long.MAX_VALUE}){
            String id=limit==262144?"caller-low":"caller-high";
            Slices probe=new Slices();NativeControlKernel.reasoning=probe;
            JSONObject spec=reasoning(id).put("memoryBytes",1);
            spec.getJSONObject("request").put("memory_bytes",limit);
            runtime.submit(spec);
            JSONObject done=awaitState(runtime,id,"completed");
            long physical=done.getLong("memoryBytes"),slice=Math.min(physical,limit);
            check(physical>=(32L<<20)&&done.getJSONObject("request").getLong("memory_bytes")==slice
                &&spec.getJSONObject("request").getLong("memory_bytes")==limit,"Scheduler reservation and caller cap conflated: "+id);
            check(probe.calls.size()==3&&successCount(runtime,id)==1,"Sliced grant lost a prefix or duplicated success: "+id);
            for(JSONObject call:probe.calls)check(call.getLong("memory_bytes")==slice&&call.getLong("maximumWork")==65000,
                "Admitted per-slice grant changed during replay: "+id);
        }
        String alias="counter-alias";JSONObject specAlias=reasoning(alias);
        JSONObject requestAlias=specAlias.getJSONObject("request");requestAlias.remove("operation");
        requestAlias.put("op","reasoning.counterfactual").put("memory_bytes",1024);
        NativeControlKernel.reasoning=request->{
            check("reasoning.counterfactual".equals(request.opt("operation"))&&request.getLong("memory_bytes")==1024,
                "Counterfactual op alias lost its smaller caller cap");
            throw new IllegalStateException("E_RESOURCE: proof records exceed memory grant");
        };
        runtime.submit(specAlias);
        check("reasoning_resource".equals(awaitState(runtime,alias,"blocked").opt("blockKind")),
            "Counterfactual grant did not stop as a resource block");
        for(long limit:new long[]{9007199254740993L,Long.MAX_VALUE}){
            String id="grant-exact-"+limit;JSONObject spec=reasoning(id);
            spec.getJSONObject("request").put("maximumWork",new java.math.BigInteger(Long.toString(limit)));
            Slices bounded=new Slices();NativeControlKernel.reasoning=bounded;runtime.submit(spec);
            JSONObject done=awaitState(runtime,id,"completed");
            check(done.getJSONObject("request").getLong("maximumWork")==limit&&bounded.calls.size()==3,
                "Exact high integer lost across replay: "+limit);
            for(JSONObject call:bounded.calls)check(call.getLong("maximumWork")==limit,"Native integer grant was rounded");
        }
        Slices probe=new Slices();NativeControlKernel.reasoning=probe;
        for(String key:new String[]{"memory_bytes","maximumWork"}){
            int n=0;
            for(Object value:new Object[]{
                new JSONObject("{\"n\":9223372036854775808}").get("n"),new java.math.BigInteger("9223372036854775808"),
                new JSONObject("{\"n\":18446744073709551615}").get("n"),new java.math.BigInteger("18446744073709551616"),
                new JSONObject("{\"n\":1.0}").get("n"),new JSONObject("{\"n\":1e1}").get("n"),
                0,-1,1.25,"1024",true,JSONObject.NULL,new JSONArray(),new JSONObject()}){
                String id="grant-invalid-"+key+"-"+(++n);JSONObject spec=reasoning(id);
                spec.getJSONObject("request").put(key,value);
                boolean rejected=false;try{runtime.submit(spec);}
                catch(IllegalArgumentException invalid){rejected=("E_RESOURCE: positive integer "+key+" required").equals(invalid.getMessage());}
                check(rejected&&task(runtime,id)==null,"Invalid caller grant admitted, coerced or overwritten: "+key+" "+value);
            }
        }
        check(probe.calls.isEmpty(),"Malformed grants entered the native kernel");
        NativeControlKernel.reasoning=null;
    }
    private static void grantFailures(ControlCognitionRuntime runtime)throws Exception{
        int index=0;
        for(String error:new String[]{
            "E_RESOURCE: grounded reasoning work grant exhausted","E_RESOURCE: proof records exceed memory grant",
            "E_RESOURCE: grounded reasoning memory grant exhausted","E_RESOURCE: grounded reasoning working set"}){
            String id="grant-first-"+(++index);
            java.util.concurrent.atomic.AtomicInteger calls=new java.util.concurrent.atomic.AtomicInteger();
            NativeControlKernel.reasoning=request->{calls.incrementAndGet();throw new IllegalStateException(error);};
            JSONObject direct=runtime.execute(reasoning(id).getJSONObject("request"));
            check(Boolean.FALSE.equals(direct.opt("objectiveComplete"))&&Boolean.TRUE.equals(direct.opt("blocked"))
                &&"reasoning_resource".equals(direct.opt("blockKind"))&&error.equals(direct.opt("nativeError"))
                &&Boolean.FALSE.equals(direct.opt("continuationSaved"))&&!direct.has("checkpoint"),
                "Direct first-grant refusal became a proof or lost its native status: "+error);
            runtime.submit(reasoning(id));
            JSONObject task=awaitState(runtime,id,"blocked");
            check("reasoning_resource".equals(task.opt("blockKind"))&&"reasoning_resource_exhausted".equals(task.opt("reason"))
                &&!task.has("completedAt")&&Boolean.FALSE.equals(task.opt("objectiveComplete"))
                &&error.equals(task.getJSONObject("result").opt("nativeError"))&&!task.getJSONObject("checkpoint").has("continuation"),
                "First-grant rejection misclassified or fabricated progress: "+error);
            runtime.taskAction(id,"pause");runtime.taskAction(id,"resume");
            check("blocked".equals(task(runtime,id).opt("status"))&&calls.get()==2&&successCount(runtime,id)==0,
                "Same grant retried or appraised as successful: "+error);
        }
        // Prefix matching would silently label malformed inputs or unrecognized
        // engine errors as grant exhaustion on a later slice.
        for(String error:new String[]{
            "E_RESOURCE: positive integer maximumWork required","E_RESOURCE: positive integer memory_bytes required",
            "E_RESOURCE: proof record depth","E_RESOURCE: grounded reasoning working set extra","E_RESOURCE: unknown"}){
            String id="grant-other-"+(++index);Slices first=new Slices();
            NativeControlKernel.reasoning=request->{if(!request.has("checkpoint"))return first.slice(request);
                throw new IllegalStateException(error);};
            runtime.submit(reasoning(id));
            JSONObject failed=awaitState(runtime,id,"failed");
            check("computation_failed".equals(failed.opt("reason"))&&failed.getLong("attempts")==2
                &&failed.getJSONObject("checkpoint").getJSONObject("continuation").getLong("completedWork")==1
                &&!failed.has("completedAt")&&successCount(runtime,id)==0,
                "A non-exhaustion exception hid as a resource block or lost its proof: "+error);
            NativeControlKernel.reasoning=request->{throw new IllegalStateException(error);};
            boolean rejected=false;try{runtime.execute(reasoning(id).getJSONObject("request"));}
            catch(IllegalStateException expected){rejected=error.equals(expected.getMessage());}
            check(rejected,"A first non-exhaustion exception hid as a resource block: "+error);
        }
        NativeControlKernel.reasoning=null;
    }
    private static void reasoningSlices(ControlCognitionRuntime runtime)throws Exception{
        callerGrants(runtime);
        grantFailures(runtime);
        Slices probe=new Slices();NativeControlKernel.reasoning=probe;
        JSONObject direct=runtime.execute(reasoning("direct").getJSONObject("request"));
        check(Boolean.FALSE.equals(direct.opt("objectiveComplete"))&&direct.getJSONObject("checkpoint").getJSONArray("derivations").length()==1,
            "Direct checkpoint was presented as a completed objective");
        check(probe.calls.size()==1&&Boolean.FALSE.equals(direct.opt("continuationSaved"))&&
            "reasoning_checkpoint_available".equals(direct.opt("reason"))&&"reasoning_checkpoint".equals(direct.opt("blockKind")),
            "A direct one-slice request silently scheduled or claimed to save more work");
        JSONObject seeded=reasoning("seeded");
        seeded.getJSONObject("request").put("checkpoint",direct.getJSONObject("checkpoint"));
        probe=new Slices();NativeControlKernel.reasoning=probe;runtime.submit(seeded);
        JSONObject seededDone=awaitState(runtime,"seeded","completed");
        check(probe.calls.size()==2&&seededDone.getJSONObject("request").getJSONObject("checkpoint").getJSONArray("derivations").length()==1
            &&seededDone.getJSONObject("result").getJSONArray("derivations").length()==2&&successCount(runtime,"seeded")==1,
            "Explicit native input prefix was overwritten, restarted or double-appraised");
        probe=new Slices();NativeControlKernel.reasoning=probe;
        String id="pause:slice";runtime.submit(reasoning(id));
        try{
            check(probe.entering.await(8,TimeUnit.SECONDS),"No second slice after the first verified checkpoint");
            JSONObject current=task(runtime,id),saved=current.getJSONObject("checkpoint").getJSONObject("continuation");
            check(!current.has("completedAt")&&successCount(runtime,id)==0,"A partial slice earned a successful appraisal");
            check(saved.getString("taskId").equals(id)&&saved.getLong("attempt")==1&&saved.getLong("completedWork")==1&&
                saved.getString("queryDigest").equals(QUERY),"Checkpoint lost its task, progress or query pin");
            check(!current.getJSONObject("request").has("checkpoint")&&current.getJSONObject("request").getString("requestId").equals("original:"+id),
                "Continuation modified the admitted request");
            runtime.taskAction(id,"pause");
        }finally{probe.release.countDown();}
        JSONObject paused=awaitState(runtime,id,"paused");
        check(paused.getJSONObject("checkpoint").getJSONObject("continuation").getLong("completedWork")==1&&
            NativeControlKernel.cancelledIds.contains("work:"+id+":2"),"Pause advanced or cancelled the wrong slice");
        runtime.taskAction(id,"resume");
        JSONObject completed=awaitState(runtime,id,"completed"),result=completed.getJSONObject("result");
        check(result.getString("status").equals("complete")&&result.isNull("checkpoint")&&
            result.getJSONArray("derivations").length()==2&&result.getJSONObject("verification").getBoolean("proof_replayed"),
            "Final proof, closure or verified steps lost");
        check(!completed.getJSONObject("checkpoint").has("continuation")&&probe.calls.size()==4&&successCount(runtime,id)==1,
            "Final closure left stale continuation or duplicate success appraisals");
        int[] prefix={0,1,1,2};
        for(int i=0;i<probe.calls.size();i++){
            JSONObject sent=probe.calls.get(i);
            check(sent.getString("requestId").equals("work:"+id+":"+(i+1))&&sent.getLong("memory_bytes")==probe.calls.get(0).getLong("memory_bytes")
                &&sent.getLong("maximumWork")==65000&&sent.getInt("rounds")==1,"Invocation identity or grant changed on replay");
            if(i==0){check(!sent.has("checkpoint"),"Invented an initial checkpoint");continue;}
            JSONObject cp=sent.getJSONObject("checkpoint");
            check(cp.getString("input_digest").equals(INPUT)&&cp.getJSONArray("derivations").length()==prefix[i]&&
                cp.getJSONArray("derivations").getJSONObject(0).getString("id").equals("derived:1"),"Lost exact native prefix or ID");
        }
        probe=new Slices();NativeControlKernel.reasoning=probe;runtime.submit(reasoning("counter"));
        JSONObject branch=awaitState(runtime,"counter","completed");
        check(branch.getBoolean("objectiveComplete")&&probe.calls.size()==3&&!branch.getJSONObject("checkpoint").has("continuation")&&
            "e".repeat(64).equals(branch.getJSONObject("result").getJSONObject("verification").opt("branch_digest"))&&
            "e".repeat(64).equals(probe.calls.get(1).getJSONObject("checkpoint").opt("branch_digest"))&&successCount(runtime,"counter")==1,
            "The exact isolated hypothetical branch failed durable continuation");
        for(String[] row:new String[][]{
            {"zero","reasoning_no_progress","1"},{"stalled","reasoning_no_progress","2"},
            {"counter-missing","reasoning_checkpoint_invalid","1"},{"counter-changed","reasoning_checkpoint_invalid","2"},{"resource","reasoning_resource","2"},
            {"unverified","reasoning_checkpoint_invalid","1"},{"mismatch","reasoning_checkpoint_invalid","1"},
            {"diverged","reasoning_checkpoint_invalid","2"},{"query-changed","reasoning_checkpoint_invalid","2"},
            {"rejected","reasoning_checkpoint_invalid","2"},{"shape","reasoning_checkpoint_invalid","1"},
            {"final-prefix","reasoning_checkpoint_invalid","3"},{"final-stop","reasoning_checkpoint_invalid","3"},
            {"final-typed","reasoning_checkpoint_invalid","3"}}){
            String key=row[0];probe=new Slices();NativeControlKernel.reasoning=probe;runtime.submit(reasoning(key));
            JSONObject blocked=awaitState(runtime,key,"blocked");
            check(row[1].equals(blocked.optString("blockKind"))&&!blocked.has("completedAt")&&
                Boolean.FALSE.equals(blocked.opt("objectiveComplete"))&&probe.calls.size()==Integer.parseInt(row[2]),"Unsafe continuation: "+key);
            check(successCount(runtime,key)==0,"Incomplete proof appraised as successful: "+key);
            JSONObject detail=blocked.getJSONObject("result");
            check(Boolean.TRUE.equals(detail.opt("blocked"))&&Boolean.FALSE.equals(detail.opt("continuationSaved")),
                "A blocked result claimed to advance the durable proof: "+key);
            if(key.startsWith("counter"))check(detail.getJSONObject("counterfactual").getBoolean("isolated")&&
                !detail.getJSONObject("counterfactual").getBoolean("base_modified")&&detail.has("checkpoint"),
                "Counterfactual branch evidence was discarded");
            if(probe.calls.size()>1)check(blocked.getJSONObject("checkpoint").getJSONObject("continuation").getLong("completedWork")==probe.calls.size()-1,
                "A failed continuation erased or advanced the last verified prefix: "+key);
        }
        NativeControlKernel.reasoning=null;
    }
    private static JSONObject dependentConversation(String id,String parent)throws Exception{
        JSONObject task=specification(id,"cognition.converse").put("dependencies",new JSONArray().put(parent));
        task.getJSONObject("request").put("conversation_id","wait-scope").put("objectiveId",id).put("text","Count one.");
        return task;
    }
    private static void stoppedConversationInputs(ControlCognitionRuntime runtime,ControlCognitiveTasks queue)throws Exception{
        runtime.detach();
        try{
            runtime.submit(specification("wait-input","reasoning.probe"));runtime.taskAction("wait-input","cancel");
            runtime.submit(dependentConversation("wait-dependency","wait-input"));
            runtime.submit(dependentConversation("wait-cancelled","wait-input"));
            JSONObject old=specification("wait-old","reasoning.probe");old.getJSONObject("request").put("conversation_id","removed-scope");
            runtime.submit(old);
            runtime.submit(dependentConversation("wait-deleted","wait-old").put("retentionAuthority","kept-fixture"));
            queue.setRetentionVerifier((row,scope)->"kept-fixture".equals(row.opt("retentionAuthority")));
            queue.discardConversation("removed-scope");
        }finally{queue.setRetentionVerifier(null);runtime.attach();}
        for(String[] pair:new String[][]{{"wait-dependency","dependency_unsatisfied"},{"wait-deleted","dependency_input_deleted"}}){
            String id=pair[0];JSONObject before=awaitState(runtime,id,"blocked");
            check(!before.has("result")&&!before.getBoolean("workerActive")&&before.getInt("attempts")==0,
                "Expected a pre-execution dependency stop");
            java.util.concurrent.atomic.AtomicInteger reads=new java.util.concurrent.atomic.AtomicInteger();
            JSONObject reply=runtime.awaitConversation(id,"wait-scope",()->{
                if(reads.incrementAndGet()>1)throw new AssertionError("Polled a final dependency stop with no producer: "+id);
                return false;
            });
            check("blocked".equals(reply.opt("taskState"))&&pair[1].equals(reply.opt("blockKind"))
                &&Boolean.TRUE.equals(reply.opt("blocked"))&&Boolean.FALSE.equals(reply.opt("objectiveComplete"))
                &&id.equals(reply.opt("taskId"))&&!reply.has("answer"),"Wrong unresolved conversation receipt: "+reply);
            JSONObject after=task(runtime,id);
            check(!after.has("result")&&!after.has("completedAt")&&after.getInt("attempts")==0,
                "Inspecting the stop manufactured a result or retried work");
        }
        boolean denied=false;
        try{runtime.awaitConversation("wait-dependency","another-scope",()->false);}catch(SecurityException expected){denied=true;}
        check(denied,"A different conversation received the dependency observation");
        JSONObject cancelled=runtime.awaitConversation("wait-cancelled","wait-scope",()->true);
        check("cancelled".equals(cancelled.opt("taskState"))&&"cancelled".equals(task(runtime,"wait-cancelled").opt("status")),
            "An accepted owner stop returned a stale dependency state");
    }
    // The test Handler delivers synchronously. Count actual waits rather than
    // comparing times under different host workloads or clock resolutions.
    @SuppressWarnings("deprecation") // Thread.getId is also available on JDK 17.
    private static long observerWaits(){
        return java.lang.management.ManagementFactory.getThreadMXBean()
            .getThreadInfo(Thread.currentThread().getId()).getWaitedCount();
    }
    private static void stillWaiting(ControlCognitionRuntime runtime,ControlCognitiveTasks queue)throws Exception{
        JSONObject healthy=runtime.snapshot().getJSONObject("health");
        Slices probe=new Slices();NativeControlKernel.reasoning=probe;
        String id="wait-thermal";JSONObject work=reasoning(id);
        work.getJSONObject("request").put("conversation_id","wait-scope").put("project","pause:slice");
        runtime.submit(work);
        try{
            check(probe.entering.await(8,TimeUnit.SECONDS),"No retained prefix before device pressure");
            // The real runtime can sample Android hardware again while
            // this test waits. Keep the fixture sensor and queue consistent.
            android.os.PowerManager.thermalStatus=4;
            queue.updateHealth(new JSONObject(healthy.toString()).put("thermal_status",4));
        }finally{probe.release.countDown();}
        try{
            JSONObject hot=awaitState(runtime,id,"blocked");
            check("device_admission".equals(hot.opt("blockKind"))&&Boolean.TRUE.equals(hot.opt("continuationPending"))
                &&Boolean.FALSE.equals(hot.opt("objectiveComplete"))&&!hot.has("result"),"No suspended checkpoint");
            java.util.concurrent.atomic.AtomicInteger reads=new java.util.concurrent.atomic.AtomicInteger();
            java.util.concurrent.atomic.AtomicLong waits=new java.util.concurrent.atomic.AtomicLong();
            JSONObject paused=runtime.awaitConversation(id,"wait-scope",()->{
                try{if(reads.incrementAndGet()==1){runtime.taskAction(id,"pause");waits.set(observerWaits());}}
                catch(Exception failure){throw new AssertionError(failure);}
                if(reads.get()==2)check(waits.get()==observerWaits(),"Lost an owner pause notification between snapshot and wait");
                if(reads.get()>2)throw new AssertionError("Owner pause did not release the observer");
                return false;
            });
            check(reads.get()==2&&"paused".equals(paused.opt("taskState")),"Temporary device pressure was treated as a final answer");
            runtime.taskAction(id,"resume");
            check("blocked".equals(queue.task(id).opt("status"))&&probe.calls.size()==2,"Resume bypassed thermal admission");
            android.os.PowerManager.thermalStatus=healthy.getInt("thermal_status");
            queue.updateHealth(healthy);JSONObject done=awaitState(runtime,id,"completed");
            check(probe.calls.size()==4&&done.getJSONObject("result").getJSONArray("derivations").length()==2
                &&probe.calls.get(2).getJSONObject("checkpoint").getJSONArray("derivations").length()==1,
                "Waiting or resuming lost the earlier committed proof");
        }finally{NativeControlKernel.reasoning=null;android.os.PowerManager.thermalStatus=healthy.getInt("thermal_status");queue.updateHealth(healthy);}
        String review="wait-review";
        JSONObject invalid=specification(review,"source.acquire");invalid.getJSONObject("request").put("conversation_id","wait-scope");
        runtime.submit(invalid);
        check("reconciliation_required".equals(awaitState(runtime,review,"blocked").opt("reason")),"Missing uncertain host return");
        queue.setReceiptVerifier((r,x)->"checked".equals(x.opt("synthetic")));
        try{
            java.util.concurrent.atomic.AtomicInteger reads=new java.util.concurrent.atomic.AtomicInteger();
            java.util.concurrent.atomic.AtomicLong waits=new java.util.concurrent.atomic.AtomicLong();
            JSONObject settled=runtime.awaitConversation(review,"wait-scope",()->{
                try{if(reads.incrementAndGet()==1){queue.reconcile(review,new JSONObject().put("completed",true)
                    .put("objectiveComplete",false).put("synthetic","checked"),false);waits.set(observerWaits());}}
                catch(Exception failure){throw new AssertionError(failure);}
                if(reads.get()==2)check(waits.get()==observerWaits(),"Lost an independently settled receipt before waiting");
                if(reads.get()>2)throw new AssertionError("Independent receipt was not observed");
                return false;
            });
            check(reads.get()==2&&"checked".equals(settled.opt("synthetic"))&&Boolean.FALSE.equals(settled.opt("objectiveComplete")),
                "Pending independent review was treated as a final stop");
        }finally{queue.setReceiptVerifier(null);}
    }
    private static void retainedCapabilityProjection(ControlCognitionRuntime runtime)throws Exception{
        JSONObject legacy=new JSONObject().put("operation","evolution.invoke").put("domain",new JSONObject().put("x",new JSONArray().put(0).put(2)));
        JSONObject pinned=new JSONObject(legacy.toString()).put("expectedRevision","4".repeat(64))
            .put("qualificationSchema",ControlNativeCognition.EXECUTABLE_QUALIFICATION);
        JSONArray rows=new JSONArray();
        for(String name:new String[]{"legacy","valid","inactive","ordinary"}){
            JSONObject row=new JSONObject().put("id",name).put("predicate","ordinary".equals(name)?"ordinary_note":ControlNativeCognition.RETAINED_EXECUTABLE)
                .put("active",!"inactive".equals(name)).put("value","legacy".equals(name)?legacy:pinned);
            rows.put(row);
        }
        java.lang.reflect.Method method=ControlCognitionRuntime.class.getDeclaredMethod("capabilities",JSONObject.class,JSONObject.class);
        method.setAccessible(true);
        JSONArray shown=(JSONArray)method.invoke(runtime,new JSONObject().put("memory",rows),new JSONObject());
        java.util.List<String> retained=new java.util.ArrayList<>();
        for(int i=0;i<shown.length();i++){String id=shown.getJSONObject(i).getString("id");if(id.startsWith("knowledge:"))retained.add(id);}
        check(retained.equals(java.util.List.of("knowledge:valid")),"Capability discovery exposed unqualified retained mechanisms: "+retained);
    }
    public static void main(String[] args)throws Exception{
        Security.addProvider(new TestProvider());Context context=new Context(Files.createTempDirectory("control-runtime-integration-").toFile());
        ControlCognitionRuntime runtime=ControlCognitionRuntime.get(context);runtime.attach();retainedCapabilityProjection(runtime);
        JSONObject spec=specification("actual-native-dispatch","reasoning.probe").put("memoryBytes",1).put("replaySafe",false);runtime.submit(spec);JSONObject completed=awaitState(runtime,"actual-native-dispatch","completed");
        check(completed.getJSONObject("result").getBoolean("ok"),"Successful unwrapped native result did not become execution receipt");check(completed.getBoolean("replaySafe"),"Host did not own pure replay classification");
        check(completed.getLong("memoryBytes")>1,"Caller bypassed host memory reservation");check(completed.getJSONObject("result").getLong("observed_budget")==completed.getLong("memoryBytes"),"Native work did not receive admitted resource budget");
        check(runtime.execute(new JSONObject().put("operation","reasoning.probe")).getLong("observed_budget")>0,"Direct native execution bypassed host resource accounting");
        boolean stopped=false;
        try{runtime.executeCancellable(new JSONObject().put("operation","source.acquire").put("content","cancel-before-host-private-408")
            .put("conversationId","cancel-before-host").put("analyze_source",false),()->true);}catch(InterruptedException expected){stopped=true;}
        check(stopped,"Already-cancelled conversation performed a host mutation");
        check(!runtime.snapshot().toString().contains("cancel-before-host-private-408"),"Cancelled host mutation retained a private source");
        stopped=false;try{runtime.executeCancellable(new JSONObject().put("operation","reasoning.cancelled_probe"),()->true);}catch(InterruptedException expected){stopped=true;}
        check(stopped&&NativeControlKernel.cancellationProbeExecutions.get()==0,"Empty-invocation native path ignored cancelled conversation");
        NativeControlKernel.blockPrepare();runtime.submit(specification("prepare-cancel-race","reasoning.long"));check(NativeControlKernel.prepared.await(10,TimeUnit.SECONDS),"Native prepare fixture did not enter");
        runtime.taskAction("prepare-cancel-race","cancel");NativeControlKernel.releasePrepare.countDown();awaitState(runtime,"prepare-cancel-race","cancelled");
        check(NativeControlKernel.longExecutions.get()==0,"Cancellation between prepare and invoke launched stopped computation");check(NativeControlKernel.cancelledIds.contains("work:prepare-cancel-race:1"),"Cancellation targeted wrong invocation identity");
        runtime.submit(specification("native-mid-stop","reasoning.blocking"));
        check(NativeControlKernel.blockingStarted.await(10,TimeUnit.SECONDS),"Mid-native cancellation fixture did not enter");
        runtime.taskAction("native-mid-stop","cancel");
        check(awaitState(runtime,"native-mid-stop","cancelled").getString("reason").equals("cancellation_acknowledged"),"Native failed cancellation envelope was misreported as a computation failure");
        runtime.execute(new JSONObject().put("operation","source.acquire").put("content","Private source facts beta204").put("conversationId","camel-conversation").put("analyze_source",false));
        check(runtime.snapshot().toString().contains("beta204"),"Source fixture not retained");runtime.forgetConversation("camel-conversation");check(!runtime.snapshot().toString().contains("beta204"),"Camel source private copy survived conversation deletion");
        boolean rejected=false;try{runtime.execute(new JSONObject().put("operation","source.acquire").put("content","Resurrect beta204").put("conversationId","camel-conversation").put("analyze_source",false));}catch(Exception expected){rejected=true;}check(rejected,"Runtime writer resurrected deleted conversation");
        JSONObject screen=runtime.execute(new JSONObject().put("operation","perception.screen.sample").put("conversationId","screen-camel"));
        check(screen.getBoolean("ok")&&screen.getString("observed_text").equals("screen-private-fixture-641"),"Explicit immediate observation lost its transient result");
        String afterScreen=runtime.snapshot().toString();
        check(!afterScreen.contains("screen-private-fixture-641")&&!afterScreen.contains("observed_context"),"Screen sample wrote private pixels/text or context to durable cognition");
        ControlScreenContext.available=false;
        JSONObject unavailable=runtime.execute(new JSONObject().put("operation","perception.screen.sample"));
        check(!unavailable.getBoolean("ok")&&unavailable.getString("error").equals("no_live_grant"),"Unavailable observation was promoted to evidence");
        check(!runtime.snapshot().toString().contains("observed_context"),"Unavailable observation wrote durable cognition");
        ControlScreenContext.available=true;
        boolean durableBlocked=false;
        try{runtime.submit(specification("private-screen-task","perception.screen.sample"));}catch(SecurityException expected){durableBlocked=true;}
        check(durableBlocked&&task(runtime,"private-screen-task")==null,"Durable queue accepted a transient-only screen result");
        java.lang.reflect.Field worker=ControlCognitionRuntime.class.getDeclaredField("tasks");worker.setAccessible(true);
        ControlCognitiveTasks oldQueue=(ControlCognitiveTasks)worker.get(runtime);
        int beforeRecovered=ControlScreenContext.calls.get();
        oldQueue.submit(specification("historical-screen-task","perception.screen.sample"));
        JSONObject legacy=awaitState(runtime,"historical-screen-task","blocked");
        check(!legacy.toString().contains("screen-private-fixture-641")&&ControlScreenContext.calls.get()==beforeRecovered,"Existing durable screen request opened a capture or retained content");
        JSONObject intake=specification("source-task","source.acquire").put("replaySafe",true);intake.getJSONObject("request").put("conversationId","task-camel").put("content","source-task-private-997").put("analyze_source",false);
        runtime.submit(intake);JSONObject retained=awaitState(runtime,"source-task","completed");check(!retained.getBoolean("replaySafe"),"Client made persistent mutation replay-safe");runtime.forgetConversation("task-camel");check(task(runtime,"source-task")==null&&!runtime.snapshot().toString().contains("source-task-private-997"),"Task/cognition copies did not share deletion provenance");
        JSONArray capabilities=runtime.snapshot().getJSONArray("capabilities");boolean missingLanguage=false;for(int i=0;i<capabilities.length();i++)if(capabilities.getJSONObject(i).optString("id").equals("native.language.general"))missingLanguage=capabilities.getJSONObject(i).optString("status").equals("not_acquired");check(missingLanguage,"Runtime inferred general intelligence from successful host orchestration");
        runtime.detach();JSONObject recovering=specification("pending-delete-before-admission","reasoning.deletion_probe");recovering.getJSONObject("request").put("conversationId","recover-priority");runtime.submit(recovering);
        context.getSharedPreferences("native_cognition_lifecycle",Context.MODE_PRIVATE).edit().putBoolean("delete:recover-priority",true).commit();runtime.attach();Thread.sleep(25);
        check(NativeControlKernel.deletionProbeExecutions.get()==0,"Recovered execution began before committed conversation deletion intent reconciled");check(task(runtime,"pending-delete-before-admission")==null,"Recovery did not remove exclusively derived queued task");
        check(!context.getSharedPreferences("native_cognition_lifecycle",Context.MODE_PRIVATE).getAll().containsKey("delete:recover-priority"),"Completed pending deletion journal not finalized");
        runtime.submit(specification("unqualified-objective","competence.construct"));
        JSONObject evidenceBlocked=awaitState(runtime,"unqualified-objective","blocked");
        check(!evidenceBlocked.getBoolean("objectiveComplete")&&evidenceBlocked.getString("blockKind").equals("independent_evidence"),"Runtime returned a completed objective from construction lacking independent qualification");
        check(evidenceBlocked.getJSONObject("result").getString("status").equals("qualification_blocked")&&!evidenceBlocked.has("completedAt"),"Runtime lost construction evidence or fabricated objective completion");
        JSONObject cognitiveRecords=runtime.snapshot().getJSONObject("records");boolean blockedExperienceObserved=false;
        for(java.util.Iterator<String> it=cognitiveRecords.keys();it.hasNext();){JSONObject experience=cognitiveRecords.getJSONObject(it.next());
            if(experience.optString("category").equals("experience")&&experience.optString("value").equals("competence.construct")){
                blockedExperienceObserved=true;check(!experience.optBoolean("objective_completion_observed")&&experience.getJSONObject("appraisal").getDouble("progress")==0,
                    "Blocked qualification appraised as successful objective completion");}}
        check(blockedExperienceObserved,"Construction outcome was not connected to actual cognitive experience");
        reasoningSlices(runtime);
        stillWaiting(runtime,oldQueue);stoppedConversationInputs(runtime,oldQueue);
        runtime.detach();
        System.out.println(checks+" runtime integration assertions passed with explicit Android/native doubles; real cognition and scheduler executed; no device/intelligence qualification");
    }
}
