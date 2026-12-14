"""Actual scoped Control client with Android transport/clock/keystore-boundary doubles.

No Nexus installation, provider, Android build, native package or device is used.
"""
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
DOUBLES = {
    "android/system/OsConstants.java": """package android.system;public class OsConstants{
public static final int O_RDONLY=1,O_DIRECTORY=2,O_CLOEXEC=4,O_NOFOLLOW=8,SEEK_SET=0;}""",
    "android/system/Os.java": """package android.system;public class Os{
public static int syncs;public static boolean failSync;
public static java.io.FileDescriptor open(String path,int flags,int mode)throws Exception{
if((flags&14)!=14)throw new AssertionError("Directory sync must reject symlinks");return new java.io.FileDescriptor();}
public static long lseek(java.io.FileDescriptor fd,long off,int whence)throws Exception{return android.os.ParcelFileDescriptor.seek(fd,off);}
 public static void fsync(java.io.FileDescriptor fd)throws Exception{if(failSync)throw new java.io.IOException("Directory durability unavailable");syncs++;}
public static void close(java.io.FileDescriptor fd){}}""",
    "android/os/SystemClock.java": """package android.os;
public class SystemClock {public static long now=100;public static long elapsedRealtime(){return now;}}""",
    "android/os/CancellationSignal.java": """package android.os;
public class CancellationSignal {private boolean cancelled;private OnCancelListener listener;public interface OnCancelListener{void onCancel();}public synchronized void setOnCancelListener(OnCancelListener next){listener=next;if(cancelled&&next!=null)next.onCancel();}public synchronized void cancel(){cancelled=true;if(listener!=null)listener.onCancel();}
public void throwIfCanceled(){if(cancelled)throw new java.util.concurrent.CancellationException();}
public boolean isCanceled(){return cancelled;}}""",
    "android/os/Bundle.java": """package android.os;
public class Bundle extends java.util.HashMap<String,Object>{
public void putString(String k,String v){put(k,v);}public String getString(String k){return (String)get(k);}
public String getString(String k,String fallback){Object v=get(k);return v==null?fallback:(String)v;}
public void putBoolean(String k,boolean v){put(k,v);}public boolean getBoolean(String k,boolean fallback){Object v=get(k);return v==null?fallback:(Boolean)v;}
public void putParcelable(String k,Object v){put(k,v);}}""",
    "android/net/Uri.java": """package android.net;
public final class Uri {private final java.net.URI value;private Uri(String value){this.value=java.net.URI.create(value);}
public static Uri parse(String value){return new Uri(value);}public String getScheme(){return value.getScheme();}
public String getAuthority(){return value.getAuthority();}public String getQuery(){return value.getQuery();}
public String getFragment(){return value.getFragment();}public java.util.List<String> getPathSegments(){
return java.util.Arrays.asList(value.getPath().substring(1).split("/"));}
public String toString(){return value.toString();}}""",
    "android/content/ComponentName.java": """package android.content;
public record ComponentName(String pkg,String name){}""",
    "android/content/Intent.java": """package android.content;
public class Intent {private final java.util.Map<String,Object> extras=new java.util.HashMap<>();
public Intent(String action){}public Intent setComponent(ComponentName c){return this;}
public Intent putExtra(String k,String v){extras.put(k,v);return this;}
public Intent putExtra(String k,long v){extras.put(k,v);return this;}
public String getStringExtra(String k){return (String)extras.get(k);}
public long getLongExtra(String k,long fallback){Object v=extras.get(k);return v==null?fallback:(Long)v;}}""",
    "android/content/pm/ProviderInfo.java": """package android.content.pm;
public class ProviderInfo{public boolean exported=true,grantUriPermissions=false;public String packageName="com.asterion.nexus";}""",
    "android/content/pm/ActivityInfo.java": """package android.content.pm;
public class ActivityInfo{public boolean exported=true;public String packageName="com.asterion.nexus";}""",
    "android/content/pm/PackageManager.java": """package android.content.pm;
public class PackageManager {public final ProviderInfo provider=new ProviderInfo();public final ActivityInfo activity=new ActivityInfo();
public ProviderInfo resolveContentProvider(String authority,int flags){if(!authority.equals("com.asterion.nexus.control-library"))throw new AssertionError();return provider;}
public ActivityInfo getActivityInfo(android.content.ComponentName name,int flags){return activity;}}""",
    "android/content/Context.java": """package android.content;
public class Context {
public final java.io.File root;public final ContentResolver resolver=new ContentResolver();
public final android.content.pm.PackageManager pm=new android.content.pm.PackageManager();
public Context(java.io.File root){this.root=root;root.mkdirs();}
public Context getApplicationContext(){return this;}public ContentResolver getContentResolver(){return resolver;}
public android.content.pm.PackageManager getPackageManager(){return pm;}
private java.io.File dir(String name){java.io.File f=new java.io.File(root,name);f.mkdirs();return f;}
public java.io.File getFilesDir(){return dir("files");}public java.io.File getNoBackupFilesDir(){return dir("nobackup");}
public java.io.File getCacheDir(){return dir("cache");}}""",
    "android/app/Activity.java": """package android.app;public class Activity{public static final int RESULT_OK=-1;}""",
    "android/os/ParcelFileDescriptor.java": """package android.os;
public class ParcelFileDescriptor implements AutoCloseable {
public static final int MODE_READ_ONLY=1;private final java.io.File file;private final java.io.FileInputStream input;
private static final java.util.Map<java.io.FileDescriptor,ParcelFileDescriptor> OPEN=new java.util.IdentityHashMap<>();
 private ParcelFileDescriptor(java.io.File f)throws Exception{file=f;input=new java.io.FileInputStream(f);OPEN.put(input.getFD(),this);}
 public java.io.FileDescriptor getFileDescriptor()throws Exception{return input.getFD();}
 public static ParcelFileDescriptor dup(java.io.FileDescriptor fd)throws Exception{return new ParcelFileDescriptor(OPEN.get(fd).file);}
 public static long seek(java.io.FileDescriptor fd,long off)throws Exception{OPEN.get(fd).input.getChannel().position(off);return off;}
public static ParcelFileDescriptor open(java.io.File f,int mode)throws Exception{if(mode!=MODE_READ_ONLY)throw new AssertionError();return new ParcelFileDescriptor(f);}
public long getStatSize(){return file.length();}public void close()throws java.io.IOException{input.close();}
public static class AutoCloseInputStream extends java.io.FilterInputStream{
private final ParcelFileDescriptor owner;public AutoCloseInputStream(ParcelFileDescriptor owner){super(owner.input);this.owner=owner;}
public void close()throws java.io.IOException{owner.close();}}}""",
    "android/content/ContentResolver.java": """package android.content;
public class ContentResolver {
public org.json.JSONObject inventory,receipt;public String failure;public java.io.File source;
public int lists,creates,receipts,closes,opens;public boolean failCreate;
public volatile boolean hold;public final java.util.concurrent.CountDownLatch entered=new java.util.concurrent.CountDownLatch(1);
public Runnable after=()->{};
public android.os.Bundle call(android.net.Uri uri,String method,String arg,android.os.Bundle input)throws java.io.IOException{
if(!uri.toString().equals("content://com.asterion.nexus.control-library")||arg!=null)throw new AssertionError();
if(!input.containsKey("scope"))throw new AssertionError();
if(hold){entered.countDown();while(hold){try{Thread.sleep(10);}catch(InterruptedException ignored){}}}
org.json.JSONObject result=null;
if(method.endsWith(".list")){lists++;result=inventory;}
else if(method.endsWith(".create")){creates++;if(failCreate)throw new java.io.IOException("uncertain");result=receipt;}
else if(method.endsWith(".receipt")){receipts++;result=receipt;}
else if(method.endsWith(".close"))closes++;else throw new AssertionError(method);
after.run();android.os.Bundle reply=new android.os.Bundle();reply.putBoolean("ok",failure==null);
if(failure!=null)reply.putString("reason",failure);else if(result!=null)reply.putString("result_json",result.toString());
return reply;}
public android.os.ParcelFileDescriptor openFileDescriptor(android.net.Uri uri,String mode,android.os.CancellationSignal stop)throws Exception{
opens++;stop.throwIfCanceled();if(!mode.equals("r"))throw new AssertionError();return android.os.ParcelFileDescriptor.open(source,1);}}""",
    "android/util/AtomicFile.java": """package android.util;
public class AtomicFile {private final java.io.File file;public AtomicFile(java.io.File file){this.file=file;}
public java.io.File getBaseFile(){return file;}public java.io.FileOutputStream startWrite()throws Exception{return new java.io.FileOutputStream(file);}
public void finishWrite(java.io.FileOutputStream stream)throws Exception{stream.close();}
public void failWrite(java.io.FileOutputStream stream)throws Exception{stream.close();}
public java.io.FileInputStream openRead()throws Exception{return new java.io.FileInputStream(file);}}""",
    "com/asterion/control/AppBridge.java": """package com.asterion.control;
final class AppBridge {static String approval="owner-approved-nexus-build";
static String approvedExternalIdentity(android.content.Context c,String p){
if(approval==null)throw new SecurityException();return approval;}}""",
}


