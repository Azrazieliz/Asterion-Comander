"""Exercise the actual dashboard ASGI stream, pixel transport and input dispatch."""
import io
import threading
import time

import httpx
import pytest
from PIL import Image
from fastapi import FastAPI, HTTPException
from fastapi.testclient import TestClient
from starlette.websockets import WebSocketDisconnect

from asterion_remote import live_stream as live, phone_bridge

TOKEN="windows-"+"w"*40
PAIR={"base_url":"http://192.168.3.8:8973","token":"phone-"+"p"*40}


def jpeg():
    out=io.BytesIO()
    Image.new("RGB",(20,30),(10,100,200)).save(out,format="JPEG",quality=95)
    return out.getvalue()


def setup(monkeypatch,lan_status,relay_status=None):
    data=jpeg()
    pairing=dict(PAIR)
    calls=[]
    monkeypatch.setattr(live,"configured_token",lambda:TOKEN)
    monkeypatch.setattr(live,"is_authorized",lambda _:False)
    monkeypatch.setattr(live,"load_phone_pairing",lambda:dict(pairing))
    monkeypatch.setattr(phone_bridge,"load",lambda:dict(pairing))
    def handler(req):
        assert req.headers["authorization"]=="Bearer "+PAIR["token"]
        if str(req.url)==live.PHONE_DISPLAY_FEED:
            if relay_status is None:return httpx.Response(503)
            calls.append(("relay",req.url.path))
            return relay_status(req) if callable(relay_status) else httpx.Response(relay_status)
        calls.append(("lan",req.url.path))
        if callable(lan_status):return lan_status(req)
        if lan_status is None:
            raise httpx.ConnectError("LAN not attached",request=req)
        return httpx.Response(lan_status)
    real_client=httpx.AsyncClient
    monkeypatch.setattr(live.httpx,"AsyncClient",lambda **kw:
                        real_client(transport=httpx.MockTransport(handler),**kw))
    def request(path,method="GET",payload=None,timeout=5,*,expected_pairing=None):
        phone_bridge.require_current_pairing(expected_pairing)
        calls.append(("rpc",path,method,payload))
        if path=="/screen":
            return httpx.Response(200,content=data,headers={"content-type":"image/jpeg"})
        return httpx.Response(200,json={"ok":True})
    monkeypatch.setattr(live,"phone_request",request)
    app=FastAPI()
    live.install_stream(app,lambda _:pytest.fail("Unexpected desktop capture"),
                        lambda _:pytest.fail("Unexpected desktop input"))
    return app,data,calls,pairing


def receive_ack(socket,id_):
    for _ in range(10):
        message=socket.receive()
        if "text" not in message:continue
        import json
        result=json.loads(message["text"])
        if result.get("type")=="input_ack" and result.get("id")==id_:
            return result
    pytest.fail("No input acknowledgement")


def test_lan_outage_uses_native_screen_and_native_input_once(monkeypatch):
    app,data,calls,pairing=setup(monkeypatch,None)
    with TestClient(app) as client, client.websocket_connect("/api/v1/stream/phone") as ws:
        ws.send_json({"token":TOKEN,"fps":12})
        assert ws.receive_json()=={"type":"stream_transport",
                                   "transport":"authenticated_snapshot_rpc","continuous":False}
        assert ws.receive_bytes()==data
        command={"type":"input","id":"once","payload":{"action":"back"}}
        ws.send_json(command)
        assert receive_ack(ws,"once")["ok"]
        ws.send_json(command)
        assert not receive_ack(ws,"once")["ok"]
        assert [c for c in calls if c[:2]==("rpc","/input")]==[
            ("rpc","/input","POST",{"action":"back"})]
        # An already authenticated view cannot continue under a replaced
        # phone registration. Do not fetch new pixels or dispatch new input.
        pairing["token"]="new-"+"n"*40
        result=ws.receive_json()
        assert result["type"]=="error"
        assert "pairing" in result["error"].lower()
        assert [c for c in calls if c[:2]==("rpc","/input")]==[
            ("rpc","/input","POST",{"action":"back"})]


