import asyncio

import httpx
import pytest
from fastapi import FastAPI
from fastapi.testclient import TestClient

from asterion_remote import github_bridge_git, native_phone_live, native_phone_pc


TOKEN = "control-test-pairing-" + "x" * 40
REQUEST_ID = "a" * 32


def frame(path="/api/v1/device-health", method="GET", token=TOKEN, body=None):
    return {"path": path, "method": method, "token": token, "body": body}


def test_reverse_requests_use_only_the_original_private_windows_agent(monkeypatch):
    actual_client = httpx.AsyncClient
    visits = []

    def handler(request):
        visits.append(request)
        return httpx.Response(200, json={"cpu_percent": 12.0, "memory": {"percent": 27}})

    monkeypatch.setattr(github_bridge_git, "agent_host", lambda: "http://127.0.0.1:8911")
    monkeypatch.setattr(httpx, "AsyncClient", lambda **args:
                        actual_client(transport=httpx.MockTransport(handler), **args))

    response = asyncio.run(native_phone_pc.windows_request(frame()))
    assert response["status"] == 200 and response["value"]["memory"]["percent"] == 27
    assert str(visits[0].url) == "http://127.0.0.1:8911/api/v1/device-health"
    assert visits[0].headers["Authorization"] == f"Bearer {TOKEN}"
    assert asyncio.run(native_phone_pc.windows_request(frame(token="invalid")))["status"] == 401
    assert len(visits) == 1


@pytest.mark.parametrize(("path", "method"), [
    ("https://example.test/api/v1/health", "GET"),
    ("/api/v1/pair", "POST"),
    ("/api/v1/screen?monitor=0", "GET"),
    ("/api/v1/phone/transfers/../pair", "POST"),
    ("/api/v1/input", "GET"),
    ("/api/v1/commands", "POST"),
    ("/api/v1/phone/transfers/" + "a" * 32, "DELETE"),
])
def test_cellular_frame_cannot_select_an_arbitrary_endpoint(path, method, monkeypatch):
    monkeypatch.setattr(github_bridge_git, "agent_host", lambda: pytest.fail("unexpected Windows call"))
    assert asyncio.run(native_phone_pc.windows_request(frame(path, method)))["status"] == 404


def test_paired_socket_returns_a_cellular_windows_receipt(monkeypatch):
    async def verified_windows_call(request):
        assert request == frame()
        return {"status": 200, "kind": "json", "value": {"ok": True}}

    monkeypatch.setattr(native_phone_live, "load_registered_phone", lambda: {"token": TOKEN})
    monkeypatch.setattr(native_phone_live, "windows_request", verified_windows_call)
    monkeypatch.setattr(native_phone_live, "try_record", lambda *args, **kwargs: None)
    app = FastAPI()
    app.include_router(native_phone_live.router)
    with TestClient(app) as client:
        with client.websocket_connect("/phone/live", headers={"Authorization": f"Bearer {TOKEN}"}) as ws:
            ws.send_json({"id": REQUEST_ID, "pc_request": frame()})
            assert ws.receive_json() == {"id": REQUEST_ID, "pc_response": {
                "status": 200, "kind": "json", "value": {"ok": True}}}
