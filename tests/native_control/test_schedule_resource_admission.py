"""Owner schedule count is limited by real resources, not the old 32-row cap."""
import os
from pathlib import Path
import shutil
import subprocess
import pytest


def test_resource_admission_and_fair_conditional_selection(tmp_path):
    javac = shutil.which("javac")
    java = shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR") or os.environ.get("ASTERION_JSON_JAR")
    if not javac or not java or not jar:
        pytest.skip("JDK and JSON dependency required")
    source = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"
    fixture = tmp_path / "ScheduleResourceHost.java"
    fixture.write_text(r'''
package com.asterion.control;
import org.json.JSONArray;
import org.json.JSONObject;
import java.util.HashSet;
final class ScheduleResourceHost {
    static void check(boolean ok,String message){if(!ok)throw new AssertionError(message);}
    public static void main(String[] args)throws Exception{
        long mib=1024L*1024;
        // Beyond the previous fixed size, admission is valid on a device
        // with actual working memory and disk. Low resources fail closed.
        AssistantScheduleAdmission.admitEncryptedRead(3*mib,128*mib);
        AssistantScheduleAdmission.admitWrite(2*mib,128*mib,256*mib);
        AssistantScheduleAdmission.admitCachedRead(2*mib,128*mib);
        boolean denied=false;
        try{AssistantScheduleAdmission.admitWrite(2*mib,1*mib,256*mib);}catch(IllegalStateException expected){denied=expected.getMessage().contains("memory");}
        check(denied,"Insufficient actual memory was admitted");
        denied=false;try{AssistantScheduleAdmission.admitWrite(2*mib,128*mib,1*mib);}catch(IllegalStateException expected){denied=expected.getMessage().contains("storage");}
        check(denied,"Insufficient actual disk was admitted");
        check(AssistantScheduleAdmission.utf8Bytes("Aé日本😀")== "Aé日本😀".getBytes(java.nio.charset.StandardCharsets.UTF_8).length,"UTF-8 admission ignored real source bytes");
        JSONArray rows=new JSONArray();
        for(int i=0;i<96;i++)rows.put(new JSONObject().put("id","task-"+i).put("kind","conditional").put("enabled",true)
            .put("last_state","not_run").put("next_ms",1000-i));
        rows.put(new JSONObject().put("id","active").put("kind","conditional").put("enabled",true).put("last_state","submitted").put("next_ms",1));
        rows.put(new JSONObject().put("id","disabled").put("kind","conditional").put("enabled",false).put("last_state","not_run").put("next_ms",1));
        check(AssistantScheduleAdmission.journalUtf8Bytes(rows)==rows.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8).length,
            "The complete encrypted journal extent was not admitted before serialization");
        HashSet<String> all=new HashSet<>();
        for(int wake=0;wake<3;wake++){
            HashSet<String> checked=new HashSet<>();
            for(int step=0;step<32;step++){
                JSONObject row=AssistantScheduleAdmission.nextConditionalDue(rows,2000,checked);
                check(row!=null,"Later owner schedule starved behind the legacy first 32 rows");
                String id=row.getString("id");check(checked.add(id)&&all.add(id),"One occurrence selected twice");
                if(wake==0&&step==0)check("task-95".equals(id),"Oldest due task lost to insertion order");
                row.put("next_ms",3000);
            }
        }
        check(all.size()==96&&AssistantScheduleAdmission.nextConditionalDue(rows,2000,new HashSet<>())==null,
            "The original owner schedule collection was not fairly served within per-wake work limits");
        JSONArray mixed=new JSONArray()
            .put(new JSONObject().put("id","local").put("kind","conditional").put("enabled",true).put("next_ms",1))
            .put(new JSONObject().put("id","timed").put("kind","inference").put("enabled",true).put("next_ms",3))
            .put(new JSONObject().put("id","native-condition").put("kind","conditional_inference").put("enabled",true).put("next_ms",2))
            .put(new JSONObject().put("id","reserved").put("kind","conditional_inference").put("enabled",true).put("next_ms",1).put("last_state","reserved"));
        check("local".equals(AssistantScheduleAdmission.nextConditionalDue(mixed,10,new HashSet<>()).getString("id")),"Reminder alarm claimed native work");
        check("native-condition".equals(AssistantScheduleAdmission.nextInferenceDue(mixed,10,new HashSet<>()).getString("id")),"Native service lost the oldest conditional inference");
        check("timed".equals(AssistantScheduleAdmission.nextInferenceDue(mixed,10,java.util.Set.of("native-condition")).getString("id")),"A checked condition starved the older timed inference");
        JSONObject proof=new JSONObject().put("state","completed").put("execution_engine",AssistantScheduleAdmission.DURABLE_NATIVE).put("native_answer_sha256","a".repeat(64)).put("native_checkpoint_sha256","b".repeat(64));
        check(AssistantScheduleAdmission.verifiedNativeOccurrence(proof),"Exact completed native prerequisite missing");
        check(!AssistantScheduleAdmission.verifiedNativeOccurrence(new JSONObject(proof.toString()).put("state","unresolved")),"Unresolved Work admitted as prerequisite");
        check(!AssistantScheduleAdmission.verifiedNativeOccurrence(new JSONObject(proof.toString()).put("manual_retry",true)),"Manual retry admitted as native prerequisite");
        check(!AssistantScheduleAdmission.verifiedNativeOccurrence(new JSONObject(proof.toString()).put("execution_engine","legacy")),"Legacy inference admitted as native prerequisite");
        check(!AssistantScheduleAdmission.verifiedNativeOccurrence(new JSONObject(proof.toString()).put("native_checkpoint_sha256","")),"Missing computation pin admitted as prerequisite");
        System.out.println("schedule_resource_admission_passed");
    }
}
''', encoding="utf-8")
    subprocess.run([javac,"--release","17","-encoding","UTF-8","-cp",jar,"-d",str(tmp_path),
                    str(source/"AssistantScheduleAdmission.java"),str(fixture)],check=True,timeout=60)
    result=subprocess.run([java,"-cp",str(tmp_path)+os.pathsep+jar,"com.asterion.control.ScheduleResourceHost"],
                          check=True,capture_output=True,text=True,timeout=60)
    assert "schedule_resource_admission_passed" in result.stdout
