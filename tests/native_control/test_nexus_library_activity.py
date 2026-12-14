"""Focused JVM lifecycle checks of the actual Control Nexus owner activity.

Only Android UI, package identity and Binder/file transports are doubled. The
production Activity, scoped Client, contract and dispatch policy are compiled
and executed together. This does not build Android or qualify a Nexus device.
"""
import os
from pathlib import Path
import subprocess
import tempfile

from test_nexus_library_client import DOUBLES as TRANSPORT_DOUBLES, ROOT

DOUBLES = dict(TRANSPORT_DOUBLES)
DOUBLES.update({
    "android/os/CancellationSignal.java": """package android.os;
public class CancellationSignal {private volatile boolean cancelled;private OnCancelListener listener;public interface OnCancelListener{void onCancel();}public synchronized void setOnCancelListener(OnCancelListener next){listener=next;if(cancelled&&next!=null)next.onCancel();}public synchronized void cancel(){cancelled=true;if(listener!=null)listener.onCancel();}
public void throwIfCanceled(){if(cancelled)throw new java.util.concurrent.CancellationException();}
public boolean isCanceled(){return cancelled;}}""",
    "android/content/Context.java": """package android.content;
public class Context {
public final java.io.File root;public final ContentResolver resolver;public final android.content.pm.PackageManager pm;
public Context(java.io.File root){this.root=root;root.mkdirs();resolver=new ContentResolver();pm=new android.content.pm.PackageManager();}
protected Context(Context application){root=application.root;resolver=application.resolver;pm=application.pm;}
public Context getApplicationContext(){return this;}public ContentResolver getContentResolver(){return resolver;}
public android.content.pm.PackageManager getPackageManager(){return pm;}
public android.content.res.Resources getResources(){return new android.content.res.Resources();}
private java.io.File dir(String name){java.io.File f=new java.io.File(root,name);f.mkdirs();return f;}
public java.io.File getFilesDir(){return dir("files");}public java.io.File getNoBackupFilesDir(){return dir("nobackup");}
public java.io.File getCacheDir(){return dir("cache");}}""",
    "android/content/Intent.java": """package android.content;
public class Intent {private final java.util.Map<String,Object> extras=new java.util.HashMap<>();
private String action;private android.net.Uri data;
public Intent(){}public Intent(String action){this.action=action;}public Intent(Context owner,Class<?> target){}
public String getAction(){return action;}public Intent setComponent(ComponentName c){return this;}
public Intent putExtra(String k,String v){extras.put(k,v);return this;}
public Intent putExtra(String k,long v){extras.put(k,v);return this;}
public Intent putExtra(String k,boolean v){extras.put(k,v);return this;}
public String getStringExtra(String k){return (String)extras.get(k);}
public long getLongExtra(String k,long fallback){Object v=extras.get(k);return v==null?fallback:(Long)v;}
public boolean getBooleanExtra(String k,boolean fallback){Object v=extras.get(k);return v==null?fallback:(Boolean)v;}
public boolean hasExtra(String k){return extras.containsKey(k);}public Intent setData(android.net.Uri value){data=value;return this;}
public android.net.Uri getData(){return data;}}""",
    "android/content/pm/PackageManager.java": """package android.content.pm;
public class PackageManager {public final ProviderInfo provider=new ProviderInfo();public final ActivityInfo activity=new ActivityInfo();
public ProviderInfo resolveContentProvider(String authority,int flags){if(!authority.equals("com.asterion.nexus.control-library"))throw new AssertionError();return provider;}
public ActivityInfo getActivityInfo(android.content.ComponentName name,int flags){return activity;}
public android.content.Intent getLaunchIntentForPackage(String name){return new android.content.Intent("launch:"+name);}}""",
    "android/app/Activity.java": """package android.app;
public class Activity extends android.content.Context {
public static final int RESULT_OK=-1,RESULT_CANCELED=0;public static android.content.Context application;
private final android.content.Context app;private final Thread owner=Thread.currentThread();
private final java.util.concurrent.ConcurrentLinkedQueue<Runnable> ui=new java.util.concurrent.ConcurrentLinkedQueue<>();
private final android.view.Window window=new android.view.Window(this);private android.content.Intent intent=new android.content.Intent();
public Object retained;public boolean changing,finishing;public android.view.View content;
public int resultCode=RESULT_CANCELED,resultWrites,consentStarts,consentCode,launches;public android.content.Intent result,consentIntent,launchIntent;
public Activity(){super(application);app=application;}public android.content.Context getApplicationContext(){return app;}
public void onCreate(android.os.Bundle saved){}public void onDestroy(){}public Object onRetainNonConfigurationInstance(){return null;}
public void onActivityResult(int requestCode,int resultCode,android.content.Intent data){}
public Object getLastNonConfigurationInstance(){return retained;}public android.content.Intent getIntent(){return intent;}
public void setIntent(android.content.Intent value){intent=value;}public android.view.Window getWindow(){return window;}
public void setContentView(android.view.View view){content=view;}public void setResult(int code){setResult(code,null);}
public void setResult(int code,android.content.Intent value){resultCode=code;result=value;if(code==RESULT_OK)resultWrites++;}
public void finish(){finishing=true;}public boolean isFinishing(){return finishing;}public boolean isChangingConfigurations(){return changing;}
public void startActivityForResult(android.content.Intent value,int code){consentStarts++;consentIntent=value;consentCode=code;}
public void startActivity(android.content.Intent value){launches++;launchIntent=value;}
public void runOnUiThread(Runnable action){if(Thread.currentThread()==owner)action.run();else ui.add(action);}
public int queuedUi(){return ui.size();}public int flushUi(){int count=0;Runnable next;while((next=ui.poll())!=null){next.run();count++;}return count;}}
""",
    "android/view/View.java": """package android.view;
public class View {public interface OnClickListener{void onClick(View view);}private OnClickListener listener;
public boolean obscured;private boolean enabled=true;public View(android.content.Context c){}
public void setFilterTouchesWhenObscured(boolean value){obscured=value;}public void setEnabled(boolean value){enabled=value;}
public boolean isEnabled(){return enabled;}public void setOnClickListener(OnClickListener value){listener=value;}
public boolean performClick(){if(!enabled||listener==null)return false;listener.onClick(this);return true;}
public void setPadding(int a,int b,int c,int d){}public void setBackgroundColor(int color){}}""",
    "android/view/ViewGroup.java": """package android.view;
public class ViewGroup extends View {public final java.util.List<View> children=new java.util.ArrayList<>();
public ViewGroup(android.content.Context c){super(c);}public void addView(View child){children.add(child);}
public void addView(View child,Object params){children.add(child);}}""",
    "android/view/Window.java": """package android.view;
public class Window{public int flags;private final View decor;public Window(android.content.Context c){decor=new View(c);}
public void addFlags(int value){flags|=value;}public View getDecorView(){return decor;}}""",
    "android/view/WindowManager.java": """package android.view;public interface WindowManager{
class LayoutParams{public static final int FLAG_SECURE=8192;}}""",
    "android/graphics/Color.java": """package android.graphics;public class Color{
public static int rgb(int r,int g,int b){return (r<<16)|(g<<8)|b;}}""",
    "android/content/res/Resources.java": """package android.content.res;public class Resources{
public android.util.DisplayMetrics getDisplayMetrics(){return new android.util.DisplayMetrics();}}""",
    "android/util/DisplayMetrics.java": """package android.util;public class DisplayMetrics{public float density=1;}""",
    "android/widget/TextView.java": """package android.widget;public class TextView extends android.view.View{
private CharSequence text="";public TextView(android.content.Context c){super(c);}public void setText(CharSequence value){text=value;}
public CharSequence getText(){return text;}public void setTextColor(int color){}public void setTextSize(int size){}}""",
    "android/widget/Button.java": """package android.widget;public class Button extends TextView{
public Button(android.content.Context c){super(c);}}""",
    "android/widget/LinearLayout.java": """package android.widget;public class LinearLayout extends android.view.ViewGroup{
public static final int VERTICAL=1;public LinearLayout(android.content.Context c){super(c);}public void setOrientation(int direction){}
public static class LayoutParams{public LayoutParams(int width,int height){}}}""",
    "android/widget/ScrollView.java": """package android.widget;public class ScrollView extends android.view.ViewGroup{
public ScrollView(android.content.Context c){super(c);}public void setFillViewport(boolean fill){}}""",
    "com/asterion/control/AppBridge.java": """package com.asterion.control;
final class AppBridge {static volatile String approval="owner-approved-nexus-build";
static volatile Runnable identityHook=()->{};static final java.util.concurrent.atomic.AtomicInteger identityChecks=new java.util.concurrent.atomic.AtomicInteger();
static String approvedExternalIdentity(android.content.Context c,String p){identityChecks.incrementAndGet();identityHook.run();
if(approval==null)throw new SecurityException();return approval;}}""",
})
DOUBLES["android/content/ContentResolver.java"] = TRANSPORT_DOUBLES[
    "android/content/ContentResolver.java"
].replace("public Runnable after=()->{};", "public Runnable after=()->{};public volatile Runnable beforeOpen=()->{};").replace(
    "opens++;stop.throwIfCanceled();if(!mode.equals(\"r\"))", "opens++;stop.throwIfCanceled();beforeOpen.run();if(!mode.equals(\"r\"))"
)


def run_activity_checks(directory):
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
        str(ROOT / "android/app/src/main/java/com/asterion/control/NexusLibraryActivity.java"),
        str(ROOT / "android/app/src/main/java/com/asterion/control/PartnerDispatchPolicy.java"),
        str(ROOT / "tests/native_control/NexusLibraryActivityTest.java"),
    ]
    subprocess.run(["java", "-m", "jdk.compiler/com.sun.tools.javac.Main", "-encoding", "UTF-8",
                    "-cp", jar, "-d", str(root), *sources], check=True, timeout=30)
    subprocess.run(["java", "-cp", str(root) + os.pathsep + jar,
                    "com.asterion.control.NexusLibraryActivityTest", str(root / "app")], check=True, timeout=35)


def test_scoped_nexus_activity_lifecycle(tmp_path):
    run_activity_checks(tmp_path)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="control-nexus-activity-") as directory:
        run_activity_checks(directory)
