"""Owner-facing deletion result, with actual sealed-store receipts and inert UI."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

SRC = Path(__file__).resolve().parents[2] / "android/app/src/main/java/com/asterion/control"


def test_memory_source_deletion_reports_only_the_exact_durable_result(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    jar = os.environ.get("CONTROL_JSON_JAR") or os.environ.get("ASTERION_JSON_JAR")
    if not javac or not java or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    activity = (SRC / "ControlCognitionActivity.java").read_text()
    delete_call = activity.index('()->runtime.execute(new JSONObject().put("operation","source.delete")')
    start = activity.rindex("perform(", 0, delete_call)
    action = activity[start:].split(")).show()", 1)[0] + ");"
    fixture = tmp_path / "SourceDeleteReceiptHost.java"
    fixture.write_text(r"""package com.asterion.control;
import org.json.*;
import java.util.*;
import javax.crypto.KeyGenerator;
import java.io.File;
final class SourceDeleteReceiptHost {
    final SourceDeleteReceiptHost runtime=this;
    final Map<AlertDialog,Object> evidenceDialogs=new LinkedHashMap<>();
    static final class AlertDialog {boolean dismissed;void dismiss(){dismissed=true;}}
    JSONArray memoryMatches;
    JSONObject response;
    String message;
    int refreshes,calls;
    void toast(String text){message=text;}
    void showNotice(String text){message=text;}
    void refresh(){refreshes++;}
    JSONObject execute(JSONObject request)throws Exception{
        if(!"source.delete".equals(request.get("operation"))||!"source".equals(request.get("id")))
            throw new AssertionError("Wrong delete request");
        calls++;
        return response;
    }
    void perform(java.util.concurrent.Callable<JSONObject> f,java.util.function.Consumer<JSONObject> g)throws Exception{
        g.accept(f.call());
    }
    void submit(String key)throws Exception{
""" + action + r"""
    }
    void check(JSONObject result,String expected,boolean retire)throws Exception{
        response=result;memoryMatches=new JSONArray().put("old result");
        var dialog=new AlertDialog();evidenceDialogs.clear();evidenceDialogs.put(dialog,new Object());
        message=null;refreshes=0;calls=0;
        submit("source");
        if(!expected.equals(message)||calls!=1||refreshes!=1||dialog.dismissed!=retire||
            (memoryMatches==null)!=retire)
            throw new AssertionError("Expected "+expected+" / retire="+retire+" but got "+message+" / "+dialog.dismissed);
    }
    static JSONObject work(String id,boolean complete)throws Exception{
        return new JSONObject().put("ok",true).put("sourceId",id).put("complete",complete)
            .put("awaitingWorkers",new JSONArray());
    }
    static JSONObject copy(JSONObject row)throws Exception{return new JSONObject(row.toString());}
    public static void main(String[] args)throws Exception{
        var store=new ControlCognitiveStore(new File(args[0]),KeyGenerator.getInstance("AES").generateKey());
        store.apply("source.put",new JSONObject().put("id","source").put("kind","project")
            .put("project","Synthetic").put("text","Only the test source."),"project:Synthetic");
        var first=store.deleteSource("source").put("task_deletion",work("source",true));
        var again=store.deleteSource("source").put("task_deletion",work("source",true));
        var host=new SourceDeleteReceiptHost();
        host.check(again,"Source was already absent.",true);
        host.check(first,"Source deleted.",true);
        String unconfirmed="Source deletion wasn’t confirmed.";
        host.check(new JSONObject(),unconfirmed,false);
        host.check(copy(first).put("committed","true"),unconfirmed,false);
        host.check(copy(first).put("kind","memory.forget"),unconfirmed,false);
        host.check(copy(first).put("removed_sources","1"),unconfirmed,false);
        host.check(copy(first).put("existed",false),unconfirmed,false);
        host.check(copy(first).put("task_deletion",work("different",true)),unconfirmed,false);
        host.check(copy(first).put("task_deletion",work("source",false)),unconfirmed,false);
        host.check(copy(first).put("task_deletion",work("source",true)
            .put("awaitingWorkers",new JSONArray().put("still-running"))),unconfirmed,false);
    }
}
""", encoding="utf-8")
    initial = [SRC / name for name in ("ControlCognitiveStore.java", "ControlCognitiveResult.java",
                                      "ControlCognitivePresentation.java", "ControlAffect.java")]
    subprocess.run([javac, "-encoding", "UTF-8", "-cp", jar, "-d", tmp_path, fixture, *initial],
                   check=True, timeout=30)
    subprocess.run([java, "-cp", str(tmp_path) + os.pathsep + jar, "com.asterion.control.SourceDeleteReceiptHost",
                    tmp_path / "sealed"], check=True, timeout=15)
