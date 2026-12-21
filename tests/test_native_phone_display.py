"""Exercise the actual relay HTTP and WS routes on a disposable loopback socket."""
import asyncio
from contextlib import asynccontextmanager, suppress
import inspect
import io
import socket
import struct
import time
from unittest.mock import patch

import httpx
import pytest
import uvicorn
from PIL import Image
from websockets.asyncio.client import connect
from websockets.exceptions import ConnectionClosed, InvalidStatus

from asterion_remote import native_phone_display as display
from asterion_remote.native_phone_relay import app

TOKEN="s"*64
AUTH={"host":"127.0.0.1:8995","authorization":"Bearer "+TOKEN}


def jpeg(size=(21,14),color="orange"):
    stream=io.BytesIO()
    Image.new("RGB",size,color).save(stream,"JPEG")
    return stream.getvalue()


@asynccontextmanager
async def server():
    pairing={"token":TOKEN,"base_url":"http://192.168.10.8:8973"}
    state=display.DisplayState()
    with socket.socket(socket.AF_INET,socket.SOCK_STREAM) as listener, \
            patch.object(display,"_state",state),patch.object(display,"load_registered_phone",lambda:pairing):
        listener.bind(("127.0.0.1",0))
        local=f"127.0.0.1:{listener.getsockname()[1]}"
        runtime=uvicorn.Server(uvicorn.Config(app,log_level="critical",access_log=False,lifespan="off",
                                             timeout_graceful_shutdown=1))
        running=asyncio.create_task(runtime.serve(sockets=[listener]))
        try:
            for _ in range(100):
                if runtime.started:break
                if running.done():running.result()
                await asyncio.sleep(.01)
            assert runtime.started
            def sender(bearer=TOKEN):
                kw={"proxy":None} if "proxy" in inspect.signature(connect).parameters else {}
                return connect("ws://"+local+"/phone/display",additional_headers={"Authorization":"Bearer "+bearer},
                               compression=None,close_timeout=1,**kw)
            async with httpx.AsyncClient(base_url="http://"+local,headers=AUTH,trust_env=False,timeout=3.0) as client:
                yield sender,client,pairing,state
        finally:
            runtime.should_exit=True
            try:await asyncio.wait_for(running,2)
            except asyncio.TimeoutError:
                running.cancel()
                with suppress(asyncio.CancelledError):await running


async def next_part(stream,expected):
    seen=bytearray()
    while True:
        seen+=await asyncio.wait_for(anext(stream),2)
        if b"\r\n\r\n" not in seen:continue
        head,body=seen.split(b"\r\n\r\n",1)
        if len(body)<len(expected)+2:continue
        assert body==expected+b"\r\n"
        assert head.startswith(b"--asterionframe\r\nContent-Type: image/jpeg\r\n")
        assert b"Content-Length: "+str(len(expected)).encode() in head
        return head


def test_authorized_viewer_causes_real_jpeg_pull_and_disconnect_retires_bytes():
    async def case():
        async with server() as (sender,client,pairing,state):
            fallback=await client.get("/phone/display/feed")
            assert fallback.status_code==503 and fallback.content[:2]!=b"\xff\xd8"
            async with sender() as phone:
                # Paired capture connection alone does not ask for pixels.
                with pytest.raises(asyncio.TimeoutError):
                    await asyncio.wait_for(phone.recv(),.15)
                async with client.stream("GET","/phone/display/feed") as readback:
                    assert readback.status_code==200
                    assert readback.headers["content-type"]=="multipart/x-mixed-replace; boundary=asterionframe"
                    assert "no-store" in readback.headers["cache-control"]
                    assert await asyncio.wait_for(phone.recv(),1)=="frame"
                    rgb=jpeg()
                    await phone.send(struct.pack(">Q",1200)+rgb)
                    header=await next_part(readback.aiter_raw(),rgb)
                    assert b"X-Asterion-Captured-Elapsed-Ms: 1200" in header
                    assert b"X-Asterion-Received-Unix-Ms:" in header
                    assert b"X-Asterion-Sequence: 1" in header
                    assert (await client.get("/phone/display/feed")).status_code==409
                for _ in range(50):
                    if state.viewer is None:break
                    await asyncio.sleep(.01)
                assert state.viewer is None and state.latest is None
                # At worst a frame request already sent before disconnect
                # remains in flight; no new pull is emitted while idle.
    asyncio.run(case())