def test_phone_gestures_require_recent_admitted_pixels_and_are_never_replayed(monkeypatch):
    app,pixels,calls,_=setup(monkeypatch,None)
    original=live.phone_request
    allow_first=threading.Event()
    entered=threading.Event()
    now=[100.0]
    nscreen=[0]
    def request(path,*args,**kwargs):
        if path=="/screen":
            nscreen[0]+=1
            if nscreen[0]!=1:raise HTTPException(503,"waiting for another frame")
            entered.set()
            assert allow_first.wait(3)
        return original(path,*args,**kwargs)
    monkeypatch.setattr(live,"phone_request",request)
    monkeypatch.setattr(live,"_monotonic",lambda:now[0])
    payload={"action":"tap","x":4,"y":7,"preview_width":20,"preview_height":30}
    with TestClient(app) as client, client.websocket_connect("/api/v1/stream/phone") as ws:
        ws.send_json({"token":TOKEN,"fps":10})
        assert entered.wait(2)
        try:
            ws.send_json({"type":"input","id":"before","payload":payload})
            denied=receive_ack(ws,"before")
            assert not denied["ok"] and "fresh Android screen pixels" in denied["error"]
            assert not any(c[:2]==("rpc","/input") for c in calls)
        finally:
            allow_first.set()
        assert ws.receive_json()["transport"]=="authenticated_snapshot_rpc"
        assert ws.receive_bytes()==pixels
        time.sleep(.035) # Do not exercise the separate 25 ms input limiter.
        ws.send_json({"type":"input","id":"current","payload":payload})
        assert receive_ack(ws,"current")["ok"]
        now[0]+=live.BOUND_FRAME_MAX_AGE+1
        time.sleep(.035)
        ws.send_json({"type":"input","id":"stale","payload":payload})
        denied=receive_ack(ws,"stale")
        assert not denied["ok"] and "fresh Android screen pixels" in denied["error"]
        assert [c for c in calls if c[:2]==("rpc","/input")]==[("rpc","/input","POST",payload)]


def test_phone_ticket_only_authorizes_the_exact_recent_frame_on_this_socket(monkeypatch):
    app,pixels,calls,_=setup(monkeypatch,None)
    with TestClient(app) as client, client.websocket_connect("/api/v1/stream/phone") as ws:
        ws.send_json({"token":TOKEN,"fps":10,"frame_input_v1":True})
        assert ws.receive_json()["transport"]=="authenticated_snapshot_rpc"
        ticket=ws.receive_json()
        assert ticket["type"]=="stream_frame" and type(ticket["frame_id"]) is int
        assert ws.receive_bytes()==pixels
        payload={"action":"tap","x":4,"y":7,"preview_width":20,"preview_height":30}
        ws.send_json({"type":"input","id":"wrong-frame","payload":payload,"frame_id":ticket["frame_id"]+1000})
        denial=receive_ack(ws,"wrong-frame")
        assert not denial["ok"] and "fresh Android screen pixels" in denial["error"]
        assert not any(c[:2]==("rpc","/input") for c in calls)
        time.sleep(.035)
        ws.send_json({"type":"input","id":"exact-frame","payload":payload,"frame_id":ticket["frame_id"]})
        assert receive_ack(ws,"exact-frame")["ok"]
        assert [c for c in calls if c[:2]==("rpc","/input")]==[("rpc","/input","POST",payload)]


