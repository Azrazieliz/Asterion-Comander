"""Run production screen measurement on generated JPEGs, never a user's screen."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]

# Just the Android/host borders: decode real JPEG data with ImageIO, drive a deterministic
# clock, expose an explicitly granted frame and revoke while an observation is in flight.
HOST = {
    "com/asterion/control/NativeControlKernel.java": """package com.asterion.control;
import org.json.JSONObject;
final class NativeControlKernel{
    static JSONObject callPerceptionHost(JSONObject request){
        throw new IllegalStateException("native perception deliberately unavailable in retained Android-boundary fixtures");
    }
}""",
    "android/os/SystemClock.java": """package android.os;
public final class SystemClock{
    public static long now;
    public static long elapsedRealtime(){return now;}
}""",
    "android/graphics/Bitmap.java": """package android.graphics;
import java.awt.image.BufferedImage;
public final class Bitmap{
    private BufferedImage image;
    public Bitmap(BufferedImage source){image=source;}
    public int getWidth(){return image.getWidth();}
    public int getHeight(){return image.getHeight();}
    public void getPixels(int[] buf,int offset,int stride,int x,int y,int w,int h){
        image.getRGB(x,y,w,h,buf,offset,stride);
    }
    public void recycle(){image=null;}
}""",
    "android/graphics/BitmapFactory.java": """package android.graphics;
import java.io.*;import javax.imageio.*;import javax.imageio.stream.MemoryCacheImageInputStream;
public final class BitmapFactory{
    public static final class Options{public int outWidth,outHeight,inSampleSize=1;public boolean inJustDecodeBounds;}
    public static int decodes=0;
    public static Bitmap decodeByteArray(byte[] jpeg,int offset,int length,Options options){
        try(var stream=new MemoryCacheImageInputStream(new ByteArrayInputStream(jpeg,offset,length))){
            var readers=ImageIO.getImageReaders(stream);
            if(!readers.hasNext())return null;
            ImageReader reader=readers.next();
            try{
                reader.setInput(stream);
                options.outWidth=reader.getWidth(0);options.outHeight=reader.getHeight(0);
                if(options.inJustDecodeBounds)return null;
                ImageReadParam params=reader.getDefaultReadParam();
                params.setSourceSubsampling(options.inSampleSize,options.inSampleSize,0,0);
                decodes++;return new Bitmap(reader.read(0,params));
            }finally{reader.dispose();}
        }catch(IOException invalid){throw new AssertionError(invalid);}
    }
}""",
    "android/os/Build.java": """package android.os;
public final class Build{public static final class VERSION{public static int SDK_INT=37;}}""",
    "android/os/Looper.java": """package android.os;
public final class Looper{public static Looper current;public static Looper myLooper(){return current;}}""",
    "android/os/Handler.java": """package android.os;
public final class Handler{
    final Looper looper=new Looper();public boolean deferred;public Runnable pending;
    public Runnable beforeDispatch=()->{};public boolean removed;
    public Looper getLooper(){return looper;}
    public boolean post(Runnable work){
        pending=work;if(!deferred){beforeDispatch.run();work.run();}return true;
    }
    public void removeCallbacks(Runnable work){removed=pending==work;}
}""",
    "android/graphics/Rect.java": """package android.graphics;
public final class Rect{
    public int left,top,right,bottom;
    public boolean isEmpty(){return left>=right||top>=bottom;}
}""",
    "android/view/accessibility/AccessibilityWindowInfo.java": """package android.view.accessibility;
import org.json.*;
public final class AccessibilityWindowInfo{
    public static final int TYPE_APPLICATION=1;
    private final JSONObject node;
    AccessibilityWindowInfo(JSONObject node){this.node=node;}
    public boolean isActive(){return !node.optBoolean("inactive");}
    public boolean isFocused(){return !node.optBoolean("unfocused");}
    public int getType(){return node.optBoolean("system")?3:TYPE_APPLICATION;}
}""",
    "android/view/accessibility/AccessibilityNodeInfo.java": """package android.view.accessibility;
