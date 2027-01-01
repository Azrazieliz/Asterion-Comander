"""Behavioral bound desktop stream and exact public upgrade coverage."""
import io
import struct
import threading
import time
from fastapi import FastAPI
from fastapi.testclient import TestClient
from PIL import Image
from asterion_remote import live_stream, cellular_ingress, native_desktop_relay
from test_selfhosted_cellular_ingress import request, TOKEN, HOST

KEY="test-windows-bearer-"+"x"*40
BINDING={"index":1,"left":-1920,"top":0,"width":32,"height":24}


def test_only_exact_authenticated_desktop_upgrade():
    assert b"GET /phone/desktop HTTP/1.1\r\n" in cellular_ingress.allowed_upgrade(request("/phone/desktop"),TOKEN,HOST)
    import pytest
    for bad in ("/phone/desktop?other=1","/phone/desktop/","/api/v1/stream/desktop"):
        with pytest.raises(ValueError):
            cellular_ingress.allowed_upgrade(request(bad),TOKEN,HOST)
    with pytest.raises(PermissionError):
        cellular_ingress.allowed_upgrade(request("/phone/desktop",token="b"*64),TOKEN,HOST)


def test_bound_stream_uses_real_display_frame_and_binds_input(monkeypatch):
    monkeypatch.setattr(live_stream,"configured_token",lambda:KEY)
    monkeypatch.setattr(live_stream,"is_authorized",lambda _:False)
    rows=[dict(BINDING)]
    sent=[]
    image=io.BytesIO()
    Image.new("RGB",(32,24),(12,34,56)).save(image,format="JPEG")
    def capture(monitor):
        assert monitor==1
        return image.getvalue()
    def execute(payload):
        sent.append(payload)
        return {"ok":True}
    app=FastAPI()
    live_stream.install_stream(app,capture,execute,lambda:{"items":rows})
    initial={"token":KEY,"monitor":1,"fps":5,"monitor_binding":BINDING}
    with TestClient(app) as client:
        with client.websocket_connect("/api/v1/stream/desktop") as ws:
            ws.send_json(initial)
            assert ws.receive_json()=={"type":"stream_binding","monitor":BINDING,"post_input_frame_v1":True}
            frame=ws.receive_bytes()
            seq=struct.unpack(">Q",frame[:8])[0]
            assert seq==1 and Image.open(io.BytesIO(frame[8:])).size==(32,24)
            payload={"action":"click","monitor":1,"x":10,"y":10}
            ws.send_json({"type":"input","id":"one","frame_id":seq,"payload":payload})
            while True:
                event=ws.receive()
                if "text" in event:
                    import json
                    ack=json.loads(event["text"])
                    if ack.get("type")=="input_ack":break
            assert ack["ok"] and ack["id"]=="one"
            assert sent==[dict(payload,expected_monitor=BINDING)]
            ws.send_json({"type":"input","id":"two","frame_id":0,"payload":payload})
            while True:
                event=ws.receive()
                if "text" in event:
                    ack=json.loads(event["text"])
                    if ack.get("type")=="input_ack":break
            assert not ack["ok"] and len(sent)==1


def test_reverse_desktop_handshake_requires_exact_monitor_and_existing_bearer():
    initial={"token":KEY,"monitor":1,"fps":8,"monitor_binding":BINDING}
    assert native_desktop_relay.valid_initial(initial)
    assert not native_desktop_relay.valid_initial(dict(initial,monitor=2))
    assert not native_desktop_relay.valid_initial(dict(initial,token=""))
    assert not native_desktop_relay.valid_initial(dict(initial,destination="example.test"))


def test_actual_jvm_fit_center_mapping(tmp_path):
    import pathlib
    import shutil
    import subprocess
    import pytest
    if not shutil.which("javac") or not shutil.which("java"):
        pytest.skip("JVM toolchain unavailable")
    source=pathlib.Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control/RemoteMonitorGeometry.java"
    harness=tmp_path/"GeometryCheck.java"
    harness.write_text("""package com.asterion.control;
public class GeometryCheck {
  public static void main(String[] args) {
    int[] p=RemoteMonitorGeometry.point(500,500,1000,1000,960,540,3840,2160);
    if(p[0]!=1920||p[1]!=1080) throw new AssertionError("center");
    if(RemoteMonitorGeometry.point(500,100,1000,1000,960,540,3840,2160)!=null) throw new AssertionError("letterbox");
    p=RemoteMonitorGeometry.point(0,219,1000,1000,960,540,3840,2160);
    if(p==null||p[0]!=0||p[1]>2) throw new AssertionError("edge");
    if(RemoteMonitorGeometry.point(Float.NaN,200,1000,1000,960,540,3840,2160)!=null) throw new AssertionError("invalid");
  }
}""",encoding="utf-8")
    subprocess.run(["javac","-d",str(tmp_path),str(source),str(harness)],check=True,timeout=30)
    subprocess.run(["java","-cp",str(tmp_path),"com.asterion.control.GeometryCheck"],check=True,timeout=15)