def test_phone_ticket_cannot_cross_authenticated_display_handover(monkeypatch):
    import asyncio
    import json
    pixels=jpeg()
    recovered=threading.Event()
    class Camera(httpx.AsyncByteStream):
        async def __aiter__(self):
            yield (b"--asterionframe\r\nContent-Type: image/jpeg\r\nContent-Length: "+
                   str(len(pixels)).encode()+b"\r\n\r\n"+pixels+b"\r\n")
            await asyncio.sleep(10)
    def lan(request):
        if not recovered.is_set():raise httpx.ConnectError("LAN not attached",request=request)
        return httpx.Response(200,headers={"content-type":"multipart/x-mixed-replace; boundary=asterionframe"},
                              stream=Camera())
    app,_,calls,_=setup(monkeypatch,lan)
    monkeypatch.setattr(live,"PHONE_LAN_RETRY_SECONDS",.05)
    with TestClient(app) as client, client.websocket_connect("/api/v1/stream/phone") as ws:
        ws.send_json({"token":TOKEN,"fps":10,"frame_input_v1":True})
        assert ws.receive_json()["transport"]=="authenticated_snapshot_rpc"
        retired=ws.receive_json()["frame_id"]
        ws.receive_bytes()
        recovered.set()
        for _ in range(10):
            message=ws.receive()
            if "text" in message and json.loads(message["text"]).get("transport")=="private_lan_mjpeg":break
        else:pytest.fail("The authenticated LAN route did not recover")
        active=ws.receive_json()["frame_id"]
        assert active>retired and ws.receive_bytes()==pixels
        payload={"action":"tap","x":4,"y":7,"preview_width":20,"preview_height":30}
        ws.send_json({"type":"input","id":"retired","payload":payload,"frame_id":retired})
        assert not receive_ack(ws,"retired")["ok"]
        time.sleep(.035)
        ws.send_json({"type":"input","id":"active","payload":payload,"frame_id":active})
        assert receive_ack(ws,"active")["ok"]
        assert [c for c in calls if c[:2]==("rpc","/input")]==[("rpc","/input","POST",payload)]


def test_uncertain_phone_dispatch_retires_socket_and_does_not_run_queued_input(monkeypatch):
    app,pixels,calls,_=setup(monkeypatch,None)
    original=live.phone_request
    mutations=[]
    def request(path,method="GET",payload=None,timeout=5,**kwargs):
        if path=="/input":
            mutations.append(payload["action"])
            raise HTTPException(503,"Phone command outcome unknown")
        return original(path,method,payload,timeout,**kwargs)
    monkeypatch.setattr(live,"phone_request",request)
    with TestClient(app) as client, client.websocket_connect("/api/v1/stream/phone") as ws:
        ws.send_json({"token":TOKEN,"fps":10})
        assert ws.receive_json()["transport"]=="authenticated_snapshot_rpc"
        assert ws.receive_bytes()==pixels
        ws.send_json({"type":"input","id":"unknown","payload":{"action":"back"}})
        ws.send_json({"type":"input","id":"queued","payload":{"action":"home"}})
        ack=receive_ack(ws,"unknown")
        assert not ack["ok"] and "outcome unknown" in ack["error"]
        for _ in range(5):
            if ws.receive()["type"]=="websocket.close":break
        else:pytest.fail("An uncertain device input did not retire the stream")
    assert mutations==["back"]


def test_gateway_timeout_of_video_route_keeps_verified_snapshot_recovery(monkeypatch):
    app,pixels,calls,_=setup(monkeypatch,504,502)
    with TestClient(app) as client, client.websocket_connect("/api/v1/stream/phone") as ws:
        ws.send_json({"token":TOKEN,"fps":10})
        assert ws.receive_json()["transport"]=="authenticated_snapshot_rpc"
        assert ws.receive_bytes()==pixels
    assert ("lan","/stream") in calls


@pytest.mark.parametrize("status",[401,403])
def test_explicit_lan_authorization_denial_cannot_fallback(monkeypatch,status):
    app,_,calls,_=setup(monkeypatch,status)
    with TestClient(app) as client, client.websocket_connect("/api/v1/stream/phone") as ws:
        ws.send_json({"token":TOKEN,"fps":12})
        assert ws.receive_json()["type"]=="error"
    assert calls==[("lan","/stream")]


def test_parser_rejects_bad_frame_terminator():
    data=jpeg()
    buffer=bytearray(b"--asterionframe\r\nContent-Type: image/jpeg\r\nContent-Length: "+
                     str(len(data)).encode()+b"\r\n\r\n"+data+b"XX")
    with pytest.raises(ValueError,match="Malformed JPEG"):
        live._take_mjpeg_frame(buffer)

@pytest.mark.parametrize("headers",[
    b"Content-Type: image/jpeg\r\nX-Content-Length: 4",
    b"Content-Type: image/jpeg\r\nContent-Length: 4\r\ncontent-length: 4",
    b"Content-Type: image/png\r\nContent-Length: 4",
    b"Content-Type: image/jpeg\r\nContent-Length: 4\x00",
])
def test_parser_never_admits_mislabeled_or_ambiguous_frames(headers):
    with pytest.raises(ValueError):
        live._take_mjpeg_frame(bytearray(b"--asterionframe\r\n"+headers+b"\r\n\r\n\xff\xd8\xff\xd9\r\n"))


