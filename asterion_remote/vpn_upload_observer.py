"""Optional, dedicated TLS receiver for manually requested VPN uplink samples.

This is not mounted on the Control worker and is never started by Control.
Use a directly terminated TLS listener: no forwarding headers are evidence.
"""
from __future__ import annotations

import argparse
import asyncio
import hashlib
import hmac
import os
import re

from fastapi import FastAPI, Request
from starlette.responses import JSONResponse

from .vpn_dns_observer import DnsObserver, CONTRACT as DNS_CONTRACT, PATH as DNS_PATH, TTL, public_peer

SAMPLE_BYTES = 4 * 1024 * 1024
CONTRACT = "asterion_vpn_upload_v1"
PATH = "/vpn-upload/v1"


def create_observer(secret: str, dns: DnsObserver | None = None, dns_bind: tuple[str,int] | None = None) -> FastAPI:
    if not re.fullmatch(r"[A-Za-z0-9_-]{43,86}", secret):
        raise ValueError("Set a high-entropy observer key, separate from all pairing keys")
    expected = ("Bearer " + secret).encode("ascii")
    from contextlib import asynccontextmanager

    @asynccontextmanager
    async def lifespan(_app):
        if dns is None or dns_bind is None:
            yield
            return
        transport,_ = await asyncio.get_running_loop().create_datagram_endpoint(lambda:dns,local_addr=dns_bind)
        try:
            yield
        finally:
            transport.close()

    app = FastAPI(docs_url=None, redoc_url=None, openapi_url=None,lifespan=lifespan)
    slots = asyncio.BoundedSemaphore(2)

    def reply(status: int, data: dict):
        return JSONResponse(data, status_code=status, headers={"Cache-Control": "no-store"})

    def one(request: Request,name: bytes) -> bytes:
        found = [value for key, value in request.scope["headers"] if key.lower() == name]
        return found[0] if len(found) == 1 else b""

    def certify_peer(request: Request) -> tuple[str, int, str]:
        if not hmac.compare_digest(one(request,b"authorization"),expected):
            return "",401,"observer_authorization_required"
        if request.scope.get("scheme") != "https" or request.scope.get("query_string"):
            return "",400,"direct_tls_observation_required"
        if any(key.lower() in (b"forwarded", b"x-forwarded-for", b"x-real-ip", b"transfer-encoding", b"content-encoding")
               for key, _ in request.scope["headers"]):
            return "",400,"ambiguous_transport"
        try:
            return public_peer(request.client.host if request.client else ""),200,""
        except ValueError:
            return "",400,"public_peer_unavailable"

    @app.post(PATH)
    async def accept(request: Request):
        peer,status,error=certify_peer(request)
        if not peer:
            return reply(status,{"error":error})
        nonce = one(request,b"x-asterion-sample")
        if (one(request,b"content-type") != b"application/octet-stream" or
                one(request,b"content-length") != str(SAMPLE_BYTES).encode("ascii") or
                not re.fullmatch(rb"[a-f0-9]{32}", nonce)):
            return reply(400, {"error": "sample_contract_mismatch"})
        if slots.locked():
            return reply(429, {"error": "observer_busy"})
        async with slots:
            size, digest = 0, hashlib.sha256()
            try:
                async with asyncio.timeout(16):
                    async for chunk in request.stream():
                        size += len(chunk)
                        if size > SAMPLE_BYTES:
                            return reply(413, {"error": "sample_exceeds_budget"})
                        digest.update(chunk)
            except TimeoutError:
                return reply(408, {"error": "sample_timed_out"})
            if size != SAMPLE_BYTES:
                return reply(400, {"error": "sample_incomplete"})
        return reply(200, {
            "contract": CONTRACT, "sample": nonce.decode("ascii"), "received_bytes": size,
            "sha256": digest.hexdigest(), "observed_peer": str(peer),
        })

    if dns is not None:
        @app.post(DNS_PATH)
        async def challenge(request: Request):
            peer,status,error=certify_peer(request)
            if not peer:
                return reply(status,{"error":error})
            if one(request,b"content-length") != b"0":
                return reply(400,{"error":"unexpected_challenge_body"})
            mark=dns.create(peer)
            if mark is None:
                return reply(429,{"error":"observer_busy"})
            token,name=mark
            return reply(200,{"contract":DNS_CONTRACT,"challenge":token,"name":name,
                              "ttl_seconds":TTL,"observed_peer":peer})

        @app.get(DNS_PATH+"/{token}")
        async def observations(request: Request,token: str):
            peer,status,error=certify_peer(request)
            if not peer:
                return reply(status,{"error":error})
            if not re.fullmatch(r"[a-f0-9]{32}",token):
                return reply(404,{"error":"unknown_challenge"})
            evidence=dns.observe(token,peer)
            return reply(200,evidence) if evidence is not None else reply(404,{"error":"unknown_challenge"})

    return app


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bind", default="127.0.0.1")
    parser.add_argument("--port", type=int, default=9443)
    parser.add_argument("--cert", required=True)
    parser.add_argument("--private-key", required=True)
    parser.add_argument("--dns-zone")
    parser.add_argument("--dns-nameserver")
    parser.add_argument("--dns-bind", default="127.0.0.1")
    parser.add_argument("--dns-port", type=int, default=53)
    args = parser.parse_args()
    if bool(args.dns_zone)!=bool(args.dns_nameserver):
        parser.error("Provide both the delegated DNS zone and its external nameserver name")
    import uvicorn
    dns=DnsObserver(args.dns_zone,args.dns_nameserver) if args.dns_zone else None
    app = create_observer(os.environ.get("ASTERION_VPN_OBSERVER_KEY", ""),dns,
                          (args.dns_bind,args.dns_port) if dns else None)
    uvicorn.run(app, host=args.bind, port=args.port, ssl_certfile=args.cert,
                ssl_keyfile=args.private_key, proxy_headers=False, access_log=False,
                limit_concurrency=8, timeout_keep_alive=3)


if __name__ == "__main__":
    main()