def test_desktop_reconnect_policy_jvm(tmp_path):
    import pathlib
    import shutil
    import subprocess
    import pytest
    if not shutil.which("javac") or not shutil.which("java"):
        pytest.skip("JVM toolchain unavailable")
    source=pathlib.Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control/DesktopReconnectPolicy.java"
    harness=tmp_path/"ReconnectCheck.java"
    harness.write_text("""package com.asterion.control;
public class ReconnectCheck {
  public static void main(String[] args) {
    DesktopReconnectPolicy p=new DesktopReconnectPolicy();
    long now=1000;
    for(long delay:new long[]{500,1000,2000,4000,8000,15000,15000,15000}){
      if(!p.ready(now))throw new AssertionError("ready");
      p.failed(now);
      if(p.ready(now+delay-1)||!p.ready(now+delay))throw new AssertionError("bounded backoff");
      now+=delay;
    }
    p.reset();if(!p.ready(now))throw new AssertionError("reset");
    if(!DesktopReconnectPolicy.fresh(13000,0,1000)||DesktopReconnectPolicy.fresh(13001,0,1000))throw new AssertionError("handshake timeout");
    if(!DesktopReconnectPolicy.fresh(4000,1000,0)||DesktopReconnectPolicy.fresh(4001,1000,0))throw new AssertionError("stale frame");
    if(DesktopReconnectPolicy.fresh(999,1000,0))throw new AssertionError("future frame");
  }
}""",encoding="utf-8")
    subprocess.run(["javac","-d",str(tmp_path),str(source),str(harness)],check=True,timeout=30)
    subprocess.run(["java","-cp",str(tmp_path),"com.asterion.control.ReconnectCheck"],check=True,timeout=15)


def test_bound_frame_age_is_capture_age_and_rechecked_after_monitor_validation(monkeypatch):
    monkeypatch.setattr(live_stream,"configured_token",lambda:KEY)
    monkeypatch.setattr(live_stream,"is_authorized",lambda _:False)
    clock=[100.0]
    monkeypatch.setattr(live_stream,"_monotonic",lambda:clock[0])
    image=io.BytesIO()
    Image.new("RGB",(32,24),(12,34,56)).save(image,format="JPEG")
    sent=[];captures=[0];invalidate=threading.Event()
    def capture(monitor):
        captures[0]+=1
        if captures[0]==1:clock[0]+=3.0
        return image.getvalue()
    def monitors():
        if invalidate.is_set():
            clock[0]+=3.0
        return {"items":[dict(BINDING)]}
    app=FastAPI()
    live_stream.install_stream(app,capture,lambda payload:(sent.append(payload) or {"ok":True}),monitors)
    with TestClient(app) as client:
        with client.websocket_connect("/api/v1/stream/desktop") as ws:
            ws.send_json({"token":KEY,"monitor":1,"fps":5,"monitor_binding":BINDING})
            assert ws.receive_json()["type"]=="stream_binding"
            frame=ws.receive_bytes()
            # First capture was already stale on admission to the wire.
            assert captures[0]>=2 and struct.unpack(">Q",frame[:8])[0]==1
            invalidate.set()
            ws.send_json({"type":"input","id":"expired","frame_id":1,
                          "payload":{"action":"click","monitor":1,"x":10,"y":10}})
            while True:
                event=ws.receive()
                if "text" in event:
                    import json
                    ack=json.loads(event["text"])
                    if ack.get("type")=="input_ack":break
            assert not ack["ok"] and not sent

def test_desktop_capture_uses_same_capture_instance_to_check_exact_geometry(monkeypatch):
    import sys
    from types import SimpleNamespace
    import pytest
    from fastapi import HTTPException
    from asterion_remote import app as desktop
    grabs=[]
    class Screen:
        monitors=[dict(left=-1920,top=0,width=32,height=24)]*2
        def __enter__(self):return self
        def __exit__(self,*args):pass
        def grab(self,bounds):
            grabs.append(dict(bounds))
            return SimpleNamespace(size=(32,24),rgb=bytes(32*24*3))
    monkeypatch.setitem(sys.modules,"mss",SimpleNamespace(mss=Screen))
    with pytest.raises(HTTPException) as stale:
        desktop._desktop_bound_jpeg(1,{**BINDING,"left":10})
    assert stale.value.status_code==409 and not grabs
    output=desktop._desktop_bound_jpeg(1,BINDING)
    assert Image.open(io.BytesIO(output)).size==(32,24)
    assert grabs==[dict(left=-1920,top=0,width=32,height=24)]


