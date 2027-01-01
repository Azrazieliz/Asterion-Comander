"""Actual JVM viewport/draft policies and web viewport math, no owner input."""
from pathlib import Path
import subprocess
import shutil
import pytest

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"

def test_desktop_viewport_and_acknowledged_draft_jvm(tmp_path):
    if not shutil.which("javac") or not shutil.which("java"):
        pytest.skip("JVM toolchain unavailable")
    harness=tmp_path/"RemoteCheck.java"
    harness.write_text("""package com.asterion.control;
public class RemoteCheck {
  static void check(boolean b,String why){if(!b)throw new AssertionError(why);}
  public static void main(String[] args){
    DesktopViewport v=new DesktopViewport();
    v.configure(1000,1000,1000,500);
    check(v.point(500,100,2000,1000)==null,"letterbox");
    int[] center=v.point(500,500,2000,1000);
    check(center[0]==1000&&center[1]==500,"fit");
    v.transform(750,500,750,500,2);
    int[] focused=v.point(750,500,2000,1000);
    check(focused[0]==1500&&focused[1]==500,"pinch anchor");
    check(v.zoom==2&&v.tx==-250,"pinch translation");
    v.transform(500,500,800,550,1);
    check(v.tx==50&&v.ty==0,"two-finger pan bounds");
    check(v.point(-1,400,2000,1000)==null,"outside clipped viewport");
    v.transform(500,500,500,500,100);
    check(v.zoom==5,"maximum");
    check(!v.configure(1000,1000,1000,500)&&v.zoom==5,"same geometry retained");
    v.configure(500,1000,1000,500);
    check(v.zoom==1&&v.tx==0&&v.ty==0,"geometry change resets");
    DesktopViewport physical=new DesktopViewport();
    physical.configure(1000,1000,3840,2160);
    long memory=256L*1024*1024;
    check(DesktopViewport.decodeSample(3840,2160,physical.scale(),memory)==4,"fit preview");
    physical.transform(750,500,750,500,4);
    check(DesktopViewport.decodeSample(3840,2160,physical.scale(),memory)==1,"pinch restores original 4K detail");
    int[] originalTarget=physical.point(750,500,3840,2160);
    check(originalTarget[0]==2880&&originalTarget[1]==1080,"physical pinch anchor");
    check(physical.sampledScaleX(1920)==2*physical.sampledScaleX(3840),"sample affects only image matrix");
    check(physical.sampledScaleY(1080)==2*physical.sampledScaleY(2160),"sample affects only image matrix");
    check(!physical.configure(1000,1000,3840,2160)&&physical.zoom==4,"original geometry stable after sample change");
    int[] resizedTarget=physical.point(750,500,3840,2160);
    check(java.util.Arrays.equals(originalTarget,resizedTarget),"physical target unchanged after decode refinement");
    check(DesktopViewport.decodeSample(3840,2160,physical.scale(),64L*1024*1024)==2,"low memory remains bounded");
    check(DesktopViewport.decodeSample(3840,2160,0,memory)==2,"initial frame bounded");
    check(physical.point(500,500,3840,2160)[0]!=1920,"panned scroll anchor follows visible view");
    DesktopTextDraft d=new DesktopTextDraft("! § é\\\\n",7);
    check(d.consume(d.value,7,true),"acknowledged exact draft");
    check(!d.consume(d.value,7,false),"failed retained");
    check(!d.consume(d.value,8,true),"newer draft retained");
    check(!d.consume("changed",7,true),"changed retained");
    DesktopTextDraft big=new DesktopTextDraft("a".repeat(131072),8);
    check(big.ackTimeout()>7000,"long acknowledgement budget");
    check(new DesktopTextDraft("a".repeat(200000),9).value.length()==200000,"unbounded draft");
  }
}""",encoding="utf-8")
    subprocess.run(["javac","-d",str(tmp_path),str(SRC/"DesktopViewport.java"),str(SRC/"DesktopTextDraft.java"),str(harness)],check=True,timeout=30)
    subprocess.run(["java","-cp",str(tmp_path),"com.asterion.control.RemoteCheck"],check=True,timeout=20)

def test_web_pinch_and_pan_math(tmp_path):
    if not shutil.which("node"):
        pytest.skip("Node toolchain unavailable")
    source=(ROOT/"asterion_remote/static/app.js").read_text(encoding="utf-8")
    start=source.index("function desktopZoomTransform(")
    end=source.index("function applyDesktopZoom(",start)
    script=tmp_path/"zoom.js"
    script.write_text(source[start:end]+"""
const a=desktopZoomTransform({zoom:1,x:0,y:0},250,0,250,0,2,1000,500,1000,1000);
if(a.zoom!==2||a.x!==-250||a.y!==0)throw Error('anchored zoom');
const b=desktopZoomTransform(a,0,0,300,50,1,1000,500,1000,1000);
if(b.x!==50||b.y!==0)throw Error('clamped pan');
const c=desktopZoomTransform(b,0,0,0,0,999,1000,500,1000,1000);
if(c.zoom!==5)throw Error('max zoom');
const d=desktopZoomTransform(c,0,0,0,0,.001,1000,500,1000,1000);
if(d.zoom!==1||d.x!==0||d.y!==0)throw Error('fit');
if(desktopZoomTransform(d,0,0,0,0,NaN,1000,500,1000,1000)!==d)throw Error('invalid scale');
""",encoding="utf-8")
    subprocess.run(["node","--check",str(ROOT/"asterion_remote/static/app.js")],check=True,timeout=30)
    subprocess.run(["node",str(script)],check=True,timeout=20)

def test_both_remote_paths_use_local_pinch_and_exact_acknowledgement():
    native=(SRC/"WindowsRemoteActivity.java").read_text(encoding="utf-8")
    web=(ROOT/"asterion_remote/static/app.js").read_text(encoding="utf-8")
    html=(ROOT/"asterion_remote/static/index.html").read_text(encoding="utf-8")
    assert "MotionEvent.ACTION_POINTER_DOWN" in native and "viewport.transform(" in native
    assert "submitted.consume(quickText.getText().toString(),draftRevision,true)" in native
    assert "viewport.point(event.getX(),event.getY()" in native
    assert "desktopZoomTransform(desktopZoom" in web and "if(multi){pressed=null;" in web
    assert "revision===desktopDraftRevision" in web and "result?.ok!==true" in web
    assert 'maxlength=' not in html.split('id="desktop-text"',1)[1].split('>',1)[0]
