"""Run the real Control signed partner code with an offline Android boundary.

Set CONTROL_JSON_JAR to an Android-compatible org.json jar. No APK, phone,
inter-app permission or actual Nexus provider is exercised by these fixtures.
"""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[1]
JAVA = ROOT / "android/app/src/main/java/com/asterion/control"
TEST = ROOT / "tests/java/com/asterion/control"

# Only OS interfaces and irrelevant Control host dependencies are doubled.
# There is deliberately no resolver API for querying/opening a private URI.
DOUBLES = {
    "android.net.Uri": """
        public record Uri(String value) {
            public static Uri parse(String v) { return new Uri(v); }
        }""",
    "android.os.Bundle": """
        public class Bundle {
            private final java.util.Map<String,String> values=new java.util.HashMap<>();
            public void putString(String k,String v){values.put(k,v);}
            public String getString(String k,String d){return values.getOrDefault(k,d);}
            public void putInt(String k,int v){putString(k,String.valueOf(v));}
            public int getInt(String k,int d){return Integer.parseInt(getString(k,String.valueOf(d)));}
        }""",
    "android.os.Build": "public class Build {public static class VERSION {public static int SDK_INT=35;}}",
    "android.os.SystemClock": "public class SystemClock {public static long elapsedRealtime(){return System.nanoTime()/1000000;}}",
    "android.os.Looper": "public class Looper {public static Looper myLooper(){return null;} public static Looper getMainLooper(){return null;}}",
    "android.os.Binder": "public class Binder {public static int getCallingUid(){return 123;}}",
    "android.os.Process": "public class Process {public static int myUid(){return 123;}}",
    "android.content.pm.ProviderInfo": """
        public class ProviderInfo {public String packageName="com.asterion.nexus"; public boolean exported=true;}""",
    "android.content.pm.Signature": """
        public class Signature {public byte[] toByteArray(){return new byte[]{1,2,3};}}""",
    "android.content.pm.SigningInfo": """
        public class SigningInfo {public Signature[] getApkContentsSigners(){return new Signature[]{new Signature()};}}""",
    "android.content.pm.PackageInfo": """
        public class PackageInfo {
            public SigningInfo signingInfo=new SigningInfo(); public Signature[] signatures;
            public String versionName="fixture"; public long lastUpdateTime=99;
            public long getLongVersionCode(){return 7;}
        }""",
    "android.content.pm.PackageManager": """
        public class PackageManager {
            public static final int GET_SIGNING_CERTIFICATES=1,GET_SIGNATURES=2;
            public final PackageInfo installed=new PackageInfo();
            public PackageInfo getPackageInfo(String p,int flags){return installed;}
            public ProviderInfo resolveContentProvider(String name,int flags){
                if(!"com.asterion.nexus.asterion.bridge".equals(name))throw new AssertionError(name);
                return new ProviderInfo();
            }
        }""",
    "android.content.SharedPreferences": """
        public class SharedPreferences {
            private final java.util.Map<String,Object> data=new java.util.concurrent.ConcurrentHashMap<>();
            public String getString(String k,String d){return (String)data.getOrDefault(k,d);}
            public long getLong(String k,long d){return (long)data.getOrDefault(k,d);}
            public SharedPreferences edit(){return this;}
            public SharedPreferences putString(String k,String v){data.put(k,v);return this;}
            public SharedPreferences putLong(String k,long v){data.put(k,v);return this;}
            public boolean commit(){return true;}
        }""",
    "android.content.ContentResolver": """
        public interface ContentResolver {
            android.os.Bundle call(android.net.Uri uri,String method,String arg,android.os.Bundle extras);
        }""",
    "android.content.Context": """
        public class Context {
            public static final int MODE_PRIVATE=0;
            private final SharedPreferences preferences=new SharedPreferences();
            private final android.content.pm.PackageManager pm=new android.content.pm.PackageManager();
            public ContentResolver resolver;
            public ContentResolver getContentResolver(){return resolver;}
            public String getPackageName(){return "com.asterion.control";}
            public android.content.pm.PackageManager getPackageManager(){return pm;}
            public SharedPreferences getSharedPreferences(String name,int mode){return preferences;}
        }""",
    "android.database.Cursor": "public interface Cursor {}",
    "android.content.ContentValues": "public class ContentValues {}",
    "android.content.ContentProvider": """
        import android.net.Uri;
        public abstract class ContentProvider {
            public Context context;
            public Context getContext(){return context;}
            public abstract boolean onCreate();
            public abstract android.os.Bundle call(String method,String arg,android.os.Bundle extras);
            public abstract android.database.Cursor query(Uri u,String[] p,String s,String[] a,String sort);
            public abstract String getType(Uri u);
            public abstract Uri insert(Uri u,ContentValues v);
            public abstract int delete(Uri u,String s,String[] a);
            public abstract int update(Uri u,ContentValues v,String s,String[] a);
        }""",
    "com.asterion.control.Host": """
        import android.content.Context;
        class AppCatalog {
            static java.util.Map<String,String> launchable(Context c){return java.util.Map.of("com.asterion.nexus","Nexus");}
        }
        class AgentService extends Context {boolean authenticatedSessionActive(String s){return false;}}
        class ControlSecurityPolicy {static boolean canTool(Context c,String name){return false;}}
        class MainActivity {static MainActivity foregroundActivity(){return null;}}
        class OnDeviceLlm {static org.json.JSONObject status(Context c){throw new UnsupportedOperationException();}}""",
}


def test_control_partner_scope(tmp_path):
    jar = os.environ.get("CONTROL_JSON_JAR")
    compiler, runtime = shutil.which("javac"), shutil.which("java")
    if not compiler or not runtime or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR required")
    sources = []
    for path, body in DOUBLES.items():
        package, _, name = path.rpartition(".")
        stub = tmp_path / (name + ".java")
        stub.write_text(f"package {package};\n{body}\n", encoding="utf-8")
        sources.append(stub)
    sources.extend(JAVA / (name + ".java") for name in (
        "AppBridge", "AppIntentFastPath", "PartnerDispatchPolicy", "AssistantCapabilities",
        "AssistantStructured", "BrowserDownloadProvider", "BrowserDownloadContract",
        "BrowserNavigationPolicy", "TorAddressPolicy", "TorRoutePolicy",
        "AssistantPartnerEvidence", "AssistantActionRecord",
    ))
    sources.append(TEST / "PartnerAuthorityTest.java")
    subprocess.run([compiler, "-source", "17", "-target", "17", "-encoding", "UTF-8", "-d", tmp_path,
                    "-cp", jar, *sources], check=True, timeout=60)
    result = subprocess.run([runtime, "-cp", os.pathsep.join([str(tmp_path), jar]),
                             "com.asterion.control.PartnerAuthorityTest"],
                            check=True, text=True, stdout=subprocess.PIPE, timeout=30)
    assert "Partner authority checks passed" in result.stdout
    print(result.stdout.strip())