def test_native_session_checks_monitor_after_bound_capture_before_exposing_pixels(monkeypatch):
    monkeypatch.setattr(live_stream,"configured_token",lambda:KEY)
    monkeypatch.setattr(live_stream,"is_authorized",lambda _:False)
    state={"items":[dict(BINDING)]}
    encoded=io.BytesIO()
    Image.new("RGB",(32,24),(12,34,56)).save(encoded,format="JPEG")
    def bound(monitor,binding):
        assert monitor==1 and binding==BINDING
        state["items"]=[dict(BINDING,left=0)]
        return encoded.getvalue()
    app=FastAPI()
    live_stream.install_stream(app,lambda _:None,lambda _:{"ok":True},lambda:state,desktop_capture_bound=bound)
    with TestClient(app) as client, client.websocket_connect("/api/v1/stream/desktop") as ws:
        ws.send_json({"token":KEY,"monitor":1,"fps":5,"monitor_binding":BINDING})
        assert ws.receive_json()["type"]=="stream_binding"
        failed=ws.receive_json()
        assert failed["type"]=="error" and "monitor changed" in failed["error"]

def test_bound_jpeg_drops_quality_not_original_geometry_when_wire_budget_is_exceeded():
    import random
    import pytest
    from fastapi import HTTPException
    from asterion_remote import app as desktop
    width,height=180,120
    source=Image.frombytes("RGB",(width,height),random.Random(393).randbytes(width*height*3))
    regular=io.BytesIO();source.save(regular,format="JPEG",quality=67,subsampling=2)
    limit=len(regular.getvalue())-1000
    body=desktop._encode_bound_desktop_jpeg(source,67,limit)
    assert len(body)<=limit<len(regular.getvalue())
    assert Image.open(io.BytesIO(body)).size==(width,height)
    with pytest.raises(HTTPException) as unavailable:
        desktop._encode_bound_desktop_jpeg(source,67,100)
    assert unavailable.value.status_code==503


def test_idle_desktop_relay_retires_slot_when_pairing_is_revoked(monkeypatch):
    import asyncio
    import pytest
    from starlette.websockets import WebSocketDisconnect

    token={"token":TOKEN}
    entered=threading.Event()
    class Worker:
        async def __aenter__(self):return self
        async def __aexit__(self,*_):return
        async def send(self,message):entered.set()
        def __aiter__(self):return self
        async def __anext__(self):
            await asyncio.Event().wait()
            raise StopAsyncIteration
    monkeypatch.setattr(native_desktop_relay,"load_registered_phone",lambda:dict(token))
    monkeypatch.setattr(native_desktop_relay,"connect",lambda *_a,**_k:Worker())
    monkeypatch.setattr(native_desktop_relay,"AUTH_RECHECK_SECONDS",.01)
    app=FastAPI();app.include_router(native_desktop_relay.router)
    with TestClient(app) as client:
        with client.websocket_connect("/phone/desktop",headers={"Authorization":"Bearer "+TOKEN}) as ws:
            ws.send_json({"token":KEY,"monitor":1,"fps":5,"monitor_binding":BINDING})
            assert entered.wait(1)
            token["token"]="r"*64
            with pytest.raises(WebSocketDisconnect) as stopped:ws.receive_text()
            assert stopped.value.code==1008
        assert not native_desktop_relay._ACTIVE


