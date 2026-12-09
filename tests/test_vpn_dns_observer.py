"""Static-authored isolated resolver observations; no public DNS traffic."""
import asyncio
import struct

import httpx

from asterion_remote import vpn_dns_observer as dns
from asterion_remote.vpn_upload_observer import create_observer


def packet(name,qtype=1):
    return struct.pack("!6H",12,0x0100,1,0,0,0)+dns.wire_name(name)+struct.pack("!2H",qtype,1)


def test_exact_challenge_observes_public_recursion_not_spoofed_headers():
    async def verify():
        observer=dns.DnsObserver("probe.example.org","ns.other.test")
        app=create_observer("x"*43,observer)
        token={"Authorization":"Bearer "+"x"*43}
        async def open_from(peer):
            return httpx.AsyncClient(base_url="https://observer.test",headers=token,
                transport=httpx.ASGITransport(app=app,client=(peer,1)))
        async with await open_from("1.1.1.1") as client:
            response=await client.post(dns.PATH)
            assert response.status_code==200
            assert (await client.post(dns.PATH,headers={"X-Forwarded-For":"1.0.0.1"})).status_code==400
            initiated=response.json()
            path=dns.PATH+"/"+initiated["challenge"]
            assert (await client.get(path)).json()["observations"]==[]
            assert observer.response(packet("not-issued.probe.example.org"),"9.9.9.9") is None
            query=packet(initiated["name"],28)
            assert observer.response(query,"192.168.3.8") is None
            received=observer.response(query,"9.9.9.9")
            assert received is not None and len(received)==len(query)
            assert struct.unpack_from("!6H",received)==(12,0x8500,1,0,0,0)
            observer.response(packet(initiated["name"],1),"9.9.9.9")
            observer.response(packet(initiated["name"],2),"8.8.8.8")
            evidence=(await client.get(path)).json()
            assert evidence["observations"]==[{"resolver":"9.9.9.9","types":[1,28]}]
        async with await open_from("1.0.0.1") as client:
            assert (await client.get(path)).status_code==404
    asyncio.run(verify())


def test_pending_probe_has_finite_retention_and_does_not_accept_compression(monkeypatch):
    now=10.0
    monkeypatch.setattr(dns.time,"monotonic",lambda:now)
    observer=dns.DnsObserver("probe.example.org","ns.other.test")
    token,name=observer.create("1.1.1.1")
    assert observer.response(packet(name),"9.9.9.9") is not None
    strange=packet(name)
    assert observer.response(strange[:12]+b"\xc0\x0c"+strange[-4:],"9.9.9.9") is None
    now+=dns.TTL+1
    assert observer.observe(token,"1.1.1.1") is None
    assert observer.response(packet(name),"9.9.9.9") is None
