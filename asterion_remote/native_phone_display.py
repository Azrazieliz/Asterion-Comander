"""Demand-driven Android display over the existing exact phone pairing."""
from __future__ import annotations

import asyncio
from concurrent.futures import ThreadPoolExecutor
from contextlib import suppress
from dataclasses import dataclass, field
import hmac
import io
import struct
import time

from fastapi import APIRouter, HTTPException, Request, WebSocket
from fastapi.responses import StreamingResponse
from PIL import Image
from starlette.websockets import WebSocketDisconnect

from .phone_bridge import load as load_registered_phone

router=APIRouter()
BOUNDARY="asterionframe"
MAX_JPEG=2*1024*1024
MAX_SIDE=2048
MAX_PIXELS=2_073_600
PULL_INTERVAL=0.1
FRAME_MAX_AGE=2.5
VIEW_IDLE=5.0
AUTH_INTERVAL=0.25
_LOCAL_HOSTS=frozenset(("127.0.0.1:8995","localhost:8995","[::1]:8995"))
_FORWARDED=frozenset(("forwarded","x-forwarded-for","x-forwarded-host","x-forwarded-proto","x-real-ip"))


class DisplayClosed(Exception):
    def __init__(self,code):
        self.code=code


@dataclass(eq=False)
class Viewer:
    token: str
    wake: asyncio.Event=field(default_factory=asyncio.Event)
    last_seen: float=field(default_factory=time.monotonic)


@dataclass(eq=False)
class Publisher:
    token: str
    stop: asyncio.Event=field(default_factory=asyncio.Event)
    close_code: int=1012
    pending: Viewer | None=None
    next_pull: float=0.0
    last_pull: float=0.0
    last_capture: int | None=None
    clock_offset: float | None=None


@dataclass(frozen=True)
class Frame:
    publisher: Publisher
    viewer: Viewer
    captured_ms: int
    received_at: float
    received_ms: int
    sequence: int
    jpeg: bytes


class DisplayState:
    def __init__(self):
        self.publisher=None
        self.viewer=None
        self.latest=None
        self.sequence=0

    def set_publisher(self,source):
        if self.publisher is not None:
            self.publisher.stop.set()
        self.publisher=source
        self.clear_frame()

    def clear_frame(self):
        self.latest=None
        if self.viewer is not None:
            self.viewer.wake.set()

    def publish(self,source,viewer,captured,received,jpeg):
        self.sequence+=1
        self.latest=Frame(source,viewer,captured,received,int(time.time()*1000),self.sequence,jpeg)
        viewer.last_seen=received
        viewer.wake.set()


_state=DisplayState()
# A single decoder may finish after a superseded publisher disconnects.
# Never enqueue a second decode job while that native call is outstanding.
_decoder=ThreadPoolExecutor(max_workers=1,thread_name_prefix="asterion-phone-display")
_decoding=None


def _token(scope):
    values=scope.headers.getlist("authorization")
    if len(values)!=1 or not values[0].startswith("Bearer "):
        return None
    candidate=values[0][7:]
    return candidate if 32<=len(candidate)<=512 and candidate.isascii() else None


def _authorized(candidate):
    if candidate is None:
        return False
    try:
        current=load_registered_phone()
    except (OSError,ValueError,TypeError):
        return False
    token=current.get("token") if isinstance(current,dict) else None
    return (isinstance(token,str) and 32<=len(token)<=512 and token.isascii()
            and hmac.compare_digest(token,candidate))


def _local(request):
    authority=request.headers.getlist("host")
    return (request.client is not None and request.client.host in ("127.0.0.1","::1")
            and len(authority)==1 and authority[0].lower() in _LOCAL_HOSTS
            and not any(name in request.headers for name in _FORWARDED))


def _parse_frame(raw):
    if not isinstance(raw,bytes):
        raise DisplayClosed(1003)
    if len(raw)>MAX_JPEG+8:
        raise DisplayClosed(1009)
    if len(raw)<12 or raw[8:10]!=b"\xff\xd8" or raw[-2:]!=b"\xff\xd9":
        raise DisplayClosed(1003)
    captured=struct.unpack_from(">Q",raw)[0]
    if captured>0x7fff_ffff_ffff_ffff:
        raise DisplayClosed(1008)
    return captured,raw[8:]


