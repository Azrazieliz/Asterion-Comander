"""Frame-bound physical pointer/chord dispatch; all OS effects are inert fixtures."""
from pathlib import Path
import os
import shutil
import subprocess
import threading
import time
from types import SimpleNamespace
from unittest.mock import patch

from fastapi import FastAPI, HTTPException
from fastapi.testclient import TestClient
from asterion_remote import live_stream
from asterion_remote.windows_pointer_keys import (
    InputState, InputNotAdmitted, dispatch_bound, INPUT_MOUSE, INPUT_KEYBOARD,
    KEYEVENTF_KEYUP, KEYEVENTF_EXTENDEDKEY, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP,
)

ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"

class State:
    def __init__(self):
        self.events=[];self.keys=set();self.buttons=set()
    def plan_keys(self,keys):return list(keys)
    def key_held(self,key):return key in self.keys
    def foreign_modifier_held(self,owned):return any(key in self.keys and key not in owned for key in ("ctrl","shift","alt","winleft"))
    def press_key(self,key):self.events.append(("down",key));self.keys.add(key)
    def release_key(self,key):self.events.append(("up",key));self.keys.remove(key)
    def button_held(self,button):return button in self.buttons
    def press_button(self,button):self.events.append(("down_button",button));self.buttons.add(button)
    def release_button(self,button):self.events.append(("up_button",button));self.buttons.remove(button)
    def move(self,x,y):self.events.append(("move",x,y))
    def scroll(self,amount):self.events.append(("scroll",amount))


def test_owned_chord_and_drag_withdrawal_and_release():
    state=State();allowed=True
    def check():
        if not allowed:raise HTTPException(409,"Original frame authority retired")
    def revoke(_duration):
        nonlocal allowed
        allowed=False
    try:dispatch_bound(None,"hotkey",keys=["ctrl","s"],authorized=check,state=state,pause=revoke)
    except HTTPException:pass
    else:raise AssertionError("Withdrawn chord completed")
    assert state.events==[("down","ctrl"),("up","ctrl")] and not state.keys
    state=State();allowed=True
    try:dispatch_bound(None,"drag",x=5,y=6,to_x=40,to_y=45,seconds=.1,
                       authorized=check,state=state,pause=revoke,clock=lambda:0)
    except HTTPException:pass
    else:raise AssertionError("Withdrawn drag completed")
    assert state.events==[("move",5,6),("down_button","left"),("up_button","left")] and not state.buttons
    state=State();allowed=True;state.keys.add("ctrl")
    try:dispatch_bound(None,"hotkey",keys=["ctrl","s"],authorized=check,state=state,pause=lambda _:None)
    except RuntimeError:pass
    else:raise AssertionError("Owner-held key accepted")
    assert not state.events and state.keys=={"ctrl"}
    state=State();state.keys.add("shift")
    try:dispatch_bound(None,"press",keys=["s"],authorized=check,state=state,pause=lambda _:None)
    except RuntimeError:pass
    else:raise AssertionError("Owner-held foreign modifier altered request")
    assert not state.events and state.keys=={"shift"}
    state=State()
    def reject(key):
        if key=="s":raise InputNotAdmitted("none admitted")
        State.press_key(state,key)
    state.press_key=reject
    try:dispatch_bound(None,"hotkey",keys=["ctrl","s"],authorized=check,state=state,pause=lambda _:None)
    except InputNotAdmitted:pass
    else:raise AssertionError("Partially refused chord accepted")
    assert state.events==[("down","ctrl"),("up","ctrl")]
    state=State();result=dispatch_bound(None,"hotkey",keys=["ctrl","shift","s"],authorized=check,state=state,pause=lambda _:None)
    assert result=={"ok":True,"target_state_verified":False}
    assert state.events==[("down","ctrl"),("down","shift"),("down","s"),("up","s"),("up","shift"),("up","ctrl")]


