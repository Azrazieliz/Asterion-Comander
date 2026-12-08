"""Phone-initiated authenticated WebSocket backchannel for direct Android native RPC.

No GitHub polling, no public Android listener, no cloud model. The phone
uses its existing Windows pairing credential over TLS. Disconnections or
timeouts are uncertain outcomes: a dispatched request is never replayed.
"""
from __future__ import annotations

import asyncio
import hashlib
import hmac
import json
import os
import secrets
from pathlib import Path
from typing import Any

from .diagnostic_core import try_record
from .pairing import is_authorized as paired_device_is_authorized
from .phone_bridge import load as load_registered_phone
from . import windows_reverse_rpc as reverse
from fastapi import APIRouter, WebSocket
from starlette.websockets import WebSocketDisconnect

# Use the canonical Windows Control pairing ledger. It is written by
# POST /api/v1/pair and is shared by both native agent and native RPC gateway.
# Do not keep a second inconsistent copy under LOCALAPPDATA.
router = APIRouter()
_active: WebSocket | None = None
_active_registration: str | None = None
_pending: dict[str, asyncio.Future] = {}
_reverse_active: dict[int, set[asyncio.Task]] = {}
# Increment only after a response matched a currently outstanding request.
# A different operation answering during a reconnect challenge is proof
# that the old socket is not dead, even if the challenge itself times out.
_response_epoch=0
_send_lock = asyncio.Lock()


class DirectPhoneUncertain(RuntimeError):
    pass


def _authorized(candidate: str) -> bool:
    # The Android primary device uses the SAME native agent token already
    # registered through /api/v1/phone/register. Its revocation immediately
    # removes cellular access, and there is no extra PC pairing requirement.
    if not isinstance(candidate, str) or not (32 <= len(candidate) <= 512):
        return False
    record = load_registered_phone()
    registered = record.get("token") if isinstance(record, dict) else None
    if isinstance(registered, str) and len(registered) >= 32:
        if hmac.compare_digest(candidate.encode(), registered.encode()):
            return True
    # Preserve compatibility with an existing owner-approved Windows pairing.
    return paired_device_is_authorized(candidate)


def _registration_identity() -> str | None:
    record=load_registered_phone()
    token=record.get("token") if isinstance(record,dict) else None
    return hashlib.sha256(token.encode()).hexdigest() if isinstance(token,str) and token else None


def _session_authorized(ws: WebSocket) -> bool:
    header=ws.headers.get("authorization","")
    return (header.startswith("Bearer ") and
            _active_registration==_registration_identity() and _authorized(header[7:]))


def _registered_session(ws: WebSocket) -> bool:
    record=load_registered_phone()
    token=record.get('token') if isinstance(record,dict) else None
    return (_active is ws and _session_authorized(ws) and isinstance(token,str)
            and hmac.compare_digest(ws.headers.get('authorization',''),'Bearer '+token))


def connected() -> bool:
    return _active is not None and _session_authorized(_active)


def _fail_pending(reason: str) -> None:
    for future in list(_pending.values()):
        if not future.done():
            future.set_exception(DirectPhoneUncertain(reason))
    _pending.clear()


async def _idle_session_unresponsive(previous: WebSocket, candidate: str) -> bool:
    """Challenge the old paired device before admitting its reconnect.

    Only the same registered phone bearer can challenge an idle session.
    A healthy connection or any dispatched request prevents takeover.
    Use the installed Android native ping RPC, not a synthetic socket flag.
    """
    registered=load_registered_phone()
    token=registered.get("token") if isinstance(registered,dict) else None
    if (not isinstance(token,str) or not hmac.compare_digest(token,candidate)
            or not hmac.compare_digest(previous.headers.get("authorization",""),"Bearer "+token)):
        return False
    if _active is not previous or _pending or _reverse_active.get(id(previous)) or not _session_authorized(previous):
        return False
    nonce=secrets.token_hex(16)
    epoch=_response_epoch
    try:
        answer=await invoke({"jsonrpc":"2.0","id":nonce,"method":"ping"},timeout=2.0)
        # A matched authenticated RPC response, even an error, is liveness.
        # The ping need not succeed as an application operation.
        return False
    except (DirectPhoneUncertain,ConnectionError):
        return _active is previous and _response_epoch==epoch


