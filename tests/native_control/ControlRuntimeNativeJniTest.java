package com.asterion.control;

import android.content.Context;
import org.json.JSONArray;
import org.json.JSONObject;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.security.Key;
import java.security.KeyStoreSpi;
import java.security.MessageDigest;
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

/** Real application cognition, encrypted stores, workers and Rust/JNI.
 * Android services and hardware KeyStore are explicit host doubles. */
public final class ControlRuntimeNativeJniTest {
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
        protected SecretKey engineGenerateKey(){
            byte[] bytes=new byte[32];
            if(Boolean.getBoolean("asterion.control.test.restart-key")){
                // Deterministic test double only. The child processes never
                // attach to a real keystore or workspace.
                try{bytes=MessageDigest.getInstance("SHA-256").digest(("synthetic-jni-restart:"+alias).getBytes(StandardCharsets.UTF_8));}
                catch(Exception unavailable){throw new AssertionError(unavailable);}
            }else random.nextBytes(bytes);
            SecretKey key=new SecretKeySpec(bytes,"AES");KEYS.put(alias,key);return key;
        }
    }
    private static JSONObject request(String operation)throws Exception{return new JSONObject().put("operation",operation);}
    private static JSONObject task(ControlCognitionRuntime runtime,String id)throws Exception{
        JSONArray tasks=runtime.snapshot().getJSONArray("tasks");for(int i=0;i<tasks.length();i++)if(tasks.getJSONObject(i).getString("id").equals(id))return tasks.getJSONObject(i);return null;
    }
    private static JSONObject completed(ControlCognitionRuntime runtime,String id)throws Exception{
        long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(20);
        while(System.nanoTime()<end){JSONObject task=task(runtime,id);if(task!=null){String status=task.getString("status");
            if(status.equals("completed"))return task.getJSONObject("result");
            if(status.equals("failed")||status.equals("blocked"))throw new AssertionError("Actual runtime task failed: "+task);}
            Thread.sleep(5);}
        throw new AssertionError("Actual runtime task did not finish: "+task(runtime,id));
    }
    private static long hidden(long x,int seed){return (2L*seed+1)*x*(x-1)/2+(seed+2)*x+7;}
    private static JSONObject blocked(ControlCognitionRuntime runtime,String id)throws Exception{
        long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(20);
        while(System.nanoTime()<end){JSONObject row=task(runtime,id);if(row!=null){String status=row.getString("status");
            if(status.equals("blocked"))return row;
            if(status.equals("completed")||status.equals("failed"))throw new AssertionError("Expected evidence block: "+row);}
            Thread.sleep(5);}
        throw new AssertionError("Expected independent evidence block");
    }
    private static JSONObject clockProof(String id)throws Exception{
        JSONObject tick=new JSONObject().put("predicate","tick").put("args",new JSONArray());
        JSONObject ready=new JSONObject().put("predicate","ready").put("args",new JSONArray());
        JSONObject fact=new JSONObject().put("id","tick-1").put("atom",tick)
            .put("source",new JSONObject().put("kind","observation").put("id","clock"));
        JSONObject rule=new JSONObject().put("id","clock-rule").put("if",new JSONArray().put(tick)).put("then",ready);
        return request("reasoning.deduce").put("project",id).put("facts",new JSONArray().put(fact))
            .put("rules",new JSONArray().put(rule)).put("queries",new JSONArray().put(ready));
    }
    private static void checkNoGrantRetry(ControlCognitionRuntime runtime,String id,String error)throws Exception{
        JSONObject row=task(runtime,id),result=row.getJSONObject("result");
        check("blocked".equals(row.opt("status"))&&"reasoning_resource".equals(row.opt("blockKind"))
            &&"reasoning_resource_exhausted".equals(row.opt("reason"))&&Boolean.FALSE.equals(row.opt("objectiveComplete"))
            &&row.getLong("attempts")==1&&!row.has("completedAt")&&!row.getBoolean("workerActive"),"Grant retried or falsely closed: "+row);
        check("resource_blocked".equals(result.opt("status"))&&error.equals(result.opt("nativeError"))
            &&Boolean.TRUE.equals(result.opt("blocked"))&&Boolean.FALSE.equals(result.opt("continuationSaved"))
            &&!result.has("checkpoint")&&!row.getJSONObject("checkpoint").has("continuation"),"Fabricated a proof on exhaustion: "+row);
        JSONObject records=runtime.snapshot().getJSONObject("records");
        for(java.util.Iterator<String> it=records.keys();it.hasNext();){
            JSONObject record=records.getJSONObject(it.next());
            if(id.equals(record.opt("project"))&&"experience".equals(record.opt("category")))
                check(!record.optBoolean("objective_completion_observed")&&record.getJSONObject("appraisal").getDouble("progress")<=0,
                    "Grant failure appraised as successful");
        }
    }
    private static void callerGrant(ControlCognitionRuntime runtime)throws Exception{
        Object aboveSigned=new JSONObject("{\"n\":9223372036854775808}").get("n");
        for(String key:new String[]{"maximumWork","memory_bytes"}){
            String overflow="jni-overflow-"+key;
            boolean rejected=false;try{
                runtime.submit(new JSONObject().put("id",overflow).put("objective","Refuse an unrepresentable caller limit")
                    .put("request",clockProof(overflow).put(key,aboveSigned)));
            }catch(IllegalArgumentException e){rejected=("E_RESOURCE: positive integer "+key+" required").equals(e.getMessage());}
            check(rejected&&task(runtime,overflow)==null,"Unrepresentable "+key+" entered the durable worker");
        }
        String exact="jni-signed-max";
        runtime.submit(new JSONObject().put("id",exact).put("objective","Keep a representable integer exact")
            .put("request",clockProof(exact).put("maximumWork",Long.MAX_VALUE).put("memory_bytes",Long.MAX_VALUE)));
        completed(runtime,exact);
        JSONObject maximum=task(runtime,exact);
        check(maximum.getJSONObject("request").getLong("maximumWork")==Long.MAX_VALUE
            &&maximum.getJSONObject("request").getLong("memory_bytes")==maximum.getLong("memoryBytes"),
            "Signed maximum was rounded or bypassed physical admission");
        String id="jni-first-memory";
        JSONObject low=clockProof(id).put("memory_bytes",1024).put("maximumWork",65000);
        runtime.submit(new JSONObject().put("id",id).put("objective","Honor the caller cap").put("memoryBytes",1).put("request",low));
        JSONObject row=blocked(runtime,id);
        check(row.getLong("memoryBytes")>=(32L<<20)&&row.getJSONObject("request").getLong("memory_bytes")==1024
            &&row.getJSONObject("request").getLong("maximumWork")==65000,"Caller changed the host reservation or lost its own cap");
        checkNoGrantRetry(runtime,id,"E_RESOURCE: proof records exceed memory grant");
        String fresh="jni-memory-two-slices";
        JSONObject request=clockProof(fresh).put("memory_bytes",262144).put("rounds",1);
        // Measure the native cost of each slice, then allow one slice but
        // strictly less than their sum. It is not a lifetime work budget.
        JSONObject first=runtime.execute(request);
        JSONObject last=runtime.execute(new JSONObject(request.toString()).put("checkpoint",first.getJSONObject("checkpoint")));
        long before=first.getLong("work_units"),after=last.getLong("work_units"),limit=Math.max(before,after);
        check(before>0&&after>0&&limit<before+after,"Clock fixture did not span two charged slices");
        runtime.submit(new JSONObject().put("id",fresh).put("objective","Check two capped clock slices")
            .put("request",request.put("maximumWork",limit)));
        JSONObject proof=completed(runtime,fresh),closed=task(runtime,fresh);
        check("fixed_point".equals(proof.getJSONObject("work_slice").opt("stop"))
            &&proof.getJSONObject("verification").getBoolean("proof_replayed")&&closed.getLong("attempts")==2
            &&closed.getLong("memoryBytes")>=(32L<<20)&&closed.getJSONObject("request").getLong("memory_bytes")==262144
            &&closed.getJSONObject("request").getLong("maximumWork")==limit&&proof.getLong("work_units")==after,
            "An independently capped task could not close after a real resumed slice");
        checkNoGrantRetry(runtime,id,"E_RESOURCE: proof records exceed memory grant");
    }
    private static void counterfactualContinuation(ControlCognitionRuntime runtime)throws Exception{
        String id="jni-isolated-counterfactual";
        JSONObject request=clockProof(id).put("operation","reasoning.counterfactual").put("rounds",1)
            .put("remove_sources",new JSONArray().put("clock"));
        JSONObject hypothetical=new JSONObject(request.getJSONArray("facts").getJSONObject(0).toString()).put("id","hypothetical-tick");
        request.put("add_facts",new JSONArray().put(hypothetical));
        request.getJSONArray("queries").put(new JSONObject().put("predicate","unobserved").put("args",new JSONArray()));
        JSONObject first=runtime.execute(request);
        check("checkpointed".equals(first.opt("status"))&&first.getJSONObject("checkpoint").optString("branch_digest").matches("[0-9a-f]{64}"),
            "Native counterfactual did not provide an exact branch-bound checkpoint");
        runtime.submit(new JSONObject().put("id",id).put("objective","Assess isolated hypothetical readiness").put("request",request));
        JSONObject finalProof=completed(runtime,id),row=task(runtime,id);
        check(row.getLong("attempts")==2&&!row.getJSONObject("checkpoint").has("continuation")&&
            first.getJSONObject("checkpoint").getString("branch_digest").equals(finalProof.getJSONObject("verification").opt("branch_digest"))&&
            finalProof.getJSONArray("queries").getJSONObject(0).getJSONArray("support").getJSONObject(0).getBoolean("hypothetical")&&
            finalProof.getJSONObject("counterfactual").getBoolean("isolated")&&!finalProof.getJSONObject("counterfactual").getBoolean("base_modified"),
            "Actual JNI durable counterfactual lost the original hypothetical branch or closure");
        String chat="reasoning-proof-chat",digest=ControlCognitiveTasks.requestSha256(finalProof);
        ControlWorkEvidence.Admission proof=runtime.reviewedAutomaticWork(id,chat,id,digest);
        JSONObject evidence=proof.evidence();String root=evidence.getString("sourceRoot");
        String queryRoot=root+":query:0",unknownRoot=root+":query:1";
        boolean hypotheticalReport=false,unknownReport=false,assertedConclusion=false;
        JSONArray facts=evidence.getJSONArray("facts");
        for(int i=0;i<facts.length();i++){
            JSONObject rowFact=facts.getJSONObject(i),atom=rowFact.getJSONObject("atom");JSONArray args=atom.getJSONArray("arguments");
            hypotheticalReport|="work_reasoning_query_has_hypothetical_support".equals(atom.opt("predicate"))&&queryRoot.equals(args.opt(0))&&Boolean.TRUE.equals(args.opt(1));
            unknownReport|="work_reasoning_query_status".equals(atom.opt("predicate"))&&unknownRoot.equals(args.opt(0))&&"unknown".equals(args.opt(1));
            assertedConclusion|="ready".equals(atom.opt("predicate"));
        }
        check(hypotheticalReport&&unknownReport&&!assertedConclusion&&proof.lease().current(),
            "Native Work proof receipt lost hypothetical/unknown distinctions or asserted a world conclusion");
        String alias="proof-query-"+root.substring("reviewed-work:".length(),"reviewed-work:".length()+12)+"-2";
        JSONObject question=new JSONObject().put("operation",ControlNativeCognition.OPERATION).put("project",id).put("conversation_id",chat)
            .put("objectiveId","reviewed-hypothetical-query").put("requestId","reviewed-hypothetical-query").put("language","fr")
            .put("text","Quels objets observe "+alias+" ?");
        JSONObject proposed=runtime.converseReviewedEvidence(question,null,new JSONArray().put(evidence),proof.lease()::current,false,()->false);
        JSONArray options=proposed.getJSONObject("capabilityPlans").getJSONArray("pendingReferenceChoices");int selected=0;
        for(int i=0;i<options.length();i++){
            JSONObject option=options.getJSONObject(i);JSONArray refs=option.getJSONArray("references");boolean relation=false,entity=false;
            for(int j=0;j<refs.length();j++){
                JSONObject ref=refs.getJSONObject(j);relation|="predicate".equals(ref.opt("semanticRole"))&&"work_reasoning_query_status".equals(ref.opt("candidateMeaning"));
                entity|="reference".equals(ref.opt("semanticRole"))&&unknownRoot.equals(ref.opt("candidateMeaning"));
            }
            if(relation&&entity){selected=option.getInt("option");break;}
        }
        check(selected>0,"The actual settled reasoning report could not be queried through native contextual grounding");
        JSONObject answer=runtime.converseReviewedEvidence(new JSONObject(question.toString()).put("objectiveId","reviewed-hypothetical-selected")
            .put("requestId","reviewed-hypothetical-selected").put("language","auto").put("text","Option "+selected),
            proposed.getJSONObject("context"),new JSONArray().put(evidence),proof.lease()::current,false,()->false);
        check("supported".equals(answer.getJSONObject("answers").opt("status"))&&ControlCognitivePresentation.interaction(answer).text().contains("unknown")
            &&!answer.getBoolean("externalEffectsAuthorized"),"Native Chat could not return the exact unknown reported by the isolated proof");
    }
    private static void firstGrant(ControlCognitionRuntime runtime)throws Exception{
        String id="jni-first-work";
        runtime.submit(new JSONObject().put("id",id).put("objective","Check one tick")
            .put("request",clockProof(id).put("maximumWork",1)));
        check(blocked(runtime,id).getJSONObject("request").getLong("maximumWork")==1,"Runtime changed the work grant");
        checkNoGrantRetry(runtime,id,"E_RESOURCE: grounded reasoning work grant exhausted");
        runtime.taskAction(id,"pause");runtime.taskAction(id,"resume");runtime.detach();runtime.attach();
        checkNoGrantRetry(runtime,id,"E_RESOURCE: grounded reasoning work grant exhausted");
        JSONObject direct=runtime.execute(clockProof("jni-direct-memory").put("memory_bytes",1024));
        check(Boolean.FALSE.equals(direct.opt("objectiveComplete"))&&"reasoning_resource".equals(direct.opt("blockKind"))
            &&"E_RESOURCE: proof records exceed memory grant".equals(direct.opt("nativeError"))&&!direct.has("checkpoint"),
            "First native memory refusal was not a truthful block");
        JSONObject hypothetical=runtime.execute(clockProof("jni-direct-hypothesis").put("operation","reasoning.counterfactual").put("maximumWork",1));
        check(Boolean.FALSE.equals(hypothetical.opt("objectiveComplete"))&&"reasoning_resource".equals(hypothetical.opt("blockKind"))
            &&!hypothetical.has("checkpoint"),"Counterfactual grant failure claimed unsupported continuation");
        for(String key:new String[]{"maximumWork","memory_bytes"}){
            boolean rejected=false;try{runtime.execute(clockProof("jni-direct-invalid").put(key,0));}
            catch(IllegalStateException e){rejected=("E_RESOURCE: positive integer "+key+" required").equals(e.getMessage());}
            check(rejected,"Malformed "+key+" became an exhausted valid grant");
        }
        // A separate submission can obtain its own grant; the original row
        // cannot be resumed or charged a second time with the same input.
        String fresh="jni-fresh-work";
        runtime.submit(new JSONObject().put("id",fresh).put("objective","Check another tick")
            .put("request",clockProof(fresh).put("maximumWork",65000)));
        JSONObject proof=completed(runtime,fresh);
        check("fixed_point".equals(proof.getJSONObject("work_slice").opt("stop"))
            &&proof.getJSONObject("verification").getBoolean("proof_replayed")
            &&"supported".equals(proof.getJSONArray("queries").getJSONObject(0).opt("status")),
            "A distinct admitted task could not close the clock proof");
        checkNoGrantRetry(runtime,id,"E_RESOURCE: grounded reasoning work grant exhausted");
    }
    private static JSONObject sample(long x,int seed)throws Exception{return new JSONObject().put("inputs",new JSONObject().put("x",x)).put("output",hidden(x,seed));}
    private static JSONObject construction(String project,int seed)throws Exception{
        JSONArray examples=new JSONArray(),validation=new JSONArray();for(long x:new long[]{-5,-2,0,1,3})examples.put(sample(x,seed));
        for(long x:new long[]{-13,17})validation.put(sample(x,seed));
        return request("competence.construct").put("project",project).put("skill_id","shared-label")
            .put("variables",new JSONArray().put("x")).put("max_degree",2).put("examples",examples).put("validation",validation)
            .put("domain",new JSONObject().put("x",new JSONArray().put(-20).put(20)));
    }
    private static long invoke(ControlCognitionRuntime runtime,JSONObject descriptor,long x)throws Exception{
        JSONObject actual=runtime.execute(new JSONObject(descriptor.toString()).put("inputs",new JSONObject().put("x",x)));
        return actual.getJSONObject("receipt").getLong("result");
    }
    // Learn an actual host policy observed through the running Control runtime.
    static long measured(ControlCognitionRuntime runtime,int bytes)throws Exception{
        JSONObject req=request("memory.recall").put("query","");
        req.put("query","q".repeat(bytes-req.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8).length));
        if(req.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8).length!=bytes)throw new AssertionError("measurement size");
        java.lang.reflect.Method method=ControlCognitionRuntime.class.getDeclaredMethod("resourceReservation",JSONObject.class);
        method.setAccessible(true);
        return (Long)method.invoke(runtime,req);
    }
    static JSONObject testRow(ControlCognitionRuntime runtime,int bytes)throws Exception{
        return new JSONObject().put("inputs",new JSONObject().put("x",bytes)).put("output",measured(runtime,bytes));
    }
    static JSONObject observeResourceRule(ControlCognitionRuntime runtime)throws Exception{
        JSONArray train=new JSONArray(),validation=new JSONArray();
        for(int bytes:new int[]{64,4096,20000,1048575,1048576,1048577,1500000,2500000})train.put(testRow(runtime,bytes));
        for(int bytes:new int[]{100000,3200000})validation.put(testRow(runtime,bytes));
        JSONObject request=request("competence.construct").put("project","reservations").put("skill_id","runtime-memory-bytes")
            .put("variables",new JSONArray().put("x")).put("examples",train).put("validation",validation)
            .put("domain",new JSONObject().put("x",new JSONArray().put(40).put(4000000)));
        runtime.submit(new JSONObject().put("id","guarded-native-acquisition").put("objective","Infer a native byte reservation rule").put("request",request));
        JSONObject result=completed(runtime,"guarded-native-acquisition");
        check(result.getBoolean("competence_acquired"),"No retained hypothesis");
        JSONObject synthesis=result.getJSONObject("synthesis");
        check(synthesis.getJSONObject("search").getBoolean("automatic_selection"),"Automatic policy not selected");
        check(synthesis.getJSONObject("verification").getInt("covered_leaves")==2,"Guard coverage missing");
        check(result.getJSONObject("evolution").getJSONObject("independentChecks").getBoolean("guardBoundariesChecked"),"Boundary tests not executed");
        JSONObject retained=result.getJSONObject("invocation");
        for(int point:new int[]{241,3990000,1048578})check(invoke(runtime,retained,point)==measured(runtime,point),"Independent runtime prediction failed");
        JSONObject partial=new JSONObject(request.toString()).put("validation",new JSONArray().put(testRow(runtime,1070))).put("skill_id","incomplete-coverage");
        runtime.submit(new JSONObject().put("id","guarded-incomplete").put("objective","Verify incomplete branch coverage blocks promotion").put("request",partial));
        check(!blocked(runtime,"guarded-incomplete").getJSONObject("result").getBoolean("competence_acquired"),"Partial evidence promoted");
        System.out.println("CONTROL_GUARDED_JNI_OBSERVED source="+synthesis.getString("source_sha256")+" threshold="+synthesis.getJSONObject("expression").getInt("threshold")+" acquired=8 withheld=2 branchcoverage=2 fresh=3 incomplete_blocked=true");
        return retained;
    }
    private static String runtimeSourceHash(){
        String hash=System.getProperty("asterion.control.test.runtime-source-sha256","");
        if(!hash.matches("[0-9a-f]{64}"))throw new AssertionError("Missing exact host observation source provenance");
        return hash;
    }
    static JSONObject blindRequest(String operation)throws Exception{
        return request("evolution."+operation).put("project","blind-reservation-test")
                .put("skill_id","runtime-sizes").put("source_generation","generated-1");
    }
    static String testBlindMeasurement(ControlCognitionRuntime runtime)throws Exception{
        JSONArray train=new JSONArray();
        for(int bytes:new int[]{64,4096,2500000,3500000})train.put(testRow(runtime,bytes));
        JSONObject fit=new JSONObject().put("variables",new JSONArray().put("x")).put("examples",train)
                .put("model","piecewise_affine").put("max_splits",1);
        JSONObject answer=runtime.execute(request("reasoning.refine").put("acquisition",fit));
        int rounds=0;long previous=Long.MAX_VALUE;
        String initialSource=answer.getString("sourceSha256");
        while(answer.getString("status").equals("measurement_needed")){
            JSONObject probe=answer.getJSONObject("probe");
            int x=probe.getJSONObject("inputs").getInt("x");
            long width=probe.getLong("thresholdCount");
            if(width>=previous || ++rounds>24)throw new AssertionError("active experiment did not narrow");
            previous=width;
            JSONObject observation=testRow(runtime,x).put("proposal",probe.getString("proposal"))
                .put("source",new JSONObject().put("kind","observation").put("purpose","acquisition")
                        .put("id","ControlCognitionRuntime.resourceReservation(memory.recall)")
                        .put("revision",runtimeSourceHash()));
            answer=runtime.execute(request("reasoning.refine").put("acquisition",fit).put("observation",observation));
            fit=answer.getJSONObject("acquisition");
        }
        check(answer.getString("status").equals("no_informative_probe"),"Unexpected refinement stop");
        check(answer.getJSONObject("expression").getInt("threshold")==1048577,"Wrong reservation boundary");
        check(!answer.getString("sourceSha256").equals(initialSource),"No executable change");
        check(fit.getJSONArray("examples").length()==rounds+4 && !answer.getBoolean("retained"),"Acquired observation continuity failed");
        train=fit.getJSONArray("examples");
        System.out.println("CONTROL_ACTIVE_JNI_PASS seed=4 rounds="+rounds+" remaining="+answer.getJSONObject("search").getJSONArray("threshold_windows")+" exact_equivalence_at=1048576 boundary="+answer.getJSONObject("expression").getInt("threshold"));
        JSONObject request=blindRequest("open_challenge").put("expectedCurrent","").put("acquisition",fit)
            .put("challengeCount",8).put("domain",new JSONObject().put("x",new JSONArray().put(64).put(4000000)));
        JSONObject frozen=runtime.execute(request);String id=frozen.getString("challenge");
        check(frozen.getString("status").equals("awaiting_independent_observations"),"No sealed holdout");
        check(!frozen.has("predictions")&&!frozen.has("expression"),"Candidate not blinded");
        check(runtime.execute(blindRequest("inspect")).getString("current").isEmpty(),"Premature activation");
        boolean pending=false;
        try{runtime.execute(blindRequest("optimize").put("expectedCurrent","").put("challenge",id));}
        catch(IllegalStateException expected){pending=expected.getMessage().contains("E_EVALUATION");}
        check(pending,"Pending challenge incorrectly permitted activation");
        JSONArray points=frozen.getJSONArray("points"),observations=new JSONArray();
        for(int index=0;index<points.length();index++){
            int x=points.getJSONObject(index).getInt("x");
            observations.put(testRow(runtime,x).put("source",new JSONObject().put("kind","observation")
                    .put("id","ControlCognitionRuntime.resourceReservation(memory.recall)")
                    .put("revision",runtimeSourceHash())));
        }
        JSONObject score=runtime.execute(blindRequest("assess_challenge").put("expectedCurrent","")
                .put("challenge",id).put("observations",observations));
        check(score.getBoolean("passed"),"An independent real measurement disagreed");
        check(score.getInt("coveredLeaves")==2&&score.getInt("nativeChecks")==points.length(),"Insufficient challenge evidence");
        check(runtime.execute(blindRequest("inspect")).getString("current").isEmpty(),"Score silently activated a candidate");
        JSONObject retained=runtime.execute(blindRequest("optimize").put("expectedCurrent","").put("challenge",id));
        check(retained.getJSONObject("heldoutEvidence").getString("assessment").equals(score.getString("assessment")),"Evidence not bound");
        for(int x:new int[]{301,1048573,1048578,3100421})check(invoke(runtime,blindRequest("invoke"),x)==measured(runtime,x),"Extra held-out invocation disagreement");
        System.out.println("CONTROL_BLIND_JNI_PASS generated="+points.length()+" training="+train.length()+" covered=2 fresh=4 no_prequalification_activation=true challenge="+id);
        return id;
    }
    private static JSONObject atom(String predicate)throws Exception{
        return new JSONObject().put("predicate",predicate).put("args",new JSONArray().put("fixture")).put("negative",false);
    }
    private static JSONObject groundedRequest()throws Exception{
        String[] predicates={"source","parsed","checked","accepted","complete"};
        JSONArray rules=new JSONArray();
        for(int i=1;i<predicates.length;i++)rules.put(new JSONObject().put("id","stage-"+i)
            .put("if",new JSONArray().put(atom(predicates[i-1]))).put("then",atom(predicates[i])));
        return request("reasoning.deduce").put("rounds",1)
            .put("facts",new JSONArray().put(new JSONObject().put("id","grounded-input")
                .put("atom",atom(predicates[0])).put("source",new JSONObject().put("kind","observation").put("id","jni-fixture"))))
            .put("rules",rules).put("queries",new JSONArray().put(atom(predicates[4])));
    }
    private static JSONObject groundedContinuation(ControlCognitionRuntime runtime)throws Exception{
        JSONObject logical=groundedRequest();
        JSONObject direct=runtime.execute(new JSONObject(logical.toString()));
        check("checkpointed".equals(direct.opt("status"))&&Boolean.FALSE.equals(direct.opt("objectiveComplete"))
            &&!Boolean.TRUE.equals(direct.opt("continuationSaved")),"A direct JNI slice implied a resolved or durably saved objective");
        check("unknown".equals(direct.getJSONArray("queries").getJSONObject(0).getString("status")),
            "The held query was claimed before the proof reached it");
        String id="jni-grounded-continuation";
        runtime.submit(new JSONObject().put("id",id).put("objective","Continue a four-step proof")
            .put("request",logical));
        JSONObject settled=completed(runtime,id),row=task(runtime,id);
        check(row.getLong("attempts")>1&&row.getLong("attempts")<=6,
            "One-round native result did not resume under the same bounded task");
        check("complete".equals(settled.opt("status"))&&
            "supported".equals(settled.getJSONArray("queries").getJSONObject(0).getString("status"))&&
            settled.getJSONArray("derivations").length()==logical.getJSONArray("rules").length()&&settled.isNull("checkpoint"),
            "Completed task did not contain the actual native fixed point");
        check(direct.getJSONObject("verification").getString("input_digest")
            .equals(settled.getJSONObject("verification").getString("input_digest")),
            "Continuation lost the immutable native input binding");
        return new JSONObject().put("id",id).put("attempts",row.getLong("attempts"));
    }
    private static final String INTERRUPTED="jni-interrupted-native-deduction";
    private static ControlCognitiveTasks taskStore(ControlCognitionRuntime runtime)throws Exception{
        java.lang.reflect.Field field=ControlCognitionRuntime.class.getDeclaredField("tasks");
        field.setAccessible(true);return (ControlCognitiveTasks)field.get(runtime);
    }
    private static void interruptedChild(String phase,Path fixture)throws Exception{
        check(Boolean.getBoolean("asterion.control.test.restart-key"),"The synthetic child key was not enabled");
        ControlCognitionRuntime runtime=ControlCognitionRuntime.get(new Context(fixture.toFile()));
        if("seal".equals(phase)){
            taskStore(runtime).setObserver(()->{
                try{
                    JSONObject row=task(runtime,INTERRUPTED);
                    if(row==null||!Boolean.TRUE.equals(row.opt("continuationPending")))return;
                    JSONObject envelope=row.getJSONObject("checkpoint").getJSONObject("continuation");
                    boolean ready="running".equals(row.opt("status"))&&Boolean.FALSE.equals(row.opt("objectiveComplete"))&&
                        row.getLong("attempts")==1&&envelope.getJSONObject("kernelCheckpoint").getJSONArray("derivations").length()==1;
                    System.out.println(ready?"CONTROL_JNI_CRASH_AFTER_SEAL":"CONTROL_JNI_CRASH_INVALID_SEAL");System.out.flush();
                    Runtime.getRuntime().halt(ready?0:8);
                }catch(Exception invalid){throw new AssertionError(invalid);}
            });
            runtime.attach();
            runtime.submit(new JSONObject().put("id",INTERRUPTED).put("objective","Continue a four-step proof")
                .put("request",groundedRequest()));
            Thread.sleep(15000);
            throw new AssertionError("Native worker never reached a durable checkpoint: "+task(runtime,INTERRUPTED));
        }
        check("recover".equals(phase),"Unexpected child phase");
        JSONObject retained=task(runtime,INTERRUPTED);
        check(retained!=null&&"queued".equals(retained.opt("status"))&&Boolean.FALSE.equals(retained.opt("objectiveComplete")),
            "The cold runtime did not reopen the unfinished task");
        JSONObject checkpoint=retained.getJSONObject("checkpoint").getJSONObject("continuation");
        check(retained.getLong("attempts")==1&&checkpoint.getJSONObject("kernelCheckpoint").getJSONArray("derivations").length()==1,
            "The cold runtime did not recover the precise sealed prefix");
        String oldInput=checkpoint.getJSONObject("kernelCheckpoint").getString("input_digest");
        runtime.attach();
        JSONObject result=completed(runtime,INTERRUPTED),settled=task(runtime,INTERRUPTED);
        check(settled.getLong("attempts")==5&&result.getJSONArray("derivations").length()==4&&
            oldInput.equals(result.getJSONObject("verification").getString("input_digest"))&&
            "supported".equals(result.getJSONArray("queries").getJSONObject(0).getString("status")),
            "The restarted runtime repeated or lost native proof work");
        runtime.detach();
        System.out.println("CONTROL_JNI_PROCESS_RESTART_PASS attempts=5 derivations=4 host_only=true");
    }
    private static void processRestart()throws Exception{
        Path fixture=Files.createTempDirectory("control-native-process-restart-");
        for(String phase:new String[]{"seal","recover"}){
            Path log=fixture.resolve(phase+".log");
            Process child=new ProcessBuilder(Path.of(System.getProperty("java.home"),"bin","java").toString(),
                "--enable-native-access=ALL-UNNAMED","-XX:-UsePerfData",
                "-Dasterion.control.test.restart-key=true","-Djava.library.path="+System.getProperty("java.library.path"),
                "-cp",System.getProperty("java.class.path"),ControlRuntimeNativeJniTest.class.getName(),phase,fixture.toString())
                .redirectErrorStream(true).redirectOutput(log.toFile()).start();
            if(!child.waitFor(25,TimeUnit.SECONDS)){
                child.destroyForcibly();throw new AssertionError("JNI continuation subprocess exceeded host test deadline: "+phase);
            }
            String output=Files.readString(log);
            check(child.exitValue()==0&&output.contains("seal".equals(phase)?"CONTROL_JNI_CRASH_AFTER_SEAL":"CONTROL_JNI_PROCESS_RESTART_PASS"),
                "Actual native continuation across process interruption failed for "+phase+": "+output);
            System.out.print(output);
        }
    }
    public static void main(String[] args)throws Exception{
        check(NativeControlKernel.available(),"Actual native library unavailable");Security.addProvider(new TestProvider());
        if(args.length==2){interruptedChild(args[0],Path.of(args[1]));return;}
        processRestart();
        Context context=new Context(Files.createTempDirectory("control-runtime-real-jni-").toFile());
        ControlCognitionRuntime runtime=ControlCognitionRuntime.get(context);runtime.attach();
        JSONObject continued=groundedContinuation(runtime);
        callerGrant(runtime);
        firstGrant(runtime);
        counterfactualContinuation(runtime);
        JSONObject guardedDescriptor=observeResourceRule(runtime);
        String blindChallenge=testBlindMeasurement(runtime);
        String source="package inspected; class RuntimeImported501 { static long square(long x) { return x * x; } }";
        JSONObject acquired=runtime.execute(request("source.acquire").put("content",source).put("language","java").put("title","RuntimeImported501.java")
            .put("project","Runtime project A").put("conversation_id","jni-private-source"));
        check(acquired.has("analysis"),"Source acquisition did not invoke actual structural analyzer");
        JSONObject analysis=acquired.getJSONObject("analysis");check(analysis.getString("schema").equals("asterion.control.source-structure/1"),"Source analysis receipt missing");
        check(analysis.getJSONArray("files").getJSONObject(0).getJSONArray("symbols").length()>=2,"No actual class/function symbols observed");
        check(runtime.snapshot().toString().contains("source_structure"),"Analyzed structure not connected to persistent memory");
        String shared="package retained; class SharedReusable882 { static int sum(int x,int y) { return x+y; } }";
        JSONObject sharedA=runtime.execute(request("source.acquire").put("content",shared).put("language","java").put("project","Runtime project A").put("retention","project"));
        JSONObject sharedB=runtime.execute(request("source.acquire").put("content",shared).put("language","java").put("project","Runtime project B").put("retention","project"));
        check(!sharedA.getString("source_id").equals(sharedB.getString("source_id")),"Equal source text collided across independently owned projects");
        JSONObject a=construction("Runtime project A",2).put("conversation_id","jni-private-source");
        JSONObject b=construction("Runtime project B",4);
        runtime.submit(new JSONObject().put("id","jni-construct-a").put("objective","Construct a validated native mechanism").put("request",a));
        JSONObject resultA=completed(runtime,"jni-construct-a");
        check(resultA.getBoolean("competence_acquired"),"Validated construction did not retain operational source");
        check(resultA.getJSONObject("synthesis").getJSONObject("verification").getBoolean("validation_passed"),"Withheld validation not passed");
        check(resultA.getJSONObject("evolution").getJSONObject("independentChecks").getBoolean("exactProgramEquivalence"),"Independent verifier was bypassed");
        JSONObject descriptorA=resultA.getJSONObject("invocation");
        check(descriptorA.getString("project").equals("Runtime project A")&&descriptorA.has("source_generation"),"Retained invocation lost project/generation binding");
        runtime.submit(new JSONObject().put("id","jni-construct-b").put("objective","Construct a separate validated mechanism").put("request",b));
        JSONObject resultB=completed(runtime,"jni-construct-b"),descriptorB=resultB.getJSONObject("invocation");
        check(resultB.getBoolean("competence_acquired"),"Second project mechanism was not acquired");
        var storeField=ControlCognitionRuntime.class.getDeclaredField("cognition");storeField.setAccessible(true);
        ControlCognitiveStore skillStore=(ControlCognitiveStore)storeField.get(runtime);
        JSONObject ownerA=new JSONObject().put("project","Runtime project A").put("conversation_id","jni-private-source").put("requestId","jni-catalog-a");
        JSONArray scopedSkills=ControlRetainedSkill.catalog(skillStore,ownerA,runtime::execute);
        boolean activeA=false;
        for(int i=0;i<scopedSkills.length();i++){
            JSONObject rowSkill=scopedSkills.getJSONObject(i);
            check(!descriptorB.getString("expectedRevision").equals(rowSkill.opt("revision"))&&!rowSkill.getBoolean("externalEffectsAuthorized"),
                "Scoped mechanism catalog exposed a foreign revision or effect authority");
            activeA|=descriptorA.getString("expectedRevision").equals(rowSkill.opt("revision"))&&"active-verified".equals(rowSkill.opt("state"));
        }
        check(activeA,"Actual acquired native mechanism was not discoverable as its active exact revision");
        JSONObject inspect=new JSONObject().put("operation","evolution.inspect").put("project",descriptorA.getString("project"))
            .put("conversation_id",descriptorA.getString("conversation_id")).put("skill_id",descriptorA.getString("skill_id"))
            .put("source_generation",descriptorA.getString("source_generation")).put("requestId","actual-scoped-inspection");
        check(ControlRetainedSkill.permitsInspection(skillStore,"Runtime project A","jni-private-source",inspect)&&
            !ControlRetainedSkill.permitsInspection(skillStore,"Runtime project A","foreign-chat",inspect)&&
            !ControlRetainedSkill.permitsInspection(skillStore,"Runtime project A","jni-private-source",new JSONObject(inspect.toString()).put("workspace","unowned")),
            "Reviewed native catalog inspection accepted a foreign conversation or arbitrary workspace");

        JSONArray privateExcluded=ControlRetainedSkill.catalog(skillStore,new JSONObject(ownerA.toString()).put("conversation_id","foreign-chat"),runtime::execute);
        for(int i=0;i<privateExcluded.length();i++)
            check(!descriptorA.getString("expectedRevision").equals(privateExcluded.getJSONObject(i).opt("revision")),"Conversation-private mechanism leaked into foreign catalog");
        JSONArray unverified=ControlRetainedSkill.catalog(skillStore,ownerA,q->{throw new IllegalStateException("fixture unavailable");});
        check(unverified.length()>0&&"unverified".equals(unverified.getJSONObject(0).opt("state")),"Unavailable native workspace was advertised as active");

        runtime.submit(new JSONObject().put("id","jni-construct-b-repeated").put("objective","Reconstruct the same validated mechanism under a new task").put("request",construction("Runtime project B",4)));
        JSONObject repeated=completed(runtime,"jni-construct-b-repeated");
        check(repeated.getBoolean("competence_acquired"),"Repeated independently retained construction changed original source authority");
        check(repeated.getJSONObject("evolution").getBoolean("reused")&&!repeated.getJSONObject("evolution").getBoolean("improved"),"Verified reuse manufactured a new improvement");
        check(repeated.getJSONObject("invocation").getString("source_generation").equals(descriptorB.getString("source_generation")),"Identical scoped construction invented a different generation");
        for(long x:new long[]{-17,-1,0,1,19}){
            check(invoke(runtime,descriptorA,x)==hidden(x,2),"Project A invocation changed learned source");
            check(invoke(runtime,descriptorB,x)==hidden(x,4),"Project B invocation collided with same-labeled skill");
        }
        JSONObject rejected=construction("Runtime project C",3);rejected.getJSONArray("validation").getJSONObject(0).put("output",-999);
        runtime.submit(new JSONObject().put("id","jni-unqualified").put("objective","Evaluate a contradictory withheld result").put("request",rejected));
        JSONObject denied=blocked(runtime,"jni-unqualified");
        check(!denied.getJSONObject("result").getBoolean("competence_acquired"),"Failed independent validation became retained competence");
        check(!denied.getBoolean("objectiveComplete")&&denied.getString("blockKind").equals("independent_evidence"),"Blocked qualification was reported as completed objective");
        // Recreate actual runtime/worker/store objects, retaining only this
        // explicitly fake platform keystore and its existing AES keys.
        runtime.detach();java.lang.reflect.Field work=ControlCognitionRuntime.class.getDeclaredField("tasks");work.setAccessible(true);
        ((ControlCognitiveTasks)work.get(runtime)).close();java.lang.reflect.Field singleton=ControlCognitionRuntime.class.getDeclaredField("instance");singleton.setAccessible(true);singleton.set(null,null);
        runtime=ControlCognitionRuntime.get(context);runtime.attach();
        JSONObject recovered=task(runtime,continued.getString("id"));
        check(recovered!=null&&"completed".equals(recovered.opt("status"))&&
            continued.getLong("attempts")==recovered.getLong("attempts")&&
            "supported".equals(recovered.getJSONObject("result").getJSONArray("queries").getJSONObject(0).getString("status")),
            "Reopened runtime lost the completed continuation or performed it again");
        System.out.println("CONTROL_DURABLE_DEDUCTION_PASS attempts="+recovered.getLong("attempts")+
            " derivations="+recovered.getJSONObject("result").getJSONArray("derivations").length()+
            " reopened=true host_only=true");
        checkNoGrantRetry(runtime,"jni-first-memory","E_RESOURCE: proof records exceed memory grant");
        checkNoGrantRetry(runtime,"jni-first-work","E_RESOURCE: grounded reasoning work grant exhausted");
        check(runtime.execute(blindRequest("challenge_status").put("challenge",blindChallenge)).getBoolean("passed"),"Reopened challenge evidence unavailable");
        check(invoke(runtime,blindRequest("invoke"),1603301)==measured(runtime,1603301),"Reopened assessed rule disagreed with fresh host measurement");
        check(invoke(runtime,guardedDescriptor,1048574)==measured(runtime,1048574),"Guarded descriptor failed after restart");
        check(invoke(runtime,descriptorA,-19)==hidden(-19,2),"Native source invocation failed after host runtime reconstruction");
        check(runtime.snapshot().toString().contains("native_executable_invocation"),"Durable invocation memory did not recover");
        runtime.forgetConversation("jni-private-source");
        check(!runtime.snapshot().toString().contains("RuntimeImported501"),"Deleted conversation retained imported source/analysis");
        boolean absent=false;try{invoke(runtime,descriptorA,3);}catch(Exception expected){absent=true;}check(absent,"Deleted conversation retained its native executable");
        check(invoke(runtime,descriptorB,3)==hidden(3,4),"Conversation deletion erased independently retained project competence");
        JSONArray caps=runtime.snapshot().getJSONArray("capabilities");boolean missing=false;for(int i=0;i<caps.length();i++)if(caps.getJSONObject(i).optString("id").equals("native.language.general"))missing=caps.getJSONObject(i).optString("status").equals("not_acquired");
        check(missing,"Successful bounded runtime manufactured general language competence");runtime.detach();
        System.out.println(new JSONObject().put("ok",true).put("checks",checks).put("applicationRuntimeExecuted",true).put("actualNativeKernel",true)
            .put("platformServices","explicit host doubles").put("androidDeviceExecuted",false).put("generalIntelligenceQualified",false));
    }
}
