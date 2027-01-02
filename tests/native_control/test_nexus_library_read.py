"""Control's owner-scoped Nexus read and preview checks, with only host fixtures.

The Android provider, grant UI, FD proxy and native drawing boundary are
inert doubles. The production consent, inventory, byte verifier and picker run.
"""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

from test_elysium_character import DOUBLES, SRC

BOUNDARY = {
    "android/os/Looper.java": """package android.os;
public final class Looper {
    private static volatile Thread mainThread;
    private static final Looper main=new Looper();
    public static void prepareMainLooper(){mainThread=Thread.currentThread();}
    public static Looper myLooper(){return Thread.currentThread()==mainThread?main:null;}
    public static Looper getMainLooper(){return main;}
}""",
    "android/os/Handler.java": """package android.os;
public final class Handler {
    public final java.util.ArrayDeque<Runnable> posted=new java.util.ArrayDeque<>();
    private final java.util.Map<Long,Runnable> timer=new java.util.HashMap<>();
    public boolean post(Runnable r){posted.add(r);return true;}
    public boolean postDelayed(Runnable r,long ms){timer.put(ms,r);return true;}
    public void removeCallbacks(Runnable r){timer.values().removeIf(t->t==r);}
    public void fire(long ms){Runnable r=timer.remove(ms);if(r==null)throw new AssertionError();r.run();}
}""",
    "android/os/Bundle.java": """package android.os;
public class Bundle extends java.util.HashMap<String,Object>{
    public void putString(String k,String value){put(k,value);}
    public String getString(String k,String fallback){return get(k) instanceof String s?s:fallback;}
    public boolean getBoolean(String k,boolean fallback){return get(k) instanceof Boolean b?b:fallback;}
}""",
    "android/os/SystemClock.java": """package android.os;
public class SystemClock{
    public static volatile long shift;
    public static long elapsedRealtime(){return System.nanoTime()/1000000+shift;}
}""",
    "android/os/CancellationSignal.java": """package android.os;
public class CancellationSignal{
    private volatile boolean cancelled;
    private Runnable listener;
    public void setOnCancelListener(Runnable next){listener=next;}
    public void cancel(){cancelled=true;if(listener!=null)listener.run();}
    public boolean isCanceled(){return cancelled;}
    public void throwIfCanceled(){if(cancelled)throw new java.util.concurrent.CancellationException();}
}""",
    "android/os/ParcelFileDescriptor.java": """package android.os;
import java.io.*;
public final class ParcelFileDescriptor implements AutoCloseable{
    private static final java.util.Map<FileDescriptor,Data> open=new java.util.concurrent.ConcurrentHashMap<>();
    private static final class Data {
        final byte[] bytes;final Runnable after;final FileInputStream stage;
        Data(byte[] bytes,Runnable after){this.bytes=bytes;this.after=after;stage=null;}
        Data(FileInputStream stage){this.stage=stage;this.bytes=null;this.after=()->{};}
        int at,refs;
    }
    private final FileDescriptor fd=new FileDescriptor();
    private final Data data;
    private static volatile Data presented;
    public ParcelFileDescriptor(byte[] bytes,Runnable after){this(new Data(bytes,after));}
    private ParcelFileDescriptor(Data data){this.data=data;data.refs++;open.put(fd,data);}
    public static final int MODE_READ_ONLY=1;
    public static ParcelFileDescriptor open(File file,int mode)throws IOException{
        if(mode!=MODE_READ_ONLY)throw new AssertionError();return new ParcelFileDescriptor(new Data(new FileInputStream(file)));
    }
    public long getStatSize(){try{return data.stage!=null?data.stage.getChannel().size():data.bytes.length;}catch(IOException e){return -1;}}
    public int getFd(){presented=data;return 9;}
    public static int presentedFirstByte()throws IOException{
        Data value=presented;if(value==null)throw new AssertionError();
        if(value.stage==null)return value.bytes[0]&255;
        long at=value.stage.getChannel().position();value.stage.getChannel().position(0);
        int result=value.stage.read();value.stage.getChannel().position(at);return result;
    }
    public FileDescriptor getFileDescriptor(){return fd;}
    public static ParcelFileDescriptor dup(FileDescriptor fd){return new ParcelFileDescriptor(open.get(fd));}
    public static void seek(FileDescriptor fd,long off){Data data=open.get(fd);data.at=(int)off;
        if(data.stage!=null)try{data.stage.getChannel().position(off);}catch(IOException e){throw new AssertionError(e);}}
    public void close()throws IOException{if(open.remove(fd)!=null&&--data.refs==0&&data.stage!=null)data.stage.close();}
    public static class AutoCloseInputStream extends InputStream{
        private final ParcelFileDescriptor f;
        public AutoCloseInputStream(ParcelFileDescriptor file){f=file;}
        public int read(byte[] b,int at,int limit)throws IOException{
            if(f.data.stage!=null)return f.data.stage.read(b,at,limit);
            int n=Math.min(limit,f.data.bytes.length-f.data.at);
            if(n<=0)return -1;
            java.lang.System.arraycopy(f.data.bytes,f.data.at,b,at,n);f.data.at+=n;
            if(f.data.at==f.data.bytes.length)f.data.after.run();
            return n;
        }
        public int read()throws IOException{byte[] one=new byte[1];return read(one,0,1)<0?-1:one[0]&255;}
        public void close()throws IOException{f.close();}
    }
}""",
    "android/system/Os.java": """package android.system;
public class Os{public static void lseek(java.io.FileDescriptor fd,long off,int whence){
    if(whence!=0||off!=0)throw new AssertionError();
    android.os.ParcelFileDescriptor.seek(fd,off);
}
}""",
    "android/system/OsConstants.java": "package android.system;public class OsConstants{public static final int SEEK_SET=0;}",
    "android/net/Uri.java": """package android.net;
public record Uri(String value){
    public static Uri parse(String value){return new Uri(value);}
    public String getAuthority(){return java.net.URI.create(value).getAuthority();}
    public String getScheme(){return java.net.URI.create(value).getScheme();}
}""",
    "android/content/ComponentName.java": """package android.content;
public record ComponentName(String pkg,String name){}""",
    "android/content/Context.java": """package android.content;
import android.content.pm.PackageManager;
public class Context {
    public final ContentResolver resolver=new ContentResolver();
    public final PackageManager pm=new PackageManager();
    public Context getApplicationContext(){return this;}
    public ContentResolver getContentResolver(){return resolver;}
    public PackageManager getPackageManager(){return pm;}
    public java.io.File getCacheDir(){return new java.io.File(System.getProperty("java.io.tmpdir"));}
}""",
    "android/content/pm/ActivityInfo.java": """package android.content.pm;
public class ActivityInfo {public boolean exported=true;public String packageName="com.asterion.nexus";}""",
    "android/content/pm/ProviderInfo.java": """package android.content.pm;
public class ProviderInfo{public boolean exported=true,grantUriPermissions=false;public String packageName="com.asterion.nexus";}""",
    "android/content/pm/PackageManager.java": """package android.content.pm;
public class PackageManager{
    public static final int PERMISSION_GRANTED=0;
    public final ActivityInfo activity=new ActivityInfo();public final ProviderInfo provider=new ProviderInfo();
    public ProviderInfo resolveContentProvider(String authority,int flags){
        if(!"com.asterion.nexus.control-library".equals(authority))throw new AssertionError(authority);return provider;
    }
    public ActivityInfo getActivityInfo(android.content.ComponentName name,int flags){
        if(!name.pkg().equals("com.asterion.nexus")||!name.name().equals("com.asterion.nexus.NexusControlLibraryConsentActivity"))
            throw new AssertionError(name);return activity;
    }
}""",
    "android/content/ContentResolver.java": """package android.content;
import android.net.Uri;
import android.os.*;
public class ContentResolver {
    public static final String SCHEME_CONTENT="content";
    public org.json.JSONObject receipt;
    public volatile String refusal;
    public volatile int lists,opens,closes;
    public String scope,expectedUri;
    public byte[] content;
    public Runnable readFinished=()->{},afterList=()->{};
    public Bundle call(Uri authority,String action,String arg,Bundle extras){
        if(!authority.value().equals("content://com.asterion.nexus.control-library")||arg!=null||
            extras.size()!=1||!scope.equals(extras.get("scope")))throw new AssertionError("Wrong bound request");
        Bundle result=new Bundle();
        if(action.equals("asterion.control.library.v1.close")){closes++;result.put("ok",true);return result;}
        if(!action.equals("asterion.control.library.v1.list"))throw new AssertionError(action);
        lists++;
        if(refusal!=null){result.put("ok",false);result.put("reason",refusal);}
        else{result.put("ok",true);result.put("result_json",receipt.toString());}
        afterList.run();return result;
    }
    public ParcelFileDescriptor openFileDescriptor(Uri address,String mode,CancellationSignal stop)throws java.io.IOException{
        if(!"r".equals(mode)||!expectedUri.equals(address.value()))throw new AssertionError("Not exact owner selection");
        stop.throwIfCanceled();
        if(refusal!=null)throw new java.io.IOException("Unavailable");
        opens++;
        return new ParcelFileDescriptor(content,readFinished);
    }
}""",
    "com/asterion/control/AppBridge.java": """package com.asterion.control;
public class AppBridge{
    static volatile String version="verified owner fixture";
    static String approvedExternalIdentity(android.content.Context c,String pkg){
        if(!pkg.equals("com.asterion.nexus")||version.isEmpty())throw new SecurityException();
        return version;
    }
}""",
}