@router.websocket("/phone/live")
async def phone_live(ws: WebSocket):
    global _active, _active_registration, _response_epoch
    header = ws.headers.get("authorization", "")
    # Record exact server-side rejection stage, NEVER the bearer or source IP.
    if not header.startswith("Bearer ") or not _authorized(header[7:]):
        try_record("security_failure",component="phone_wss_relay",severity="warning",
                   state="failed",attributes={"stage":"authorization",
                       "reason":"missing_bearer_header" if not header.startswith("Bearer ") else "unapproved_phone_key"})
        await ws.close(code=1008)
        return
    # The challenge must run outside the send lock so the old session can
    # actually answer it. Revalidate the exact predecessor under that lock.
    previous=_active
    before_probe=_response_epoch
    stale=False
    if previous is not None and _session_authorized(previous):
        stale=await _idle_session_unresponsive(previous,header[7:])
    async with _send_lock:
        # Preserve a healthy or busy session and never replace a different
        # predecessor that connected during the probe. An idle, unresponsive
        # old session with the same registered bearer may be retired.
        if _active is not None:
            if _session_authorized(_active) and not (
                    stale and _active is previous and not _pending
                    and not _reverse_active.get(id(previous)) and _response_epoch==before_probe):
                try_record("transport_error",component="phone_wss_relay",severity="warning",
                           state="failed",attributes={"stage":"upgrade","reason":"session_already_active"})
                await ws.close(code=1008)
                return
            revoked=_active
            _active=None
            _active_registration=None
            _fail_pending("Phone pairing or authenticated session changed; previous request outcome uncertain")
            try:
                await asyncio.wait_for(revoked.close(code=1008),1.0)
            except (RuntimeError,WebSocketDisconnect,OSError,asyncio.TimeoutError):
                pass
        # Recheck after the previous asynchronous close.
        if not _authorized(header[7:]):
            await ws.close(code=1008)
            return
        registration=_registration_identity()
        await ws.accept()
        _active=ws
        _active_registration=registration
    try_record("phone_connected",component="phone_wss_relay",state="connected",
               attributes={"stage":"websocket_accepted"})
    reverse_tasks: set[asyncio.Task] = set()
    reverse_ids: set[str] = set()
    _reverse_active[id(ws)] = reverse_tasks

    async def reverse_reply(request_id: str, command: Any):
        answer = await reverse.dispatch(command, authorized=lambda: _registered_session(ws))
        async with _send_lock:
            if _registered_session(ws):
                await ws.send_text(json.dumps({'windows_response': request_id, **answer},
                                              separators=(',', ':'), allow_nan=False))

    def retire_reverse(task: asyncio.Task):
        reverse_tasks.discard(task)
        if not task.cancelled():
            task.exception()

    try:
        while True:
            raw = await ws.receive_text()
            if _active is not ws:
                break
            if not _session_authorized(ws):
                await ws.close(code=1008)
                break
            if len(raw) > 8_000_000:
                raise ValueError("Android native RPC result too large")
            message = json.loads(raw)
            if not isinstance(message, dict):
                continue
            if message.get("pong") is True:
                continue
            if 'windows_request' in message:
                request_id = message['windows_request']
                if (not _registered_session(ws) or set(message) != {'windows_request','operation'}
                        or not isinstance(request_id,str) or not reverse.REQUEST_ID.fullmatch(request_id)
                        or request_id in reverse_ids or len(reverse_ids) >= reverse.MAX_SESSION_IDS
                        or len(raw.encode('utf-8')) > reverse.MAX_REQUEST
                        or len(reverse_tasks) >= reverse.MAX_IN_FLIGHT):
                    # No duplicate dispatch. Close this exact connection so the
                    # phone treats outstanding mutations as uncertain, not refused.
                    await ws.close(code=1008)
                    break
                reverse_ids.add(request_id)
                _response_epoch += 1
                task=asyncio.create_task(reverse_reply(request_id,message['operation']))
                reverse_tasks.add(task)
                task.add_done_callback(retire_reverse)
                continue
            id_ = message.get("id")
            if not isinstance(id_, str):
                continue
            future = _pending.pop(id_, None)
            if future is None or future.done():
                continue
            response = message.get("rpc")
            if not isinstance(response, dict) or response.get("jsonrpc") != "2.0":
                future.set_exception(DirectPhoneUncertain("Invalid phone native RPC response"))
            else:
                future.set_result(response)
    except (WebSocketDisconnect, ValueError, RuntimeError):
        pass
    finally:
        # Stop waiting for the local worker on disconnect. An already dispatched
        # operation may have committed; never claim it was cancelled or replay it.
        outstanding=list(reverse_tasks)
        for task in outstanding:
            task.cancel()
        if outstanding:
            await asyncio.gather(*outstanding,return_exceptions=True)
        _reverse_active.pop(id(ws),None)
        if _active is ws:
            _active = None
            _active_registration = None
            try_record("transport_error",component="phone_wss_relay",severity="warning",
                       state="disconnected",attributes={"stage":"session_end"})
            _fail_pending("Phone direct HTTPS session dropped; outcome uncertain")


async def invoke(rpc: dict[str, Any], timeout: float = 22.0) -> dict:
    ws = _active
    if ws is None or not _session_authorized(ws):
        raise ConnectionError("Phone direct cellular connection is offline")
    method = rpc.get("method")
    if method not in ("tools/call", "tools/list", "ping"):
        raise ValueError("Unsupported Android native RPC relay method")
    if method == "tools/call":
        params = rpc.get("params")
        name = params.get("name") if isinstance(params, dict) else None
        if not isinstance(name, str) or not name.startswith("control_phone_"):
            raise ValueError("Not an Android Control tool")
    id_ = secrets.token_hex(16)
    future = asyncio.get_running_loop().create_future()
    _pending[id_] = future
    async def dispatch_and_wait():
        async with _send_lock:
            if _active is not ws or not _session_authorized(ws):
                raise DirectPhoneUncertain("Phone session or pairing changed before dispatch")
            await ws.send_text(json.dumps({"id": id_, "rpc": rpc}, separators=(",", ":")))
        answer=await future
        if answer.get("id")!=rpc.get("id"):
            raise DirectPhoneUncertain("Native RPC response identity mismatch")
        return answer
    try:
        # A stalled send or lock acquisition must consume the same bounded
        # budget as the response. A timeout is uncertain, never replayable.
        answer=await asyncio.wait_for(dispatch_and_wait(), timeout)
        global _response_epoch
        _response_epoch+=1
        return answer
    except (asyncio.TimeoutError, WebSocketDisconnect, RuntimeError, OSError) as exc:
        raise DirectPhoneUncertain("Android direct native RPC command outcome uncertain") from exc
    finally:
        _pending.pop(id_, None)
        if not future.done():
            future.cancel()
        elif not future.cancelled():
            # A send failure may race revocation before this future is
            # awaited. Retrieve its terminal exception, never replay.
            future.exception()