def test_native_owned_events_use_actual_mapping_count_and_release_only():
    state=InputState.__new__(InputState)
    state.pg=SimpleNamespace(failSafeCheck=lambda:None)
    state.mapping={"ctrl":0x11,"s":0x53,"1":0x131,"winleft":0x5b}
    state.swapped=True
    assert state.plan_keys(["ctrl","1"])==[0x11,0x10,0x31]
    assert state.plan_keys(["ctrl","s"])==[0x11,0x53]
    events=[];held=set()
    state.async_state=lambda key:0x8000 if key in held else 0
    def send(size,batch,abi):
        assert size==1
        event=batch[0]
        if event.type==INPUT_KEYBOARD:
            code,flags=event.u.ki.wVk,event.u.ki.dwFlags
            events.append(("key",code,flags))
            if flags&KEYEVENTF_KEYUP:held.discard(code)
            else:held.add(code)
        elif event.type==INPUT_MOUSE:
            flags=event.u.mi.dwFlags;events.append(("mouse",flags))
            if flags==MOUSEEVENTF_RIGHTDOWN:held.add(2)
            elif flags==MOUSEEVENTF_RIGHTUP:held.discard(2)
        return 1
    state.send=send
    state.press_key(0x5b);state.release_key(0x5b)
    state.press_button("left");state.release_button("left")
    assert events==[("key",0x5b,KEYEVENTF_EXTENDEDKEY),("key",0x5b,KEYEVENTF_EXTENDEDKEY|KEYEVENTF_KEYUP),
                    ("mouse",MOUSEEVENTF_RIGHTDOWN),("mouse",MOUSEEVENTF_RIGHTUP)]
    assert not held
    state.send=lambda *_:0
    try:state.press_key(0x53)
    except InputNotAdmitted:pass
    else:raise AssertionError("Native input count mismatch accepted")


def test_bound_chord_disconnect_observed_even_when_video_capture_stalls():
    key="owner-fixture-"+"x"*40
    binding={"index":1,"left":0,"top":0,"width":32,"height":24}
    first_capture=True;video_release=threading.Event();admitted=threading.Event();advance=threading.Event();finished=threading.Event()
    state=State()
    def capture(monitor):
        nonlocal first_capture
        if first_capture:first_capture=False
        else:video_release.wait(5)
        return b'\xff\xd8mock\xff\xd9'
    def execute(payload,preflight,continuation):
        preflight()
        def pause(_):
            admitted.set();advance.wait(5)
        try:return dispatch_bound(None,"hotkey",keys=payload["keys"],authorized=continuation,state=state,pause=pause)
        finally:finished.set()
    app=FastAPI();live_stream.install_stream(app,capture,lambda _:{"ok":False},
                        lambda:{"items":[binding]},desktop_input_bound=execute)
    try:
        with patch.object(live_stream,"configured_token",lambda:key),patch.object(live_stream,"is_authorized",lambda _:False),TestClient(app) as client:
            with client.websocket_connect("/api/v1/stream/desktop") as ws:
                ws.send_json({"token":key,"monitor":1,"fps":5,"monitor_binding":binding});ws.receive_json()
                seq=int.from_bytes(ws.receive_bytes()[:8],"big")
                ws.send_json({"type":"input","id":"original-chord","frame_id":seq,"payload":{"action":"hotkey","monitor":1,"keys":["ctrl","s"]}})
                assert admitted.wait(3)
                ws.close();time.sleep(.12);advance.set()
            assert finished.wait(3)
            assert state.events==[("down","ctrl"),("up","ctrl")] and not state.keys
    finally:
        advance.set();video_release.set()


def test_native_key_selection_supports_explicit_chords_and_functions(tmp_path):
    jdk=os.environ.get("CONTROL_JDK")
    java=str(Path(jdk)/"bin/java") if jdk else shutil.which("java")
    javac=str(Path(jdk)/"bin/javac") if jdk else shutil.which("javac")
    if not java or not javac:
        import pytest
        pytest.skip("JDK required")
    activity=(SRC/"WindowsRemoteActivity.java").read_text()
    assert "current!=original||!fresh()||original.pending!=null" in activity
    assert 'key(chord.length==1?"press":"hotkey",chord)' in activity
    harness=tmp_path/"ChordCheck.java"
    harness.write_text(r'''
package com.asterion.control;
class ChordCheck {
 static void require(boolean valid){if(!valid)throw new AssertionError();}
 public static void main(String[] args){
  require(java.util.Arrays.equals(DesktopKeyChord.keys(new boolean[]{true,true,false,false},"s"),new String[]{"ctrl","shift","s"}));
  require(java.util.Arrays.equals(DesktopKeyChord.keys(new boolean[]{false,false,false,true},"winleft"),new String[]{"winleft"}));
  require(java.util.Arrays.equals(DesktopKeyChord.keys(new boolean[]{false,false,true,false},"f4"),new String[]{"alt","f4"}));
  require(DesktopKeyChord.KEYS.contains("f24")&&DesktopKeyChord.KEYS.contains("pageup")&&DesktopKeyChord.KEYS.contains("apps"));
  try{DesktopKeyChord.keys(new boolean[]{false,false,false,false},"arbitrary command");throw new AssertionError();}
  catch(IllegalArgumentException expected){}
  System.out.println("Native exact physical chord selection passed");
 }
}
''',encoding="utf-8")
    subprocess.run([javac,"-d",str(tmp_path),str(SRC/"DesktopKeyChord.java"),str(harness)],check=True,timeout=30)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.ChordCheck"],check=True,timeout=15)
