"""Drive real CaptureService consent/lifecycle callbacks on a deterministic host.

No projection, Android process, user media, network or certificate is needed.
The Android API jar supplies only unexecuted platform types. Notification posting,
visibility, grants and time are synthetic. Pixel tests live in test_control_screen_context.
"""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]

# These are test-only, per-run sources, not APK classes.
ADAPTERS = {
    "android.content.Context": """
public class Context {
    public static final String MEDIA_PROJECTION_SERVICE="projection",WINDOW_SERVICE="window";
    public final android.app.NotificationManager notices=new android.app.NotificationManager();
    public final android.app.KeyguardManager keyguard=new android.app.KeyguardManager();
    public final android.media.projection.MediaProjectionManager grants=new android.media.projection.MediaProjectionManager();
    public <T>T getSystemService(Class<T> k){return k.cast(k==android.app.NotificationManager.class?notices:keyguard);}
    public Object getSystemService(String key){return MEDIA_PROJECTION_SERVICE.equals(key)?grants:new android.view.WindowManager();}
    public android.os.Looper getMainLooper(){return new android.os.Looper();}
}""",
    "android.content.Intent": """
public class Intent {
    private String action;
    private final java.util.Map<String,Object> fields=new java.util.HashMap<>();
    public Intent(Context c,Class<?> service){}
    public Intent setAction(String name){action=name;return this;}
    public String getAction(){return action;}
    public Intent setData(android.net.Uri uri){return this;}
    public Intent putExtra(String name,Object value){fields.put(name,value);return this;}
    public long getLongExtra(String k,long fallback){return ((Number)fields.getOrDefault(k,fallback)).longValue();}
    public int getIntExtra(String k,int fallback){return (int)getLongExtra(k,fallback);}
    public <T>T getParcelableExtra(String k,Class<T> cls){return cls.cast(fields.get(k));}
    public Object getParcelableExtra(String k){return fields.get(k);}
}""",
    "android.app.Service": """
public class Service extends android.content.Context{
    public static final int START_NOT_STICKY=2;
    public void startForeground(int id,Notification n,int flags){notices.notify(id,n);}
    public void stopSelf(){}
    public int onStartCommand(android.content.Intent i,int flags,int id){return START_NOT_STICKY;}
    public android.os.IBinder onBind(android.content.Intent i){return null;}
    public void onDestroy(){}
    public void onConfigurationChanged(android.content.res.Configuration c){}
}""",
    "android.app.Notification": """
public class Notification{
    public final android.os.Bundle extras=new android.os.Bundle();
    public Action[] actions=new Action[0];
    public PendingIntent deleteIntent;
    public static class Action{
        public PendingIntent actionIntent;public boolean requireAuth;
        public static class Builder{
            Action a=new Action();
            public Builder(android.graphics.drawable.Icon icon,String title,PendingIntent p){a.actionIntent=p;}
            public Builder setAuthenticationRequired(boolean b){a.requireAuth=b;return this;}
            public Action build(){return a;}
        }
    }
    public static class Builder{
        Notification n=new Notification();
        public Builder(android.content.Context c,String channel){}
        public Builder setSmallIcon(int i){return this;}
        public Builder setContentTitle(String s){return this;}
        public Builder setContentText(String s){return this;}
        public Builder setOnlyAlertOnce(boolean v){return this;}
        public Builder setOngoing(boolean v){return this;}
        public Builder addAction(Action action){
            n.actions=java.util.Arrays.copyOf(n.actions,n.actions.length+1);
            n.actions[n.actions.length-1]=action;return this;
        }
        public Builder setDeleteIntent(PendingIntent p){n.deleteIntent=p;return this;}
        public Notification build(){return n;}
    }
}""",
    "android.app.NotificationManager": """
import android.service.notification.StatusBarNotification;
public class NotificationManager{
    public static final int IMPORTANCE_NONE=0,IMPORTANCE_LOW=2;
    public boolean enabled=true,visible=true,reject;public int id;
    public NotificationChannel channel;public Notification posted;
    public void createNotificationChannel(NotificationChannel c){if(channel==null)channel=c;}
    public NotificationChannel getNotificationChannel(String s){return channel;}
    public boolean areNotificationsEnabled(){return enabled;}
    public void notify(int id,Notification n){if(reject)throw new SecurityException();posted=n;this.id=id;}
    public StatusBarNotification[] getActiveNotifications(){
        return visible?new StatusBarNotification[]{new StatusBarNotification(id,posted)}:new StatusBarNotification[0];
    }
}""",
    "android.app.NotificationChannel": """
public class NotificationChannel {
    public int importance;
    public NotificationChannel(String id,String name,int importance){this.importance=importance;}
    public int getImportance(){return importance;}
}""",
    "android.service.notification.StatusBarNotification": """
import android.app.Notification;
public record StatusBarNotification(int id,Notification n){
    public int getId(){return id;}public Notification getNotification(){return n;}
}""",
    "android.app.PendingIntent": """
import android.content.*;
public class PendingIntent{
    public static final int FLAG_IMMUTABLE=1,FLAG_ONE_SHOT=2;
    public Intent intent;
    public static PendingIntent getService(Context c,int request,Intent i,int flags){
        if(flags!=(FLAG_ONE_SHOT|FLAG_IMMUTABLE))throw new AssertionError("Reusable or mutable notification");
        PendingIntent p=new PendingIntent();p.intent=i;return p;
    }
}""",
    "android.app.KeyguardManager": "public class KeyguardManager{public boolean locked;public boolean isDeviceLocked(){return locked;}}",
    "android.os.Bundle": """
public class Bundle{
    long token;
    public void putLong(String k,long v){token=v;}
    public long getLong(String k,long fallback){return token;}
}""",
    "android.os.Build": "public class Build{public static class VERSION{public static int SDK_INT=37;}}",
    "android.os.SystemClock": "public class SystemClock{public static long now=1000;public static long elapsedRealtime(){return now;}}",
    "android.os.Looper": "public class Looper{public static Looper myLooper(){return null;}}",
    "android.os.HandlerThread": """
public class HandlerThread{
    public HandlerThread(String s){}public void start(){}public boolean isAlive(){return true;}
    public Looper getLooper(){return new Looper();}public void quitSafely(){}
}""",
    "android.os.Handler": """
public class Handler{
    public static final java.util.ArrayDeque<Runnable> scheduled=new java.util.ArrayDeque<>();
    public Handler(Looper l){}public Looper getLooper(){return null;}
    public boolean postDelayed(Runnable r,long delay){scheduled.add(r);return true;}
    public boolean post(Runnable r){r.run();return true;}public void removeCallbacks(Runnable r){}
    public static void tick(long elapsed){SystemClock.now+=elapsed;scheduled.remove().run();}
}""",
    "android.media.projection.MediaProjectionManager": """
public class MediaProjectionManager{
    public MediaProjection current;
    public MediaProjection getMediaProjection(int result,android.content.Intent grant){
        return current=result==1&&grant!=null?new MediaProjection():null;
    }
}""",
    "android.media.projection.MediaProjection": """
import android.hardware.display.VirtualDisplay;
public class MediaProjection{
    public Callback events;
    public static class Callback{
        public void onStop(){}public void onCapturedContentResize(int w,int h){}
        public void onCapturedContentVisibilityChanged(boolean visible){}
    }
    public void registerCallback(Callback c,android.os.Handler h){events=c;}
    public VirtualDisplay createVirtualDisplay(String n,int w,int h,int d,int f,Object s,Object c,android.os.Handler t){
        return new VirtualDisplay();
    }
    public void stop(){}
}""",
    "android.hardware.display.VirtualDisplay": """
public class VirtualDisplay{public void setSurface(Object s){}public void resize(int w,int h,int d){}public void release(){}}""",
    "android.media.ImageReader": """
public class ImageReader{
    public static ImageReader newInstance(int w,int h,int format,int count){return new ImageReader();}
    public void setOnImageAvailableListener(java.util.function.Consumer<ImageReader> callback,android.os.Handler handler){}
    public Object getSurface(){return null;}public void close(){}public Image acquireLatestImage(){return null;}
}""",
    "android.util.DisplayMetrics": "public class DisplayMetrics{public int widthPixels=512,heightPixels=512,densityDpi=200;}",
    "android.view.WindowManager": """
public class WindowManager{public WindowManager getDefaultDisplay(){return this;}public void getRealMetrics(android.util.DisplayMetrics m){}}""",
    "android.net.Uri": "public class Uri{public static Uri parse(String value){return new Uri();}}",
    "android.graphics.drawable.Icon": """
public class Icon{public static Icon createWithResource(android.content.Context c,int i){return new Icon();}}""",
    "android.util.Log": """
public class Log{public static void w(String tag,String s){}public static void e(String tag,String s,Exception e){}}""",
    "com.asterion.control.LocalBorders": """
class ConnectionDiagnostics{static void failure(CaptureService c,String code,String text){}}
class PerformanceManager{static int captureIntervalMs(){return 65;}static int jpegQuality(){return 62;}}
class AgentService{static void retirePhoneDisplayCapture(){}}
class ControlAccessibilityService{
    static ControlAccessibilityService active;
    org.json.JSONObject visibleScreen(CaptureService.Frame frame){throw new AssertionError("No accessibility read authorized");}
    android.view.accessibility.AccessibilityNodeInfo getRootInActiveWindow(){throw new AssertionError("No window authorized");}
}""",
}