def _valid_jpeg(jpeg):
    try:
        with Image.open(io.BytesIO(jpeg),formats=("JPEG",)) as image:
            width,height=image.size
            if (not 1<=width<=MAX_SIDE or not 1<=height<=MAX_SIDE
                or width*height>MAX_PIXELS or image.mode not in ("L","RGB")):
                return False
            image.load()
            return True
    except (OSError,ValueError,SyntaxError,Image.DecompressionBombError):
        return False


async def _admit_jpeg(jpeg):
    global _decoding
    if _decoding is not None and not _decoding.done():
        return None
    _decoding=_decoder.submit(_valid_jpeg,jpeg)
    # If this socket is displaced, the in-progress decode remains the
    # single bounded worker until it finishes. Its pixels cannot publish.
    return await asyncio.shield(asyncio.wrap_future(_decoding))


def _check_publisher(source):
    if _state.publisher is not source:
        raise DisplayClosed(1012)
    if source.stop.is_set():
        raise DisplayClosed(source.close_code)
    if not _authorized(source.token):
        raise DisplayClosed(1008)


def _viewer_for(source):
    viewer=_state.viewer
    if viewer is not None and hmac.compare_digest(source.token,viewer.token):
        return viewer
    return None


async def _pull(ws,source):
    while True:
        _check_publisher(source)
        now=time.monotonic()
        # The deployed wire protocol has no request ID. Never overwrite an
        # outstanding demand, even if its reader closed. A late reply either
        # belongs to that reader or is discarded; it cannot satisfy another.
        if source.pending is not None and now-source.last_pull>FRAME_MAX_AGE:
            raise DisplayClosed(1011)
        viewer=_viewer_for(source)
        if viewer is None:
            await asyncio.sleep(AUTH_INTERVAL)
            continue
        if now-viewer.last_seen>VIEW_IDLE:
            raise DisplayClosed(1011)
        if now>=source.next_pull and source.pending is None:
            source.pending=viewer
            source.last_pull=now
            source.next_pull=now+PULL_INTERVAL
            await asyncio.wait_for(ws.send_text("frame"),timeout=1.0)
        await asyncio.sleep(PULL_INTERVAL)


async def _receive(ws,source):
    while True:
        message=await ws.receive()
        if message["type"]=="websocket.disconnect":
            return
        _check_publisher(source)
        # A late reply to a retired viewer may still be in flight, but no
        # decode or publication is allowed without a current demand.
        pending=source.pending
        source.pending=None
        if pending is None:
            raise DisplayClosed(1008)
        if pending is not _viewer_for(source):
            continue
        captured,jpeg=_parse_frame(message.get("bytes"))
        received=time.monotonic()
        if source.last_capture is not None and captured<=source.last_capture:
            raise DisplayClosed(1008)
        offset=received-captured/1000
        # Clocks are independent, so the first demand is an offset baseline,
        # not a cross-device timestamp assertion. Bound additional queued
        # capture age and implausible advances on this same phone connection.
        if (received-source.last_pull>FRAME_MAX_AGE or
            (source.clock_offset is not None and abs(offset-source.clock_offset)>FRAME_MAX_AGE)):
            raise DisplayClosed(1008)
        admitted=await _admit_jpeg(jpeg)
        if admitted is False:
            raise DisplayClosed(1003)
        if admitted is None:
            continue
        _check_publisher(source)
        if pending is not _viewer_for(source):
            continue
        if time.monotonic()-received>FRAME_MAX_AGE:
            raise DisplayClosed(1008)
        source.last_capture=captured
        source.clock_offset=offset if source.clock_offset is None else min(source.clock_offset,offset)
        _state.publish(source,pending,captured,received,jpeg)


