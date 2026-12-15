"""Execute MainActivity's Windows status UI with inert receipts and a virtual clock.

No phone, network or worker is contacted. Preserve separate evidence for the
phone relay, Windows telemetry and Windows-to-phone reachability.
"""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]


@pytest.fixture(scope="module")
def windows_ui(tmp_path_factory):
    home = os.environ.get("ASTERION_JAVA_HOME", os.environ.get("JAVA_HOME", ""))
    javac = str(Path(home) / "bin/javac") if home else shutil.which("javac")
    java = str(Path(home) / "bin/java") if home else shutil.which("java")
    jar = os.environ.get("ASTERION_JSON_JAR", "")
    if not all(p and Path(p).is_file() for p in (javac, java, jar)):
        pytest.skip("Set ASTERION_JAVA_HOME and ASTERION_JSON_JAR to execute Windows status UI")

    main = (ROOT / "android/app/src/main/java/com/asterion/control/MainActivity.java").read_text()
    def block(start, end):
        return main[main.index(start):main.index(end, main.index(start))]

    fields = block("  private String workerPhoneState=", "  private boolean destroyed=")
    ui = block("  private void updateConnectionIssue()", "  private void fullRepair(")
    route = block("  private String authenticatedNativeRoute()", "  private boolean useReverseWindowsRoute(")
    check = block("  private void checkHost()", "  private void startAgent(")
    binding = "\n".join(line for line in main.splitlines()
                        if "prefs.registerOnSharedPreferenceChangeListener(" in line)
    source = r'''
import org.json.JSONObject;
import java.util.Locale;
public class MainActivity {
    static long now = 100000L;
    static class android { static class os { static class SystemClock {
        static long elapsedRealtime(){return now;}
    }}}
    static class Network {}
    static class ConnectivityManager {
        Network active=new Network();
        Network getActiveNetwork(){return active;}
    }
    ConnectivityManager cm=new ConnectivityManager();
    ConnectivityManager getSystemService(Class<?> type){return cm;}
    static class SharedPreferences {
        interface OnSharedPreferenceChangeListener {void onSharedPreferenceChanged(SharedPreferences p,String key);}
        OnSharedPreferenceChangeListener callback;
        void registerOnSharedPreferenceChangeListener(OnSharedPreferenceChangeListener c){callback=c;}
        String url="A",token="one";
        String getString(String key,String fallback){return key.equals("url")?url:token;}
        boolean getBoolean(String key,boolean fallback){return true;}
        void replace(String key,String value){
            if(key.equals("url"))url=value;else token=value;
            if(callback!=null)callback.onSharedPreferenceChanged(this,key);
        }
    }
    SharedPreferences prefs=new SharedPreferences();
    SharedPreferences getSharedPreferences(String name,int mode){return prefs;}
    MainActivity(){''' + binding + r'''}
    static class TextView {
        String text="";
        boolean positive;
        void setText(String s){text=s;positive|=s.contains("Online");} String getText(){return text;}
        void setTextColor(int color){} void setMaxLines(int n){}
    }
    TextView pcName=new TextView(),pcConnection=new TextView(),hostHealth=new TextView(),
        homeConnectionIssue=new TextView(),connectionIssue=new TextView(),remoteConnection=new TextView();
    static final int MODE_PRIVATE=0;
    static class AgentService {static boolean running=true,listenerReady=true;static String PREF_REMOTE_ENABLED="agent";}
    static class ControlAccessibilityService {static Object active;}
    static class CaptureService {static boolean active;}
    static class DesignSystem {static final int TEAL=1,WARNING=2,MUTED=3;}
    static class ConnectionDiagnostics {
        static void success(Object c){} static void failure(Object c,String code,String msg){}
        static String lastFailure(Object c){return "";}
    }
    static boolean direct;
    static class PhoneDirectMcp {
        static JSONObject status()throws Exception{return new JSONObject().put("connected",direct).put("route","self_hosted_wifi");}
    }
    static class TransportConnectivity {
        static JSONObject report(Object c)throws Exception{return new JSONObject().put("connected",true).put("network","wifi");}
    }
    boolean hostRefreshing,destroyed,reverse,delay;
    boolean useReverseWindowsRoute(){return reverse;}
    java.util.concurrent.Executor healthIo=Runnable::run;
    Runnable pending;
    void runOnUiThread(Runnable r){if(delay)pending=r;else r.run();}
    String reply="good";
    int calls;
    JSONObject windowsHealthRequest(String u,String t,String path,boolean via,int c,int r,int n)throws Exception{
        calls++;
        boolean phone=path.endsWith("/phone");
        if(reply.equals("timeout") || (phone&&reply.equals("phoneTimeout")))throw new java.net.SocketTimeoutException();
        if(reply.equals("denied"))return new JSONObject().put("status",403);
        if(phone&&reply.equals("slow"))now+=25001;
        JSONObject body=new JSONObject();
        if(phone)body.put("reachable",true).put("transport",reply.equals("mismatch")?"lan":"native_wss");
        else if(!reply.equals("invalid"))body.put("host","PC-A").put("memory",new JSONObject().put("percent",41)).put("cpu_percent",17);
        return new JSONObject().put("status",200).put("body",body);
    }
''' + fields + ui + route + check + r'''
    String visible(){return String.join("|",pcName.text,pcConnection.text,hostHealth.text,
        homeConnectionIssue.text,connectionIssue.text,remoteConnection.text);}
    void ensure(boolean ok){if(!ok)throw new AssertionError(visible());}
    void noVerified(){ensure(!visible().contains("Windows verified"));}
    void noHost(){
        noVerified();
        ensure(!visible().contains("PC-A")&&!visible().contains("Offline")&&!visible().contains("Online")
            &&!visible().contains("worker online")&&!visible().contains("CPU 17"));
    }
    void run(String mode){
        switch(mode){
        case "timeout":case "invalid":
            reply=mode;checkHost();noHost();ensure(calls==1&&pcConnection.text.contains("unverified"));return;
        case "denied":
            direct=true;reply=mode;checkHost();noHost();
            ensure(calls==1&&pcConnection.text.contains("403")&&homeConnectionIssue.text.contains("Phone relay connected"));return;
        case "phoneTimeout":case "mismatch":
            reverse=true;reply=mode;checkHost();noVerified();
            ensure(calls==2&&pcConnection.text.startsWith("Online"));return;
        case "delayedUi":
            delay=true;checkHost();now+=25001;pending.run();noHost();ensure(!pcConnection.positive);return;
        case "slow":
            reply=mode;checkHost();noHost();ensure(!pcConnection.positive);return;
        case "relay":
            direct=true;reply="timeout";checkHost();noHost();
            ensure(homeConnectionIssue.text.contains("Phone relay connected"));
            direct=false;updateConnectionIssue();noHost();ensure(!visible().contains("relay connected")&&!visible().contains("Connected ·"));return;
        }
        checkHost();ensure(pcConnection.text.startsWith("Online")&&homeConnectionIssue.text.contains("Windows verified"));
        switch(mode){
        case "age":
            now+=25000;updateConnectionIssue();ensure(homeConnectionIssue.text.contains("Windows verified"));
            hostRefreshing=true;now++;updateConnectionIssue();noHost();ensure(calls==2);
            hostRefreshing=false;checkHost();ensure(homeConnectionIssue.text.contains("Windows verified"));return;
        case "network":
            cm.active=new Network();updateConnectionIssue();noHost();return;
        case "token":case "url":
            prefs.replace(mode,"replacement");updateConnectionIssue();noHost();return;
        case "unpair":
            prefs.replace("token","");checkHost();noHost();ensure(pcConnection.text.contains("Not linked")&&calls==2);return;
        case "newerMessage":
            remoteConnection.setText("Pairing in progress");now+=25001;updateConnectionIssue();noHost();
            ensure(remoteConnection.text.equals("Pairing in progress"));return;
        case "agent":
            AgentService.running=false;updateConnectionIssue();noVerified();
            ensure(pcConnection.text.startsWith("Online"));return;
        case "failedRefresh":
            reply="timeout";checkHost();noHost();ensure(calls==3);return;
        case "tokenABA":
            delay=true;checkHost();prefs.replace("token","two");prefs.replace("token","one");
            pending.run();noHost();return;
        case "networkLate":
            delay=true;checkHost();cm.active=new Network();pending.run();noHost();return;
        case "obsoleteResult":
            delay=true;checkHost();prefs.replace("url","B");pending.run();updateConnectionIssue();noHost();return;
        default:throw new AssertionError(mode);
        }
    }
    public static void main(String[] args){new MainActivity().run(args[0]);}
}
'''
    tmp = tmp_path_factory.mktemp("windows-status")
    file = tmp / "MainActivity.java"
    file.write_text(source)
    subprocess.run([javac, "-cp", jar, str(file)], check=True, timeout=30)
    return [java, "-cp", os.pathsep.join((str(tmp), jar)), "MainActivity"]


@pytest.mark.parametrize("case", [
    "timeout", "invalid", "denied", "phoneTimeout", "mismatch", "relay", "age", "network",
    "delayedUi", "slow", "url", "token", "unpair", "newerMessage", "agent", "failedRefresh",
    "obsoleteResult", "tokenABA", "networkLate",
])
def test_windows_status_receipts(windows_ui, case):
    subprocess.run([*windows_ui, case], check=True, timeout=15)
