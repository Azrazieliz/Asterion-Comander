"""Drive real CaptureService consent/lifecycle callbacks on a deterministic host.

No projection, Android process, user media, network or certificate is needed.
Android signatures are optional. Notifications, visibility, time, projection
callbacks, and the in-memory RGBA image queue are entirely synthetic.
"""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]

# These are test-only, per-run sources, not APK classes.
ADAPTERS = {
    "com.asterion.control.ControlEventJournal": """class ControlEventJournal{
      static void write(android.content.Context c,String kind,String stage,String state,String reason,long duration){}
    }""",
    "android.content.Context": """
public class Context {
    public static final String MEDIA_PROJECTION_SERVICE="projection",WINDOW_SERVICE="window";
    public static final int MODE_PRIVATE=0;
    public final SharedPreferences diagnostics=new SharedPreferences();
    public SharedPreferences getSharedPreferences(String name,int mode){
        if(!"control_connection_diagnostics".equals(name)||mode!=MODE_PRIVATE)throw new AssertionError("Unexpected storage");
        diagnostics.opens++;diagnostics.onOpen.run();
        if(diagnostics.rejectOpen)throw new IllegalStateException("private diagnostic open error");
        return diagnostics;
    }
    public final android.app.NotificationManager notices=new android.app.NotificationManager();
    public final android.app.KeyguardManager keyguard=new android.app.KeyguardManager();
    public final android.media.projection.MediaProjectionManager grants=new android.media.projection.MediaProjectionManager();
    public <T>T getSystemService(Class<T> k){return k.cast(k==android.app.NotificationManager.class?notices:keyguard);}
    public Object getSystemService(String key){return MEDIA_PROJECTION_SERVICE.equals(key)?grants:new android.view.WindowManager();}
    public android.os.Looper getMainLooper(){return new android.os.Looper();}
}""",
    "android.content.SharedPreferences": """
public class SharedPreferences{
    public Runnable onOpen=()->{};
    public boolean rejectOpen,rejectApply;
    public int opens,saves;
    private final java.util.Map<String,Object> entries=new java.util.HashMap<>(),pending=new java.util.HashMap<>();
    public SharedPreferences edit(){pending.clear();return this;}
    public SharedPreferences putString(String k,String v){pending.put(k,v);return this;}
    public SharedPreferences putLong(String k,long v){pending.put(k,v);return this;}
    public String getString(String k,String v){return (String)entries.getOrDefault(k,v);}
    public long getLong(String k,long v){return (long)entries.getOrDefault(k,v);}
    public void apply(){
        if(rejectApply)throw new IllegalStateException("private diagnostic write error");
        entries.putAll(pending);saves++;
    }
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
    public int selfStops;public void stopSelf(){selfStops++;}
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
    public Callback events;public static boolean rejectDisplay;public int stops;
    public static class Callback{
        public void onStop(){}public void onCapturedContentResize(int w,int h){}
        public void onCapturedContentVisibilityChanged(boolean visible){}
    }
    public void registerCallback(Callback c,android.os.Handler h){events=c;}
    public VirtualDisplay createVirtualDisplay(String n,int w,int h,int d,int f,Object s,Object c,android.os.Handler t){
        if(rejectDisplay)throw new IllegalStateException("synthetic display rejection");
        return new VirtualDisplay();
    }
    public void stop(){stops++;}
}""",
    "android.hardware.display.VirtualDisplay": """
public class VirtualDisplay{
    public static int releases;
    public void setSurface(Object s){}public void resize(int w,int h,int d){}public void release(){releases++;}
}""",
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
class PerformanceManager{static int captureIntervalMs(){return 65;}static int jpegQuality(){return 62;}}
class AgentService{static int retirements;static void retirePhoneDisplayCapture(long session){if(session<=0)throw new AssertionError("Invalid stop session");retirements++;}}
class ControlAccessibilityService{
    static ControlAccessibilityService active;
    org.json.JSONObject visibleScreen(CaptureService.Frame frame){throw new AssertionError("No accessibility read authorized");}
    android.view.accessibility.AccessibilityNodeInfo getRootInActiveWindow(){throw new AssertionError("No window authorized");}
}""",
}


# Production CaptureService and ControlScreenContext run together below. Only
# generated colors enter the fake image queue, and JPEG I/O stays in memory.
# None of these test-only classes are part of the application.
FRAME_ADAPTERS = {
    "android.media.ImageReader": """
import java.util.function.Consumer;
public class ImageReader{
    public static ImageReader current;
    final int width,height;
    Consumer<ImageReader> callback;
    Image pending;
    public boolean closed;
    ImageReader(int w,int h){width=w;height=h;}
    public static ImageReader newInstance(int w,int h,int format,int count){return current=new ImageReader(w,h);}
    public void setOnImageAvailableListener(Consumer<ImageReader> listener,android.os.Handler handler){callback=listener;}
    public Object getSurface(){return null;}public void close(){closed=true;}
    public Image acquireLatestImage(){Image result=pending;pending=null;return result;}
    public void emit(int rgb,int pad,int trim){
        Image frame=new Image(width,height,rgb,pad,trim);
        pending=frame;callback.accept(this);
        if(!frame.closed||pending!=null)throw new AssertionError("Synthetic image was not retired");
    }
}""",
    "android.media.Image": """
import java.nio.ByteBuffer;
public class Image{
    public static class Plane{
        final ByteBuffer bytes;final int stride;
        Plane(int w,int h,int rgb,int pad,int trim){
            stride=(w+pad)*4;bytes=ByteBuffer.allocate(stride*h);
            for(int y=0;y<h;y++)for(int x=0;x<w+pad;x++)bytes.putInt(((x<w?rgb:0x0000ff)<<8)|255);
            bytes.flip();bytes.limit(bytes.limit()-4*trim);
        }
        public ByteBuffer getBuffer(){return bytes;}public int getPixelStride(){return 4;}
        public int getRowStride(){return stride;}
    }
    final Plane plane;boolean closed;
    Image(int w,int h,int rgb,int pad,int trim){plane=new Plane(w,h,rgb,pad,trim);}
    public Plane[] getPlanes(){return new Plane[]{plane};}
    public void close(){if(closed)throw new AssertionError("Duplicate image close");closed=true;}
}""",
    "android.graphics.Bitmap": """
import java.awt.image.BufferedImage;
import java.io.*;
import java.nio.ByteBuffer;
import javax.imageio.ImageIO;
import javax.imageio.stream.MemoryCacheImageOutputStream;
public class Bitmap{
    public enum Config{ARGB_8888}
    public enum CompressFormat{PNG,JPEG}
    public static Runnable duringCompress=()->{};
    public static int live;
    BufferedImage image;
    Bitmap(BufferedImage image){this.image=image;live++;}
    public static Bitmap createBitmap(int w,int h,Config config){
        return new Bitmap(new BufferedImage(w,h,BufferedImage.TYPE_INT_RGB));
    }
    public static Bitmap createBitmap(int[] pixels,int w,int h,Config config){
        Bitmap b=createBitmap(w,h,config);b.image.setRGB(0,0,w,h,pixels,0,w);return b;
    }
    public void copyPixelsFromBuffer(ByteBuffer data){
        for(int y=0;y<getHeight();y++)for(int x=0;x<getWidth();x++)image.setRGB(x,y,data.getInt()>>>8);
    }
    public int getWidth(){return image.getWidth();}public int getHeight(){return image.getHeight();}
    public void getPixels(int[] arr,int offset,int stride,int x,int y,int w,int h){image.getRGB(x,y,w,h,arr,offset,stride);}
    public boolean compress(CompressFormat format,int ignored,OutputStream out){
        duringCompress.run();
        try(var stream=new MemoryCacheImageOutputStream(out)){return ImageIO.write(image,format.name(),stream);}
        catch(IOException failure){throw new AssertionError(failure);}
    }
    public boolean isRecycled(){return image==null;}
    public void recycle(){if(isRecycled())throw new AssertionError("Double recycle");image=null;live--;}
}""",
    "android.graphics.BitmapFactory": """
import java.io.*;import javax.imageio.ImageIO;import javax.imageio.stream.MemoryCacheImageInputStream;
public class BitmapFactory{
    public static class Options{public int outWidth,outHeight,inSampleSize=1;public boolean inJustDecodeBounds;}
    public static Runnable duringDecode=()->{};
    public static int decodes;
    public static Bitmap decodeByteArray(byte[] jpeg,int offset,int length,Options options){
        try(var stream=new MemoryCacheImageInputStream(new ByteArrayInputStream(jpeg,offset,length))){
            var reader=ImageIO.getImageReaders(stream).next();
            try{
                reader.setInput(stream);options.outWidth=reader.getWidth(0);options.outHeight=reader.getHeight(0);
                if(options.inJustDecodeBounds)return null;
                var params=reader.getDefaultReadParam();
                params.setSourceSubsampling(options.inSampleSize,options.inSampleSize,0,0);
                decodes++;duringDecode.run();return new Bitmap(reader.read(0,params));
            }finally{reader.dispose();}
        }catch(IOException failure){throw new AssertionError(failure);}
    }
}""",
    "android.graphics.Canvas": """
public class Canvas{
    final Bitmap target;
    public Canvas(Bitmap b){target=b;}
    public void drawBitmap(Bitmap b,Rect src,Rect dst,Paint ignored){
        var g=target.image.createGraphics();
        try{
            g.drawImage(b.image,dst.left,dst.top,dst.right,dst.bottom,src.left,src.top,src.right,src.bottom,null);
        }finally{g.dispose();}
    }
}""",
    "android.graphics.Rect": """
public class Rect{
    public int left,top,right,bottom;
    public Rect(){}public Rect(int l,int t,int r,int b){left=l;top=t;right=r;bottom=b;}
    public boolean isEmpty(){return left>=right||top>=bottom;}
}""",
    "android.graphics.Paint": """
public class Paint{
    public static final int FILTER_BITMAP_FLAG=2;
    public Paint(int mode){}public void setXfermode(PorterDuffXfermode mode){}
}""",
    "android.graphics.PorterDuffXfermode": "public class PorterDuffXfermode{public PorterDuffXfermode(PorterDuff.Mode m){}}",
    "android.graphics.PorterDuff": "public class PorterDuff{public enum Mode{SRC}}",
}

# Signatures for the optional no-Android-jar run. No accessibility surface
# can be resolved: LocalBorders rejects access before these types are used.
PLATFORM_SIGNATURES = {
    "android.R": """
public class R{public static class drawable{
    public static final int ic_menu_camera=1,ic_menu_close_clear_cancel=2,ic_menu_view=3;
}}""",
    "android.content.pm.ServiceInfo": "public class ServiceInfo{public static final int FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION=32;}",
    "android.hardware.display.DisplayManager": "public class DisplayManager{public static final int VIRTUAL_DISPLAY_FLAG_AUTO_MIRROR=16;}",
    "android.graphics.PixelFormat": "public class PixelFormat{public static final int RGBA_8888=1;}",
    "android.content.res.Configuration": "public class Configuration{}",
    "android.os.IBinder": "public interface IBinder{}",
    "android.view.accessibility.AccessibilityWindowInfo": """
public abstract class AccessibilityWindowInfo{
    public static final int TYPE_APPLICATION=1;
    public abstract int getType();public abstract boolean isFocused();public abstract boolean isActive();
}""",
    "android.view.accessibility.AccessibilityNodeInfo": """
public abstract class AccessibilityNodeInfo{
    public abstract int getWindowId();public abstract CharSequence getPackageName();
    public abstract AccessibilityWindowInfo getWindow();public abstract int getInputType();
    public abstract boolean isVisibleToUser();public abstract boolean isPassword();public abstract boolean isEditable();
    public abstract boolean isAccessibilityDataSensitive();public abstract boolean isClickable();
    public abstract int getChildCount();public abstract AccessibilityNodeInfo getChild(int i);
    public abstract CharSequence getText();public abstract CharSequence getContentDescription();
    public abstract String getViewIdResourceName();public abstract void getBoundsInScreen(android.graphics.Rect r);
}""",
}


def _compile_capture(temp, *, frames):
    home = os.environ.get("ASTERION_JAVA_HOME", os.environ.get("JAVA_HOME", ""))
    javac = str(Path(home) / "bin/javac") if home else shutil.which("javac")
    java = str(Path(home) / "bin/java") if home else shutil.which("java")
    jar = os.environ.get("ASTERION_ANDROID_JAR", "")
    json = os.environ.get("ASTERION_JSON_JAR", "")
    if jar and not Path(jar).is_file():
        pytest.fail("Configured ASTERION_ANDROID_JAR is missing")
    if not javac or not Path(javac).is_file() or not java or not (jar or Path(json).is_file()):
        pytest.skip("Set ASTERION_JAVA_HOME and ASTERION_JSON_JAR (or ASTERION_ANDROID_JAR)")
    adapters = ADAPTERS.copy()
    if frames or not jar:
        adapters.update(FRAME_ADAPTERS)
    if not jar:
        adapters.update(PLATFORM_SIGNATURES)
    cp = os.pathsep.join(p for p in (json, jar) if p)
    sources = []
    for qualified, code in adapters.items():
        package, name = qualified.rsplit(".", 1)
        file = temp / package.replace(".", "/") / (name + ".java")
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text("package " + package + ";\n" + code, encoding="utf-8")
        sources.append(str(file))
    base = ROOT / "android/app/src/main/java/com/asterion/control"
    sources.extend(str(base / (name + ".java")) for name in ("CaptureService", "ControlScreenContext", "PhoneDisplayPolicy", "ConnectionDiagnostics"))
    fixture = "CaptureFrameBoundaryTest" if frames else "CaptureTrackingLifecycleTest"
    sources.append(str(Path(__file__).with_name(fixture + ".java")))
    subprocess.run([javac, "-cp", cp, "-d", str(temp), *sources], check=True, timeout=60)
    return [java, "-Djava.awt.headless=true", "-cp", str(temp) + os.pathsep + cp, "com.asterion.control." + fixture]


def test_session_and_notice_lifecycle(tmp_path):
    test = subprocess.run(_compile_capture(tmp_path, frames=False), text=True, capture_output=True, timeout=15)
    assert test.returncode == 0, test.stdout + test.stderr


@pytest.fixture(scope="module")
def capture_frames(tmp_path_factory):
    return _compile_capture(tmp_path_factory.mktemp("synthetic-frame-pipeline"), frames=True)


@pytest.mark.parametrize("case", [
    "opt_in", "cadence", "lease_expiry", "visibility", "resize", "throttle", "padded", "truncated",
    "revoke_encode", "revoke_decode", "expiry_decode", "sharing_stop", "repeat", "last_fresh",
    "gap_changed", "gap_equal", "gap_resume",
    "detail_expiry", "detail_last_fresh", "detail_concurrent_expiry", "detail_concurrent_fresh",
    "detail_revoke", "detail_resize",
    "diagnostic_revoke_open", "diagnostic_revoke_apply", "diagnostic_revoke_ok",
    "diagnostic_resize_open", "diagnostic_resize_apply", "diagnostic_resize_ok",
    "diagnostic_start_open", "diagnostic_start_apply", "diagnostic_start_ok", "diagnostic_stale",
])
def test_synthetic_frame_pipeline(capture_frames, case):
    result = subprocess.run([*capture_frames, case], text=True, capture_output=True, timeout=15)
    assert result.returncode == 0, result.stdout + result.stderr