import android.graphics.Rect;import org.json.*;
public final class AccessibilityNodeInfo{
    private final JSONObject node;private final String pkg;
    public static Runnable beforeChild=()->{};public static int labels;
    public AccessibilityNodeInfo(JSONObject node,String pkg){this.node=node;this.pkg=pkg;}
    public CharSequence getPackageName(){return node.optBoolean("foreign")?"another.pkg":pkg;}
    public int getWindowId(){return node.optBoolean("other_window")?2:1;}
    public AccessibilityWindowInfo getWindow(){return new AccessibilityWindowInfo(node);}
    public int getInputType(){return node.optBoolean("input_field")?1:0;}
    public boolean isVisibleToUser(){return !node.optBoolean("hidden");}
    public boolean isPassword(){return node.optBoolean("password");}
    public boolean isEditable(){return node.optBoolean("editable");}
    public boolean isClickable(){return node.optBoolean("clickable");}
    public boolean isAccessibilityDataSensitive(){return node.optBoolean("sensitive");}
    public void getBoundsInScreen(Rect b){
        JSONArray a=node.optJSONArray("bounds");
        b.left=a==null?0:a.optInt(0);b.top=a==null?0:a.optInt(1);
        b.right=a==null?100:a.optInt(2);b.bottom=a==null?100:a.optInt(3);
    }
    public int getChildCount(){return node.has("children")?node.optJSONArray("children").length():0;}
    public AccessibilityNodeInfo getChild(int i){
        beforeChild.run();return new AccessibilityNodeInfo(node.optJSONArray("children").optJSONObject(i),pkg);
    }
    public String getText(){labels++;return node.optString("text");}
    public String getContentDescription(){return node.optString("description");}
    public String getViewIdResourceName(){return node.optString("id");}
}""",
    "com/asterion/control/ControlAccessibilityService.java": """package com.asterion.control;
import org.json.*;import android.os.*;import android.view.accessibility.AccessibilityNodeInfo;
final class ControlAccessibilityService{
    static ControlAccessibilityService active;String pkg="fixture.example";
    int dumps;JSONObject page;Runnable duringRead=()->{};Handler main=new Handler();
    AccessibilityNodeInfo getRootInActiveWindow(){
        dumps++;String before=pkg;duringRead.run();return new AccessibilityNodeInfo(page.optJSONObject("root"),before);
    }
    JSONObject visibleScreen(CaptureService.Frame frame){return ControlScreenContext.visibleScreen(this,main,frame);}
    JSONObject visibleScreen(CaptureService.Frame frame,java.util.function.BooleanSupplier stopped){return ControlScreenContext.visibleScreen(this,main,frame,stopped);}
}""",
    "com/asterion/control/CaptureService.java": """package com.asterion.control;
