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
import java.io.*;import java.awt.image.BufferedImage;import javax.imageio.ImageIO;
public final class BitmapFactory{
    public static final class Options{public int outWidth,outHeight,inSampleSize=1;public boolean inJustDecodeBounds;}
    public static int decodes=0;
    public static Bitmap decodeByteArray(byte[] jpeg,int offset,int length,Options options){
        try{
            BufferedImage image=ImageIO.read(new ByteArrayInputStream(jpeg,offset,length));
            if(image==null)return null;
            options.outWidth=image.getWidth();options.outHeight=image.getHeight();
            if(options.inJustDecodeBounds)return null;
            if(options.inSampleSize!=1)throw new AssertionError("Fixture expects no subsampling");
            decodes++;return new Bitmap(image);
        }catch(IOException invalid){throw new AssertionError(invalid);}
    }
}""",
    "com/asterion/control/ControlAccessibilityService.java": """package com.asterion.control;
import org.json.*;
final class ControlAccessibilityService{
    static ControlAccessibilityService active;String pkg="fixture.example";
    int dumps;JSONObject page;Runnable duringRead=()->{};
    JSONObject dump(){dumps++;duringRead.run();return page;}
    String currentPackage(){return pkg;}
}""",
    "com/asterion/control/CaptureService.java": """package com.asterion.control;
import android.os.SystemClock;
final class CaptureService{
    static final class Frame{
        final long capturedAtMs,capturedElapsedMs,generation;final byte[] jpeg;
        final int width=128,height=128,nativeWidth=512,nativeHeight=512;
        Frame(byte[] bytes,long elapsed,long epoch){
            jpeg=bytes;capturedAtMs=elapsed+100000;capturedElapsedMs=elapsed;generation=epoch;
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
                str(Path(__file__).with_name("ControlScreenContextTest.java"))]
    subprocess.run([javac, "-cp", jar, "-d", str(temp), *sources], check=True, timeout=60)
    return [java, "-Djava.awt.headless=true", "-cp", str(temp) + os.pathsep + jar,
            "com.asterion.control.ControlScreenContextTest"]


@pytest.mark.parametrize("case", [
    "no_grant", "expired", "revoke_during_read", "revoke_repeat", "stale_during_read",
    "revoke_accessibility", "foreground_switch", "private_subtree", "equal_luminance",
    "local_change", "no_redecode", "masked_frame", "motion", "opt_in", "cadence",
    "expired_notice", "new_grant", "replace_during_read", "concurrent_stop",
])
def test_screen_observation(screen_runner, case):
    result = subprocess.run([*screen_runner, case], text=True, capture_output=True, timeout=10)
    assert result.returncode == 0, result.stdout + result.stderr
