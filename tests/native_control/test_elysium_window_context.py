"""The non-activity window requires a display-associated context on Android R+."""
import shutil
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
SRC = ROOT / "android/app/src/main/java/com/asterion/control"
STUBS = {
    "android/os/Build.java": "package android.os; public class Build {public static class VERSION {public static int SDK_INT;}}",
    "android/view/Display.java": "package android.view; public class Display {public static final int DEFAULT_DISPLAY=0;}",
    "android/view/WindowManager.java": "package android.view; public class WindowManager {public static class LayoutParams {public static final int TYPE_APPLICATION_OVERLAY=2038;}}",
    "android/hardware/display/DisplayManager.java": """package android.hardware.display;
public class DisplayManager { public android.view.Display display = new android.view.Display();
 public android.view.Display getDisplay(int id){if(id!=0)throw new AssertionError();return display;}}""",
    "android/content/Context.java": """package android.content;
import android.view.Display; import android.hardware.display.DisplayManager;
public class Context {
 public DisplayManager dm = new DisplayManager();public boolean hasDisplay,hasWindow;
 public <T>T getSystemService(Class<T> type){if(type!=DisplayManager.class)throw new AssertionError();return type.cast(dm);}
 public Context createDisplayContext(Display d){if(d==null||d!=dm.display||hasDisplay)throw new AssertionError();
 Context c=new Context();c.hasDisplay=true;return c;}
 public Context createWindowContext(int type,Object options){if(!hasDisplay||hasWindow||type!=2038)throw new AssertionError();
 Context c=new Context();c.hasDisplay=true;c.hasWindow=true;return c;}
}""",
    "com/asterion/control/WindowContextHost.java": """package com.asterion.control;
import android.os.Build; import android.content.Context;
public class WindowContextHost {
 public static void main(String[] args) {
  Context service=new Context();
  Build.VERSION.SDK_INT=29;if(ElysiumWindowContext.create(service)!=service)throw new AssertionError();
  for(int api:new int[]{30,31,35,37}){Build.VERSION.SDK_INT=api;
   Context visual=ElysiumWindowContext.create(service);if(visual==service||!visual.hasWindow)throw new AssertionError();}
  service.dm.display=null; assertRefused(service);service.dm=null;assertRefused(service);
 }
 static void assertRefused(Context c){try{ElysiumWindowContext.create(c);throw new AssertionError();}
 catch(IllegalStateException expected){}}
}""",
}


def test_application_overlay_window_context(tmp_path):
    javac, java = shutil.which("javac"), shutil.which("java")
    if not javac or not java:
        pytest.skip("JDK required")
    files = []
    for name, content in STUBS.items():
        path = tmp_path / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(content, encoding="utf-8")
        files.append(path)
    subprocess.run([javac, "-d", tmp_path, SRC / "ElysiumWindowContext.java", *files], check=True)
    subprocess.run([java, "-cp", tmp_path, "com.asterion.control.WindowContextHost"], check=True)
