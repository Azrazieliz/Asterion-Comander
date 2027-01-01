"""Owner-facing Windows semantic inspection uses only exact tickets and existing input/content grants."""
from pathlib import Path
import shutil
import subprocess
import pytest

MAIN=(Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control/MainActivity.java").read_text()


def section(first,last):
    return MAIN[MAIN.index(first):MAIN.index(last,MAIN.index(first))]


def test_windows_semantic_entry_has_independent_scope_and_typed_exact_request(tmp_path):
    java,javac=shutil.which("java"),shutil.which("javac")
    if not java or not javac:pytest.skip("JDK required")
    assert '"Inspect Windows controls"' in section("private void showRemoteWorkspaces(","private void showPerformanceWorkspace(")
    assert 'WindowsSemanticUi.show(this,io' in section("private void showWindowsSemanticUi(","static boolean validSemanticUiRequest(")
    route=section("private JSONObject pcWindowsSemanticRequest(","private void showWindowsManagedJobs(")
    assert 'pcBoundWindowsRequest(binding,method,path,body,()->action?windowsSemanticAct(binding):windowsSemanticRead(binding))' in route
    assert "transferPolicyAllowsWrites" not in route and "windowsWorkStop" not in route
    methods=section("  private boolean windowsSemanticRead(","  private void showWindowsSemanticUi(")+section(
        "  static boolean validSemanticUiRequest(","  private JSONObject pcWindowsSemanticRequest(")
    host=tmp_path/"SemanticEntryHost.java"
    host.write_text(r'''
import java.util.*;
class SemanticEntryHost{
    static final class JSONObject extends LinkedHashMap<String,Object>{
        static final Object NULL=new Object();
        public JSONObject put(String name,Object value){super.put(name,value);return this;}
        Object opt(String name){return get(name);}boolean has(String name){return containsKey(name);}int length(){return size();}
    }
    boolean paired=true,content=true,input=true;
    record WindowsWorkBinding(){}
    boolean windowsWorkOutput(WindowsWorkBinding binding){return binding!=null&&paired&&content;}
    static class ControlSecurityPolicy{
        static boolean canRemote(SemanticEntryHost host,String method,String path){
            if(!"POST".equals(method)||!"/input".equals(path))throw new AssertionError();
            return host.input;
        }
    }
''' + methods + r'''
    static void require(boolean yes){if(!yes)throw new AssertionError();}
    public static void main(String[] args){
        String observe="/api/v1/phone/windows-ui/observe",action="/api/v1/phone/windows-ui/action",ticket="a".repeat(32),cursor="b".repeat(32);
        require(validSemanticUiRequest("POST",observe,new JSONObject()));
        require(validSemanticUiRequest("POST",observe,new JSONObject().put("ticket",ticket)));
        require(validSemanticUiRequest("POST",observe,new JSONObject().put("ticket",ticket).put("after",cursor)));
        require(!validSemanticUiRequest("POST",observe,new JSONObject().put("after",cursor)));
        require(!validSemanticUiRequest("POST",observe,new JSONObject().put("ticket",ticket).put("hwnd",7)));
        require(!validSemanticUiRequest("GET",observe,new JSONObject()));
        for(String name:new String[]{"focus","invoke","toggle"}){
            require(validSemanticUiRequest("POST",action,new JSONObject().put("ticket",ticket).put("action",name)));
            require(!validSemanticUiRequest("POST",action,new JSONObject().put("ticket",ticket).put("action",name).put("value","text")));
        }
        require(validSemanticUiRequest("POST",action,new JSONObject().put("ticket",ticket).put("action","set_value").put("value","")));
        require(validSemanticUiRequest("POST",action,new JSONObject().put("ticket",ticket).put("action","set_value").put("value","É😀")));
        require(!validSemanticUiRequest("POST",action,new JSONObject().put("ticket",ticket).put("action","set_value").put("value","\ud800")));
        require(!validSemanticUiRequest("POST",action,new JSONObject().put("ticket",ticket).put("action","set_value").put("value","x".repeat(131073))));
        require(!validSemanticUiRequest("POST",action,new JSONObject().put("ticket",ticket).put("action","shell")));
        require(!validSemanticUiRequest("POST",action,new JSONObject().put("ticket",ticket).put("action","invoke").put("pid",4)));
        SemanticEntryHost host=new SemanticEntryHost();var binding=new WindowsWorkBinding();
        require(host.windowsSemanticRead(binding)&&host.windowsSemanticAct(binding));
        host.input=false;require(host.windowsSemanticRead(binding)&&!host.windowsSemanticAct(binding));
        host.input=true;host.content=false;require(!host.windowsSemanticRead(binding)&&!host.windowsSemanticAct(binding));
        host.content=true;host.paired=false;require(!host.windowsSemanticAct(binding));
        System.out.println("Exact semantic observation/action shape, Unicode input and separate content/input permission passed");
    }
}
''',encoding="utf-8")
    subprocess.run([javac,"-d",str(tmp_path),str(host)],check=True)
    subprocess.run([java,"-cp",str(tmp_path),"SemanticEntryHost"],check=True)