def test_live_lan_frames_resume_on_the_same_authenticated_phone_websocket(monkeypatch):
    data=jpeg()
    recovered=threading.Event()
    entered=threading.Event()
    class Camera(httpx.AsyncByteStream):
        async def __aiter__(self):
            yield b"--asterionframe\r\nContent-Type: image/jpeg\r\nContent-Length: "+str(len(data)).encode()+b"\r\n\r\n"+data+b"\r\n"
            import asyncio
            await asyncio.sleep(10)  # Keep the actual simulated stream open until client leaves.
    def lan(request):
        if not recovered.is_set():raise httpx.ConnectError("Link not attached",request=request)
        entered.set()
        return httpx.Response(200,headers={"content-type":"multipart/x-mixed-replace; boundary=asterionframe"},stream=Camera())
    app,snapshot,calls,_=setup(monkeypatch,lan)
    monkeypatch.setattr(live,"PHONE_LAN_RETRY_SECONDS",0.05)
    with TestClient(app) as client, client.websocket_connect("/api/v1/stream/phone") as ws:
        ws.send_json({"token":TOKEN,"fps":10})
        assert ws.receive_json()["transport"]=="authenticated_snapshot_rpc"
        assert ws.receive_bytes()==snapshot
        ws.send_json({"type":"input","id":"before-handover","payload":{"action":"back"}})
        assert receive_ack(ws,"before-handover")["ok"]
        recovered.set()
        assert entered.wait(2)
        for _ in range(5):
            item=ws.receive()
            if "text" in item:
                import json
                route=json.loads(item["text"])
                if route.get("transport")=="private_lan_mjpeg":break
        else:pytest.fail("LAN recovery did not publish actual live pixels")
        assert route["continuous"] and ws.receive_bytes()==data
        ws.send_json({"type":"input","id":"before-handover","payload":{"action":"back"}})
        assert not receive_ack(ws,"before-handover")["ok"]
        assert sum(c[:2]==("rpc","/input") for c in calls)==1


def test_recovery_explicit_lan_denial_is_terminal(monkeypatch):
    revoked=threading.Event()
    def lan(request):
        if revoked.is_set():return httpx.Response(403)
        raise httpx.ConnectError("Link not attached",request=request)
    app,_,_,_=setup(monkeypatch,lan)
    monkeypatch.setattr(live,"PHONE_LAN_RETRY_SECONDS",0.05)
    with TestClient(app) as client, client.websocket_connect("/api/v1/stream/phone") as ws:
        ws.send_json({"token":TOKEN,"fps":10})
        assert ws.receive_json()["transport"]=="authenticated_snapshot_rpc"
        ws.receive_bytes()
        revoked.set()
        for _ in range(5):
            item=ws.receive()
            if "text" in item:
                import json
                problem=json.loads(item["text"])
                if problem["type"]=="error":break
        else:pytest.fail("Authorization denial not propagated")
        assert "Phone stream denied" in problem["error"]

def test_continuous_native_wss_video_on_cellular_without_private_lan(monkeypatch):
    import asyncio
    import json
    a=jpeg()
    changed=io.BytesIO()
    Image.new("RGB",(20,30),(210,30,50)).save(changed,format="JPEG")
    b=changed.getvalue()
    class Camera(httpx.AsyncByteStream):
        async def __aiter__(self):
            for value in (a,b):
                yield (b"--asterionframe\r\nContent-Type: image/jpeg\r\nContent-Length: "+
                       str(len(value)).encode()+b"\r\n\r\n"+value+b"\r\n")
                await asyncio.sleep(.2)
            await asyncio.sleep(10)
    def feed(req):
        assert req.url.host=="127.0.0.1" and req.url.port==8995
        return httpx.Response(200,headers={"content-type":"multipart/x-mixed-replace; boundary=asterionframe"},
                              stream=Camera())
    app,_,calls,pairing=setup(monkeypatch,None,feed)
    with TestClient(app) as client, client.websocket_connect("/api/v1/stream/phone") as ws:
        ws.send_json({"token":TOKEN,"fps":10})
        for _ in range(5):
            item=ws.receive()
            if "text" in item and json.loads(item["text"]).get("transport")=="native_wss_mjpeg":
                assert json.loads(item["text"])["continuous"]
                break
        else:pytest.fail("Continuous authenticated route did not reach the dashboard")
        assert ws.receive_bytes()==a
        assert ws.receive_bytes()==b
        ws.send_json({"type":"input","id":"owner","payload":{"action":"back"}})
        assert receive_ack(ws,"owner")["ok"]
        assert sum(c[:2]==("rpc","/input") for c in calls)==1
        assert len([c for c in calls if c[0]=="relay"])==1


