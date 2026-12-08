"""Exercise reverse dispatch against an actual ASGI worker and live WS relay."""
import asyncio
import json

import httpx
import pytest
from fastapi import FastAPI, Header, HTTPException, Request
from fastapi.testclient import TestClient
from starlette.websockets import WebSocketDisconnect

from asterion_remote import native_phone_live as live
from asterion_remote import windows_reverse_rpc as reverse

PHONE = "registered-phone-" + "a" * 40
WINDOWS = "paired-windows-" + "b" * 40


def command(path="/api/v1/device-health", method="GET", body=None, bearer=WINDOWS):
    return {"method": method, "path": path, "bearer": bearer, "body": body}


def test_reverse_allowlist_excludes_proxy_and_privilege_paths():
    for path in ["http://example.test/a", "/api/v1/files", "/api/v1/pair",
                 "/api/v1/phone/register", "/api/v1/phone/transfers/../pair",
                 "/api/v1/phone/transfers/" + "a"*32 + "?x=y",
                 "/api/v1/phone/transfers/" + "a"*32 + "/%63ancel"]:
        assert not reverse.allowed("POST", path)
    assert reverse.allowed("GET", "/api/v1/device-health")
    assert reverse.allowed("POST", "/api/v1/phone/transfers/" + "a"*32 + "/cancel")
    assert not reverse.allowed("DELETE", "/api/v1/phone/transfers/" + "a"*32)


def test_reverse_live_session_nested_callback_and_original_authorization(monkeypatch):
    state = {"token": PHONE}
    for key, value in {"_active": None, "_active_registration": None, "_pending": {},
                       "_reverse_active": {}, "_send_lock": asyncio.Lock(),
                       "load_registered_phone": lambda: dict(state),
                       "paired_device_is_authorized": lambda _: False,
                       "try_record": lambda *a, **kw: None}.items():
        monkeypatch.setattr(live, key, value)
    worker = FastAPI()
    calls = []

    @worker.get("/api/v1/device-health")
    async def health(authorization: str = Header()):
        if authorization != "Bearer " + WINDOWS:
            raise HTTPException(401, "Denied")
        return {"host": "test-machine", "memory": {"percent": 30}}

    @worker.get("/api/v1/phone")
    async def phone(authorization: str = Header()):
        if authorization != "Bearer " + WINDOWS:
            raise HTTPException(401, "Denied")
        result = await live.invoke({"jsonrpc": "2.0", "id": "nested", "method": "ping"})
        return {"reachable": result["result"]["ok"], "transport": "native_wss"}

    @worker.post("/api/v1/phone/transfers")
    async def transfer(request: Request, authorization: str = Header()):
        if authorization != "Bearer " + WINDOWS:
            raise HTTPException(401, "Denied")
        value = await request.json()
        calls.append(value)
        return {"id": value["request_id"]}

    original_client = httpx.AsyncClient

    def local_client(**kwargs):
        assert kwargs["trust_env"] is False
        assert kwargs["follow_redirects"] is False
        return original_client(transport=httpx.ASGITransport(app=worker), **kwargs)

    monkeypatch.setattr(reverse.httpx, "AsyncClient", local_client)
    app = FastAPI()
    app.include_router(live.router)
    with TestClient(app) as client:
        with client.websocket_connect("/phone/live", headers={"Authorization": "Bearer " + PHONE}) as socket:
            def request(i, op):
                socket.send_json({"windows_request": i, "operation": op})
            request("1"*32, command())
            assert socket.receive_json() == {"windows_response": "1"*32, "status": 200,
                                            "body": {"host": "test-machine", "memory": {"percent": 30}}}
            request("2"*32, command("/api/v1/phone"))
            nested = socket.receive_json()
            assert nested["rpc"]["method"] == "ping"
            socket.send_json({"id": nested["id"], "rpc": {"jsonrpc": "2.0", "id": "nested",
                                                         "result": {"ok": True}}})
            assert socket.receive_json()["body"] == {"reachable": True, "transport": "native_wss"}
            request("3"*32, command(bearer="invalid-windows-" + "x"*40))
            assert socket.receive_json()["status"] == 401
            payload = {"request_id": "d"*32, "pc_path": "test.txt"}
            request("4"*32, command("/api/v1/phone/transfers", "POST", payload))
            assert socket.receive_json()["body"] == {"id": "d"*32}
            assert calls == [payload]
            request("4"*32, command("/api/v1/phone/transfers", "POST", payload))
            with pytest.raises(WebSocketDisconnect):
                socket.receive_json()
            assert calls == [payload]


def test_reverse_denied_before_local_worker_dispatch():
    assert asyncio.run(reverse.dispatch(command(), authorized=lambda: False))["status"] == 401
    assert asyncio.run(reverse.dispatch(command("/api/v1/files"), authorized=lambda: True))["status"] == 404
    assert asyncio.run(reverse.dispatch(command(body={"unexpected": True}), authorized=lambda: True))["status"] == 400
