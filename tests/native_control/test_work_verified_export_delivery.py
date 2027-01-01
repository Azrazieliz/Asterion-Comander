"""Actual Work picker identity and readback helper, independent of Android UI."""
from pathlib import Path
import shutil
import subprocess
import pytest

JAVA=Path(__file__).resolve().parents[2]/"android/app/src/main/java/com/asterion/control"

def test_work_export_current_identity_and_destination_bytes(tmp_path):
    javac,java=shutil.which("javac"),shutil.which("java")
    if not javac or not java:pytest.skip("JDK required")
    s=(JAVA/"ControlCognitionActivity.java").read_text()
    actual=s[s.index("    record WorkOwner("):s.index("    private static boolean terminal(")]
    json=tmp_path/"org/json";json.mkdir(parents=True)
    (json/"JSONObject.java").write_text("""
package org.json;
public class JSONObject extends java.util.TreeMap<String,Object>{
    public JSONObject put(String k,Object v){super.put(k,v);return this;}
    public Object opt(String k){return get(k);}
    public JSONObject optJSONObject(String k){return get(k) instanceof JSONObject j?j:null;}
    public JSONObject getJSONObject(String k){return (JSONObject)get(k);}
    public JSONArray optJSONArray(String k){return get(k) instanceof JSONArray j?j:null;}
    public boolean has(String k){return containsKey(k);}
    public boolean isNull(String k){return get(k)==null;}
}
""")
    (json/"JSONArray.java").write_text("""
package org.json;
public class JSONArray extends java.util.ArrayList<Object>{
    public JSONArray put(Object value){add(value);return this;}
    public int length(){return size();}
    public JSONObject optJSONObject(int i){return i>=0&&i<size()&&get(i) instanceof JSONObject j?j:null;}
}
""")
    harness=tmp_path/"WorkExportHost.java"
    harness.write_text("""
package com.asterion.control;
import org.json.*;
import java.util.*;
import java.io.*;
class ControlCognitiveTasks{
    static String requestSha256(JSONObject value)throws Exception{
        return ControlWorkExportVerification.digest(value.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8));}
}
class WorkExportHost{
    static class WorkLinks{
        static boolean published(JSONObject row){return row!=null&&!Boolean.TRUE.equals(row.opt("deletionPending"))&&!Boolean.TRUE.equals(row.opt("revoked"));}
    }
    static class WorkEvidence{
        final int index;WorkEvidence(int index){this.index=index;}
        Initiative initiative;
        JSONObject row(JSONObject source){return source.optJSONArray("tasks").optJSONObject(index);}
    }
    static class Initiative{boolean live=true;Initiative rebind(JSONObject source){return live?this:null;}}
"""+actual+"""
    static void check(boolean value){if(!value)throw new AssertionError();}
    interface Check{void run()throws Exception;}
    static void reject(Check c)throws Exception{try{c.run();throw new AssertionError("Invalid output verified");}catch(IOException|SecurityException|InterruptedException expected){}}
    static void mainCheck()throws Exception{
        var result=new JSONObject().put("source","original exact source");
        var selected=new JSONObject().put("id","selected").put("createdAt",9L).put("operation","construct").put("result",result);
        var other=new JSONObject().put("id","unrelated");
        var state=new JSONObject().put("work",new JSONObject().put("revision",7L)).put("tasks",new JSONArray().put(selected).put(other));
        var evidence=new WorkEvidence(0);
        var owner=new WorkOwner(evidence,7L,"selected",9L,"construct",true,ControlCognitiveTasks.requestSha256(result),null);
        check(owner.current(state)&&owner.exportCurrent(state));
        state.put("tasks",new JSONArray().put(other).put(selected));
        check(!owner.current(state)&&owner.exportCurrent(state)); // stale dialog, exact returned picker
        byte[] expected="source bytes, including é".getBytes(java.nio.charset.StandardCharsets.UTF_8);
        var pending=new PendingExport(expected,owner);
        var sink=new ByteArrayOutputStream();
        check(pending.write(()->state,()->true,()->sink)&&Arrays.equals(sink.toByteArray(),expected));
        var forbidden=(java.util.concurrent.Callable<OutputStream>)()->{throw new AssertionError("Opened invalid destination");};
        state.put("tasks",new JSONArray().put(other).put(selected).put(new JSONObject().put("id","selected")));
        check(!pending.write(()->state,()->true,forbidden));
        state.put("tasks",new JSONArray().put(other).put(selected));
        selected.put("createdAt",10L);check(!owner.exportCurrent(state));selected.put("createdAt",9L);
        selected.put("operation","other");check(!owner.exportCurrent(state));selected.put("operation","construct");
        selected.put("result",new JSONObject().put("source","changed"));check(!owner.exportCurrent(state));selected.put("result",result);
        selected.put("deletionPending",true);check(!pending.write(()->state,()->true,forbidden));selected.remove("deletionPending");
        selected.put("revoked",true);check(!owner.exportCurrent(state));selected.remove("revoked");
        state.getJSONObject("work").put("revision",6L);check(!owner.exportCurrent(state));state.getJSONObject("work").put("revision",8L);
        var whole=owner.exactRow(ControlCognitiveTasks.requestSha256(selected));
        check(whole.exportCurrent(state));selected.put("status","changed");check(!whole.exportCurrent(state));selected.remove("status");
        evidence.initiative=new Initiative();check(owner.exportCurrent(state));evidence.initiative.live=false;check(!owner.exportCurrent(state));evidence.initiative=null;
        String pin=ControlWorkExportVerification.digest(expected);
        ControlWorkExportVerification.verify(new ByteArrayInputStream(sink.toByteArray()),expected.length,pin,()->{});
        byte[] shortened=Arrays.copyOf(expected,expected.length-1);
        byte[] longer=Arrays.copyOf(expected,expected.length+1),tampered=expected.clone();tampered[0]^=1;
        for(byte[] actual:new byte[][]{shortened,longer,tampered})reject(()->ControlWorkExportVerification.verify(new ByteArrayInputStream(actual),expected.length,pin,()->{}));
        reject(()->ControlWorkExportVerification.verify(null,expected.length,pin,()->{}));
        reject(()->ControlWorkExportVerification.verify(new ByteArrayInputStream(expected),expected.length,pin,()->{throw new InterruptedException();}));
        String empty=ControlWorkExportVerification.digest(new byte[0]);
        ControlWorkExportVerification.verify(new ByteArrayInputStream(new byte[0]),0,empty,()->{});
        reject(()->ControlWorkExportVerification.verify(new ByteArrayInputStream(new byte[]{1}),0,empty,()->{}));
        System.out.println("Stable exact Work picker identity and destination readback passed");
    }
    public static void main(String[] args)throws Exception{mainCheck();}
}
""")
    subprocess.run([javac,"-d",str(tmp_path),str(harness),str(JAVA/"ControlWorkExportVerification.java"),str(JAVA/"NexusVerifiedStream.java"),*map(str,json.glob("*.java"))],check=True)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.WorkExportHost"],check=True)
    result=s[s.index("    private void receiveExport("):s.index("    // Picker suggestion only.")]
    assert "checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),Intent.FLAG_GRANT_READ_URI_PERMISSION)" in result
    assert "ControlWorkExportVerification.verify(reopened,staged.bytes().length,digest" in result
    assert 'put("verified",false)' in result and 'put("verified",true)' in result
    assert "staged.owner().exportCurrent(runtime.snapshot())" in result
    assert "no automatic retry or deletion" in result
    assert "exportReviewedDerived(" in s and "owner.exactRow(pin)" in s