def test_loopback_feed_refuses_wrong_pairing_origin_forwarded_header_and_queries():
    async def case():
        async with server() as (sender,client,pairing,state):
            with pytest.raises(InvalidStatus) as error:
                async with sender("x"*64):pytest.fail("revoked phone accepted")
            assert error.value.response.status_code==403
            for path,headers in (
                ("/phone/display/feed",{"authorization":"Bearer "+"x"*64}),
                ("/phone/display/feed",{"host":"public.owner.example:8996"}),
                ("/phone/display/feed",{"x-forwarded-for":"192.168.1.15"}),
                ("/phone/display/feed",{"forwarded":"for=192.168.1.15"}),
                ("/phone/display/feed?bypass=1",{}),
            ):
                assert (await client.get(path,headers=headers)).status_code==403
            transport=httpx.ASGITransport(app=app,client=("192.168.10.8",46000))
            async with httpx.AsyncClient(transport=transport,base_url="http://127.0.0.1:8995",headers=AUTH) as nonlocal_peer:
                assert (await nonlocal_peer.get("/phone/display/feed")).status_code==403
            assert state.viewer is None and state.latest is None
    asyncio.run(case())


@pytest.mark.parametrize("bad,code",[
    ("text",1003),
    (struct.pack(">Q",1)+b"x"*(display.MAX_JPEG+1),1009),
    (struct.pack(">Q",1)+b"\xff\xd8bad-jpeg\xff\xd9",1003),
    (struct.pack(">Q",1)+jpeg((2049,8)),1003),
    (struct.pack(">Q",2**63)+jpeg(),1008),
])
def test_malformed_oversize_or_bad_frame_types_never_enter_feed(bad,code):
    async def case():
        async with server() as (sender,client,pairing,state):
            async with sender() as phone:
                async with client.stream("GET","/phone/display/feed") as viewer:
                    assert await asyncio.wait_for(phone.recv(),1)=="frame"
                    await phone.send(bad)
                    with pytest.raises(ConnectionClosed) as error:
                        await asyncio.wait_for(phone.recv(),1)
                    assert error.value.rcvd.code==code
                    assert await viewer.aread()==b""
                    assert state.latest is None
    asyncio.run(case())


@pytest.mark.parametrize("next_stamp",[1200,1199,10_000])
def test_old_duplicate_or_discontinuous_capture_clock_retires_display(next_stamp):
    async def case():
        async with server() as (sender,client,pairing,state):
            async with sender() as phone:
                async with client.stream("GET","/phone/display/feed") as viewer:
                    rgb=jpeg()
                    assert await asyncio.wait_for(phone.recv(),1)=="frame"
                    await phone.send(struct.pack(">Q",1200)+rgb)
                    parts=viewer.aiter_raw()
                    await next_part(parts,rgb)
                    assert await asyncio.wait_for(phone.recv(),1)=="frame"
                    await phone.send(struct.pack(">Q",next_stamp)+rgb)
                    with pytest.raises(ConnectionClosed) as error:
                        await asyncio.wait_for(phone.recv(),1)
                    assert error.value.rcvd.code==1008
                    assert state.latest is None
    asyncio.run(case())


def test_revocation_removes_pending_pixels_without_requesting_more_images():
    async def case():
        async with server() as (sender,client,pairing,state):
            async with sender() as phone:
                async with client.stream("GET","/phone/display/feed") as viewer:
                    assert await asyncio.wait_for(phone.recv(),1)=="frame"
                    pairing["token"]="r"*64
                    await phone.send(struct.pack(">Q",1)+jpeg())
                    with pytest.raises(ConnectionClosed) as error:
                        await asyncio.wait_for(phone.recv(),1)
                    assert error.value.rcvd.code==1008
                    assert await viewer.aread()==b""
                    assert state.latest is None
                assert (await client.get("/phone/display/feed")).status_code==403
    asyncio.run(case())


def test_slow_feed_retains_only_the_newest_frame_beyond_its_current_write():
    async def case():
        state=display.DisplayState()
        with patch.object(display,"_state",state),patch.object(display,"load_registered_phone",lambda:{"token":TOKEN}):
            source=display.Publisher(TOKEN);viewer=display.Viewer(TOKEN)
            state.set_publisher(source);state.viewer=viewer
            frames=[jpeg(color=color) for color in ("red","green","blue")]
            state.publish(source,viewer,1,time.monotonic(),frames[0])
            body=display._feed(viewer)
            try:
                assert b"X-Asterion-Sequence: 1" in await anext(body)
                state.publish(source,viewer,2,time.monotonic(),frames[1])
                state.publish(source,viewer,3,time.monotonic(),frames[2])
                assert await anext(body)==frames[0]
                assert await anext(body)==b"\r\n"
                assert b"X-Asterion-Sequence: 3" in await anext(body)
                assert await anext(body)==frames[2]
            finally:
                await body.aclose()
            assert state.latest is None and state.viewer is None
    asyncio.run(case())


