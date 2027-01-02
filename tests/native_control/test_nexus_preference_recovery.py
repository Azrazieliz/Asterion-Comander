"""Exercise shipping AppBridge recovery and dispatch with a controlled Android boundary."""
import os
from pathlib import Path
import subprocess
import pytest
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from test_control_partner_scope import DOUBLES, JAVA


def test_exact_reviewed_preference_recovery(tmp_path):
    home = os.environ.get("ASTERION_JAVA_HOME")
    jar = os.environ.get("ASTERION_JSON_JAR") or os.environ.get("CONTROL_JSON_JAR")
    if not home or not jar:
        pytest.skip("Set ASTERION_JAVA_HOME and ASTERION_JSON_JAR")
    home=Path(home)
    names=["android.net.Uri","android.os.Bundle","android.os.Build","android.os.SystemClock","android.os.Looper","android.content.pm.ProviderInfo","android.content.pm.Signature","android.content.pm.SigningInfo","android.content.pm.PackageInfo","android.content.pm.PackageManager","android.content.ContentResolver","android.content.Context"]
    stubs={name:DOUBLES[name] for name in names}
    stubs["android.content.pm.ProviderInfo"]=stubs["android.content.pm.ProviderInfo"].replace("public boolean exported", 'public String name="FixtureProvider", authority="com.asterion.nexus.asterion.bridge"; public boolean exported')
    stubs["android.content.pm.PackageInfo"]=stubs["android.content.pm.PackageInfo"].replace("public String versionName", 'public String packageName="com.asterion.nexus"; public String versionName')
    stubs["android.content.SharedPreferences"]="""public class SharedPreferences {
        private final java.util.Map<String,Object> data=new java.util.concurrent.ConcurrentHashMap<>();
        public String getString(String k,String d){return (String)data.getOrDefault(k,d);}
        public long getLong(String k,long d){return (long)data.getOrDefault(k,d);}
        public java.util.Map<String,?> getAll(){return new java.util.HashMap<>(data);}
        public boolean contains(String k){return data.containsKey(k);}
        public Editor edit(){return new Editor();}
        public class Editor{private final java.util.Map<String,Object> pending=new java.util.HashMap<>();
            public Editor putString(String k,String v){pending.put(k,v);return this;}
            public Editor putLong(String k,long v){pending.put(k,v);return this;}
            public Editor remove(String k){pending.put(k,null);return this;}
            public boolean commit(){pending.forEach((k,v)->{if(v==null)data.remove(k);else data.put(k,v);});return true;}
        }
    }"""
    stubs["com.asterion.control.UnavailableOtherPaths"]="""import android.content.Context;import org.json.*;
        class AppCatalog{static java.util.Map<String,String> launchable(Context c){return java.util.Map.of("com.asterion.nexus","Nexus");}}
        class AgentService extends Context{long remoteAuthorityRevision(){throw new AssertionError("Remote authority not exercised");}boolean authenticatedSessionActive(String s){throw new AssertionError("Remote service not exercised");}}
        class MainActivity extends Context{static MainActivity foregroundActivity(){throw new AssertionError("UI not exercised");}}
        class ControlSecurityPolicy{static boolean canTool(Context c,String n){throw new AssertionError("Remote permission not exercised");}}
        class ControlNexusRoutePublisher{static boolean stillCurrent(Context c,JSONObject o){throw new AssertionError("Route not exercised");}static void changed(){}static boolean matchesBrowserDownloadRoute(Context c,String r){throw new AssertionError("Browser route not exercised");}}
        class ControlCognitiveTasks{static String requestSha256(JSONObject o){throw new AssertionError("Unrelated typed outcome not exercised");}}
    """
    files=[]
    for path,body in stubs.items():
        package,_,name=path.rpartition(".");file=tmp_path/(name+".java");file.write_text(f"package {package};\n{body}\n");files.append(file)
    files.extend(JAVA/(name+".java") for name in ("AppBridge","PartnerDispatchPolicy","PartnerTypedContract","NexusPreferenceWire","NexusLibraryProtocol","BrowserDownloadContract","BrowserNavigationPolicy","TorAddressPolicy","TorRoutePolicy","PartnerRemoteAuthority","PartnerApprovalReview","PartnerReceiptJournal"))
    files.append(Path(__file__).with_name("NexusPreferenceRecoveryHost.java"))
    subprocess.run([home/"bin/javac","--release","17","-cp",jar,"-d",tmp_path,*files],check=True)
    subprocess.run([home/"bin/java","-cp",os.pathsep.join((str(tmp_path),jar)),"com.asterion.control.NexusPreferenceRecoveryHost"],check=True,timeout=100)
