"""Exact native managed Windows job routing and local authorization, not device execution."""
from pathlib import Path
import shutil
import subprocess
import pytest

MAIN=(Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control/MainActivity.java").read_text()


def section(first,last):
    return MAIN[MAIN.index(first):MAIN.index(last,MAIN.index(first))]


def test_managed_job_workspace_reuses_only_existing_status_content_and_performance_authority(tmp_path):
    java,javac=shutil.which("java"),shutil.which("javac")
    if not java or not javac:pytest.skip("JDK required")
    assert '"Review Windows work"' in section("private void showPerformanceWorkspace(","private void showAssistantSettingsWorkspace(")
    assert 'WindowsManagedJobs.show(this,io' in section("private void showWindowsManagedJobs(","static String windowsWorkCapability(")
    transport=section("private JSONObject pcManagedJobRequest(","private void managePcPerformance(")
    assert "WindowsReverseRpc.requestWindows" in transport and "ControlPrivateVpn.openPairedPc" in transport
    assert "setInstanceFollowRedirects(false)" in transport
    assert "transferPolicyAllowsWrites" not in transport and "pcTransferRequest" not in transport
    methods=section("  private record WindowsWorkBinding(","  // The installed worker already owns the actual scanner.")+section(
        "  static String windowsWorkCapability(","  private JSONObject pcManagedJobRequest(")
    host=tmp_path/"ManagedRouteHost.java"
    host.write_text(r'''
import java.util.*;
class ManagedRouteHost{
    boolean destroyed,paired=true,status=true,content=true,normal=true;
    long hostPairingGeneration=1;String notice="";
    static class Prefs extends HashMap<String,String>{String getString(String key,String fallback){return getOrDefault(key,fallback);}}
    final Prefs prefs=new Prefs();
    static class JSONObject extends LinkedHashMap<String,Object>{
        public JSONObject put(String name,Object value){super.put(name,value);return this;}
        Object opt(String name){return get(name);}int length(){return size();}
    }
    static class ControlSecurityPolicy{
        static boolean canRemote(ManagedRouteHost h,String method,String path){
            if("GET".equals(method)&&"/health".equals(path))return h.status;
            if("GET".equals(method)&&"/ui".equals(path))return h.content;
            if("POST".equals(method)&&"/performance/optimize".equals(path))return h.normal;
            throw new AssertionError("Unexpected permission");
        }
    }
    boolean retainedReadEnabled(){return paired;}
    void toast(String msg){notice=msg;}
''' + methods + r'''
    static void require(boolean yes){if(!yes)throw new AssertionError();}
    public static void main(String[] args){
        ManagedRouteHost h=new ManagedRouteHost();h.prefs.put("url","https://original");h.prefs.put("token","original-key");
        var binding=h.captureWindowsWork();require(binding!=null);
        String id="a".repeat(32),base="/api/v1/phone/managed-jobs",pin="b".repeat(64);
        require(windowsWorkCapability("GET",base+"?scope=history&before="+id,null).equals("status"));
        require(windowsWorkCapability("GET",base+"/"+id,null).equals("status"));
        require(windowsWorkCapability("GET",base+"/"+id+"?output=1",null).equals("content"));
        require(windowsWorkCapability("POST",base+"/"+id+"/stop",new JSONObject().put("request_fingerprint",pin)).equals("normal_only"));
        require(windowsWorkCapability("POST","/api/v1/performance/jobs",new JSONObject().put("mode","restore")).equals("normal_only"));
        require(windowsWorkCapability("POST","/api/v1/performance/jobs",new JSONObject().put("mode","favor_foreground")).equals("normal_only"));
        require(windowsWorkCapability("POST","/api/v1/performance/jobs",new JSONObject().put("mode","kill")).isEmpty());
        require(windowsWorkCapability("POST",base+"/"+id+"/stop",new JSONObject().put("request_fingerprint",pin).put("pid",2)).isEmpty());
        require(windowsWorkCapability("POST",base+"/"+id+"/stop",new JSONObject().put("request_fingerprint","bad")).isEmpty());
        require(windowsWorkCapability("POST",base,null).isEmpty()&&windowsWorkCapability("GET",base+"?scope=all",null).isEmpty());
        require(windowsWorkCapability("GET",base+"/"+id+"?output=1&shell=1",null).isEmpty());
        require(windowsWorkCapability("POST","/api/v1/shell",new JSONObject()).isEmpty());
        h.content=false;h.normal=false;require(h.windowsWorkPermitted(binding,"status")&&!h.windowsWorkPermitted(binding,"content")&&!h.windowsWorkPermitted(binding,"normal_only"));
        h.content=true;require(h.windowsWorkOutput(binding)&&!h.windowsWorkStop(binding));
        h.normal=true;require(h.windowsWorkStop(binding));
        h.prefs.put("token","other");require(!h.windowsWorkCurrent(binding));
        h.prefs.put("token","original-key");h.hostPairingGeneration++;require(!h.windowsWorkCurrent(binding));
        binding=h.captureWindowsWork();h.status=false;require(!h.windowsWorkCurrent(binding));require(h.captureWindowsWork()==null);
        System.out.println("Managed job route limits, original pairing and independent capability checks passed");
    }
}
''',encoding="utf-8")
    subprocess.run([javac,"-d",str(tmp_path),str(host)],check=True)
    subprocess.run([java,"-cp",str(tmp_path),"ManagedRouteHost"],check=True)
