"""Dedicated continuous native Windows display channel over the existing TLS ingress.

The only upstream is the original authenticated Windows desktop WebSocket.
Separate from the phone's RPC socket, so display traffic cannot starve command
receipts. Both existing pairings are required; no arbitrary HTTP or WS proxy.
"""
from __future__ import annotations

import asyncio
import contextlib
from dataclasses import dataclass, field
import hashlib
import hmac
import inspect
import json

from fastapi import APIRouter, WebSocket, WebSocketDisconnect
from websockets.asyncio.client import connect
from websockets.exceptions import WebSocketException
from .phone_bridge import load as load_registered_phone
from .desktop_view_continuity import HEADER as DESKTOP_VIEW_HEADER, parse as parse_desktop_view

router=APIRouter()
WORKER="ws://127.0.0.1:8911/api/v1/stream/desktop"
MAX_FRAME=4_000_008
MAX_COMMAND=1_000_000  # 131072 UTF-16 units, including worst-case JSON escaping
AUTH_RECHECK_SECONDS=.5
_ACTIVE=False
_ACTIVE_SLOT=None
_PENDING_SLOT=None


@dataclass(eq=False)
class ViewSlot:
    phone_key: str
    view: tuple[str, int] | None
    windows_key: str | None = None
    stop: asyncio.Event=field(default_factory=asyncio.Event)
    done: asyncio.Event=field(default_factory=asyncio.Event)

    def can_succeed(self, prior):
        return (prior is not None and prior.windows_key is not None and
                self.view is not None and prior.view is not None and
                hmac.compare_digest(self.phone_key,prior.phone_key) and
                self.view[0]==prior.view[0] and self.view[1]>prior.view[1])


def authorized(ws):
    if ws.scope.get("query_string"):return False
    values=ws.headers.getlist("authorization")
    if len(values)!=1:return False
    try:record=load_registered_phone()
    except (OSError,ValueError,TypeError):return False
    phone=record.get('token') if isinstance(record,dict) else None
    bearer=values[0]
    return (isinstance(phone,str) and 32<=len(phone)<=512 and
            hmac.compare_digest(bearer.encode(),('Bearer '+phone).encode()))


def valid_initial(row):
    if not isinstance(row,dict) or set(row)!={'token','monitor','fps','monitor_binding'}:
        return False
    token=row['token'];monitor=row['monitor'];fps=row['fps'];binding=row['monitor_binding']
    return (isinstance(token,str) and 32<=len(token)<=512 and token.isascii()
            and all(32<ord(ch)<127 for ch in token)
            and type(monitor) is int and 0<=monitor<=16 and type(fps) is int and 1<=fps<=20
            and isinstance(binding,dict) and set(binding)=={'index','left','top','width','height'}
            and all(type(v) is int for v in binding.values()) and binding['index']==monitor
            and 1<=binding['width']<=16384 and 1<=binding['height']<=16384
            and binding['width']*binding['height']<=32_000_000)


