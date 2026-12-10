"""Cellular WSS phone RPC: authentication, exact Android tools and no side-effect replay."""
from __future__ import annotations

import json
from pathlib import Path

import httpx
import pytest
from fastapi import FastAPI, HTTPException
from fastapi.testclient import TestClient

from asterion_remote import native_phone_rpc as rpc
from asterion_remote import phone_bridge

TOKEN = "paired-native-control-test-" + "K" * 40


def app_client(monkeypatch, online=True):
    monkeypatch.setattr(rpc, "load_registered_phone", lambda: {"token": TOKEN})
    monkeypatch.setattr(rpc, "connected", lambda: online)
    app = FastAPI()
    app.include_router(rpc.router)
    return TestClient(app, client=("127.0.0.1", 8123))


def test_phone_rpc_is_loopback_and_pairing_only(monkeypatch):
    monkeypatch.setattr(rpc, "load_registered_phone", lambda: {"token": TOKEN})
    app = FastAPI()
    app.include_router(rpc.router)
    with TestClient(app) as public_client:
        assert public_client.post("/phone/rpc", json={"path": "/health"}).status_code == 403
    with app_client(monkeypatch) as client:
        assert client.post("/phone/rpc", json={"path": "/health"}).status_code == 401
        assert client.post("/phone/rpc", headers={"Authorization": "Bearer bad"},
                           json={"path": "/health"}).status_code == 401


def test_phone_rpc_connected_cellular_uses_android_tool(monkeypatch):
    called = []
    async def invoke(record, timeout):
        called.append((record, timeout))
        return {"jsonrpc": "2.0", "id": record["id"],
                "result": {"content": [{"type": "text", "text": json.dumps(
                    {"ok": True, "network": "cellular", "connected": True})}]}}
    monkeypatch.setattr(rpc, "invoke", invoke)
    with app_client(monkeypatch) as client:
        result = client.post("/phone/rpc", headers={"Authorization": "Bearer " + TOKEN},
                             json={"path": "/network/status", "method": "GET"}).json()
    assert result["kind"] == "json"
    assert result["value"]["network"] == "cellular"
    assert called[0][0]["params"] == {"name": "control_phone_network_status", "arguments": {}}
    assert len(called) == 1


def test_post_dispatch_is_once_and_preserves_arguments(monkeypatch):
    sent = []
    async def invoke(record, timeout):
        sent.append(record)
        return {"jsonrpc": "2.0", "id": record["id"],
                "result": {"content": [{"type": "text", "text": '{"ok":true}'}]}}
    monkeypatch.setattr(rpc, "invoke", invoke)
    with app_client(monkeypatch) as client:
        resp = client.post("/phone/rpc", headers={"Authorization": "Bearer " + TOKEN},
                           json={"path": "/input", "method": "POST",
                                 "payload": {"action": "home"}})
        assert resp.status_code == 200, resp.text
    assert len(sent) == 1
    assert sent[0]["params"]["arguments"] == {"action": "home"}


def test_missing_socket_is_proven_not_dispatched(monkeypatch):
    with app_client(monkeypatch, online=False) as client:
        resp = client.post("/phone/rpc", headers={"Authorization": "Bearer " + TOKEN},
                           json={"path": "/input", "method": "POST",
                                 "payload": {"action": "home"}})
    assert resp.status_code == 503
    assert resp.json()["detail"] == {"state": "no_session", "dispatched": False}


def test_uncertain_socket_cannot_be_called_success(monkeypatch):
    async def uncertain(record, timeout):
        raise rpc.DirectPhoneUncertain("session dropped")
    monkeypatch.setattr(rpc, "invoke", uncertain)
    with app_client(monkeypatch) as client:
        resp = client.post("/phone/rpc", headers={"Authorization": "Bearer " + TOKEN},
                           json={"path": "/input", "method": "POST",
                                 "payload": {"action": "home"}})
    assert resp.status_code == 504
    assert resp.json()["detail"]["dispatched"] is True