def test_retention_rejects_aged_frames_even_before_the_capture_connection_closes():
    state=display.DisplayState()
    with patch.object(display,"_state",state),patch.object(display,"load_registered_phone",lambda:{"token":TOKEN}):
        source=display.Publisher(TOKEN);viewer=display.Viewer(TOKEN)
        state.set_publisher(source);state.viewer=viewer
        state.publish(source,viewer,1,time.monotonic()-display.FRAME_MAX_AGE-1,jpeg())
        assert not display._frame_current(state.latest,viewer)


def test_same_phone_reconnect_retires_prior_publisher_and_accepts_new_capture_clock():
    async def case():
        async with server() as (sender,client,pairing,state):
            async with sender() as previous:
                async with client.stream("GET","/phone/display/feed") as viewer:
                    old=jpeg(color="blue")
                    assert await asyncio.wait_for(previous.recv(),1)=="frame"
                    await previous.send(struct.pack(">Q",1300)+old)
                    parts=viewer.aiter_raw()
                    await next_part(parts,old)
                    # Hold the last in-flight pull deliberately. Depending on
                    # handshake timing it can already be buffered before the
                    # replacement connects, and is not a stale publication.
                    assert await asyncio.wait_for(previous.recv(),1)=="frame"
                    async with sender() as phone:
                        with pytest.raises(ConnectionClosed) as error:
                            await asyncio.wait_for(previous.recv(),1)
                        assert error.value.rcvd.code==1012
                        assert await asyncio.wait_for(phone.recv(),1)=="frame"
                        new=jpeg(color="yellow")
                        await phone.send(struct.pack(">Q",2)+new)
                        header=await next_part(parts,new)
                        assert b"X-Asterion-Captured-Elapsed-Ms: 2" in header
                        assert b"X-Asterion-Sequence: 2" in header
    asyncio.run(case())


def test_unsolicited_phone_pixels_never_allocate_a_feed_frame():
    async def case():
        async with server() as (sender,client,pairing,state):
            async with sender() as phone:
                await phone.send(struct.pack(">Q",1)+jpeg())
                with pytest.raises(ConnectionClosed) as error:
                    await asyncio.wait_for(phone.recv(),1)
                assert error.value.rcvd.code==1008
                assert state.latest is None
    asyncio.run(case())


def test_missing_capture_fills_no_feed_and_retires_stalled_sender_only_on_demand():
    async def case():
        with patch.object(display,"VIEW_IDLE",.5):
            async with server() as (sender,client,pairing,state):
                async with sender() as phone:
                    with pytest.raises(asyncio.TimeoutError):
                        await asyncio.wait_for(phone.recv(),.6)
                    async with client.stream("GET","/phone/display/feed") as viewer:
                        assert await asyncio.wait_for(phone.recv(),1)=="frame"
                        with pytest.raises(ConnectionClosed) as error:
                            while True:assert await asyncio.wait_for(phone.recv(),1)=="frame"
                        assert error.value.rcvd.code==1011
                        assert await viewer.aread()==b""
                        assert state.latest is None
    asyncio.run(case())


def test_late_reply_to_retired_viewer_cannot_satisfy_replacement_demand():
    async def case():
        async with server() as (sender,client,_,state):
            async with sender() as phone:
                async with client.stream("GET","/phone/display/feed") as old:
                    assert old.status_code==200
                    assert await asyncio.wait_for(phone.recv(),1)=="frame"
                    original=state.viewer
                for _ in range(50):
                    if state.viewer is None:break
                    await asyncio.sleep(.01)
                assert state.viewer is None
                async with client.stream("GET","/phone/display/feed") as replacement:
                    assert replacement.status_code==200 and state.viewer is not original
                    with pytest.raises(asyncio.TimeoutError):
                        await asyncio.wait_for(phone.recv(),.35)
                    await phone.send(struct.pack(">Q",1000)+jpeg(color="red"))
                    assert await asyncio.wait_for(phone.recv(),1)=="frame"
                    assert state.latest is None
                    expected=jpeg(color="green")
                    await phone.send(struct.pack(">Q",1500)+expected)
                    await next_part(replacement.aiter_raw(),expected)
    asyncio.run(case())
