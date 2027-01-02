"""Authenticated same-view recovery through the existing desktop relay."""
from pathlib import Path
import asyncio
import base64
import json
import os
import shutil
import subprocess
import threading
from unittest.mock import patch

from fastapi import FastAPI
from fastapi.testclient import TestClient
from starlette.websockets import WebSocketDisconnect
from asterion_remote import cellular_ingress, native_desktop_relay as relay
from asterion_remote.desktop_view_continuity import HEADER

PHONE="paired-phone-"+"p"*40
WINDOWS="paired-windows-"+"w"*40
VIEW="a"*32
BINDING={"index":1,"left":0,"top":0,"width":32,"height":24}
INITIAL={"token":WINDOWS,"monitor":1,"fps":5,"monitor_binding":BINDING}
ROOT=Path(__file__).resolve().parents[1]
SRC=ROOT/"android/app/src/main/java/com/asterion/control"


def test_exact_desktop_continuity_header_only_on_native_desktop():
    def upgrade(path,view=None):
        headers=[f"GET {path} HTTP/1.1","Host: control.example.org:8996","Upgrade: websocket",
                 "Connection: Upgrade","Sec-WebSocket-Key: "+base64.b64encode(b"a"*16).decode(),
                 "Sec-WebSocket-Version: 13","Authorization: Bearer "+PHONE]
        if view is not None:headers.append("X-Asterion-Desktop-View: "+view)
        return ("\r\n".join(headers)+"\r\n\r\n").encode()
    admitted=cellular_ingress.allowed_upgrade(upgrade("/phone/desktop",VIEW+".2"),PHONE,"control.example.org")
    assert b"X-Asterion-Desktop-View: "+(VIEW+".2").encode()+b"\r\n" in admitted
    assert b"X-Asterion-Desktop-View:" not in cellular_ingress.allowed_upgrade(upgrade("/phone/desktop"),PHONE,"control.example.org")
    for path,view in (("/phone/live",VIEW+".2"),("/phone/display",VIEW+".2"),
                      ("/phone/desktop",VIEW+".0"),("/phone/desktop",VIEW+".01"),
                      ("/phone/desktop",VIEW+".9223372036854775808")):
        try:cellular_ingress.allowed_upgrade(upgrade(path,view),PHONE,"control.example.org")
        except ValueError:pass
        else:raise AssertionError("Unexpected continuity admitted")


def test_same_exact_view_successor_closes_old_worker_without_replay():
    events=[]
    opened=threading.Event()
    entered=threading.Event()
    class Worker:
        def __init__(self,index):self.index=index
        async def __aenter__(self):
            events.append(("open",self.index))
            if self.index==2:assert ("closed",1) in events
            return self
        async def __aexit__(self,*_):events.append(("closed",self.index))
        async def send(self,message):
            row=json.loads(message)
            if set(row)==set(INITIAL):
                assert row==INITIAL
                events.append(("initial",self.index))
                if self.index==1:opened.set()
                else:entered.set()
            else:events.append(("input",self.index,row["id"]))
        def __aiter__(self):return self
        async def __anext__(self):
            await asyncio.Event().wait()
            raise StopAsyncIteration
    count=0
    def connect(*_a,**_k):
        nonlocal count
        count+=1
        return Worker(count)
    def headers(view):return {"Authorization":"Bearer "+PHONE,HEADER:view}
    app=FastAPI();app.include_router(relay.router)
    with patch.object(relay,"load_registered_phone",lambda:{"token":PHONE}),patch.object(relay,"connect",connect),patch.object(relay,"AUTH_RECHECK_SECONDS",.01):
        with TestClient(app) as client:
            with client.websocket_connect("/phone/desktop",headers=headers(VIEW+".1")) as old:
                old.send_json(INITIAL);assert opened.wait(1)
                # The worker may have consumed this input; neither relay
                # nor the replacement transport can reissue it.
                old.send_json({"type":"input","id":"original","frame_id":1,"payload":{"action":"click","monitor":1}})
                import time
                deadline=time.monotonic()+1
                while ("input",1,"original") not in events and time.monotonic()<deadline:time.sleep(.01)
                assert ("input",1,"original") in events
                for view in (VIEW+".1","b"*32+".2"):
                    try:
                        with client.websocket_connect("/phone/desktop",headers=headers(view)):raise AssertionError("Unrelated viewer admitted")
                    except WebSocketDisconnect as rejected:assert rejected.code==1013
                with client.websocket_connect("/phone/desktop",headers=headers(VIEW+".2")) as wrong:
                    wrong.send_json(dict(INITIAL,token="different-windows-"+"z"*40))
                    try:wrong.receive_text()
                    except WebSocketDisconnect as rejected:assert rejected.code==1008
                    else:raise AssertionError("Replacement Windows identity admitted")
                assert count==1 and ("closed",1) not in events
                with client.websocket_connect("/phone/desktop",headers=headers(VIEW+".3")) as new:
                    assert dict((k.lower(),v) for k,v in new.extra_headers).get(HEADER.encode())==(VIEW+".3").encode()
                    new.send_json(INITIAL)
                    assert entered.wait(1)
                    try:old.receive_text()
                    except WebSocketDisconnect as stopped:assert stopped.code==1012
                    else:raise AssertionError("Original viewer did not retire")
                    assert events==[("open",1),("initial",1),("input",1,"original"),("closed",1),("open",2),("initial",2)]
                    assert relay._ACTIVE
        assert not relay._ACTIVE and relay._ACTIVE_SLOT is None and relay._PENDING_SLOT is None


