"""Production Character binding, authority owner and view, with host Android doubles.

No device, APK, Android service or physical visual qualification is exercised.
Run directly with CONTROL_JSON_JAR pointing at the real org.json JAR.
"""
from pathlib import Path
import os
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "android/app/src/main/java/com/asterion/control"
DOUBLES = {
    "android/net/Uri.java": """package android.net;
public record Uri(String text) {
 public static Uri parse(String value){return new Uri(value);}
 public String getScheme(){return java.net.URI.create(text).getScheme();}
 public String getAuthority(){return java.net.URI.create(text).getAuthority();}
 public String toString(){return text;}
}""",
    "android/content/Intent.java": "package android.content; public class Intent {public static final int FLAG_GRANT_READ_URI_PERMISSION=1;}",
    "android/content/pm/PackageManager.java": "package android.content.pm; public class PackageManager {public static final int PERMISSION_GRANTED=0;}",
    "android/content/SharedPreferences.java": """package android.content;
public interface SharedPreferences {
 boolean getBoolean(String name,boolean fallback);String getString(String name,String fallback);Editor edit();
 interface Editor {Editor putBoolean(String name,boolean value);Editor putString(String name,String value);Editor remove(String name);boolean commit();void apply();}
}""",
    "android/content/MemoryPreferences.java": """package android.content;
public class MemoryPreferences implements SharedPreferences {
 public final java.util.Map<String,Object> values=new java.util.HashMap<>();public boolean fail;
 public boolean getBoolean(String key,boolean fallback){Object v=values.get(key);return v instanceof Boolean b?b:fallback;}
 public String getString(String key,String fallback){Object v=values.get(key);return v instanceof String s?s:fallback;}
 public Editor edit(){return new Editor(){
  final java.util.Map<String,Object> changes=new java.util.HashMap<>();
  public Editor putBoolean(String k,boolean v){changes.put(k,v);return this;}
  public Editor putString(String k,String v){changes.put(k,v);return this;}
  public Editor remove(String k){changes.put(k,null);return this;}
  public boolean commit(){if(fail)return false;changes.forEach((k,v)->{if(v==null)values.remove(k);else values.put(k,v);});return true;}
  public void apply(){commit();}
 };}
}""",
    "android/content/Context.java": """package android.content;
public class Context {
 public static final int MODE_PRIVATE=0;
 public final MemoryPreferences prefs=new MemoryPreferences();public final ContentResolver resolver=new ContentResolver();
 public boolean allowed=true;public Context getApplicationContext(){return this;}
 public SharedPreferences getSharedPreferences(String name,int mode){return prefs;}
 public ContentResolver getContentResolver(){return resolver;}
 public int checkUriPermission(android.net.Uri uri,int pid,int uid,int flags){return flags==1&&(allowed||resolver.persisted.contains(uri))?0:-1;}
}""",
    "android/content/ContentResolver.java": """package android.content;
public class ContentResolver {
 public final java.util.Set<android.net.Uri> persisted=new java.util.HashSet<>();
 public final java.util.Set<android.database.ContentObserver> observers=new java.util.HashSet<>();
 public int takes,releases,opens,closes;public boolean offer=true,open=true;
 public record Permission(android.net.Uri getUri){public boolean isReadPermission(){return true;}}
 public java.util.List<Permission> getPersistedUriPermissions(){return persisted.stream().map(Permission::new).toList();}
 public void takePersistableUriPermission(android.net.Uri uri,int flags){takes++;if(!offer)throw new SecurityException();persisted.add(uri);}
 public void releasePersistableUriPermission(android.net.Uri uri,int flags){releases++;persisted.remove(uri);}
 public android.os.ParcelFileDescriptor openFileDescriptor(android.net.Uri uri,String mode,android.os.CancellationSignal signal)throws java.io.IOException{
  opens++;if(!open||signal.isCanceled())throw new java.io.IOException();return new android.os.ParcelFileDescriptor(()->closes++);
 }
 public void registerContentObserver(android.net.Uri uri,boolean descendants,android.database.ContentObserver observer){observers.add(observer);}
 public void unregisterContentObserver(android.database.ContentObserver observer){observers.remove(observer);}
}""",
    "android/provider/DocumentsContract.java": """package android.provider;
public class DocumentsContract {public static boolean isDocumentUri(android.content.Context c,android.net.Uri uri){return uri!=null&&"documents.test".equals(uri.getAuthority());}}
""",
    "android/database/ContentObserver.java": "package android.database; public abstract class ContentObserver {public ContentObserver(android.os.Handler h){}public void onChange(boolean selfChange){}}",
    "android/os/Process.java": "package android.os; public class Process {public static int myPid(){return 1;}public static int myUid(){return 1;}}",
    "android/os/Looper.java": """package android.os;
public class Looper {static final Thread OWNER=Thread.currentThread();static final Looper MAIN=new Looper();public static Looper getMainLooper(){return MAIN;}public static Looper myLooper(){return Thread.currentThread()==OWNER?MAIN:null;}}
""",
    "android/os/Handler.java": """package android.os;
public class Handler {
 public static final java.util.concurrent.LinkedBlockingQueue<Runnable> posted=new java.util.concurrent.LinkedBlockingQueue<>();
 public final java.util.List<Runnable> delayed=new java.util.ArrayList<>();
 public Handler(Looper l){}public boolean post(Runnable r){posted.add(r);return true;}
 public boolean postDelayed(Runnable r,long delay){delayed.add(r);return true;}
 public void removeCallbacks(Runnable r){posted.remove(r);delayed.removeIf(x->x==r);}
 public void removeCallbacksAndMessages(Object ignored){delayed.clear();}
}""",
    "android/os/CancellationSignal.java": """package android.os;
public class CancellationSignal {private volatile boolean stopped;private Runnable callback;
 public void setOnCancelListener(Runnable r){callback=r;if(stopped&&r!=null)r.run();}public boolean isCanceled(){return stopped;}
 public void cancel(){stopped=true;if(callback!=null)callback.run();}}
""",
    "android/os/ParcelFileDescriptor.java": """package android.os;
public class ParcelFileDescriptor implements AutoCloseable {final Runnable close;public ParcelFileDescriptor(Runnable close){this.close=close;}
 public int getFd(){return 0;}public long getStatSize(){return 1024;}public void close()throws java.io.IOException{close.run();}}
""",
    "android/graphics/Bitmap.java": """package android.graphics;
public record Bitmap(int[] argb,int width,int height) {public enum Config{ARGB_8888}
 public static Bitmap createBitmap(int[] pixels,int w,int h,Config config){return new Bitmap(pixels.clone(),w,h);}
 public int getWidth(){return width;}public int getHeight(){return height;}public void recycle(){java.util.Arrays.fill(argb,0);}}
""",
    "android/graphics/RectF.java": "package android.graphics; public record RectF(float left,float top,float right,float bottom){}",
    "android/graphics/Paint.java": """package android.graphics;
public class Paint {public static final int ANTI_ALIAS_FLAG=1,FILTER_BITMAP_FLAG=2;public enum Align{CENTER}
 private float size;public Paint(int f){}public void setColor(int c){}public void setTextSize(float s){size=s;}public float getTextSize(){return size;}public void setTextAlign(Align a){}}
""",
    "android/graphics/Canvas.java": """package android.graphics;
public class Canvas {public Bitmap bitmap;public RectF rectangle;public final java.util.List<String> text=new java.util.ArrayList<>();
 public void drawBitmap(Bitmap b,Object source,RectF target,Paint paint){bitmap=b;rectangle=target;}
 public void drawText(String value,float x,float y,Paint p){text.add(value);}
 public void drawRoundRect(float l,float t,float r,float b,float rx,float ry,Paint p){}}
""",
    "com/asterion/control/ElysiumPresenceView.java": """package com.asterion.control;
class ElysiumPresenceView {enum Surface{WORKSPACE,OVERLAY}record Frame(String state){}
 private CharSequence description="shared cognition";int baseDraws,invalidations;
 ElysiumPresenceView(android.content.Context c,Surface s){}
 void bindFrame(Frame f,boolean quiet){description=f.state();}void setQuiet(boolean q){description="quiet "+q;}
 void setContentDescription(CharSequence s){description=s;}CharSequence getContentDescription(){return description;}
 int getWidth(){return 112;}int getHeight(){return 160;}void invalidate(){invalidations++;}
 float voiceAmplitude(){return (float)ElysiumVoicePresentation.amplitude();}
 void continueVoicePresentation(){}
 protected void onDraw(android.graphics.Canvas c){baseDraws++;}
 public org.json.JSONObject renderingMeasurements(){return new org.json.JSONObject();}}
""",
    "com/asterion/control/ElysiumOverlayService.java": "package com.asterion.control; class ElysiumOverlayService {static final String PREFERENCES=\"presence\";}",
    "com/asterion/control/NexusLibraryClient.java": """package com.asterion.control;
class NexusLibraryClient {static boolean live;static boolean hasLiveRead(android.content.Context c,android.net.Uri uri){return live&&"com.asterion.nexus.control-library".equals(uri.getAuthority());}
 static android.os.ParcelFileDescriptor openCharacter(android.content.Context c,android.net.Uri uri,android.os.CancellationSignal signal)throws java.io.IOException{
  if("com.asterion.nexus.control-library".equals(uri.getAuthority())&&!hasLiveRead(c,uri))throw new SecurityException();
  return c.getContentResolver().openFileDescriptor(uri,"r",signal);
 }
 static org.json.JSONObject descriptor(android.content.Context c,android.net.Uri uri){if(!hasLiveRead(c,uri))throw new SecurityException();String value=uri.toString();return new org.json.JSONObject().put("revision",value.substring(value.lastIndexOf('/')+1));}}
""",
}