def test_transient_snapshot_failure_does_not_cancel_live_relay_start(monkeypatch):
    import asyncio
    import json
    pixels=jpeg()
    failed=threading.Event()
    class Camera(httpx.AsyncByteStream):
        async def __aiter__(self):
            assert await asyncio.to_thread(failed.wait,2)
            yield (b"--asterionframe\r\nContent-Type: image/jpeg\r\nContent-Length: "+
                   str(len(pixels)).encode()+b"\r\n\r\n"+pixels+b"\r\n")
            await asyncio.sleep(10)
    def feed(req):
        return httpx.Response(200,headers={"content-type":"multipart/x-mixed-replace; boundary=asterionframe"},stream=Camera())
    app,_,_,_=setup(monkeypatch,None,feed)
    def unavailable(*a,**kw):
        failed.set()
        raise HTTPException(503,"snapshot starting")
    monkeypatch.setattr(live,"phone_request",unavailable)
    with TestClient(app) as client, client.websocket_connect("/api/v1/stream/phone") as ws:
        ws.send_json({"token":TOKEN,"fps":10})
        assert ws.receive_json()=={"type":"stream_transport","transport":"native_wss_mjpeg","continuous":True}
        assert ws.receive_bytes()==pixels


def test_dashboard_consumes_actual_loopback_relay_from_paired_phone_sender(monkeypatch):
    import asyncio
    import json
    import struct
    from test_native_phone_display import TOKEN as PHONE_TOKEN, server

    async def case():
        async with server() as (open_phone,client,_,_):
            real_client=httpx.AsyncClient
            feed=str(client.base_url).rstrip("/")+"/phone/display/feed"
            app=FastAPI()
            monkeypatch.setattr(live,"configured_token",lambda:TOKEN)
            monkeypatch.setattr(live,"is_authorized",lambda _:False)
            monkeypatch.setattr(live,"PHONE_DISPLAY_FEED",feed)
            pairing={**PAIR,"token":PHONE_TOKEN}
            monkeypatch.setattr(live,"load_phone_pairing",lambda:dict(pairing))
            monkeypatch.setattr(phone_bridge,"load",lambda:dict(pairing))
            def offline(request):
                raise httpx.ConnectError("Private LAN unavailable",request=request)
            class RoutingTransport(httpx.AsyncBaseTransport):
                def __init__(self):self.direct=httpx.AsyncHTTPTransport()
                async def handle_async_request(self,request):
                    if str(request.url)!=feed:return offline(request)
                    request.headers["Host"]="127.0.0.1:8995"
                    return await self.direct.handle_async_request(request)
                async def aclose(self):await self.direct.aclose()
            monkeypatch.setattr(live.httpx,"AsyncClient",lambda **kw:
                                real_client(transport=RoutingTransport(),**kw))
            snapshot=jpeg()
            monkeypatch.setattr(live,"phone_request",lambda *a,**kw:httpx.Response(
                200,content=snapshot,headers={"content-type":"image/jpeg"}))
            live.install_stream(app,lambda _:pytest.fail("Unexpected desktop capture"),
                                lambda _:pytest.fail("Unexpected desktop input"))
            expected=io.BytesIO()
            Image.new("RGB",(22,33),(200,43,78)).save(expected,format="JPEG")
            actual=expected.getvalue()
            def browser_dashboard():
                with TestClient(app) as dashboard, dashboard.websocket_connect("/api/v1/stream/phone") as ws:
                    ws.send_json({"token":TOKEN,"fps":10})
                    for _ in range(6):
                        item=ws.receive()
                        if "text" not in item:continue
                        row=json.loads(item["text"])
                        assert row.get("type")!="error"
                        if row.get("transport")=="native_wss_mjpeg":
                            assert row["continuous"]
                            assert ws.receive_bytes()==actual
                            return
                    pytest.fail("No actual paired relay pixels on the dashboard")
            async with open_phone() as publisher:
                request=asyncio.create_task(asyncio.to_thread(browser_dashboard))
                try:
                    assert await asyncio.wait_for(publisher.recv(),3)=="frame"
                    await publisher.send(struct.pack(">Q",1200)+actual)
                    await asyncio.wait_for(request,4)
                finally:
                    if not request.done():request.cancel()
    asyncio.run(case())