@router.websocket("/phone/display")
async def phone_display(ws: WebSocket):
    identity=_token(ws)
    if ws.scope.get("query_string") or not _authorized(identity):
        await ws.close(code=1008)
        return
    await ws.accept()
    if not _authorized(identity):
        await ws.close(code=1008)
        return
    source=Publisher(identity)
    _state.set_publisher(source)
    receive=asyncio.create_task(_receive(ws,source))
    pull=asyncio.create_task(_pull(ws,source))
    stopped=asyncio.create_task(source.stop.wait())
    tasks=(receive,pull,stopped)
    code=1000
    try:
        done,_=await asyncio.wait(tasks,return_when=asyncio.FIRST_COMPLETED)
        if _state.publisher is not source:
            code=1012
        elif stopped in done:
            code=source.close_code
        else:
            for task in (receive,pull):
                if task in done:
                    task.result()
    except DisplayClosed as exc:
        code=exc.code
    except (WebSocketDisconnect,RuntimeError,OSError,asyncio.TimeoutError):
        code=1011
    finally:
        if _state.publisher is source:
            _state.publisher=None
            _state.clear_frame()
        for task in tasks:
            task.cancel()
        await asyncio.gather(*tasks,return_exceptions=True)
        with suppress(WebSocketDisconnect,RuntimeError,OSError,asyncio.TimeoutError):
            await asyncio.wait_for(ws.close(code=code),timeout=1.0)


def _frame_current(frame,viewer):
    return (frame is not None and frame.viewer is viewer and frame.publisher is _state.publisher
            and _state.viewer is viewer and _authorized(viewer.token)
            and 0<=time.monotonic()-frame.received_at<=FRAME_MAX_AGE)


def _retire_viewer(viewer):
    if _state.viewer is viewer:
        _state.viewer=None
        _state.clear_frame()


async def _feed(viewer):
    last=0
    try:
        while _state.viewer is viewer and _authorized(viewer.token):
            publisher=_state.publisher
            if publisher is None or _viewer_for(publisher) is not viewer:
                return
            if time.monotonic()-viewer.last_seen>VIEW_IDLE:
                publisher.close_code=1011
                publisher.stop.set()
                return
            frame=_state.latest
            if _frame_current(frame,viewer) and frame.sequence>last:
                last=frame.sequence
                yield (f"--{BOUNDARY}\r\nContent-Type: image/jpeg\r\nContent-Length: {len(frame.jpeg)}\r\n"
                       f"X-Asterion-Captured-Elapsed-Ms: {frame.captured_ms}\r\n"
                       f"X-Asterion-Received-Unix-Ms: {frame.received_ms}\r\n"
                       f"X-Asterion-Sequence: {frame.sequence}\r\n\r\n").encode("ascii")
                if not _frame_current(frame,viewer):
                    return
                yield frame.jpeg
                yield b"\r\n"
                continue
            viewer.wake.clear()
            try:
                await asyncio.wait_for(viewer.wake.wait(),timeout=AUTH_INTERVAL)
            except asyncio.TimeoutError:
                pass
    finally:
        _retire_viewer(viewer)


class DisplayFeedResponse(StreamingResponse):
    def __init__(self,viewer):
        self.viewer=viewer
        super().__init__(_feed(viewer),media_type=f"multipart/x-mixed-replace; boundary={BOUNDARY}",
            headers={"Cache-Control":"no-store, private","Pragma":"no-cache","X-Content-Type-Options":"nosniff",
                     "Cross-Origin-Resource-Policy":"same-origin"})

    async def __call__(self,scope,receive,send):
        async def bounded_send(message):
            await asyncio.wait_for(send(message),timeout=2.0)
        try:
            await super().__call__(scope,receive,bounded_send)
        except asyncio.TimeoutError:
            # A stalled local reader does not own the only viewer indefinitely.
            with suppress(asyncio.TimeoutError,OSError,RuntimeError):
                await bounded_send({"type":"http.response.body","body":b"","more_body":False})
        finally:
            # Also release a reservation cancelled before the generator starts.
            _retire_viewer(self.viewer)


@router.get("/phone/display/feed")
async def phone_display_feed(request: Request):
    identity=_token(request)
    if request.scope.get("query_string") or not _local(request) or not _authorized(identity):
        raise HTTPException(403,"Android display requires local paired authorization")
    publisher=_state.publisher
    if publisher is None or not hmac.compare_digest(publisher.token,identity):
        raise HTTPException(503,"No authenticated Android display publisher")
    if _state.viewer is not None:
        raise HTTPException(409,"Android display already has a local viewer")
    viewer=Viewer(identity)
    _state.clear_frame()
    _state.viewer=viewer
    return DisplayFeedResponse(viewer)
