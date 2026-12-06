"""Exercise the actual ingress supervisor, including recovery without restarting it."""
import asyncio
import base64
import json

import pytest

from asterion_remote import cellular_ingress as ingress


def test_supervisor_recovers_provisioning_dns_and_address_loss(monkeypatch, tmp_path):
    state = {}
    observations = []
    servers = []
    step = 0
    a = "2001:4860::1234"
    b = "2001:4860::5678"
    monkeypatch.setattr(ingress, "IDENTITY", tmp_path / "not-yet-provisioned")

    def revision():
        if step == 0:
            raise FileNotFoundError()
        return ("identity", 2 if step >= 5 else 1)

    def read_identity():
        if step == 5:
            raise ValueError("stored_cellular_pin_mismatch")
        return "owner.example", object()

    async def resolve(host):
        assert host == "owner.example"
        if step == 2:
            raise OSError("temporary DNS failure")
        return (a,) if step < 3 else (a, b)

    def assigned(address):
        return address == (a if step < 3 else b)

    class Server:
        def __init__(self, address):
            self.address = address
            self.closed = False

        def is_serving(self):
            return not self.closed

        def close(self):
            self.closed = True

        async def wait_closed(self):
            assert self.closed

    async def start(handler, *, host, port, family, ssl, **kwargs):
        assert assigned(host)
        assert port == ingress.PORT
        assert ssl is not None
        server = Server(host)
        servers.append(server)
        return server

    async def tick(seconds):
        nonlocal step
        assert seconds == 10
        observations.append((state["state"], state["listener_active"]))
        step += 1
        if step == 7:
            raise asyncio.CancelledError()

    monkeypatch.setattr(ingress, "_identity_revision", revision)
    monkeypatch.setattr(ingress, "_read_listener_identity", read_identity)
    monkeypatch.setattr(ingress, "_address_assigned", assigned)
    monkeypatch.setattr(ingress, "resolve_addresses", resolve)
    monkeypatch.setattr(ingress.asyncio, "start_server", start)
    monkeypatch.setattr(ingress.asyncio, "sleep", tick)

    with pytest.raises(asyncio.CancelledError):
        asyncio.run(ingress.maintain_listener(state))

    assert observations == [
        ("unprovisioned", False),
        ("listening", True),
        ("listening_dns_unverified", True),
        ("listening", True),
        ("listening", True),
        ("identity_invalid", False),
        ("listening", True),
    ]
    assert [s.address for s in servers] == [a, b, b]
    assert all(s.closed for s in servers)
    assert state == {"state": "stopped", "listener_active": False}


def test_identity_pin_failure_prevents_opening_listener(monkeypatch, tmp_path):
    monkeypatch.setattr(ingress, "IDENTITY", tmp_path)
    (tmp_path / "endpoint.json").write_text(json.dumps({
        "version": 2, "hostname": "owner.example", "port": ingress.PORT,
        "certificate_der_b64": base64.b64encode(b"expected").decode("ascii"),
    }), encoding="utf-8")
    (tmp_path / "server.pem").write_text("fixture", encoding="ascii")
    monkeypatch.setattr(ingress.ssl, "PEM_cert_to_DER_cert", lambda _: b"different")

    def forbidden(*args, **kwargs):
        pytest.fail("A mismatched certificate must not become the TLS context")

    monkeypatch.setattr(ingress, "tls_context", forbidden)
    with pytest.raises(ValueError, match="stored_cellular_pin_mismatch"):
        ingress._read_listener_identity()