def test_route_map_matches_android_implemented_tools():
    src = (Path(__file__).resolve().parents[1] / "android/app/src/main/java/"
           "com/asterion/control/AndroidMcp.java").read_text(encoding="utf-8")
    for name in rpc.ROUTES.values():
        assert 'case "' + name + '"' in src, name


def test_unknown_route_cannot_dispatch(monkeypatch):
    with app_client(monkeypatch) as client:
        resp = client.post("/phone/rpc", headers={"Authorization": "Bearer " + TOKEN},
                           json={"path": "/shell", "method": "POST", "payload": {}})
    assert resp.status_code == 404
    assert resp.json()["detail"]["dispatched"] is False


def test_windows_phone_bridge_uses_wss_before_private_lan(monkeypatch, tmp_path):
    monkeypatch.setattr(phone_bridge, "STATE", tmp_path / "pair.json")
    phone_bridge.STATE.write_text(json.dumps({"base_url": "http://192.168.5.8:8973",
                                                "token": TOKEN}))
    seen = []
    class Native:
        def post(self, url, json, headers, timeout):
            seen.append(("wss", json["path"]))
            return httpx.Response(200, json={"kind": "json",
                                                "value": {"network": "cellular"}})
        def request(self, *a, **kw):
            raise AssertionError("Cellular command must not dial stale LAN address")
    monkeypatch.setattr(phone_bridge, "_phone_http", Native())
    result = phone_bridge.request("/network/status").json()
    assert result["network"] == "cellular"
    assert seen == [("wss", "/network/status")]


def test_no_replay_of_uncertain_phone_post(monkeypatch, tmp_path):
    monkeypatch.setattr(phone_bridge, "STATE", tmp_path / "pair.json")
    phone_bridge.STATE.write_text(json.dumps({"base_url": "http://192.168.5.8:8973",
                                                "token": TOKEN}))
    class Lost:
        def post(self, *args, **kwargs):
            raise httpx.ReadTimeout("socket response vanished")
        def request(self, *a, **kw):
            raise AssertionError("POST side effect must NEVER replay over LAN")
    monkeypatch.setattr(phone_bridge, "_phone_http", Lost())
    with pytest.raises(HTTPException, match="outcome unknown"):
        phone_bridge.request("/input", "POST", {"action": "home"})


def test_no_session_allows_private_lan_fallback(monkeypatch, tmp_path):
    monkeypatch.setattr(phone_bridge, "STATE", tmp_path / "pair.json")
    phone_bridge.STATE.write_text(json.dumps({"base_url": "http://192.168.5.8:8973",
                                                "token": TOKEN}))
    seen = []
    class NoSession:
        def post(self, *a, **kw):
            seen.append("native-no-session")
            return httpx.Response(503, json={"detail": {"state": "no_session",
                                                           "dispatched": False}})
        def request(self, method, url, json, headers, timeout):
            seen.append("private-lan")
            return httpx.Response(200, json={"ok": True})
    monkeypatch.setattr(phone_bridge, "_phone_http", NoSession())
    assert phone_bridge.request("/health").json()["ok"] is True
    assert seen == ["native-no-session", "private-lan"]


def test_wss_roundtrip_probe_never_falls_back_to_wifi(monkeypatch, tmp_path):
    monkeypatch.setattr(phone_bridge, "STATE", tmp_path / "pair.json")
    phone_bridge.STATE.write_text(json.dumps({"base_url":"http://192.168.5.8:8973",
                                              "token":TOKEN}))
    attempted=[]
    monkeypatch.setattr(phone_bridge, "_request_via_outbound_wss",
                        lambda *a, **kw: attempted.append("wss") or None)
    class NoLan:
        def request(self, *args, **kwargs):
            pytest.fail("Native WSS-only verification must not use private LAN")
    monkeypatch.setattr(phone_bridge, "_phone_http", NoLan())
    assert phone_bridge.probe_native_wss_roundtrip() == {
        "verified": False, "reason": "native_wss_unavailable"}
    assert attempted == ["wss"]


