"""Existing read-only Windows security scanner's owner UI and exact receipt semantics."""
from pathlib import Path
import shutil
import subprocess
import pytest

ROOT=Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"


def test_file_safety_receipts_and_narrow_read_only_route(tmp_path):
    java,javac=shutil.which("java"),shutil.which("javac")
    if not java or not javac:pytest.skip("JDK required")
    main=(ROOT/"MainActivity.java").read_text()
    workspace=(ROOT/"WindowsFileSafetyWorkspace.java").read_text()
    assert '"Inspect Windows file safety",this::showWindowsFileSafety' in main.replace('"Read-only scan and original worker evidence",','')
    route=main[main.index("private boolean windowsSafetyCurrent("):main.index("private void showWindowsManagedJobs(")]
    assert "windowsWorkOutput(binding)" in route and "pairedLanStillValid(this)" in route
    assert 'scan?"/api/v1/v2/security/scan":"/api/v1/phone/file-picker"' in route
    assert "/security/quarantine" not in route and "transferPolicyAllowsWrites" not in route
    assert "pcBoundWindowsRequest(binding" in route and "windowsSafetyPairCurrent(binding,pin)" in route
    assert "setReadTimeout(120000)" in route
    assert "useReverseWindowsRoute()||!ControlPrivateVpn.pairedLanStillValid(this)" in route
    assert 'setPositiveButton("Scan",(x,y)->start(path,selected))' in workspace
    submit=workspace[workspace.index("    private void startDurable("):workspace.index("    private void readRetained(")]
    assert submit.index(".commit()")<submit.index('durableExchange(id,"POST"')
    resume=workspace[workspace.index("    private void readRetained("):workspace.index("    private void confirmCancel(")]
    assert 'durableExchange(id,"GET",SCANS+"/"+id,null)' in resume and '"POST"' not in resume
    cancellation=workspace[workspace.index("    private void confirmCancel("):workspace.index("    private void confirmClear(")]
    assert cancellation.index("putBoolean(CANCEL,true).commit()")<cancellation.index('durableExchange(id,"POST"')
    assert "receipt.fingerprint()" in cancellation and "retainedMatches(id)" in cancellation
    assert "current source metadata no longer matches" in workspace
    receipt=workspace[workspace.index("    static record Receipt("):workspace.index("    private final Activity owner;")].strip()
    methods=workspace[workspace.index("    static boolean validPath("):workspace.index("    private int dp(")]
    durable=workspace[workspace.index("    static DurableReceipt durableReview("):workspace.index("    private boolean visible()")]
    durable_guard=main[main.index("  static boolean validDurableFileSafetyRequest("):main.index("  private JSONObject pcDurableFileSafetyRequest(")]
    guard=main[main.index("  static boolean validFileSafetyRequest("):main.index("  private JSONObject pcFileSafetyRequest(")]
    fixture=tmp_path/"FileSafetyHost.java"
    fixture.write_text(r'''
import java.util.*;
class FileSafetyHost{
    static final class JSONObject extends LinkedHashMap<String,Object>{
        static final Object NULL=new Object();
        public JSONObject put(String name,Object value){super.put(name,value);return this;}
        Object opt(String name){return get(name);}boolean has(String name){return containsKey(name);}
        int length(){return size();}
        String optString(String name){return get(name) instanceof String s?s:"";}
        JSONObject optJSONObject(String name){return get(name) instanceof JSONObject j?j:null;}
        JSONArray optJSONArray(String name){return get(name) instanceof JSONArray j?j:null;}
    }
    static final class JSONArray extends ArrayList<Object>{
        JSONArray put(Object value){add(value);return this;}
        Object opt(int i){return i>=0&&i<size()?get(i):null;}
        int length(){return size();}
    }
    static final class WindowsFileSafetyWorkspace{
''' + receipt + methods + durable + r'''
    }
''' + guard + durable_guard + r'''
    static void require(boolean yes){if(!yes)throw new AssertionError();}
    static JSONObject report(String verdict,String profile,String engine,JSONArray findings){
        return new JSONObject().put("ok",true).put("verdict",verdict).put("profile",profile).put("antivirus",engine)
            .put("file_sha256","a".repeat(64)).put("size",1024).put("detected_type","zip_container")
            .put("coverage","read_only_static_and_optional_local_signature").put("safe_guarantee",false).put("cloud_upload",false).put("findings",findings);
    }
    static void denied(JSONObject result,String profile){
        try{WindowsFileSafetyWorkspace.review(result,profile);throw new AssertionError("Invalid scanner receipt admitted");}catch(IllegalArgumentException expected){}
    }
    public static void main(String[] args){
        var staticOnly=WindowsFileSafetyWorkspace.review(report("no_known_threat_detected","quick","not_available",new JSONArray()),"quick");
        require(staticOnly.heading().equals("No known threat detected")&&staticOnly.detail().contains("does not guarantee safety")&&staticOnly.detail().contains("not available"));
        require(WindowsFileSafetyWorkspace.review(report("incomplete","deep","not_available",new JSONArray()),"auto").heading().equals("Incomplete scan coverage"));
        require(WindowsFileSafetyWorkspace.review(report("suspicious","deep","scanner_error",new JSONArray().put("archive_path_traversal")),"auto").detail().contains("archive path traversal"));
        require(WindowsFileSafetyWorkspace.review(report("malicious","deep","malware_detected",new JSONArray().put("antivirus_signature_match")),"deep").heading().equals("Malicious signature detected"));
        require(WindowsFileSafetyWorkspace.review(new JSONObject().put("ok",false).put("reason","file_changed_during_scan"),"auto").heading().equals("Scan not completed"));
        denied(report("no_known_threat_detected","standard","not_available",new JSONArray()),"standard");
        denied(report("no_known_threat_detected","quick","not_available",new JSONArray()).put("safe_guarantee",true),"quick");
        denied(report("no_known_threat_detected","quick","not_available",new JSONArray()).put("cloud_upload",true),"quick");
        denied(report("malicious","deep","not_available",new JSONArray()),"deep");
        denied(report("incomplete","quick","not_available",new JSONArray()),"quick");
        denied(report("no_known_threat_detected","quick","not_available",new JSONArray()),"deep");
        require(validFileSafetyRequest(true,new JSONObject().put("path","Documents\\file.zip").put("profile","auto")));
        require(!validFileSafetyRequest(true,new JSONObject().put("path","Documents\\file.zip").put("profile","auto").put("quarantine",true)));
        require(!validFileSafetyRequest(true,new JSONObject().put("path","bad\npath").put("profile","auto")));
        require(!validFileSafetyRequest(true,new JSONObject().put("path","x").put("profile","execute")));
        require(validFileSafetyRequest(false,new JSONObject().put("path",JSONObject.NULL).put("mode","files")));
        require(validFileSafetyRequest(false,new JSONObject().put("path",".").put("mode","files").put("after",new JSONObject())));
        require(!validFileSafetyRequest(false,new JSONObject().put("path",".").put("mode","directories")));
        String id="b".repeat(32),fp="c".repeat(64),route="/api/v1/phone/file-safety/scans";
        JSONObject submit=new JSONObject().put("request_id",id).put("path","Documents/a.zip").put("profile","deep");
        require(validDurableFileSafetyRequest("POST",route,submit));
        require(!validDurableFileSafetyRequest("POST",route,submit.put("quarantine",true)));
        require(validDurableFileSafetyRequest("GET",route+"/"+id,null));
        require(!validDurableFileSafetyRequest("GET",route+"/"+id,new JSONObject()));
        require(!validDurableFileSafetyRequest("GET",route+"/bad",null));
        require(validDurableFileSafetyRequest("POST",route+"/"+id+"/cancel",new JSONObject().put("request_fingerprint",fp)));
        require(!validDurableFileSafetyRequest("POST",route+"/"+id+"/cancel",new JSONObject().put("request_fingerprint",fp).put("delete",true)));
        var result=report("no_known_threat_detected","quick","not_available",new JSONArray());
        JSONObject envelope=new JSONObject().put("id",id).put("kind","windows_security_scan").put("phase","finished")
            .put("request_fingerprint",fp).put("requested_profile","auto").put("stop_requested",false)
            .put("replay_allowed",false).put("source_metadata_matches",false).put("result_verified",true).put("result",result);
        require(WindowsFileSafetyWorkspace.durableReview(envelope,id,"auto","").verified());
        require(!WindowsFileSafetyWorkspace.durableReview(envelope,id,"auto",fp).metadataMatches());
        try{WindowsFileSafetyWorkspace.durableReview(envelope,id,"deep",fp);throw new AssertionError();}catch(IllegalArgumentException expected){}
        try{WindowsFileSafetyWorkspace.durableReview(envelope,id,"auto","d".repeat(64));throw new AssertionError();}catch(IllegalArgumentException expected){}
        try{WindowsFileSafetyWorkspace.durableReview(envelope.put("result_verified",false),id,"auto",fp);throw new AssertionError();}catch(IllegalArgumentException expected){}
        var running=envelope.put("phase","running").put("result",JSONObject.NULL).put("stop_requested",true);
        require(WindowsFileSafetyWorkspace.durableReview(running,id,"auto",fp).active());
        require(!WindowsFileSafetyWorkspace.durableReview(running,id,"auto",fp).verified());
        try{WindowsFileSafetyWorkspace.durableReview(running.put("replay_allowed",true),id,"auto",fp);throw new AssertionError();}catch(IllegalArgumentException expected){}
        System.out.println("Read-only scanner request limits, actual receipt distinctions, durable identity and historical evidence passed");
    }
}
''',encoding="utf-8")
    subprocess.run([javac,"-d",str(tmp_path),str(fixture)],check=True)
    subprocess.run([java,"-cp",str(tmp_path),"FileSafetyHost"],check=True)