def run_host(out):
    java = os.environ.get("JAVA") or shutil.which("java")
    javac = os.environ.get("JAVAC") or shutil.which("javac")
    jar = os.environ.get("CONTROL_JSON_JAR") or os.environ.get("ASTERION_JSON_JAR")
    if not java or not jar or not Path(jar).is_file():
        raise RuntimeError("JDK compiler module and real CONTROL_JSON_JAR required")
    files = []
    for name, source in DOUBLES.items():
        target = out / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(source, encoding="utf-8")
        files.append(str(target))
    compiler = [javac] if javac else [java, "-m", "jdk.compiler/com.sun.tools.javac.Main"]
    subprocess.run(compiler + ["-encoding", "UTF-8", "-cp", jar, "-d", str(out), *files,
        *[str(SRC / (name + ".java")) for name in ("ElysiumCharacter", "ElysiumCharacterMotion", "ElysiumPlaybackClock", "ElysiumVoicePresentation", "NativeVoicePlayback", "NativeVoiceRuntime", "ElysiumCharacterBinding", "ElysiumManifestation", "ElysiumManifestationView")],
        str(Path(__file__).with_name("ElysiumManifestationHost.java"))], check=True, timeout=60)
    subprocess.run([java, "-cp", str(out) + os.pathsep + jar, "com.asterion.control.ElysiumManifestationHost"], check=True, timeout=60)


def test_character_manifestation_authority_and_binding(tmp_path):
    if not (os.environ.get("CONTROL_JSON_JAR") or os.environ.get("ASTERION_JSON_JAR")):
        import pytest
        pytest.skip("real org.json JAR required")
    run_host(tmp_path)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as work:
        run_host(Path(work))