def test_wss_roundtrip_probe_requires_real_native_network_response(monkeypatch, tmp_path):
    monkeypatch.setattr(phone_bridge, "STATE", tmp_path / "pair.json")
    phone_bridge.STATE.write_text(json.dumps({"base_url":"http://192.168.5.8:8973",
                                              "token":TOKEN}))
    monkeypatch.setattr(phone_bridge, "_request_via_outbound_wss",
                        lambda *args, **kwargs: httpx.Response(
                            200, json={"network":"cellular","connected":True}))
    verified=phone_bridge.probe_native_wss_roundtrip()
    assert verified["verified"] is True
    assert verified["network"] == "cellular"
    assert verified["transport"] == "native_wss"
    assert verified["roundtrip_ms"] >= 0
    assert verified["observed_unix_ms"] > 0
    monkeypatch.setattr(phone_bridge, "_request_via_outbound_wss",
                        lambda *args, **kwargs: httpx.Response(200, json={"ok":True}))
    assert phone_bridge.probe_native_wss_roundtrip()["verified"] is False


def test_transfer_rpc_has_strict_route_specific_chunk_budget(monkeypatch):
    import base64
    content=base64.b64encode(b'a'*(512*1024)).decode()
    payload={'transfer_id':'valid-id-123','offset':0,'data':content}
    name,args=rpc.resolved_tool('POST','/transfer/chunk',payload)
    assert name=='control_phone_transfer_chunk' and args==payload
    for invalid in [dict(payload,data='%%%'),dict(payload,data=content+'AAAA'),
                    dict(payload,offset=-1),dict(payload,transfer_id='../bad'),
                    dict(payload,extra='x')]:
        with pytest.raises(HTTPException):
            rpc.resolved_tool('POST','/transfer/chunk',invalid)
    with pytest.raises(HTTPException):
        rpc.resolved_tool('POST','/input',{'data':content})


def test_ipv6_private_pairing_preserves_required_brackets():
    assert phone_bridge.validate_base('http://[fd00::7]:8973')=='http://[fd00::7]:8973'


def test_actual_websocket_session_revocation_and_reconnect(monkeypatch):
    """Real ASGI WebSocket + HTTP RPC, not a mock invoke or simulated phone result."""
    from concurrent.futures import ThreadPoolExecutor
    from starlette.websockets import WebSocketDisconnect
    from asterion_remote import native_phone_live as live
    from fastapi import FastAPI
    state={"token":TOKEN}
    next_token="new-pairing-"+"N"*40
    monkeypatch.setattr(live,"load_registered_phone",lambda:dict(state))
    monkeypatch.setattr(rpc,"load_registered_phone",lambda:dict(state))
    monkeypatch.setattr(live,"paired_device_is_authorized",lambda _:False)
    monkeypatch.setattr(live,"try_record",lambda *a,**kw:None)
    monkeypatch.setattr(live,"_active",None)
    monkeypatch.setattr(live,"_active_registration",None)
    monkeypatch.setattr(live,"_pending",{})
    import asyncio
    monkeypatch.setattr(live,"_send_lock",asyncio.Lock())
    app=FastAPI()
    app.include_router(live.router)
    app.include_router(rpc.router)
    def headers(token):return {"Authorization":"Bearer "+token}
    def answer(socket,network):
        envelope=socket.receive_json()
        req=envelope["rpc"]
        assert req["params"]["name"]=="control_phone_network_status"
        socket.send_json({"id":envelope["id"],"rpc":{"jsonrpc":"2.0","id":req["id"],
            "result":{"content":[{"type":"text","text":json.dumps({"network":network,"connected":True})}]}}})
    with TestClient(app,client=("127.0.0.1",8123)) as client, ThreadPoolExecutor(max_workers=1) as pool:
        def request(token):
            return client.post("/phone/rpc",headers=headers(token),
                json={"path":"/network/status","timeout_seconds":2})
        with client.websocket_connect("/phone/live",headers=headers(TOKEN)) as old:
            future=pool.submit(request,TOKEN)
            answer(old,"wifi")
            assert future.result(timeout=5).json()["value"]["network"]=="wifi"
            # A second valid socket cannot steal a live pairing which
            # answers the actual authenticated liveness challenge.
            def duplicate():
                with pytest.raises(WebSocketDisconnect):
                    with client.websocket_connect("/phone/live",headers=headers(TOKEN)):
                        pytest.fail("responsive authorized session silently replaced")
            rejected=pool.submit(duplicate)
            ping=old.receive_json()
            assert ping["rpc"]["method"]=="ping"
            old.send_json({"id":ping["id"],"rpc":{"jsonrpc":"2.0","id":ping["rpc"]["id"],"result":{}}})
            rejected.result(timeout=5)
            future=pool.submit(request,TOKEN)
            answer(old,"wifi")
            assert future.result(timeout=5).json()["value"]["network"]=="wifi"
            state["token"]=next_token
            assert request(next_token).status_code==503
            assert request(TOKEN).status_code==401
            with client.websocket_connect("/phone/live",headers=headers(next_token)) as new:
                future=pool.submit(request,next_token)
                answer(new,"cellular")
                result=future.result(timeout=5)
                assert result.status_code==200 and result.json()["value"]["network"]=="cellular"
            assert not live.connected()