@router.websocket('/phone/desktop')
async def desktop(ws: WebSocket):
    global _ACTIVE,_ACTIVE_SLOT,_PENDING_SLOT
    if not authorized(ws):
        await ws.close(code=1008)
        return
    try:
        values=ws.headers.getlist(DESKTOP_VIEW_HEADER)
        if len(values)>1:raise ValueError("Duplicate desktop continuity")
        view_header=values[0] if values else None
        view=parse_desktop_view(view_header) if view_header is not None else None
    except ValueError:
        await ws.close(code=1008)
        return
    # Reserve one candidate before awaiting its first message. No concurrent
    # initializations or replacement of an unrelated active view.
    slot=ViewSlot(hashlib.sha256(ws.headers.getlist("authorization")[0].encode()).hexdigest(),view)
    prior=_ACTIVE_SLOT
    if _PENDING_SLOT is not None or (prior is not None and not slot.can_succeed(prior)):
        await ws.close(code=1013)
        return
    _PENDING_SLOT=slot
    tasks=[]
    close_code=1000
    def current():
        return _ACTIVE_SLOT is slot and not slot.stop.is_set() and authorized(ws)
    try:
        await ws.accept(headers=[(DESKTOP_VIEW_HEADER.encode("ascii"),view_header.encode("ascii"))] if view_header is not None else None)
        initial=await asyncio.wait_for(ws.receive_text(),5)
        if len(initial)>4096 or not authorized(ws):
            close_code=1008;return
        parsed=json.loads(initial)
        if not valid_initial(parsed):
            close_code=1008;return
        slot.windows_key=hashlib.sha256(parsed["token"].encode()).hexdigest()
        if prior is not None:
            # Even a legitimate new phone socket must present the exact
            # original Windows bearer for this logical view. No takeover of
            # another viewer or another pairing.
            if not slot.can_succeed(prior) or not hmac.compare_digest(slot.windows_key,prior.windows_key):
                close_code=1008;return
            if _ACTIVE_SLOT is prior:
                prior.stop.set()
                try:await asyncio.wait_for(prior.done.wait(),5)
                except asyncio.TimeoutError:
                    close_code=1013;return
        if _PENDING_SLOT is not slot or _ACTIVE_SLOT is not None or not authorized(ws):
            close_code=1013;return
        _PENDING_SLOT=None
        _ACTIVE_SLOT=slot;_ACTIVE=True
        kwargs=dict(open_timeout=4,close_timeout=2,max_size=MAX_FRAME,max_queue=1,
                    compression=None,ping_interval=20,ping_timeout=15)
        # websockets 14 has no system proxy support; 15+ must explicitly disable it.
        if 'proxy' in inspect.signature(connect).parameters:kwargs['proxy']=None
        async with connect(WORKER,**kwargs) as worker:
            if not current():return
            await worker.send(initial)  # original worker independently checks Windows bearer

            async def display():
                async for message in worker:
                    if not current():return
                    if isinstance(message,bytes):
                        if not 12<=len(message)<=MAX_FRAME or message[8:10]!=b'\xff\xd8' or message[-2:]!=b'\xff\xd9':
                            raise ValueError('Invalid bound desktop frame')
                        await asyncio.wait_for(ws.send_bytes(message),4)
                    else:
                        if len(message)>16384:raise ValueError('Invalid desktop receipt')
                        row=json.loads(message)
                        if not isinstance(row,dict) or row.get('type') not in ('stream_binding','input_ack','error'):
                            raise ValueError('Invalid desktop message')
                        await asyncio.wait_for(ws.send_text(message),4)

            async def input_():
                while current():
                    raw=await ws.receive_text()
                    if len(raw.encode('utf-8'))>MAX_COMMAND:raise ValueError('Desktop input exceeds budget')
                    row=json.loads(raw)
                    if not isinstance(row,dict) or set(row)!={'type','id','frame_id','payload'} or row['type']!='input':
                        raise ValueError('Invalid desktop input envelope')
                    if not current():return
                    await asyncio.wait_for(worker.send(raw),4)

            async def monitor_approval():
                while current():
                    try:await asyncio.wait_for(slot.stop.wait(),AUTH_RECHECK_SECONDS)
                    except asyncio.TimeoutError:pass

            watch=asyncio.create_task(monitor_approval())
            tasks=[asyncio.create_task(display()),asyncio.create_task(input_()),watch]
            try:
                ended,_=await asyncio.wait(tasks,return_when=asyncio.FIRST_COMPLETED)
                if slot.stop.is_set():close_code=1012
                elif watch in ended or not authorized(ws):close_code=1008
            finally:
                # Close input forwarding before leaving the old upstream WS.
                # A successor is not admitted until this context has exited.
                for task in tasks:task.cancel()
                await asyncio.gather(*tasks,return_exceptions=True)
                tasks=[]
    except (WebSocketDisconnect,WebSocketException,OSError,ValueError,TypeError,RuntimeError,asyncio.TimeoutError):
        pass
    finally:
        for task in tasks:task.cancel()
        if tasks:await asyncio.gather(*tasks,return_exceptions=True)
        if _PENDING_SLOT is slot:_PENDING_SLOT=None
        if _ACTIVE_SLOT is slot:_ACTIVE_SLOT=None;_ACTIVE=False
        slot.done.set()
        with contextlib.suppress(Exception):await ws.close(code=close_code)
