"""Focused owner incident-selection and local destination binding tests."""
from pathlib import Path
import shutil
import subprocess
import pytest

ROOT=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"

def test_selected_incident_snapshot_is_redacted_immutable_and_local_only(tmp_path):
    java,javac=shutil.which("java"),shutil.which("javac")
    if not java or not javac:pytest.skip("JDK required")
    main=(ROOT/"MainActivity.java").read_text()
    assert 'reviewIncidentExport(data,exits,filter.getSelectedItemPosition(),capturedMs)' in main
    gate=main[main.index("  private void receiveIncidentExport("):main.index("  /** A single readable incident UI")]
    assert "localDestination(destination.getScheme(),destination.getAuthority())" in gate
    assert "isDocumentUri(this,destination)" in gate and "checkUriPermission(" in gate
    assert 'openOutputStream(destination,"wt")' in gate and 'snapshot.verifies(readback)' in gate
    assert "ControlEventJournal.snapshot" not in gate
    assert "staged.request()!=request" in gate
    # Stub only platform JSON serialization for the host. The unmodified
    # production snapshot selection, digest, scope and exact byte comparison execute.
    json=tmp_path/"org/json";json.mkdir(parents=True)
    (json/"JSONObject.java").write_text(r'''
package org.json;
import java.util.*;
public class JSONObject extends LinkedHashMap<String,Object>{
    public JSONObject(){} public JSONObject(String value){throw new UnsupportedOperationException("Parse not used by host");}
    public JSONObject put(String name,Object value){super.put(name,value);return this;}
    public Object opt(String name){return get(name);}
    public String optString(String name){return get(name) instanceof String s?s:"";}
    public String getString(String name){return (String)get(name);}
    public JSONArray optJSONArray(String name){return get(name) instanceof JSONArray j?j:null;}
    static String quote(String s){return "\""+s.replace("\\","\\\\").replace("\"","\\\"")+"\"";}
    static String encode(Object o){return o instanceof String s?quote(s):String.valueOf(o);}
    public String toString(){StringJoiner out=new StringJoiner(",","{","}");for(var e:entrySet())out.add(quote(e.getKey())+":"+encode(e.getValue()));return out.toString();}
    public String toString(int i){return toString();}
}
''')
    (json/"JSONArray.java").write_text(r'''
package org.json;
import java.util.*;
public class JSONArray extends ArrayList<Object>{
    public JSONArray put(Object value){add(value);return this;}
    public int length(){return size();}
    public JSONObject getJSONObject(int i){return (JSONObject)get(i);}
    public String toString(){StringJoiner out=new StringJoiner(",","[","]");for(Object o:this)out.add(JSONObject.encode(o));return out.toString();}
}
''')
    pkg=tmp_path/"com/asterion/control";pkg.mkdir(parents=True)
    (pkg/"NexusLibraryProtocol.java").write_text('''package com.asterion.control;
class NexusLibraryProtocol {static String hash(byte[] value)throws Exception{return java.util.HexFormat.of().formatHex(java.security.MessageDigest.getInstance("SHA-256").digest(value));}}
''')
    (pkg/"IncidentHost.java").write_text(r'''
package com.asterion.control;
import org.json.*;
import java.nio.charset.StandardCharsets;
class IncidentHost{
    static void require(boolean value){if(!value)throw new AssertionError();}
    static JSONObject event(long seq,String kind,String state,String reason){
        return new JSONObject().put("seq",seq).put("utc_ms",1L).put("kind",kind).put("stage","boot")
            .put("state",state).put("reason_code",reason).put("duration_ms",5L)
            .put("untrusted_extra","PRIVATE_EXTRA_DO_NOT_EXPORT");
    }
    static String text(ControlIncidentSnapshotExport.Snapshot snapshot){return new String(snapshot.copy(),StandardCharsets.UTF_8);}
    public static void main(String[] args)throws Exception{
        var rows=new JSONArray().put(event(3,"transport_failure","failed","token_secret"))
            .put(event(2,"vpn_connected","completed","authenticated"))
            .put(event(1,"service_failure","failed","owner_requested"));
        var journal=new JSONObject().put("scope","asterion_control_process_only").put("events",rows).put("retained_count",9L);
        var exits=new JSONObject().put("scope","own_process_only").put("supported",true).put("exits",
            new JSONArray().put(new JSONObject().put("timestamp_ms",8L).put("reason_code",5).put("status",137)
            .put("importance",100).put("pss_kb",40L).put("rss_kb",50L).put("process","com.asterion.control:asterion_browser")
            .put("trace","PRIVATE_RAW_TRACE"))).put("last_java_crash_main","PRIVATE_STACK");
        var reviewed=ControlIncidentSnapshotExport.prepare(journal,exits,1,100L);
        var all=ControlIncidentSnapshotExport.prepare(journal,exits,0,100L);
        var exit=ControlIncidentSnapshotExport.prepare(journal,exits,2,100L);
        require(reviewed.count==1&&all.count==3&&exit.count==1);
        String r=text(reviewed),a=text(all),e=text(exit);
        require(r.contains("transport_failure")&&r.contains("redacted_non_identifier")&&!r.contains("vpn_connected")&&!r.contains("owner_requested"));
        require(a.contains("vpn_connected")&&!a.contains("PRIVATE_EXTRA")&&!a.contains("token_secret"));
        require(e.contains("pss_kb")&&e.contains("browser")&&!e.contains("PRIVATE_RAW_TRACE")&&!e.contains("PRIVATE_STACK")&&!e.contains("transport_failure"));
        byte[] exact=reviewed.copy();require(reviewed.verifies(exact));rows.clear();require(reviewed.verifies(exact));
        exact[0]^=1;require(!reviewed.verifies(exact));
        reviewed.wipe();require(!reviewed.verifies(exact));
        require(ControlIncidentSnapshotExport.localDestination("content","com.android.externalstorage.documents"));
        require(ControlIncidentSnapshotExport.localDestination("content","com.android.providers.downloads.documents"));
        require(!ControlIncidentSnapshotExport.localDestination("content","com.google.android.apps.docs.storage"));
        require(!ControlIncidentSnapshotExport.localDestination("file","com.android.externalstorage.documents"));
        int one=ControlIncidentSnapshotExport.next(),two=ControlIncidentSnapshotExport.next();
        require(one!=two&&ControlIncidentSnapshotExport.request(one)&&ControlIncidentSnapshotExport.request(two));
        require(!ControlIncidentSnapshotExport.request(123));
        System.out.println("Selected incident scope, redaction, frozen bytes, hash/readback identity and local-only destination passed");
    }
}
''')
    subprocess.run([javac,"-d",str(tmp_path),str(ROOT/"ControlIncidentSnapshotExport.java"),*map(str,json.glob("*.java")),*map(str,pkg.glob("*.java"))],check=True)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.IncidentHost"],check=True)
