"""Private Windows pairing and broker contract, using an in-process transport."""
import asyncio
import base64
import hashlib
import json
import time

import httpx
import pytest
from fastapi import FastAPI
from fastapi.testclient import TestClient

from asterion_remote import native_routes, pairing, vpn_regional_broker as broker
from asterion_remote import windows_reverse_rpc as reverse

OWNER = "windows-admin-" + "0" * 36
WINDOWS = "windows-paired-" + "1" * 36
PHONE = "registered-phone-" + "2" * 36
BROKER = "independent-broker-" + "3" * 36
URL = "https://regional.example.test/private/enroll"
ATTEMPT = {"attempt_id": "a" * 32, "public_key": base64.b64encode(bytes(range(32))).decode()}
PEER = base64.b64encode(bytes(range(1, 33))).decode()
COUNTRY = "JP"


def lease(**changes):
    return {**ATTEMPT, "country": COUNTRY, "peer_public_key": PEER,
            "endpoint": "[2606:4700:4700::1111]:51820", "client_ipv4": "10.19.0.4/32",
            "client_ipv6": "fd42:4242::4/128", "dns": ["10.19.0.1", "2606:4700:4700::1111"],
            "expires_at_ms": time.time_ns() // 1_000_000 + 60_000, **changes}


class Body(httpx.AsyncByteStream):
    def __init__(self, value):
        self.value = value

    async def __aiter__(self):
        yield self.value


@pytest.fixture
def env(monkeypatch, tmp_path):
    ledger = tmp_path / "authorized.json"
    ledger.write_text(json.dumps([{"hash": hashlib.sha256(WINDOWS.encode()).hexdigest()}]), encoding="utf-8")
    monkeypatch.setattr(pairing, "PAIRED", ledger)
    monkeypatch.setattr(native_routes, "load", lambda: {"token": PHONE})
    monkeypatch.setenv("ASTERION_API_TOKEN", OWNER)
    monkeypatch.setenv(broker.URL_ENV, URL)
    monkeypatch.setenv(broker.TOKEN_ENV, BROKER)
    monkeypatch.setenv(broker.COUNTRY_ENV, COUNTRY)
    app = FastAPI()
    app.include_router(native_routes.router)
    return app, ledger


def post(client, value=ATTEMPT, token=WINDOWS):
    return client.post(broker.API_PATH, json=value, headers={"Authorization": "Bearer " + token})


def mock_broker(monkeypatch, callback):
    actual = httpx.AsyncClient
    clients = []

    def make_client(**kwargs):
        clients.append(kwargs)
        return actual(transport=httpx.MockTransport(callback), **kwargs)

    monkeypatch.setattr(broker.httpx, "AsyncClient", make_client)
    return clients


def response(payload, status=200, **headers):
    return httpx.Response(status, headers={"content-type": "application/json", **headers},
                          stream=Body(payload if isinstance(payload, bytes) else json.dumps(payload).encode()))


def test_endpoint_sends_only_approved_country_public_key_and_independent_bearer(env, monkeypatch):
    app, _ = env
    record = lease()
    calls = []

    async def upstream(req):
        calls.append(req)
        assert req.method == "POST" and str(req.url) == URL
        assert req.headers["authorization"] == "Bearer " + BROKER
        assert req.headers["accept-encoding"] == "identity"
        assert json.loads(await req.aread()) == {**ATTEMPT, "country": COUNTRY}
        assert all(secret not in str(req.headers) for secret in (WINDOWS, PHONE, OWNER))
        return response(record)

    clients = mock_broker(monkeypatch, upstream)
    with TestClient(app) as client:
        for token in (PHONE, OWNER, "unpaired-" + "x" * 48):
            assert post(client, token=token).status_code == 401
        result = post(client)
    assert result.status_code == 200 and result.json() == record
    assert result.headers["cache-control"] == "no-store"
    assert len(calls) == 1
    assert clients[0]["trust_env"] is False and clients[0]["follow_redirects"] is False


@pytest.mark.parametrize("configured_token", [None, OWNER, PHONE, WINDOWS])
def test_unconfigured_or_reused_pairing_token_never_contacts_broker(env, monkeypatch, configured_token):
    app, _ = env
    if configured_token is None:
        monkeypatch.delenv(broker.TOKEN_ENV)
    else:
        monkeypatch.setenv(broker.TOKEN_ENV, configured_token)

    async def unexpected(_):
        pytest.fail("No broker request may be made")

    mock_broker(monkeypatch, unexpected)
    with TestClient(app) as client:
        assert post(client).status_code == 503


@pytest.mark.parametrize("target", [
    "http://regional.example.test/enroll", "https://user@regional.example.test/enroll",
    "https://regional.example.test/enroll?token=forbidden", "https://regional.example.test/e#other",
])
def test_malformed_admin_url_is_unconfigured(env, monkeypatch, target):
    monkeypatch.setenv(broker.URL_ENV, target)
    with pytest.raises(broker.BrokerUnavailable):
        broker.configured_broker()


def test_pairing_revoked_before_reply_loses_lease(env, monkeypatch):
    app, ledger = env

    async def revoke(_request):
        ledger.write_text("[]", encoding="utf-8")
        return response(lease())

    mock_broker(monkeypatch, revoke)
    with TestClient(app) as client:
        result = post(client)
    assert result.status_code == 401
    assert "peer_public_key" not in result.json()


@pytest.mark.parametrize("fields", [
    {"attempt_id": "b" * 32}, {"public_key": PEER}, {"country": "FR"},
    {"peer_public_key": ATTEMPT["public_key"]}, {"private_key": "do not relay"},
    {"endpoint": "regional.example.test:51820"}, {"endpoint": "127.0.0.1:51820"},
    {"endpoint": "224.0.0.1:51820"}, {"endpoint": "[2001:db8::1]:51820"},
    {"endpoint": "[2606:4700:4700:0:0:0:0:1111]:51820"},
    {"endpoint": "1.1.1.1:06553"}, {"endpoint": "1.1.1.1:65536"},
    {"client_ipv4": "10.19.0.4/0"}, {"client_ipv4": "1.1.1.1/32"}, {"client_ipv4": "10.19.0.0/24"},
    {"client_ipv6": "fd42:4242::4/6"}, {"client_ipv6": "fe80::4/128"},
    {"dns": []}, {"dns": ["1.1.1.1"] * 2}, {"dns": ["127.0.0.1"]}, {"dns": ["::ffff:808:808"]},
    {"dns": ["1.1.1.1", "8.8.8.8", "9.9.9.9", "8.8.4.4", "1.0.0.1"]},
    {"expires_at_ms": True}, {"expires_at_ms": 1}, {"expires_at_ms": 9_000_000_000_000},
])
def test_unbound_or_invalid_lease_is_never_forwarded(env, monkeypatch, fields):
    app, _ = env

    async def bad(_):
        return response(lease(**fields))

    mock_broker(monkeypatch, bad)
    with TestClient(app) as client:
        result = post(client)
    assert result.status_code == 502 and result.json() == {"detail": "Regional VPN broker did not return a valid bound lease"}


def test_stream_bound_no_redirects_no_duplicates_no_retry(env, monkeypatch):
    app, _ = env
    responses = [
        response(lease(), 307, location="https://elsewhere.example.test/steal"),
        response(b"x" * (broker.MAX_REPLY_BYTES + 1)),
        response(json.dumps(lease()).encode()[:-1] + b',"country":"JP"}'),
        response(lease(), **{"content-encoding": "gzip"}),
    ]
    calls = []

    async def upstream(req):
        calls.append(str(req.url))
        return responses.pop(0)

    mock_broker(monkeypatch, upstream)
    with TestClient(app) as client:
        for _ in range(4):
            assert post(client).status_code == 502
    assert calls == [URL] * 4 and responses == []


def test_invalid_body_is_rejected_at_direct_and_reverse_boundaries(env, monkeypatch):
    app, _ = env
    # Change only unused trailing Base64 bits. Decoding the 32 bytes is not
    # sufficient; canonical encoding is checked before any outbound request.
    alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
    key = ATTEMPT["public_key"]
    noncanonical = key[:-2] + alphabet[alphabet.index(key[-2]) + 1] + "="

    async def unexpected(_):
        pytest.fail("Invalid ingress must not be forwarded")

    mock_broker(monkeypatch, unexpected)
    with TestClient(app) as client:
        for value in (None, {}, {"device": ATTEMPT}, dict(ATTEMPT, country="JP"),
                      dict(ATTEMPT, attempt_id="A" * 32), dict(ATTEMPT, public_key=noncanonical),
                      dict(ATTEMPT, public_key="A" * 43 + "=")):
            assert post(client, value).status_code in (400, 415)
            result = asyncio.run(reverse.dispatch(
                {"method": "POST", "path": broker.API_PATH, "bearer": WINDOWS, "body": value}, authorized=lambda: True))
            assert result["status"] == 400
        raw = json.dumps(ATTEMPT)[:-1] + ',"attempt_id":"' + ATTEMPT["attempt_id"] + '"}'
        headers = {"Authorization": "Bearer " + WINDOWS, "Content-Type": "application/json"}
        assert client.post(broker.API_PATH, content=raw, headers=headers).status_code == 400
        assert client.post(broker.API_PATH, content=b" " * (broker.MAX_REQUEST_BYTES + 1), headers=headers).status_code == 413
    command = {"method": "POST", "path": broker.API_PATH, "bearer": WINDOWS, "body": ATTEMPT}
    assert reverse.allowed("POST", broker.API_PATH) and reverse.allowed("GET", broker.API_PATH)
    assert not reverse.allowed("POST", broker.API_PATH + "?host=untrusted")
    assert asyncio.run(reverse.dispatch(command, authorized=lambda: False))["status"] == 401


def test_reverse_forwards_terminal_receipt_only_for_exact_admitted_attempt(env, monkeypatch):
    app, _ = env
    terminal = {**ATTEMPT, "state": "enrollment_ended"}
    responses = [response(terminal, 410),
                 response({**terminal, "public_key": PEER}, 410),
                 response({"detail": "proxy route retired"}, 410)]
    calls = []

    async def upstream(request):
        calls.append(json.loads(await request.aread()))
        return responses.pop(0)

    mock_broker(monkeypatch, upstream)
    with TestClient(app) as client:
        ended = post(client)
        assert ended.status_code == 410 and ended.json() == terminal
        assert ended.headers["cache-control"] == "no-store"
        assert post(client).status_code == 502
        assert post(client).status_code == 502
    assert calls == [{**ATTEMPT, "country": COUNTRY}] * 3


def test_terminal_receipt_with_revoked_pairing_is_withheld(env, monkeypatch):
    app, ledger = env

    async def upstream(_request):
        ledger.write_text("[]", encoding="utf-8")
        return response({**ATTEMPT, "state": "enrollment_ended"}, 410)

    mock_broker(monkeypatch, upstream)
    with TestClient(app) as client:
        result = post(client)
    assert result.status_code == 401 and "public_key" not in result.json()

def test_regional_readiness_never_contacts_relay_or_exposes_secrets(env, monkeypatch):
    app, _ = env

    async def unexpected(_):
        pytest.fail("Readiness must not contact the broker")

    mock_broker(monkeypatch, unexpected)
    owner_headers = {"Authorization": "Bearer " + WINDOWS}
    with TestClient(app) as client:
        for token in (PHONE, OWNER):
            assert client.get(broker.API_PATH, headers={"Authorization":"Bearer " + token}).status_code == 401
        result = client.get(broker.API_PATH, headers=owner_headers)
        assert result.status_code == 200 and result.json() == {"state":"configured","country":COUNTRY}
        assert result.headers["cache-control"] == "no-store"
        monkeypatch.delenv(broker.URL_ENV)
        result = client.get(broker.API_PATH, headers=owner_headers)
        assert result.status_code == 503 and result.json() == {"state":"not_configured"}
    assert asyncio.run(reverse.dispatch(
        {"method":"GET","path":broker.API_PATH,"bearer":WINDOWS,"body":ATTEMPT},
        authorized=lambda:True))["status"] == 400
