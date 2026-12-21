"""Real store -> ControlAffect -> native presence draw commands, with host UI doubles only."""
import os
from pathlib import Path
import shutil
import subprocess

import pytest

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "android/app/src/main/java/com/asterion/control"

# Capture the geometry submitted to Canvas, not paint colors, pixels or frame rates.
# A controllable uptime makes skipped frames and quiet mode deterministic.
DOUBLES = {
    "android/content/Context.java": "package android.content; public class Context {}",
    "android/os/SystemClock.java": """package android.os;
public class SystemClock {public static long now=100; public static long uptimeMillis(){return now;}}""",
    "android/view/View.java": """package android.view;
public class View {
    public static final int IMPORTANT_FOR_ACCESSIBILITY_YES=1, VISIBLE=0;
    public int invalidations, delayed; public boolean shown=true;
    private CharSequence description;
    public View(android.content.Context context){}
    public void setMinimumWidth(int n){} public void setMinimumHeight(int n){}
    public int getWidth(){return 112;} public int getHeight(){return 160;}
    public void setContentDescription(CharSequence text){description=text;}
    public CharSequence getContentDescription(){return description;}
    public void setImportantForAccessibility(int value){} public void setFocusable(boolean b){}
    public void invalidate(){invalidations++;} public void postInvalidateDelayed(long ms){delayed++;}
    public boolean isShown(){return shown;} public int getWindowVisibility(){return VISIBLE;}
    protected void onDraw(android.graphics.Canvas c){}
}""",
    "android/graphics/Color.java": "package android.graphics; public class Color {public static final int WHITE=-1;}",
    "android/graphics/Shader.java": "package android.graphics; public class Shader {public static int created; public Shader(){created++;} public enum TileMode {CLAMP}}",
    "android/graphics/RadialGradient.java": """package android.graphics;
public class RadialGradient extends Shader {public RadialGradient(float x,float y,float r,int[] c,float[] p,TileMode t){}}""",
    "android/graphics/LinearGradient.java": """package android.graphics;
public class LinearGradient extends Shader {public LinearGradient(float x,float y,float a,float b,int[] c,float[] p,TileMode t){}}""",
    "android/graphics/Bitmap.java": """package android.graphics; public class Bitmap {
        public int getWidth(){return 40;} public int getHeight(){return 80;}
    }""",
    "android/graphics/RectF.java": """package android.graphics; public class RectF {
        public void set(float l,float t,float r,float b){}
    }""",
    "android/graphics/Paint.java": """package android.graphics;
public class Paint {
    public static final int ANTI_ALIAS_FLAG=1,FILTER_BITMAP_FLAG=2;
    public enum Align {CENTER}
    public void setTextSize(float size){} public void setTextAlign(Align a){} public float descent(){return 2;}
    public enum Style {FILL,STROKE} public enum Cap {ROUND} public enum Join {ROUND}
    public Paint(int flags){} public void setShader(Shader s){} public void setColor(int c){}
    public void setStyle(Style s){} public void setStrokeWidth(float w){}
    public void setStrokeCap(Cap c){} public void setStrokeJoin(Join j){}
}""",
    "android/graphics/Path.java": """package android.graphics;
public class Path {
    final java.util.List<Float> points=new java.util.ArrayList<>();
    public void reset(){points.clear();} public void close(){}
    public void moveTo(float x,float y){points.add(x);points.add(y);}
    public void lineTo(float x,float y){moveTo(x,y);}
    public void quadTo(float a,float b,float x,float y){moveTo(a,b);moveTo(x,y);}
    public void cubicTo(float a,float b,float c,float d,float x,float y){moveTo(a,b);quadTo(c,d,x,y);}
}""",
    "android/graphics/Canvas.java": """package android.graphics;
public class Canvas {
    public final java.util.List<Float> points=new java.util.ArrayList<>();
    public Bitmap bitmap; public String caption; public float baseline;
    public void drawBitmap(Bitmap b,Object unused,RectF r,Paint p){bitmap=b;}
    public void drawText(String t,float x,float y,Paint p){caption=t;baseline=y;}
    public void save(){} public void restore(){} public void translate(float x,float y){} public void scale(float x,float y){}
    public void rotate(float angle,float x,float y){points.add(angle);}
    public void drawPath(Path p,Paint paint){points.addAll(p.points);}
    public void drawOval(float x,float y,float a,float b,Paint p){java.util.Collections.addAll(points,x,y,a,b);}
    public void drawCircle(float x,float y,float r,Paint p){java.util.Collections.addAll(points,x,y,r);}
    public void drawRoundRect(float x,float y,float a,float b,float u,float v,Paint p){}
    public void drawArc(float x,float y,float a,float b,float u,float v,boolean useCenter,Paint p){}
}""",
    "com/asterion/control/DesignSystem.java": """package com.asterion.control;
class DesignSystem {static int dp(android.content.Context c,int v){return v;}}""",
}


def test_grounded_affect_reaches_presence_geometry(tmp_path):
    home = os.environ.get("ASTERION_JAVA_HOME") or os.environ.get("JAVA_HOME")
    javac = os.environ.get("JAVAC") or (str(Path(home) / "bin/javac") if home else shutil.which("javac"))
    java = os.environ.get("JAVA") or (str(Path(home) / "bin/java") if home else shutil.which("java"))
    jar = os.environ.get("CONTROL_JSON_JAR") or os.environ.get("ASTERION_JSON_JAR")
    if not javac or not java or not jar or not Path(jar).is_file():
        pytest.skip("JDK and CONTROL_JSON_JAR or ASTERION_JSON_JAR required")
    files = []
    for name, source in DOUBLES.items():
        path = tmp_path / "stubs" / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(source, encoding="utf-8")
        files.append(path)
    files.extend(SRC / (name + ".java") for name in (
        "ControlCognitiveStore", "ControlAffect", "ElysiumPlacement", "ElysiumPresenceView", "ElysiumFloatingView"
    ))
    files.append(Path(__file__).with_name("ElysiumPresenceViewTest.java"))
    classes = tmp_path / "classes"
    build = subprocess.run([javac, "-encoding", "UTF-8", "-cp", jar, "-d", classes, *files],
                           text=True, capture_output=True, timeout=60)
    assert build.returncode == 0, build.stdout + build.stderr
    result = subprocess.run([java, "-cp", str(classes) + os.pathsep + jar,
                             "com.asterion.control.ElysiumPresenceViewTest", tmp_path / "store"],
                            text=True, capture_output=True, timeout=60)
    assert result.returncode == 0, result.stdout + result.stderr
    assert "grounded presence assertions passed" in result.stdout
