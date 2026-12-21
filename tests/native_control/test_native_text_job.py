"""Exercise the Android job/journal boundary without a phone or a model."""
import os
from pathlib import Path
import shutil
import subprocess
import pytest


def test_native_text_job_binds_the_answer_and_never_replays_failed_or_old_work(tmp_path):
    jar = os.environ.get("CONTROL_JSON_JAR") or os.environ.get("ASTERION_JSON_JAR")
    java = shutil.which("java")
    if not (jar and java):
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    src = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"
    files = {
        "android/content/SharedPreferences.java": """
package android.content;
public class SharedPreferences {
    private final java.util.Map<String,String> rows = new java.util.concurrent.ConcurrentHashMap<>();
    public String getString(String key,String fallback){return rows.getOrDefault(key,fallback);}
    public Editor edit(){return new Editor();}
    public class Editor {String k,v; public Editor putString(String k,String v){this.k=k;this.v=v;return this;}
        public boolean commit(){rows.put(k,v);return true;}}
}
""",
        "android/content/Context.java": """
package android.content;
public class Context {
    public static final int MODE_PRIVATE=0;
    private SharedPreferences prefs=new SharedPreferences();
    public Context getApplicationContext(){return this;}
    public SharedPreferences getSharedPreferences(String name,int mode){return prefs;}
}
""",
        "com/asterion/control/NativeTextJobHost.java": """
package com.asterion.control;
import org.json.JSONObject;
import android.content.Context;
class ControlCognitionRuntime {
    static int calls;
    static final ControlCognitionRuntime INSTANCE=new ControlCognitionRuntime();
    static ControlCognitionRuntime get(Context context){return INSTANCE;}
    JSONObject answerTextJob(JSONObject q,java.util.function.BooleanSupplier stop)throws Exception {
        calls++;
        String text=q.getString("text");
        if(text.equals("cancel")){while(!stop.getAsBoolean())Thread.sleep(2);throw new InterruptedException();}
        return new JSONObject().put("schema","asterion.control.interaction-result/1").put("state","answered")
            .put("objectiveComplete",!text.equals("unknown")).put("answer","local answer")
            .put("grounding",new JSONObject().put("utteranceSource",text.equals("mismatch")?"another":"transient:fixture")
                .put("worldEffectsExecuted",text.equals("mutated")))
            .put("checkpoint",new JSONObject().put("digest","b".repeat(64)));
    }
    void cancelInvocation(String id){}
}
class ControlNativeCognition {static final String OPERATION="cognition.converse";
    static String sourceIdentity(JSONObject q){return "utterance:fixture";}}
class ControlCognitivePresentation {record Reply(String text,String state){}}
class ControlCognitiveResult {static ControlCognitivePresentation.Reply reply(String op,JSONObject r)throws Exception{
    return new ControlCognitivePresentation.Reply(r.getString("answer"),"completed");}}
public class NativeTextJobHost {
    static void check(boolean value,String label){if(!value)throw new AssertionError(label);}
    static JSONObject submit(Context c,String id,String prompt)throws Exception{return OnDeviceAiJobs.submit(c,new JSONObject().put("request_id",id).put("prompt",prompt));}
    static JSONObject waitFor(Context c,String id,String expected)throws Exception{
        for(int i=0;i<1000;i++){var r=OnDeviceAiJobs.status(c,id);
            if(expected.equals(r.optString("state")))return r;
            if(java.util.Set.of("completed","failed","cancelled").contains(r.optString("state")))throw new AssertionError(r.toString());
            Thread.sleep(5);}
        throw new AssertionError("timed out "+id);
    }
    public static void main(String[] args)throws Exception{
        try{
            Context c=new Context();var prefs=c.getSharedPreferences("journal",0);
            submit(c,"same-job-001","compute");var one=waitFor(c,"same-job-001","completed");
            check("control_native_cognition".equals(one.getString("engine"))&&one.getBoolean("answer_complete"),"wrong engine or completion");
            check("local answer".equals(one.getString("text"))&&one.getJSONObject("generation_receipt").getJSONObject("generation").getString("checkpoint_sha256").equals("b".repeat(64)),"unbound output");
            check(!prefs.getString("same-job-001","").contains("local answer")&&!prefs.getString("same-job-001","").contains("compute"),"private content stored");
            check(submit(c,"same-job-001","compute").getBoolean("reused")&&ControlCognitionRuntime.calls==1,"duplicate calculation");
            try{submit(c,"same-job-001","different");throw new AssertionError("ID collision accepted");}catch(IllegalArgumentException good){}
            for(String caseName:new String[]{"unknown","mismatch","mutated"}){
                String id="failed-job-"+caseName;submit(c,id,caseName);var r=waitFor(c,id,"failed");
                check(!r.has("text")&&!r.has("generation_receipt"),"failed job delivered an answer");
            }
            submit(c,"cancel-job-001","cancel");waitFor(c,"cancel-job-001","running");
            OnDeviceAiJobs.cancel(c,"cancel-job-001");waitFor(c,"cancel-job-001","cancelled");
            prefs.edit().putString("legacy-job-001",new JSONObject().put("state","completed").put("finish_reason","end_of_generation").toString()).commit();
            var legacy=OnDeviceAiJobs.status(c,"legacy-job-001");
            check("on_device_llama_cpp".equals(legacy.getString("engine"))&&legacy.getBoolean("answer_complete")&&!legacy.has("text"),"historical receipt relabelled");
            prefs.edit().putString("ambiguous-job",new JSONObject().put("state","running").put("engine","control_native_cognition").toString()).commit();
            check("outcome_unknown".equals(OnDeviceAiJobs.status(c,"ambiguous-job").getString("state")),"missing receipt retried");
            System.out.println("Native text host boundary passed");
        }catch(Throwable failure){failure.printStackTrace();System.exit(1);}
        System.exit(0);
    }
}
""",
    }
    for name, body in files.items():
        path = tmp_path / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(body)
    subprocess.run([java,"-m","jdk.compiler/com.sun.tools.javac.Main","-cp",jar,"-d",str(tmp_path),
                    str(src/"OnDeviceAiJobs.java"),*[str(tmp_path/name) for name in files]],check=True,timeout=30)
    subprocess.run([java,"-cp",os.pathsep.join([str(tmp_path),jar]),"com.asterion.control.NativeTextJobHost"],check=True,timeout=15)
