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
    private static JSONObject specification(String id,String operation)throws Exception{return new JSONObject().put("id",id).put("objective","Orchestrate "+id).put("request",new JSONObject().put("operation",operation));}
    private static JSONObject task(ControlCognitionRuntime runtime,String id)throws Exception{
        JSONArray tasks=runtime.snapshot().getJSONArray("tasks");for(int i=0;i<tasks.length();i++)if(tasks.getJSONObject(i).getString("id").equals(id))return tasks.getJSONObject(i);return null;
    }
    private static JSONObject awaitState(ControlCognitionRuntime runtime,String id,String target)throws Exception{
        long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(15);while(System.nanoTime()<end){JSONObject task=task(runtime,id);if(task!=null&&target.equals(task.optString("status")))return task;Thread.sleep(5);}
        throw new AssertionError("Expected "+id+" "+target+", observed "+task(runtime,id));
    }
    public static void main(String[] args)throws Exception{
        Security.addProvider(new TestProvider());Context context=new Context(Files.createTempDirectory("control-runtime-integration-").toFile());
        ControlCognitionRuntime runtime=ControlCognitionRuntime.get(context);runtime.attach();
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
        runtime.detach();
        System.out.println(checks+" runtime integration assertions passed with explicit Android/native doubles; real cognition and scheduler executed; no device/intelligence qualification");
    }
}
