"""Production scoped Nexus client against controlled provider/Android host fixture."""
import os
from pathlib import Path
import subprocess
from test_nexus_library_read import BOUNDARY
from test_elysium_character import DOUBLES, SRC

def test_scope_and_single_create(tmp_path):
    home=Path(os.environ["ASTERION_JAVA_HOME"])
    jar=os.environ["ASTERION_JSON_JAR"]
    doubles={k:v for k,v in BOUNDARY.items() if "Handler" not in k}
    doubles["android/system/Os.java"]=doubles["android/system/Os.java"].replace("whence!=0||off!=0","whence!=0||off<0")
    doubles["android/os/Bundle.java"]=doubles["android/os/Bundle.java"].replace("public void putString","public String getString(String k){return getString(k,null);} public long getLong(String k){return ((Number)get(k)).longValue();} public void putParcelable(String k,Object v){put(k,v);} public void putString")
    doubles["android/content/Context.java"]=doubles["android/content/Context.java"].replace("public java.io.File getCacheDir()", "public java.io.File getFilesDir(){return getCacheDir();} public java.io.File getCacheDir()")
    doubles["android/content/Context.java"]=doubles["android/content/Context.java"].replace("public final ContentResolver resolver", "public static final int MODE_PRIVATE=0; private final java.util.Map<String,SharedPreferences> prefs=new java.util.HashMap<>(); public SharedPreferences getSharedPreferences(String name,int mode){return prefs.computeIfAbsent(name,k->new SharedPreferences());} public final ContentResolver resolver")
    doubles["android/content/SharedPreferences.java"]="""package android.content;
public class SharedPreferences {
    private final java.util.Map<String,Object> values=new java.util.HashMap<>();
    public java.util.Map<String,?> getAll(){return new java.util.HashMap<>(values);} public String getString(String k,String d){return values.get(k) instanceof String s?s:d;}
    public Editor edit(){return new Editor();}
    public class Editor {private final java.util.Map<String,Object> changes=new java.util.HashMap<>();
        public Editor putString(String k,String v){changes.put(k,v);return this;}
        public Editor remove(String k){changes.put(k,null);return this;}
        public boolean commit(){changes.forEach((k,v)->{if(v==null)values.remove(k);else values.put(k,v);});return true;}
    }
}"""
    doubles["android/content/Intent.java"]=DOUBLES["android/content/Intent.java"].replace("    public Intent(String action)", """    public static final int FLAG_GRANT_WRITE_URI_PERMISSION=2; public final android.os.Bundle extras=new android.os.Bundle();
    public ComponentName component;
    public Intent setComponent(ComponentName value){component=value;return this;}
    public android.os.Bundle getExtras(){return extras;}
    public Intent putExtra(String name,String value){extras.put(name,value);return this;}
    public Intent putExtra(String name,long value){extras.put(name,value);return this;}
    public Intent(String action)""")
    doubles["android/content/ContentResolver.java"]=doubles["android/content/ContentResolver.java"].replace("public org.json.JSONObject receipt;", "public org.json.JSONObject receipt,writeReceipt; public String writeRequest; public int creates,receipts; public boolean receiptOffline;").replace("extras.size()!=1||","").replace('if(action.equals("asterion.control.library.v1.close"))', '''if(action.equals("asterion.control.library.v1.create")||action.equals("asterion.control.library.v1.receipt")){
        if(!writeRequest.equals(extras.get("request_json")))throw new AssertionError("wrong write request");
        if(action.endsWith("create")){creates++; if(!(extras.get("source") instanceof ParcelFileDescriptor))throw new AssertionError("source missing"); return null;}
        receipts++; if(receiptOffline){result.put("ok",false);result.put("reason","UNAVAILABLE");return result;} result.put("ok",true);result.put("result_json",writeReceipt.toString());return result;
        }
        if(extras.size()!=1)throw new AssertionError("scope widened");
        if(action.equals("asterion.control.library.v1.close"))''')
    doubles["com/asterion/control/ControlNativeCognition.java"]="package com.asterion.control; final class ControlNativeCognition { interface Kernel { org.json.JSONObject call(org.json.JSONObject q) throws Exception; } }"
    doubles["com/asterion/control/ControlCognitiveTasks.java"]="package com.asterion.control; final class ControlCognitiveTasks {static String requestSha256(org.json.JSONObject q)throws Exception{return NexusSpecialistDelivery.digest(q);}}"
    files=[]
    for rel,source in doubles.items():
        p=tmp_path/rel;p.parent.mkdir(parents=True,exist_ok=True);p.write_text(source);files.append(p)
    files.extend(SRC/f"{name}.java" for name in ("NexusLibraryProtocol","NexusVerifiedStream","NexusOperationalLibraryProtocol","NexusOperationalLibraryClient","NexusOperationalAcquisition","NexusNativeKnowledgeSession","NexusKnowledgePredicate","ProjectSourceText","NexusSpecialistDelivery","NexusSpecialistProjectExport","FolderBundle","PartnerDispatchPolicy"))
    files.extend(Path(__file__).with_name(name+".java") for name in ("NexusOperationalProtocolHost","NexusOperationalClientHost","NexusSpecialistProjectExportHost"))
    subprocess.run([home/"bin/javac","--release","17","-cp",jar,"-d",tmp_path,*files],check=True)
    kernel=os.environ.get("CONTROL_KERNEL")
    props=["-Dcontrol.kernel="+kernel] if kernel else []
    subprocess.run([home/"bin/java",*props,"-cp",os.pathsep.join((str(tmp_path),jar)),"com.asterion.control.NexusOperationalClientHost"],check=True,timeout=100)
