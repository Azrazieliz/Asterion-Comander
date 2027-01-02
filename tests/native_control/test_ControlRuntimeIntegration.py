"""Real runtime/store/tasks orchestration against explicitly labelled host doubles.

ASTERION_JAVA_HOME and ASTERION_JSON_JAR select an installed isolated toolchain.
No device is started, no owner signing key is accessed and no AI model is loaded.
"""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]
STUBS = {
    "android/content/Context.java": r'''package android.content;
import java.io.File;import java.util.*;
public class Context {
 public static final int MODE_PRIVATE=0;public static final String ACTIVITY_SERVICE="activity",BATTERY_SERVICE="battery",POWER_SERVICE="power";
 private final File directory;private final Map<String,SharedPreferences> preferences=new HashMap<>();
 public Context(File directory){this.directory=directory;}public Context getApplicationContext(){return this;}
 public File getNoBackupFilesDir(){return directory;}
 public Object getSystemService(String kind){if(kind.equals(ACTIVITY_SERVICE))return new android.app.ActivityManager();if(kind.equals(BATTERY_SERVICE))return new android.os.BatteryManager();return new android.os.PowerManager();}
 public SharedPreferences getSharedPreferences(String name,int mode){return preferences.computeIfAbsent(name,k->new SharedPreferences());}
}''',
    "android/content/SharedPreferences.java": r'''package android.content;import java.util.*;
public class SharedPreferences{private final Map<String,Object> values=new HashMap<>();public synchronized Map<String,?> getAll(){return new HashMap<>(values);}public synchronized String getString(String key,String fallback){Object value=values.get(key);return value==null?fallback:(String)value;}public Editor edit(){return new Editor();}
public final class Editor{private final Map<String,Object> put=new HashMap<>();private final Set<String> remove=new HashSet<>();public Editor putBoolean(String key,boolean value){put.put(key,value);return this;}public Editor putString(String key,String value){if(value==null){put.remove(key);remove.add(key);}else{remove.remove(key);put.put(key,value);}return this;}public Editor remove(String key){remove.add(key);return this;}public boolean commit(){synchronized(SharedPreferences.this){for(String key:remove)values.remove(key);values.putAll(put);}return true;}}}''',
    "android/app/ActivityManager.java": r'''package android.app;public class ActivityManager{public static final class MemoryInfo{public long availMem,totalMem,threshold;public boolean lowMemory;}public void getMemoryInfo(MemoryInfo info){info.availMem=1L<<30;info.totalMem=2L<<30;info.threshold=1L<<26;}}''',
    "android/os/Looper.java": r'''package android.os;public class Looper{public static Looper getMainLooper(){return new Looper();}}''',
    "android/os/Handler.java": r'''package android.os;public class Handler{public Handler(Looper looper){}public boolean post(Runnable work){work.run();return true;}}''',
    "android/os/SystemClock.java": r'''package android.os;public class SystemClock{public static long elapsedRealtime(){return System.nanoTime()/1000000;}}''',
    "android/os/BatteryManager.java": r'''package android.os;public class BatteryManager{public static final int BATTERY_PROPERTY_CAPACITY=4;public int getIntProperty(int property){return 80;}public boolean isCharging(){return true;}}''',
    "android/os/PowerManager.java": r'''package android.os;public class PowerManager{public static volatile int thermalStatus;public static volatile boolean powerSave;public int getCurrentThermalStatus(){return thermalStatus;}public boolean isPowerSaveMode(){return powerSave;}public boolean isInteractive(){return true;}}''',
    "android/security/keystore/KeyGenParameterSpec.java": r'''package android.security.keystore;import java.security.spec.AlgorithmParameterSpec;public class KeyGenParameterSpec implements AlgorithmParameterSpec{public String alias;public KeyGenParameterSpec(String alias){this.alias=alias;}public static class Builder{private String alias;public Builder(String alias,int flags){this.alias=alias;}public Builder setBlockModes(String... modes){return this;}public Builder setEncryptionPaddings(String... modes){return this;}public Builder setKeySize(int size){return this;}public KeyGenParameterSpec build(){return new KeyGenParameterSpec(alias);}}}''',
    "android/security/keystore/KeyProperties.java": r'''package android.security.keystore;public class KeyProperties{public static final String KEY_ALGORITHM_AES="AES",BLOCK_MODE_GCM="GCM",ENCRYPTION_PADDING_NONE="NoPadding";public static final int PURPOSE_ENCRYPT=1,PURPOSE_DECRYPT=2;}''',
    "com/asterion/control/NativeControlKernel.java": r'''package com.asterion.control;
import org.json.*;import java.util.*;import java.util.concurrent.*;import java.util.concurrent.atomic.*;
public class NativeControlKernel{
 public interface ReasoningFixture{JSONObject slice(JSONObject request)throws Exception;}
 public static volatile ReasoningFixture reasoning;
 public static CountDownLatch prepared=new CountDownLatch(0),releasePrepare=new CountDownLatch(0),blockingStarted=new CountDownLatch(1);public static boolean block;
 public static Set<String> cancelledIds=ConcurrentHashMap.newKeySet();public static AtomicInteger longExecutions=new AtomicInteger(),deletionProbeExecutions=new AtomicInteger(),cancellationProbeExecutions=new AtomicInteger();
 public static boolean available(){return true;}public static JSONObject availability()throws org.json.JSONException{return new JSONObject().put("available",true).put("fixture",true);}
  static JSONObject callAuthenticatedContinuation(JSONObject request)throws Exception{return call(request);}
 public static void blockPrepare(){block=true;prepared=new CountDownLatch(1);releasePrepare=new CountDownLatch(1);}
 public static JSONObject call(JSONObject request)throws Exception{
 String op=request.optString("operation"),id=request.optString("requestId");
 if(op.equals("foundation.prepare")){if(block){block=false;prepared.countDown();if(!releasePrepare.await(10,TimeUnit.SECONDS))throw new AssertionError("prepare barrier timed out");}return new JSONObject().put("prepared",true);}
 if(op.equals("foundation.cancel")){cancelledIds.add(id);return new JSONObject().put("cancelled",true);}
 if(op.equals("foundation.release"))return new JSONObject().put("released",true);
 if(op.equals("reasoning.long"))longExecutions.incrementAndGet();if(op.equals("reasoning.deletion_probe"))deletionProbeExecutions.incrementAndGet();
 if(op.equals("reasoning.cancelled_probe"))cancellationProbeExecutions.incrementAndGet();
 if(op.equals("reasoning.blocking")){blockingStarted.countDown();long end=System.nanoTime()+TimeUnit.SECONDS.toNanos(10);while(!cancelledIds.contains(id)&&System.nanoTime()<end)Thread.sleep(5);if(cancelledIds.contains(id))throw new IllegalStateException("E_CANCELLED");throw new AssertionError("blocking native fixture was not cancelled");}
 if(cancelledIds.contains(id))throw new InterruptedException("fixture_native_cancelled");
 if(reasoning!=null&&(op.equals("reasoning.deduce")||op.equals("reasoning.counterfactual")))return reasoning.slice(new JSONObject(request.toString()));
 return new JSONObject().put("executed_operation",op).put("observed_budget",request.optLong("memory_bytes",-1));
 }}''',
    # This runtime fixture has no signed partner or admitted project editor.
    # Return ordinary native cognition unchanged; never simulate an effect.
    "com/asterion/control/ControlNativeActions.java": r'''package com.asterion.control;
import android.content.Context;import org.json.JSONObject;import java.util.List;
final class ControlNativeActions{
    static JSONObject finish(Context app,ControlCognitiveStore store,JSONObject owner,JSONObject result,
            ControlNativeCognition.Kernel kernel,List<AssistantActionRecord> live){
        if("awaiting-action".equals(result.opt("state"))){
            JSONObject meaning=result.optJSONObject("meaning"),plan=result.optJSONObject("plan");
            // Production finish returns a symbolic non-invocation goal plan
            // unchanged. The fixture still refuses any real provider/skill
            // resolution that it cannot faithfully execute.
            if(meaning==null||!"invoke".equals(meaning.opt("act"))||plan==null)return result;
            if("catalog".equals(plan.opt("kind"))&&"capabilities".equals(plan.opt("resource"))){
                try{return ControlCapabilityReadout.resolve(owner,result,kernel);}
                catch(Exception unavailable){throw new IllegalStateException(unavailable);}
            }
            throw new AssertionError("Unexpected action resolution in runtime-only fixture");
        }
        return result;
    }
    static JSONObject finishReviewedProposal(Context app,ControlCognitiveStore store,JSONObject owner,JSONObject result,ControlNativeCognition.Kernel kernel)throws Exception{
        if(!ControlCognitivePresentation.directReviewedInvocation(owner,result))return result;
        JSONObject plan=result.optJSONObject("plan");
        if("catalog".equals(plan.opt("kind"))&&"capabilities".equals(plan.opt("resource")))return ControlCapabilityReadout.resolve(owner,result,kernel);
        ControlReviewedLocalWork.Capability local=ControlReviewedLocalWork.capability(plan);
        if(local!=null)return result.put("reviewedOwnerWorkProposal",true).put("answers",new JSONObject().put("status","reviewable-local-work").put("capability",local.descriptor()).put("externalEffectsAuthorized",false));
        return result; // No signed partner or action dispatch is simulated here.
    }
    static JSONObject editSelectedSource(ControlCognitiveStore store,JSONObject owner,ControlNativeCognition.Kernel kernel){
        throw new AssertionError("Unexpected document edit in runtime-only fixture");}
}''',
    "com/asterion/control/AppBridge.java": r'''package com.asterion.control;import android.content.Context;import org.json.*;public class AppBridge{public static JSONObject list(Context c)throws org.json.JSONException{return new JSONObject().put("ok",true).put("apps",new JSONArray());}public static JSONObject capabilities(Context c,String pkg)throws org.json.JSONException{return new JSONObject().put("ok",true);}public static JSONObject invoke(Context c,JSONObject proposal)throws org.json.JSONException{return new JSONObject().put("ok",true).put("status","accepted");}public static JSONObject operation(Context c,String pkg,String id,boolean cancel)throws org.json.JSONException{return new JSONObject().put("ok",true).put("status","completed");}}''',
    "com/asterion/control/AssistantCapabilities.java": r'''package com.asterion.control;import android.content.Context;import org.json.JSONObject;public class AssistantCapabilities{public static void validate(Context c,JSONObject proposal){} public static JSONObject proposal(String text){throw new AssertionError("Unexpected action proposal in runtime-only fixture");}}''',
    "com/asterion/control/ControlAssistantMemory.java": r'''package com.asterion.control;import android.content.Context;public class ControlAssistantMemory{
public static void deleteConversation(Context c,String id){}
static final java.util.Set<String> revokedReviewedContinuations=new java.util.HashSet<>();
static synchronized void revokeReviewedContinuations(Context c,java.util.Collection<String> ids){revokedReviewedContinuations.addAll(ids);}
private static final java.util.Map<String,String> fixtureSources=new java.util.HashMap<>();
private static final java.util.Set<String> fixtureKnown=new java.util.HashSet<>();
static synchronized void fixtureSource(String project,String id,String digest){String key=project+"\n"+id;fixtureKnown.add(key);fixtureSources.put(key,digest);}
static synchronized void fixtureWithdraw(String project,String id){fixtureSources.remove(project+"\n"+id);}
private static final java.util.Map<String,String> fixtureReviewedHistory=new java.util.HashMap<>();
static synchronized void fixtureReviewedContinuation(String project,String conversation,String reply,String digest){fixtureReviewedHistory.put(project+"\n"+conversation+"\n"+reply,digest);}
static synchronized boolean reviewedContinuationCurrent(Context c,String project,String conversation,String reply,String digest){return digest.equals(fixtureReviewedHistory.get(project+"\n"+conversation+"\n"+reply));}
static synchronized boolean projectSourceRevisionCurrent(Context c,String project,String id,String sha){String key=project+"\n"+id;
if(!fixtureKnown.contains(key))throw new AssertionError("Actual Android project source required");
return sha.equals(fixtureSources.get(key));}}''',
    "com/asterion/control/ControlScreenContext.java": r'''package com.asterion.control;import org.json.JSONObject;public class ControlScreenContext{static volatile boolean available=true;static final java.util.concurrent.atomic.AtomicInteger calls=new java.util.concurrent.atomic.AtomicInteger();public static JSONObject observe()throws org.json.JSONException{calls.incrementAndGet();return available?new JSONObject().put("ok",true).put("observed_text","screen-private-fixture-641"):new JSONObject().put("ok",false).put("error","no_live_grant");}}''',
    "com/asterion/control/ControlSelfSource.java": r'''package com.asterion.control;import android.content.Context;import org.json.JSONObject;public class ControlSelfSource{public static JSONObject list(Context c,JSONObject request)throws org.json.JSONException{return new JSONObject().put("files",new org.json.JSONArray());}public static JSONObject source(Context c,String path)throws org.json.JSONException{return new JSONObject().put("path",path).put("source","fixture self source");}}''',
}


