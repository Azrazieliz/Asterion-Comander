"""Optional, dedicated TLS receiver for manually requested VPN uplink samples.

This is not mounted on the Control worker and is never started by Control.
Use a directly terminated TLS listener: no forwarding headers are evidence.
"""
from __future__ import annotations

import argparse
import asyncio
import hashlib
import hmac
import ipaddress
import os
import re

from fastapi import FastAPI, Request
from starlette.responses import JSONResponse

SAMPLE_BYTES = 4 * 1024 * 1024
CONTRACT = "asterion_vpn_upload_v1"
PATH = "/vpn-upload/v1"


def create_observer(secret: str) -> FastAPI:
    if not re.fullmatch(r"[A-Za-z0-9_-]{43,86}", secret):
        raise ValueError("Set a high-entropy observer key, separate from all pairing keys")
    expected = ("Bearer " + secret).encode("ascii")
    app = FastAPI(docs_url=None, redoc_url=None, openapi_url=None)
    slots = asyncio.BoundedSemaphore(2)

    def reply(status: int, data: dict):
        return JSONResponse(data, status_code=status, headers={"Cache-Control": "no-store"})

    @app.post(PATH)
    async def accept(request: Request):
        def one(name: bytes) -> bytes:
            found = [value for key, value in request.scope["headers"] if key.lower() == name]
            return found[0] if len(found) == 1 else b""

        if not hmac.compare_digest(one(b"authorization"), expected):
            return reply(401, {"error": "observer_authorization_required"})
        if request.scope.get("scheme") != "https" or request.scope.get("query_string"):
            return reply(400, {"error": "direct_tls_observation_required"})
        if any(key.lower() in (b"forwarded", b"x-forwarded-for", b"x-real-ip", b"transfer-encoding", b"content-encoding")
               for key, _ in request.scope["headers"]):
            return reply(400, {"error": "ambiguous_transport"})
        nonce = one(b"x-asterion-sample")
        if (one(b"content-type") != b"application/octet-stream" or
                one(b"content-length") != str(SAMPLE_BYTES).encode("ascii") or
                not re.fullmatch(rb"[a-f0-9]{32}", nonce)):
            return reply(400, {"error": "sample_contract_mismatch"})
        try:
            peer = ipaddress.ip_address(request.client.host if request.client else "")
            if isinstance(peer, ipaddress.IPv6Address) and peer.ipv4_mapped is not None:
                peer = peer.ipv4_mapped
            if not peer.is_global or peer.is_multicast or getattr(peer, "scope_id", None) is not None:
                raise ValueError("Not a public observation")
        except ValueError:
            return reply(400, {"error": "public_peer_unavailable"})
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

    return app


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bind", default="127.0.0.1")
    parser.add_argument("--port", type=int, default=9443)
    parser.add_argument("--cert", required=True)
    parser.add_argument("--private-key", required=True)
    args = parser.parse_args()
    import uvicorn
    app = create_observer(os.environ.get("ASTERION_VPN_OBSERVER_KEY", ""))
    uvicorn.run(app, host=args.bind, port=args.port, ssl_certfile=args.cert,
                ssl_keyfile=args.private_key, proxy_headers=False, access_log=False,
                limit_concurrency=8, timeout_keep_alive=3)


if __name__ == "__main__":
    main()