def test_bound_text_continuation_revoked_on_disconnect_even_when_video_stalls(monkeypatch):
    from asterion_remote import windows_text_input as native
    monkeypatch.setattr(live_stream,"configured_token",lambda:KEY)
    monkeypatch.setattr(live_stream,"is_authorized",lambda _:False)
    first_capture=True
    video_release=threading.Event()
    dispatched=threading.Event()
    advance=threading.Event()
    finished=threading.Event()
    batches=[]
    def capture(monitor):
        nonlocal first_capture
        if first_capture:
            first_capture=False
        else:
            video_release.wait(5)
        return b'\xff\xd8mock\xff\xd9'
    def execute(payload,preflight,continuation):
        preflight()
        def send(size,events,abi):
            batches.append(size//2)
            dispatched.set()
            return size
        try:
            native._send_batches([[ord("x")]*200],send,lambda:(10,20,30,40),
                                 pause=lambda _:advance.wait(5),continue_authorized=continuation)
        finally:finished.set()
        return {"ok":True}
    app=FastAPI()
    live_stream.install_stream(app,capture,lambda _:{"ok":False},
                               lambda:{"items":[BINDING]},desktop_input_bound=execute)
    try:
        with TestClient(app) as client:
            with client.websocket_connect("/api/v1/stream/desktop") as ws:
                ws.send_json({"token":KEY,"monitor":1,"fps":5,"monitor_binding":BINDING})
                ws.receive_json()
                seq=struct.unpack(">Q",ws.receive_bytes()[:8])[0]
                ws.send_json({"type":"input","id":"one","frame_id":seq,"payload":{"action":"type","monitor":1,"text":"x"*200}})
                assert dispatched.wait(3)
                # Revoke the peer before the thread resumes. A next input
                # while the original is pending is equally forbidden.
                ws.close()
                time.sleep(.15)
                advance.set()
            assert finished.wait(3)
            assert batches==[96]
    finally:
        advance.set()
        video_release.set()


def test_bound_desktop_post_input_fence_retires_old_and_crossing_captures(monkeypatch):
    monkeypatch.setattr(live_stream,"configured_token",lambda:KEY)
    monkeypatch.setattr(live_stream,"is_authorized",lambda _:False)
    old=io.BytesIO();new=io.BytesIO()
    Image.new("RGB",(32,24),(12,34,56)).save(old,format="JPEG")
    Image.new("RGB",(32,24),(210,34,56)).save(new,format="JPEG")
    started=threading.Event();release=threading.Event();effect=threading.Event()
    crossing=threading.Event();release_crossing=threading.Event();during=[0];sent=[]
    def capture(monitor):
        if started.is_set() and not effect.is_set():
            during[0]+=1
            if during[0]>1:
                crossing.set()
                if not release_crossing.wait(5):raise RuntimeError("crossing capture fixture expired")
            return old.getvalue() # Captured before effect, even if encoding returns afterward.
        return new.getvalue() if effect.is_set() else old.getvalue()
    def execute(payload):
        sent.append(payload)
        if len(sent)==1:
            started.set()
            if not release.wait(5):raise RuntimeError("input fixture expired")
            effect.set()
        return {"ok":True}
    app=FastAPI();live_stream.install_stream(app,capture,execute,lambda:{"items":[dict(BINDING)]})
    payload={"action":"click","monitor":1,"x":10,"y":10}
    import json
    def sequence(raw):return struct.unpack(">Q",raw[:8])[0]
    try:
        with TestClient(app) as client:
            with client.websocket_connect("/api/v1/stream/desktop") as ws:
                ws.send_json({"token":KEY,"monitor":1,"fps":10,"monitor_binding":BINDING})
                assert ws.receive_json()["post_input_frame_v1"] is True
                first=sequence(ws.receive_bytes())
                ws.send_json({"type":"input","id":"first","frame_id":first,"payload":payload})
                assert started.wait(3)
                active_pixels=sequence(ws.receive_bytes())
                assert active_pixels>first and crossing.wait(3)
                release.set()
                ack=ws.receive_json()
                assert ack["id"]=="first" and ack["ok"] and ack["after_frame_id"]==active_pixels
                assert effect.is_set()
                release_crossing.set()
                post=ws.receive_bytes()
                # The in-flight old capture completed after the successful
                # ACK, but must be dropped, not mislabeled as post-acknowledgement.
                assert sequence(post)>ack["after_frame_id"] and post[8:]==new.getvalue()
                ws.send_json({"type":"input","id":"fresh","frame_id":sequence(post),"payload":payload})
                while True:
                    event=ws.receive()
                    if "text" in event and (next_ack:=json.loads(event["text"])).get("type")=="input_ack":break
                assert next_ack["ok"] and len(sent)==2
                time.sleep(.04) # distinguish a stale frame refusal from the existing input rate limiter
                ws.send_json({"type":"input","id":"old","frame_id":active_pixels,"payload":payload})
                while True:
                    event=ws.receive()
                    if "text" in event and (refusal:=json.loads(event["text"])).get("type")=="input_ack":break
                assert refusal["id"]=="old" and not refusal["ok"] and "Fresh displayed frame" in refusal["error"] and len(sent)==2
    finally:
        release.set();release_crossing.set()