def test_real_runtime_task_memory_and_cancellation_orchestration(tmp_path):
    java_home = os.environ.get("ASTERION_JAVA_HOME", os.environ.get("JAVA_HOME", ""))
    javac = str(Path(java_home) / "bin" / "javac") if java_home else shutil.which("javac")
    java = str(Path(java_home) / "bin" / "java") if java_home else shutil.which("java")
    jar = os.environ.get("ASTERION_JSON_JAR", "")
    if not javac or not Path(javac).is_file() or not java or not jar or not Path(jar).is_file():
        pytest.skip("Host runtime regression requires JDK + runnable org.json via ASTERION_JAVA_HOME/ASTERION_JSON_JAR")
    sources = []
    for name, text in STUBS.items():
        target = tmp_path / "stubs" / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text)
        sources.append(str(target))
    base = ROOT / "android/app/src/main/java/com/asterion/control"
    sources += [str(base / (name + ".java")) for name in (
        "ControlCognitionRuntime","ControlResourcePulse","ControlRetainedSkill","ControlConnectionEvidence", "AssistantMemorySearch", "ProjectSourceIndex", "ProjectSourceText", "ControlNativeCognition", "AssistantActionRecord", "ControlCognitiveStore", "ControlAffect", "ControlCognitiveTasks","ControlTaskIdentity", "ControlAttentionPolicy", "ControlCapabilityReadout", "ControlDocumentAcquisition", "ControlCorpusAcquisition","ControlRepositoryAcquisition", "ControlRepositoryFocus","ControlRepositoryEvidence","ControlWorkEvidence","ControlLanguageTrial","ControlProjectKnowledge", "SourceStructureLookup", "DocumentLookup", "DocumentEvidence",
        "AssistantPartnerEvidence", "PartnerDispatchPolicy", "ControlReviewedLocalWork", "ControlReviewedWorkProgress", "ControlReviewedWorkflowLearning", "ControlReviewedContinuation",
        "ControlCognitivePresentation", "ControlCognitiveResult", "AssistantStructured", "AssistantResearchPlan", "ControlImageMeasurements", "ControlImageEvidence", "ControlVisualGlyphModel", "ControlVisualRaster", "ControlVisualTextLines", "ControlVisualIconRecognition", "ControlVisualLayoutModel", "ControlVisualChartAnalysis","ControlVisualDiagramAnalysis","ControlVisualDiagramPaths", "ElysiumInitiative",
    )]
    sources.append(str(Path(__file__).with_name("ControlRuntimeIntegrationTest.java")))
    sources.append(str(Path(__file__).with_name("ControlRuntimePersistenceTest.java")))
    classes = tmp_path / "classes"
    compile_result = subprocess.run([javac, "-cp", jar, "-d", str(classes), *sources], text=True, capture_output=True, timeout=60)
    assert compile_result.returncode == 0, compile_result.stdout + compile_result.stderr
    result = subprocess.run([java, "-cp", str(classes) + os.pathsep + jar, "com.asterion.control.ControlRuntimeIntegrationTest"],
                            text=True, capture_output=True, timeout=45)
    assert result.returncode == 0, result.stdout + result.stderr
    assert "runtime integration assertions passed" in result.stdout
    print(result.stdout.strip())
    recovery = subprocess.run([java, "-Djava.io.tmpdir=" + str(tmp_path), "-cp", str(classes) + os.pathsep + jar,
                               "com.asterion.control.ControlRuntimePersistenceTest"],
                              text=True, capture_output=True, timeout=90)
    assert recovery.returncode == 0, recovery.stdout + recovery.stderr
    assert "CONTROL_PERSISTENCE_ALL_PASS children=13 real_device=false" in recovery.stdout
    print(recovery.stdout.strip())
