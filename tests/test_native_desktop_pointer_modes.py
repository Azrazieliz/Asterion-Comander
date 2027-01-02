"""Actual owner gesture policy and physical inverse map; no Windows input."""
from pathlib import Path
import shutil
import subprocess
import pytest

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"

def test_selected_pane_target_and_hover_preserve_physical_geometry(tmp_path):
    if not shutil.which("javac") or not shutil.which("java"):pytest.skip("JVM toolchain unavailable")
    harness=tmp_path/"OwnerGestureCheck.java"
    harness.write_text("""package com.asterion.control;
public class OwnerGestureCheck {
 static void check(boolean value,String reason){if(!value)throw new AssertionError(reason);}
 public static void main(String[] args) {
   var v=new DesktopViewport();
   v.configure(1000,600,3840,2160);
   v.transform(750,300,750,300,3);
   int[] pane=v.point(750,300,3840,2160);
   int[] end=v.point(750,156,3840,2160);
   var wheel=DesktopPointerGesture.finish(DesktopPointerGesture.WHEEL,pane,end,0,-144,1);
   check(wheel.action().equals("scroll")&&wheel.amount()==-3,"owner swipes up to scroll content down");
   check(wheel.x()==pane[0]&&wheel.y()==pane[1]&&wheel.x()!=v.point(500,300,3840,2160)[0],"wheel uses selected off-center physical pane");
   var down=DesktopPointerGesture.finish(DesktopPointerGesture.WHEEL,pane,end,0,96,2);
   check(down.amount()==1,"density independent direction");
   check(DesktopPointerGesture.finish(DesktopPointerGesture.WHEEL,pane,end,80,40,1)==null,"horizontal swipe does not scroll");
   check(DesktopPointerGesture.finish(DesktopPointerGesture.WHEEL,pane,end,0,3,1)==null,"tap in wheel mode has no effect");
   check(DesktopPointerGesture.finish(DesktopPointerGesture.WHEEL,pane,null,0,-100,1).x()==pane[0],"end outside raster does not shift original wheel anchor");
   var hover=DesktopPointerGesture.finish(DesktopPointerGesture.HOVER,pane,end,0,-144,1);
   check(hover.action().equals("move")&&hover.x()==end[0]&&hover.y()==end[1],"hover move does not click or drag");
   var tapHover=DesktopPointerGesture.finish(DesktopPointerGesture.HOVER,pane,pane,0,0,1);
   check(tapHover.action().equals("move"),"tap moves pointer for contextual tooltip");
   check(DesktopPointerGesture.finish(DesktopPointerGesture.HOVER,pane,null,0,1,1)==null,"hover outside raster not dispatched");
   var drag=DesktopPointerGesture.finish(DesktopPointerGesture.LEFT,pane,end,0,-144,1);
   check(drag.action().equals("drag")&&drag.x()==pane[0]&&drag.toY()==end[1],"ordinary left drag retained");
   check(DesktopPointerGesture.finish(DesktopPointerGesture.LEFT,pane,pane,1,1,1).action().equals("click"),"left click retained");
   check(DesktopPointerGesture.finish(DesktopPointerGesture.RIGHT,pane,pane,1,1,1).action().equals("right_click"),"right click retained");
   check(DesktopPointerGesture.finish(DesktopPointerGesture.DOUBLE,pane,pane,1,1,1).action().equals("double_click"),"double click retained");
   check(DesktopPointerGesture.finish(DesktopPointerGesture.RIGHT,pane,end,0,-144,1)==null,"right mode cannot silently emit left drag");
   check(DesktopPointerGesture.finish(DesktopPointerGesture.HOVER,null,end,0,1,1)==null,"no original coordinate, no operation");
   check(DesktopPointerGesture.finish(DesktopPointerGesture.WHEEL,pane,end,Double.NaN,100,1)==null,"invalid gesture rejected");
 }
}
""",encoding="utf-8")
    subprocess.run(["javac","-d",str(tmp_path),str(SRC/"DesktopViewport.java"),str(SRC/"DesktopPointerGesture.java"),str(harness)],check=True,timeout=30)
    subprocess.run(["java","-cp",str(tmp_path),"com.asterion.control.OwnerGestureCheck"],check=True,timeout=20)


def test_native_integration_keeps_original_frame_and_no_multitouch_dispatch():
    native=(SRC/"WindowsRemoteActivity.java").read_text()
    touch=native[native.index("private boolean touch("):native.index("private void action(")]
    assert "gestureMode=tapMode" in touch
    assert "DesktopPointerGesture.finish(gestureMode,start,end" in touch
    assert "current.dispatch(p,gestureFrame,gestureTime)" in touch
    assert "if(multiTouch||event.getPointerCount()>1)" in touch
    assert "gestureStart=null;" in touch
    assert 'if("scroll".equals(command.action()))p.put("amount",command.amount())' in touch
    assert "frameId<=afterInputFloor" in native and "pending!=null" in native