@pytest.fixture(scope="module")
def scenario(tmp_path_factory):
    home = os.environ.get("ASTERION_JAVA_HOME", os.environ.get("JAVA_HOME", ""))
    javac = str(Path(home) / "bin/javac") if home else shutil.which("javac")
    java = str(Path(home) / "bin/java") if home else shutil.which("java")
    jar = os.environ.get("ASTERION_JSON_JAR", os.environ.get("CONTROL_JSON_JAR", ""))
    if not all(p and Path(p).is_file() for p in (javac, java, jar)):
        pytest.skip("Set ASTERION_JAVA_HOME and ASTERION_JSON_JAR for scoped Nexus host replay")

    temp = tmp_path_factory.mktemp("nexus-read")
    doubles = {**DOUBLES, **BOUNDARY}
    # New room presentation borrows the same already-admitted picker pixels.
    # Its unrelated panel rendering is not part of this host read fixture.
    doubles["com/asterion/control/ElysiumRoomPanel.java"] = """package com.asterion.control;
final class ElysiumRoomPanel {
    record Resident(ElysiumCharacter.Selected selected,android.graphics.Bitmap pixels){}
}"""
    doubles["android/graphics/Bitmap.java"] = doubles["android/graphics/Bitmap.java"].replace(
        "public boolean recycled;", "public boolean recycled; public boolean isRecycled(){return recycled;}"
    )
    doubles["android/app/Activity.java"] = doubles["android/app/Activity.java"].replace(
        "class Activity {", "class Activity extends android.content.Context {"
    ).replace("    public final ContentResolver resolver=new ContentResolver();", "")
    doubles["android/content/Intent.java"] = doubles["android/content/Intent.java"].replace(
        "    public Intent(String action)", """    public final android.os.Bundle extras=new android.os.Bundle();
    public ComponentName component;
    public Intent setComponent(ComponentName value){component=value;return this;}
    public android.os.Bundle getExtras(){return extras;}
    public Intent putExtra(String name,String value){extras.put(name,value);return this;}
    public Intent putExtra(String name,long value){extras.put(name,value);return this;}
    public String getStringExtra(String name){return extras.get(name) instanceof String s?s:null;}
    public long getLongExtra(String name,long fallback){return extras.get(name) instanceof Long l?l:fallback;}
    public Intent(String action)"""
    )
    files=[]
    for relative,text in doubles.items():
        path=temp / relative
        path.parent.mkdir(parents=True,exist_ok=True)
        path.write_text(text,encoding="utf-8")
        files.append(path)
    # Observe the actual Java display state machine, replacing only the JNI
    # boundary. This is not a native K01 or Android proxy FD qualification.
    state=(SRC/"ElysiumCharacter.java").read_text(encoding="utf-8")
    index=state.index("    static Frame project(")
    projected=temp/"ElysiumCharacter.java"
    projected.write_text(state[:index]+"""    static Frame project(int fd,Request request){return NexusLibraryReadHost.project(fd,request);}
    static void cancel(long token){}
}
""",encoding="utf-8")
    files.append(projected)
    files.extend(SRC / f"{name}.java" for name in (
        "ElysiumCharacterPicker", "ElysiumFloatingCharacter", "NexusLibraryClient", "NexusLibraryProtocol", "NexusVerifiedStream", "PartnerDispatchPolicy",
    ))
    files.append(Path(__file__).with_name("NexusLibraryReadHost.java"))
    subprocess.run([javac,"--release","17","-encoding","UTF-8","-cp",jar,"-d",temp,*files],check=True,timeout=45)
    return [java,"-cp",os.pathsep.join((str(temp),jar)),"com.asterion.control.NexusLibraryReadHost"]

@pytest.mark.parametrize("case",[
    "exact", "original", "missing-owner-approval", "provider-changed", "wrong-contract",
    "cancelled", "expired", "extra-data", "modified-bytes", "mutated-after-verification", "truncated-file",
    "other-revision", "out-of-scope", "revoked-before-project", "revoked-after-project",
    "late-revocation", "idle-revocation", "app-replaced", "background", "rotation",
    "float-linked", "float-contextual", "float-revoke", "float-timeout", "float-lock", "float-dismiss",
])
def test_owner_scoped_nexus_read(scenario,case):
    subprocess.run([*scenario,case],check=True,timeout=7)