def test_session_and_notice_lifecycle(tmp_path):
    home = os.environ.get("ASTERION_JAVA_HOME", os.environ.get("JAVA_HOME", ""))
    javac = str(Path(home) / "bin/javac") if home else shutil.which("javac")
    java = str(Path(home) / "bin/java") if home else shutil.which("java")
    jar = os.environ.get("ASTERION_ANDROID_JAR", "")
    if not javac or not Path(javac).is_file() or not java or not Path(jar).is_file():
        pytest.skip("Set ASTERION_JAVA_HOME and ASTERION_ANDROID_JAR to run the capture lifecycle host test")
    sources = []
    for qualified, code in ADAPTERS.items():
        package, name = qualified.rsplit(".", 1)
        file = tmp_path / package.replace(".", "/") / (name + ".java")
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text("package " + package + ";\n" + code, encoding="utf-8")
        sources.append(str(file))
    base = ROOT / "android/app/src/main/java/com/asterion/control"
    sources.extend(str(base / (name + ".java")) for name in ("CaptureService", "ControlScreenContext", "PhoneDisplayPolicy"))
    sources.append(str(Path(__file__).with_name("CaptureTrackingLifecycleTest.java")))
    subprocess.run([javac, "-cp", jar, "-d", str(tmp_path), *sources], check=True, timeout=60)
    test = subprocess.run([java, "-cp", str(tmp_path) + os.pathsep + jar, "com.asterion.control.CaptureTrackingLifecycleTest"],
                          text=True, capture_output=True, timeout=15)
    assert test.returncode == 0, test.stdout + test.stderr
