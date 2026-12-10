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
    async def probe(address, host):
        return True

    monkeypatch.setattr(ingress, "_probe_listener", probe)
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

    async def probe(address, host):
        return True

    monkeypatch.setattr(ingress,"_probe_listener",probe)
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


def test_false_green_listener_is_detected_and_rebound_without_identity_change(monkeypatch):
    state={}
    observations=[]
    servers=[]
    address="2001:4860::1234"
    monkeypatch.setattr(ingress,"_identity_revision",lambda:("same",))
    monkeypatch.setattr(ingress,"_read_listener_identity",lambda:("owner.example",object(),False,None))
    monkeypatch.setattr(ingress,"_address_assigned",lambda _:True)

    async def resolve(_):
        return (address,)

    class Server:
        closed=False
        def is_serving(self):return True  # reproduce Windows' stale green flag
        def close(self):self.closed=True
        async def wait_closed(self):assert self.closed

    async def start(_callback,**kwargs):
        assert kwargs["host"]==address
        result=Server()
        servers.append(result)
        return result

    async def probe(selected,host):
        assert selected==address and host=="owner.example"
        return len(servers)>1

    async def tick(seconds):
        assert seconds==10
        observations.append(dict(state))
        if len(observations)==3:
            raise asyncio.CancelledError()

    monkeypatch.setattr(ingress,"resolve_addresses",resolve)
    monkeypatch.setattr(ingress,"_probe_listener",probe)
    monkeypatch.setattr(ingress.asyncio,"start_server",start)
    monkeypatch.setattr(ingress.asyncio,"sleep",tick)
    with pytest.raises(asyncio.CancelledError):
        asyncio.run(ingress.maintain_listener(state))
    assert observations==[
        {"state":"listener_probe_failed","listener_active":False},
        {"state":"listener_probe_failed","listener_active":False},
        {"state":"listening","listener_active":True},
    ]
    assert len(servers)==2 and all(server.closed for server in servers)


def test_transient_probe_failure_does_not_restart_the_listener(monkeypatch):
    state={}
    observations=[]
    starts=[]
    address="2001:4860::1234"
    monkeypatch.setattr(ingress,"_identity_revision",lambda:("same",))
    monkeypatch.setattr(ingress,"_read_listener_identity",lambda:("owner.example",object(),False,None))
    monkeypatch.setattr(ingress,"_address_assigned",lambda _:True)

    async def resolve(_):return (address,)
    class Server:
        def is_serving(self):return True
        def close(self):pass
        async def wait_closed(self):pass
    async def start(_callback,**kwargs):
        starts.append(kwargs["host"])
        return Server()
    async def probe(_address,_host):return len(observations) not in (0,2)
    async def tick(_):
        observations.append(state["listener_active"])
        if len(observations)==4:raise asyncio.CancelledError()
    monkeypatch.setattr(ingress,"resolve_addresses",resolve)
    monkeypatch.setattr(ingress,"_probe_listener",probe)
    monkeypatch.setattr(ingress.asyncio,"start_server",start)
    monkeypatch.setattr(ingress.asyncio,"sleep",tick)
    with pytest.raises(asyncio.CancelledError):asyncio.run(ingress.maintain_listener(state))
    assert starts==[address]
    assert observations==[False,True,False,True]


def test_local_probe_checks_actual_tls_peer_and_closed_socket(monkeypatch,tmp_path):
    identity=tmp_path/"identity"
    monkeypatch.setattr(ingress,"IDENTITY",identity)
    monkeypatch.setattr(ingress,"pairing_token",lambda:"x"*40)
    ingress.provision("control.owner.example",tmp_path/"control-cellular-endpoint.json",hostname=True)
    async def exercise():
        async def handler(reader,writer):
            try:await reader.read(1024)
            finally:await ingress.close(writer)
        server=await asyncio.start_server(handler,"127.0.0.1",0,
                                          ssl=ingress.tls_context(identity))
        monkeypatch.setattr(ingress,"PORT",server.sockets[0].getsockname()[1])
        try:
            assert await ingress._probe_listener("127.0.0.1","control.owner.example")
            assert not await ingress._probe_listener("127.0.0.1","unrelated.owner.example")
        finally:
            server.close()
            await server.wait_closed()
        assert not await ingress._probe_listener("127.0.0.1","control.owner.example")
    asyncio.run(exercise())