import android.os.SystemClock;
final class CaptureService{
    static final class Frame{
        final long capturedAtMs,capturedElapsedMs,generation;final byte[] jpeg;
        final int width,height,nativeWidth,nativeHeight;
        Frame(byte[] bytes,long elapsed,long epoch){this(bytes,elapsed,epoch,128,128,512,512);}
        Frame(byte[] bytes,long elapsed,long epoch,int width,int height,int nativeWidth,int nativeHeight){
            jpeg=bytes;capturedAtMs=elapsed+100000;capturedElapsedMs=elapsed;generation=epoch;
            this.width=width;this.height=height;this.nativeWidth=nativeWidth;this.nativeHeight=nativeHeight;
        }
        boolean fresh(long now,long limit){return now>=capturedElapsedMs&&now-capturedElapsedMs<limit;}
    }
    static Frame posted;static Runnable onRead=()->{};
    static ControlScreenContext.Session session;
    static ControlScreenContext.Session observationSession(Frame frame){
        if(!currentCaptureGeneration(frame)||!frame.fresh(SystemClock.now,2500))return null;
        if(session==null||session.generation!=frame.generation)session=new ControlScreenContext.Session(frame.generation);
        return session;
    }
    static Frame currentFrame(long ttl){
        Frame frame=posted;onRead.run();
        return frame!=null&&frame.fresh(SystemClock.now,ttl)?frame:null;
    }
    static boolean currentCaptureGeneration(Frame frame){return posted!=null&&frame.generation==posted.generation;}
    // Explicit synthetic native raster, independent of the JPEG preview.
    static final class ObservationLease {
        final Frame frame;final ControlScreenContext.Session owner;
        ObservationLease(Frame frame,ControlScreenContext.Session owner){this.frame=frame;this.owner=owner;}
        boolean authorized(){return owner==session&&currentCaptureGeneration(frame);}
        boolean current(){return authorized()&&frame.fresh(SystemClock.now,2500);}
    }
    static ObservationLease observationLease(Frame frame){
        ControlScreenContext.Session owner=observationSession(frame);return owner==null?null:new ObservationLease(frame,owner);
    }
    static int[] copyObservationRaster(Frame frame,long grant){
        if(frame!=posted||observationSession(frame)==null||(long)frame.nativeWidth*frame.nativeHeight>grant/4)return null;
        return new int[frame.nativeWidth*frame.nativeHeight];
    }
    static int[] copyObservationTile(Frame frame,int x,int y,int w,int h){
        if(frame!=posted||observationSession(frame)==null)throw new IllegalStateException("E_NATIVE_FRAME_REPLACED");
        return new int[w*h];
    }
}"""
}


@pytest.fixture(scope="module")
def screen_runner(tmp_path_factory):
    home = os.environ.get("ASTERION_JAVA_HOME", os.environ.get("JAVA_HOME", ""))
    javac = str(Path(home) / "bin/javac") if home else shutil.which("javac")
    java = str(Path(home) / "bin/java") if home else shutil.which("java")
    jar = os.environ.get("ASTERION_JSON_JAR", "")
    if not javac or not Path(javac).is_file() or not java or not Path(jar).is_file():
        pytest.skip("Set ASTERION_JAVA_HOME and ASTERION_JSON_JAR to run the screen context host tests")
    temp = tmp_path_factory.mktemp("screen-jpeg")
    sources = []
    for path, code in HOST.items():
        dest = temp / path
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(code, encoding="utf-8")
        sources.append(str(dest))
    sources += [str(ROOT / "android/app/src/main/java/com/asterion/control/ControlScreenContext.java"),
                str(ROOT / "android/app/src/main/java/com/asterion/control/NativeObservationTransport.java"),
                str(ROOT / "android/app/src/main/java/com/asterion/control/PhoneDisplayPolicy.java"),
                str(Path(__file__).with_name("ControlScreenContextTest.java"))]
    subprocess.run([javac, "-cp", jar, "-d", str(temp), *sources], check=True, timeout=60)
    return [java, "-Djava.awt.headless=true", "-cp", str(temp) + os.pathsep + jar,
            "com.asterion.control.ControlScreenContextTest"]


@pytest.mark.parametrize("case", [
    "no_grant", "expired", "revoke_during_read", "revoke_repeat", "stale_during_read",
    "revoke_accessibility", "foreground_switch", "private_subtree", "equal_luminance",
    "local_change", "no_redecode", "masked_frame", "motion", "opt_in", "cadence",
    "expired_notice", "new_grant", "replace_during_read", "concurrent_stop",
    "restricted_fields", "unfocused", "system_ui", "bounded_labels", "queued_revoke",
    "timed_out", "tree_revocation", "wide_tree", "main_caller",
    "delivery_gap", "measurement_cost", "frame_skew", "portrait", "landscape", "wrong_geometry",
])
def test_screen_observation(screen_runner, case):
    result = subprocess.run([*screen_runner, case], text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr
