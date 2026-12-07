"""Exercise actual authenticated route and decoded-frame recovery evidence."""
import io
import json

import httpx
import pytest
from PIL import Image

from asterion_remote import native_routes, phone_bridge

TOKEN = "fixture-" * 8
BASE = "http://192.168.5.8:8973"


def setup_phone(monkeypatch, tmp_path, handler):
    monkeypatch.setattr(phone_bridge, "STATE", tmp_path / "pair.json")
    phone_bridge.STATE.write_text(json.dumps({
        "base_url": BASE, "token": TOKEN, "device": "Samsung"
    }), encoding="utf-8")
    client = httpx.Client(transport=httpx.MockTransport(handler),
                          trust_env=False, follow_redirects=False)
    monkeypatch.setattr(phone_bridge, "_phone_http", client)
    return client


@pytest.mark.parametrize("route", ["native_wss", "private_lan"])
def test_phone_status_records_actual_authenticated_transport(monkeypatch, tmp_path, route):
    seen = []
    health = {"ok": True, "device": "Samsung", "accessible": True, "capture": False,
              "remote_transport": {"direct_mcp": {"connected": True}}}

    def handler(req):
        assert req.headers["authorization"] == "Bearer " + TOKEN
        seen.append(str(req.url))
        if req.url.host == "127.0.0.1":
            if route == "native_wss":
                return httpx.Response(200, json={"kind": "json", "value": health})
            return httpx.Response(503, json={"detail": {"state": "no_session", "dispatched": False}})
        assert str(req.url) == BASE + "/health"
        return httpx.Response(200, json=health)

    with setup_phone(monkeypatch, tmp_path, handler):
        result = native_routes.phone_status()
    assert result["reachable"] is True and result["transport"] == route
    assert result["roundtrip_ms"] >= 0 and result["observed_unix_ms"] > 0
    assert len(seen) == (1 if route == "native_wss" else 2)


@pytest.mark.parametrize("health", [{"ok": False, "device": "Samsung"},
                                   {"ok": True, "device": "Other"},
                                   {"device": "Samsung"}, []])
def test_bad_health_cannot_certify_phone(monkeypatch, tmp_path, health):
    def handler(req):
        return httpx.Response(200, json={"kind": "json", "value": health})
    with setup_phone(monkeypatch, tmp_path, handler):
        result = native_routes.phone_status()
    assert result["reachable"] is False
    assert "transport" not in result


def test_replaced_pairing_invalidates_native_probe(monkeypatch, tmp_path):
    def handler(req):
        phone_bridge.save_pairing({"base_url": "http://192.168.5.9:8973",
                                   "token": TOKEN, "device": "Samsung"})
        return httpx.Response(200, json={"kind": "json", "value": {"network": "wifi"}})
    with setup_phone(monkeypatch, tmp_path, handler):
        assert phone_bridge.probe_native_wss_roundtrip()["verified"] is False


@pytest.mark.parametrize("mode", ["valid", "stale", "corrupt", "wrong_geometry", "inactive"])
def test_recovery_frame_is_decoded_not_inferred_from_capture_flag(monkeypatch, tmp_path, mode):
    seen = []
    size = (64, 32) if mode != "wrong_geometry" else (32, 32)
    buf = io.BytesIO()
    Image.new("RGB", size, (20, 40, 60)).save(buf, "JPEG")
    payload = b"not pixels" if mode == "corrupt" else buf.getvalue()
    status = {"ok": True, "capture_authorized": mode != "inactive", "stream_ready": True,
              "last_frame_age_ms": 6000 if mode == "stale" else 50,
              "frame_width": 64, "frame_height": 32}

    def handler(req):
        if req.url.host == "127.0.0.1":
            return httpx.Response(503, json={"detail": {"state": "no_session", "dispatched": False}})
        seen.append(req.url.path)
        if req.url.path == "/stream/status":
            return httpx.Response(200, json=status)
        assert req.url.path == "/screen"
        return httpx.Response(200, content=payload, headers={"content-type": "image/jpeg"})

    with setup_phone(monkeypatch, tmp_path, handler):
        result = native_routes.phone_screen_status(verify_frame=True)
    evidence = result["frame_verification"]
    assert evidence["verified"] is (mode == "valid")
    if mode == "valid":
        assert evidence["width"] == 64 and evidence["height"] == 32
        assert evidence["transport"] == "private_lan"
        assert set(evidence) == {"verified", "transport", "width", "height", "observed_unix_ms"}
    if mode in ("stale", "inactive"):
        assert seen == ["/stream/status"]
    else:
        assert seen == ["/stream/status", "/screen"]


@pytest.mark.parametrize("route", ["native_wss", "private_lan"])
def test_redirect_never_certifies_transport_or_replays_input(monkeypatch, tmp_path, route):
    seen = []
    def handler(req):
        seen.append((req.method, str(req.url)))
        if route == "private_lan" and req.url.host == "127.0.0.1":
            return httpx.Response(503, json={"detail": {"state": "no_session", "dispatched": False}})
        return httpx.Response(302, headers={"Location": "http://192.168.5.9:8973/health"},
                              json={"kind": "json", "value": {"ok": True, "device": "Samsung"},
                                    "ok": True, "device": "Samsung"})
    with setup_phone(monkeypatch, tmp_path, handler):
        assert native_routes.phone_status()["reachable"] is False
        seen.clear()
        from fastapi import HTTPException
        with pytest.raises(HTTPException):
            phone_bridge.request("/input", "POST", {"action": "home"})
    assert len(seen) == (1 if route == "native_wss" else 2)
    assert all("192.168.5.9" not in url for _, url in seen)