def test_actual_asgi_stale_session_reconnect_and_response_identity(monkeypatch):
    from concurrent.futures import ThreadPoolExecutor
    import asyncio
    from asterion_remote import native_phone_live as live
    monkeypatch.setattr(live,"load_registered_phone",lambda:{"token":TOKEN})
    monkeypatch.setattr(rpc,"load_registered_phone",lambda:{"token":TOKEN})
    monkeypatch.setattr(live,"paired_device_is_authorized",lambda _:False)
    monkeypatch.setattr(live,"try_record",lambda *a,**kw:None)
    monkeypatch.setattr(live,"_active",None)
    monkeypatch.setattr(live,"_active_registration",None)
    monkeypatch.setattr(live,"_pending",{})
    monkeypatch.setattr(live,"_send_lock",asyncio.Lock())
    app=FastAPI()
    app.include_router(live.router)
    app.include_router(rpc.router)
    headers={"Authorization":"Bearer "+TOKEN}
    with TestClient(app,client=("127.0.0.1",8123)) as client, ThreadPoolExecutor(max_workers=1) as pool:
        def request():
            return client.post("/phone/rpc",headers=headers,json={"path":"/health","timeout_seconds":2})
        with client.websocket_connect("/phone/live",headers=headers) as stale:
            # No answer from the original authenticated socket. The real
            # server-side challenge must time out, close it and admit the
            # same paired device, not require a credential change.
            with client.websocket_connect("/phone/live",headers=headers) as replacement:
                abandoned=stale.receive_json()
                assert abandoned["rpc"]["method"]=="ping"
                future=pool.submit(request)
                message=replacement.receive_json()
                assert message["rpc"]["params"]["name"]=="control_phone_health"
                replacement.send_json({"id":message["id"],"rpc":{
                    "jsonrpc":"2.0","id":"wrong-request",
                    "result":{"content":[{"type":"text","text":'{"ok":true}'}]}}})
                assert future.result(timeout=5).status_code==504
                future=pool.submit(request)
                message=replacement.receive_json()
                replacement.send_json({"id":message["id"],"rpc":{
                    "jsonrpc":"2.0","id":message["rpc"]["id"],
                    "result":{"content":[{"type":"text","text":'{"ok":true}'}]}}})
                assert future.result(timeout=5).json()["value"]=={"ok":True}
        assert not live.connected()