def test_view_identity_retains_only_current_attempt_and_legacy_negotiation(tmp_path):
    jdk=os.environ.get("CONTROL_JDK")
    java=str(Path(jdk)/"bin/java") if jdk else shutil.which("java")
    javac=str(Path(jdk)/"bin/javac") if jdk else shutil.which("javac")
    if not java or not javac:
        import pytest
        pytest.skip("JDK required")
    activity=(SRC/"WindowsRemoteActivity.java").read_text()
    assert activity.index("SSLSocket legacy=dialRoute(false)")<activity.index("sendJson(new JSONObject().put(\"token\",windows)")
    assert "viewContinuity.mayFallbackBeforeInitial(viewAttempt)" in activity
    assert "uncertainInput||connection!=null&&connection.pending!=null" in activity
    source=tmp_path/"ViewCheck.java"
    source.write_text(r'''
package com.asterion.control;
class ViewCheck {
 static void require(boolean valid){if(!valid)throw new AssertionError();}
 public static void main(String[] args){
    DesktopViewContinuity one=new DesktopViewContinuity();
    String a=one.nextAttempt();require(one.offer(a)&&one.mayFallbackBeforeInitial(a));
    one.negotiated(a,true);require(!one.mayFallbackBeforeInitial(a));
    DesktopViewContinuity rotated=new DesktopViewContinuity();rotated.restore(one.snapshot());
    String b=rotated.nextAttempt();require(b.equals(a.substring(0,32)+".2")&&!rotated.mayFallbackBeforeInitial(b));
    rotated.negotiated(a,false);require(rotated.offer(b));
    rotated.resetIdentity();String c=rotated.nextAttempt();require(!c.startsWith(a.substring(0,32))&&rotated.mayFallbackBeforeInitial(c));
    rotated.negotiated(c,false);String d=rotated.nextAttempt();require(!rotated.offer(d));
    rotated.reprobe();require(rotated.offer(d)&&rotated.mayFallbackBeforeInitial(d));
    System.out.println("Same-view rotation, monotonic attempts, stale acknowledgement rejection, pairing reset and pre-initial legacy fallback passed");
 }
}
''',encoding="utf-8")
    subprocess.run([javac,"-d",str(tmp_path),str(SRC/"DesktopViewContinuity.java"),str(source)],check=True,timeout=30)
    subprocess.run([java,"-cp",str(tmp_path),"com.asterion.control.ViewCheck"],check=True,timeout=15)
