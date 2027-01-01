"""Run actual Elysium preference client against an explicitly controlled
provider/Android boundary, never claiming the paired app was installed."""
import os
from pathlib import Path
import subprocess
from test_nexus_library_read import BOUNDARY
from test_elysium_character import SRC


def test_preference_client_all_operations(tmp_path):
    home = Path(os.environ["ASTERION_JAVA_HOME"])
    jar = os.environ["ASTERION_JSON_JAR"]
    names = ("android/content/pm/ProviderInfo.java", "android/content/pm/PackageManager.java", "android/content/pm/ActivityInfo.java", "android/content/ComponentName.java", "android/net/Uri.java", "android/os/CancellationSignal.java", "android/os/Bundle.java")
    doubles = {name: BOUNDARY[name] for name in names}
    doubles["android/os/Bundle.java"] = doubles["android/os/Bundle.java"].replace("public void putString", "public String getString(String k){return getString(k,null);} public void putString")
    doubles["android/content/SharedPreferences.java"] = """package android.content;
public class SharedPreferences {
    private final java.util.Map<String,Object> values=new java.util.HashMap<>();
    public String getString(String k,String d){return values.get(k) instanceof String s?s:d;}
    public int getInt(String k,int d){return values.get(k) instanceof Integer i?i:d;}
    public java.util.Map<String,?> getAll(){return new java.util.HashMap<>(values);}
    public Editor edit(){return new Editor();}
    public class Editor {private final java.util.Map<String,Object> changed=new java.util.HashMap<>();
        public Editor putString(String k,String v){changed.put(k,v);return this;}
        public Editor putInt(String k,int v){changed.put(k,v);return this;}
        public Editor remove(String k){changed.put(k,null);return this;}
        public boolean commit(){changed.forEach((k,v)->{if(v==null)values.remove(k);else values.put(k,v);});return true;}
    }
}"""
    doubles["android/content/Context.java"] = """package android.content;
public class Context {
    public static final int MODE_PRIVATE=0;
    public final ContentResolver resolver=new ContentResolver();
    public final android.content.pm.PackageManager pm=new android.content.pm.PackageManager();
    private final SharedPreferences prefs=new SharedPreferences();
    public Context getApplicationContext(){return this;}
    public ContentResolver getContentResolver(){return resolver;}
    public android.content.pm.PackageManager getPackageManager(){return pm;}
    public SharedPreferences getSharedPreferences(String name,int mode){return prefs;}
}"""
    doubles["android/content/ContentResolver.java"] = """package android.content;
import android.net.Uri;import android.os.*;import org.json.*;import com.asterion.control.NexusPreferenceClientHost;
public class ContentResolver {
    public final java.util.Set<String> seen=java.util.concurrent.ConcurrentHashMap.newKeySet();
    public volatile boolean sizeProbe; public volatile int sizeRequests;
    public Bundle call(Uri authority,String action,String arg,Bundle extras){
        if(!authority.value().equals("content://com.asterion.nexus.control-library")||arg!=null)throw new AssertionError("Wrong exact provider");
        try{String name=action.substring(action.lastIndexOf('.')+1);seen.add(name);
            JSONObject row=name.equals("capabilities")?new JSONObject():new JSONObject(extras.getString("request_json"));
            // Deliberately return current authority; caller must reject any stale pin.
            Bundle out=new Bundle();
            if(sizeProbe&&name.equals("snapshot")){sizeRequests++;if(row.getLong("expectedRevision")!=7L||row.getInt("offset")!=19)throw new AssertionError("Changed page fence");
                if(row.optInt("limit",10)>2){out.put("ok",false);out.putString("reason","PAGE_TOO_LARGE");return out;}}out.put("ok",true);out.putString("result_json",NexusPreferenceClientHost.fixture(name,row).toString());return out;
        }catch(Exception e){throw new AssertionError(e);}
    }
}"""
    doubles["com/asterion/control/AppBridge.java"] = """package com.asterion.control;
import android.content.Context;import org.json.*;
final class AppBridge {
    static volatile String version="a".repeat(64);static boolean deferNext;static JSONObject attempted;static int submissions;
    static java.util.Map<String,JSONObject> settled=new java.util.HashMap<>();
    static JSONObject resumeReviewedPreference(Context c,JSONObject proposal,String pin)throws Exception{
        if(!pin.equals(version))throw new SecurityException("Peer changed");submissions++;
        if(deferNext){deferNext=false;attempted=new JSONObject(proposal.toString());return new JSONObject().put("ok",false).put("status","outcome_unknown");}
        if(attempted!=null){if(!attempted.toString().equals(proposal.toString()))throw new AssertionError("Exact originally approved payload changed on retry");attempted=null;}
        return invokePinned(c,proposal);
    }
    static String approvedExternalIdentity(Context c,String pkg){return version;}
    static JSONObject invokePinned(Context c,JSONObject proposal)throws Exception{
        String id=proposal.getString("request_id"),action=proposal.getString("action");
        NexusPreferenceWire.requireMutation(action,proposal.getJSONObject("payload"));
        JSONObject body=new JSONObject().put("revision",8L);
        JSONObject result=new JSONObject().put("package",NexusPreferenceWire.PACKAGE).put("request_id",id).put("action",action).put("ok",true).put("status","completed").put("preference_receipt",body).put("result_sha256",NexusLibraryProtocol.hash(body.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8)));
        JSONObject receipt=new JSONObject().put("request_id",id).put("ok",true).put("status","completed").put("result",result);settled.put(id,receipt);return receipt;
    }
    static boolean hasReviewedPreferenceJournal(Context c,String requestId){return settled.containsKey(requestId);}
    static boolean reviewedPreferenceJournalCurrent(Context c,String requestId){return settled.containsKey(requestId)&&"a".repeat(64).equals(version);}
    static JSONObject operation(Context c,String pkg,String requestId,boolean cancel){if(cancel||!settled.containsKey(requestId))throw new AssertionError("Unexpected status query");return settled.get(requestId);}
}"""
    doubles["com/asterion/control/NexusPreferenceOutboxKey.java"] = """package com.asterion.control;
final class NexusPreferenceOutboxKey { static javax.crypto.SecretKey key(boolean create){return new javax.crypto.spec.SecretKeySpec(new byte[32],"AES");} }"""
    doubles["com/asterion/control/AssistantCapabilities.java"] = "package com.asterion.control; final class AssistantCapabilities { static void validate(android.content.Context c,org.json.JSONObject p) throws Exception { p.put(\"expected_authority_revision\",\"a\".repeat(64)); }}"
    doubles["com/asterion/control/NexusSpecialistDelivery.java"] = "package com.asterion.control; final class NexusSpecialistDelivery { static String digest(org.json.JSONObject p) throws Exception { return NexusLibraryProtocol.hash(p.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8)); }}"
    doubles["com/asterion/control/ControlNativeCognition.java"] = "package com.asterion.control; final class ControlNativeCognition { interface Kernel { org.json.JSONObject call(org.json.JSONObject q) throws Exception; } }"
    files = []
    for name, body in doubles.items():
        p = tmp_path / name
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(body)
        files.append(p)
    files.extend(SRC / f"{name}.java" for name in ("NexusPreferenceClient", "NexusPreferenceWire", "NexusLibraryProtocol", "PartnerDispatchPolicy", "NexusPreferenceOutbox"))
    files.append(Path(__file__).with_name("NexusPreferenceClientHost.java"))
    subprocess.run([home/"bin/javac", "--release", "17", "-cp", jar, "-d", tmp_path, *files], check=True)
    subprocess.run([home/"bin/java", "-cp", os.pathsep.join((str(tmp_path), jar)), "com.asterion.control.NexusPreferenceClientHost"], check=True, timeout=100)
