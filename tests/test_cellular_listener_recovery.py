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
        return "owner.example", object(), False, None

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


def test_opt_in_v4_and_v6_keep_independent_exact_listener_lifetimes(monkeypatch):
    import socket

    state={}
    routes=[]
    closed=[]
    addresses=("2001:4860::1234","1.1.1.1")
    step=0
    assigned=set(addresses)
    open_routes=set()
    tasks=[]
    monkeypatch.setattr(ingress,"_identity_revision",lambda:("same",))
    monkeypatch.setattr(ingress,"_read_listener_identity",lambda:("owner.example",object(),True,None))
    monkeypatch.setattr(ingress,"_address_assigned",lambda address:address in assigned)

    async def resolve(host,*,ipv4=False):
        assert host=="owner.example" and ipv4
        return addresses

    async def handler(address,_writer):
        open_routes.add(address)
        try:await asyncio.Event().wait()
        finally:open_routes.remove(address)

    class Server:
        def __init__(self,address):self.address=address
        def is_serving(self):return self.address not in closed
        def close(self):closed.append(self.address)
        async def wait_closed(self):return

    async def start(callback,*,host,family,**kwargs):
        assert kwargs["ssl"] is not None
        routes.append((host,family))
        tasks.append(asyncio.create_task(callback(host,None)))
        return Server(host)

    async def tick(_):
        nonlocal step
        step+=1
        await asyncio.get_running_loop().run_in_executor(None,lambda:None)
        if step==1:
            assert open_routes==set(addresses)
            assigned.remove(addresses[1])
        else:
            assert open_routes=={addresses[0]}
            assert state=={"state":"listening","listener_active":True}
            raise asyncio.CancelledError()

    monkeypatch.setattr(ingress,"resolve_addresses",resolve)
    monkeypatch.setattr(ingress,"make_handler",lambda _:handler)
    monkeypatch.setattr(ingress.asyncio,"start_server",start)
    monkeypatch.setattr(ingress.asyncio,"sleep",tick)
    with pytest.raises(asyncio.CancelledError):asyncio.run(ingress.maintain_listener(state))
    assert routes==[(addresses[0],socket.AF_INET6),(addresses[1],socket.AF_INET)]
    assert closed==[addresses[1],addresses[0]]
    assert all(t.cancelled() for t in tasks)


def test_ipv4_cannot_expand_a_legacy_literal_or_accept_private_targets():
    with pytest.raises(ValueError):
        ingress.configured_host({"version":1,"port":ingress.PORT,"ipv6":"2001:4860::1","allow_ipv4":True})
    with pytest.raises(ValueError):
        ingress.configured_host({"version":2,"port":ingress.PORT,"hostname":"owner.example","allow_ipv4":"true"})
    for wrong in ("127.0.0.1","192.168.1.20","100.64.1.50","224.2.3.4","192.0.2.10"):
        with pytest.raises(ValueError):ingress.global_v4(wrong)
    assert ingress.global_v4("1.1.1.1")=="1.1.1.1"


def test_nat_binding_stays_exact_and_requires_an_admitted_public_dns_record():
    config={"version":2,"hostname":"owner.example","port":ingress.PORT,
            "allow_ipv4":True,"windows_ipv4_bind":"192.168.1.11"}
    assert ingress.configured_host(config)=="owner.example"
    assert ingress.configured_nat_binding(config)=="192.168.1.11"
    assert ingress.local_bind_addresses(("2001:4860::1","1.1.1.1"),"192.168.1.11")==("2001:4860::1","192.168.1.11")
    assert ingress.local_bind_addresses(("2001:4860::1",),"192.168.1.11")==("2001:4860::1",)
    for wrong in ("0.0.0.0","127.0.0.1","100.64.1.50","1.1.1.1","192.168.1.0/24"):
        with pytest.raises(ValueError):ingress.configured_host({**config,"windows_ipv4_bind":wrong})
    with pytest.raises(ValueError):ingress.configured_host({**config,"allow_ipv4":False})