def test_stalled_lan_does_not_hold_up_separately_admitted_continuous_relay(monkeypatch):
    import asyncio
    import json
    pixels=jpeg()
    lan_closed=threading.Event()

    class StalledLan(httpx.AsyncByteStream):
        async def __aiter__(self):
            try:
                # The connection is active but never completes a frame.
                while True:
                    yield b"metadata or partial bytes"
                    await asyncio.sleep(.01)
            finally:lan_closed.set()

    class Cellular(httpx.AsyncByteStream):
        async def __aiter__(self):
            yield (b"--asterionframe\r\nContent-Type: image/jpeg\r\nContent-Length: "+
                   str(len(pixels)).encode()+b"\r\n\r\n"+pixels+b"\r\n")
            await asyncio.sleep(10)

    media={"content-type":"multipart/x-mixed-replace; boundary=asterionframe"}
    app,_,_,_=setup(monkeypatch,
        lambda _:httpx.Response(200,headers=media,stream=StalledLan()),
        lambda _:httpx.Response(200,headers=media,stream=Cellular()))
    monkeypatch.setattr(live,"PHONE_VIDEO_IDLE_SECONDS",.25)
    monkeypatch.setattr(live,"PHONE_LAN_RETRY_SECONDS",10.0)
    with TestClient(app) as client, client.websocket_connect("/api/v1/stream/phone") as ws:
        ws.send_json({"token":TOKEN,"fps":10})
        for _ in range(6):
            item=ws.receive()
            if "text" not in item:continue
            row=json.loads(item["text"])
            assert row.get("type")!="error"
            if row.get("transport")=="native_wss_mjpeg":
                assert row["continuous"] and ws.receive_bytes()==pixels
                break
        else:pytest.fail("Stalled LAN blocked the cellular route")
        assert lan_closed.wait(2), "Partial HTTP chunks must not extend the frame deadline"


def test_long_snapshot_outage_does_not_close_live_recovery_socket(monkeypatch):
    import asyncio
    pixels=jpeg()
    third_failed=threading.Event()
    calls=0

    class Cellular(httpx.AsyncByteStream):
        async def __aiter__(self):
            assert await asyncio.to_thread(third_failed.wait,2)
            await asyncio.sleep(.05)
            yield (b"--asterionframe\r\nContent-Type: image/jpeg\r\nContent-Length: "+
                   str(len(pixels)).encode()+b"\r\n\r\n"+pixels+b"\r\n")
            await asyncio.sleep(10)

    def feed(_):
        return httpx.Response(200,headers={"content-type":"multipart/x-mixed-replace; boundary=asterionframe"},
                              stream=Cellular())
    app,_,_,_=setup(monkeypatch,None,feed)
    def unavailable(*a,**kw):
        nonlocal calls
        calls+=1
        if calls==3:third_failed.set()
        raise HTTPException(503,"snapshot still unavailable")
    monkeypatch.setattr(live,"phone_request",unavailable)
    monkeypatch.setattr(live,"PHONE_SNAPSHOT_RETRY_UNIT_SECONDS",.005)
    with TestClient(app) as client, client.websocket_connect("/api/v1/stream/phone") as ws:
        ws.send_json({"token":TOKEN,"fps":10})
        assert ws.receive_json()=={"type":"stream_transport","transport":"native_wss_mjpeg","continuous":True}
        assert ws.receive_bytes()==pixels
        assert calls>=3