def run_client_checks(directory):
    root = Path(directory)
    jar = os.environ.get("CONTROL_JSON_JAR")
    if not jar:
        raise RuntimeError("Set CONTROL_JSON_JAR to an org.json host dependency")
    sources = []
    for path, code in DOUBLES.items():
        target = root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(code, encoding="utf-8")
        sources.append(str(target))
    sources += [
        str(ROOT / "android/app/src/main/java/com/asterion/control/NexusLibraryProtocol.java"),
        str(ROOT / "android/app/src/main/java/com/asterion/control/NexusLibraryClient.java"),
        str(ROOT / "android/app/src/main/java/com/asterion/control/NexusVerifiedStream.java"),
        str(ROOT / "android/app/src/main/java/com/asterion/control/PartnerDispatchPolicy.java"),
        str(ROOT / "tests/native_control/NexusLibraryClientTest.java"),
    ]
    subprocess.run(["java", "-m", "jdk.compiler/com.sun.tools.javac.Main", "-encoding", "UTF-8",
                    "-cp", jar, "-d", str(root), *sources], check=True)
    subprocess.run(["java", "-cp", str(root) + os.pathsep + jar,
                    "com.asterion.control.NexusLibraryClientTest", str(root / "app")], check=True)


def test_scoped_nexus_client(tmp_path):
    run_client_checks(tmp_path)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="control-nexus-client-") as directory:
        run_client_checks(directory)
