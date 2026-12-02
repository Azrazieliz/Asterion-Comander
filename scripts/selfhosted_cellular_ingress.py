"""Self-hosted cellular-only TLS ingress for the existing native phone WSS.

The Windows/Android LAN path and local RPC listener are unchanged. Only the
original authenticated /phone/live upgrade may cross this IPv6 TLS listener.
The signed Android build contains the public certificate and literal address.
No public RPC endpoint, external provider, DNS, or account is required.
"""
from __future__ import annotations

import argparse
import asyncio
import base64
import hmac
import ipaddress
import json
import os
from pathlib import Path
import shutil
import ssl
import subprocess

PORT = 8996
LIMIT = 16384
STATE = Path(os.environ.get("LOCALAPPDATA", str(Path.home()))) / "AsterionControl"
PAIRING = STATE / "phone-pairing.json"
IDENTITY = STATE / "cellular-tls"
UPSTREAM = ("127.0.0.1", 8995)
ALLOWED = {
    "host", "upgrade", "connection", "sec-websocket-key",
    "sec-websocket-version", "authorization",
}


def global_v6(value: str) -> str:
    ip = ipaddress.IPv6Address(value)
    if not ip.is_global or ip not in ipaddress.IPv6Network("2000::/3") or "%" in value:
        raise ValueError("A globally routable owner IPv6 address is required")
    return ip.compressed


def pairing_token() -> str:
    record = json.loads(PAIRING.read_text(encoding="utf-8-sig"))
    token = record.get("token")
    if not isinstance(token, str) or not 32 <= len(token) <= 512:
        raise ValueError("Existing phone pairing unavailable")
    return token


def allowed_upgrade(raw: bytes, token: str, host: str) -> bytes:
    """Parse and reconstruct the sole allowed request; never forward raw headers."""
    if len(raw) > LIMIT or not raw.endswith(b"\r\n\r\n"):
        raise ValueError("Invalid upgrade")
    lines = raw[:-4].decode("ascii").split("\r\n")
    if lines.pop(0) != "GET /phone/live HTTP/1.1":
        raise ValueError("Only native phone upgrade is allowed")
    headers = {}
    for line in lines:
        if ":" not in line or line[:1].isspace():
            raise ValueError("Invalid header")
        key, value = line.split(":", 1)
        key = key.lower()
        value = value.strip()
        if key not in ALLOWED or key in headers or not value or any(ord(c)<32 or ord(c)>126 for c in value):
            raise ValueError("Invalid header")
        headers[key] = value
    if set(headers) != ALLOWED:
        raise ValueError("Missing header")
    if headers["upgrade"].lower() != "websocket" or headers["connection"].lower() != "upgrade" or headers["sec-websocket-version"] != "13":
        raise ValueError("Invalid upgrade")
    authority = headers["host"]
    if not authority.startswith("[") or not authority.endswith("]:" + str(PORT)):
        raise ValueError("Invalid authority")
    if global_v6(authority[1:authority.rfind("]")]) != global_v6(host):
        raise ValueError("Wrong endpoint")
    nonce = headers["sec-websocket-key"]
    if len(nonce) != 24 or len(base64.b64decode(nonce, validate=True)) != 16:
        raise ValueError("Invalid WebSocket nonce")
    auth = headers["authorization"]
    if not auth.startswith("Bearer ") or not hmac.compare_digest(auth[7:].encode(), token.encode()):
        raise PermissionError("Existing phone pairing rejected")
    return ("GET /phone/live HTTP/1.1\r\n"
            "Host: 127.0.0.1:8995\r\n"
            "Upgrade: websocket\r\n"
            "Connection: Upgrade\r\n"
            "Sec-WebSocket-Key: " + nonce + "\r\n"
            "Sec-WebSocket-Version: 13\r\n"
            "Authorization: " + auth + "\r\n\r\n").encode("ascii")


async def close(writer):
    if writer is not None:
        writer.close()
        try:
            await asyncio.wait_for(writer.wait_closed(), 2)
        except (OSError, asyncio.TimeoutError):
            pass


async def pump(reader, writer):
    while True:
        data = await asyncio.wait_for(reader.read(65536), 90)
        if not data:
            return
        writer.write(data)
        await asyncio.wait_for(writer.drain(), 15)


def make_handler(host, *, token_reader=pairing_token, upstream=UPSTREAM):
    active = 0

    async def handler(reader, writer):
        nonlocal active
        if active >= 4:
            await close(writer)
            return
        active += 1
        local_writer = None
        tasks = []
        try:
            raw = await asyncio.wait_for(reader.readuntil(b"\r\n\r\n"), 5)
            request = allowed_upgrade(raw, token_reader(), host)
            local_reader, local_writer = await asyncio.wait_for(
                asyncio.open_connection(*upstream, limit=LIMIT), 3)
            local_writer.write(request)
            await asyncio.wait_for(local_writer.drain(), 3)
            response = await asyncio.wait_for(local_reader.readuntil(b"\r\n\r\n"), 5)
            # Never turn the public port into a general HTTP proxy.
            if not response.startswith(b"HTTP/1.1 101 "):
                raise ValueError("Original relay rejected upgrade")
            writer.write(response)
            await asyncio.wait_for(writer.drain(), 5)
            tasks = [asyncio.create_task(pump(reader, local_writer)),
                     asyncio.create_task(pump(local_reader, writer))]
            await asyncio.wait(tasks, return_when=asyncio.FIRST_COMPLETED)
        except (OSError, ValueError, UnicodeError, asyncio.TimeoutError,
                asyncio.IncompleteReadError, asyncio.LimitOverrunError):
            # No request bodies, credentials, peer addresses, or raw errors logged.
            pass
        finally:
            for task in tasks:
                task.cancel()
            if tasks:
                await asyncio.gather(*tasks, return_exceptions=True)
            await close(local_writer)
            await close(writer)
            active -= 1

    return handler


def openssl_path() -> str:
    installed = shutil.which("openssl")
    if installed:
        return installed
    git_openssl = Path(os.environ.get("ProgramFiles", r"C:\Program Files")) / "Git" / "usr" / "bin" / "openssl.exe"
    if git_openssl.is_file():
        return str(git_openssl)
    raise RuntimeError("Existing OpenSSL installation unavailable")


def provision(host, asset):
    host = global_v6(host)
    pairing_token()  # No new pairing or regenerated credentials.
    cert = IDENTITY / "server.pem"
    key = IDENTITY / "server-key.pem"
    record = IDENTITY / "endpoint.json"
    if IDENTITY.exists():
        # Never silently replace a pinned identity or accept a partial state.
        if not (cert.is_file() and key.is_file() and record.is_file()):
            raise RuntimeError("Existing cellular identity is incomplete")
        config = json.loads(record.read_text(encoding="utf-8"))
        if config["ipv6"] != host or config["port"] != PORT:
            raise RuntimeError("IPv6 changed; owner-pinned endpoint must be reprovisioned")
    else:
        IDENTITY.mkdir(mode=0o700)
        # Keep key and endpoint in owner-local AppData, never Git or output logs.
        subprocess.run([openssl_path(), "req", "-x509", "-newkey", "rsa:3072",
                        "-sha256", "-days", "730", "-nodes", "-subj",
                        "/CN=Asterion-Control-Cellular", "-keyout", str(key),
                        "-out", str(cert), "-addext", "subjectAltName=IP:" + host,
                        "-addext", "basicConstraints=critical,CA:FALSE",
                        "-addext", "keyUsage=critical,digitalSignature,keyEncipherment",
                        "-addext", "extendedKeyUsage=serverAuth"],
                       check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                       creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0), timeout=30)
        config = {"version": 1, "ipv6": host, "port": PORT}
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.minimum_version = ssl.TLSVersion.TLSv1_2
    context.load_cert_chain(str(cert), str(key))
    public_der = ssl.PEM_cert_to_DER_cert(cert.read_text(encoding="ascii"))
    config["certificate_der_b64"] = base64.b64encode(public_der).decode("ascii")
    record.write_text(json.dumps(config), encoding="utf-8")
    asset = Path(asset)
    if asset.name != "control-cellular-endpoint.json":
        raise ValueError("Use the designated signed Android asset")
    asset.parent.mkdir(parents=True, exist_ok=True)
    asset.write_text(json.dumps(config), encoding="utf-8")
    print("OWNER_CELLULAR_IDENTITY_PROVISIONED")


async def serve():
    cfg = json.loads((IDENTITY / "endpoint.json").read_text(encoding="utf-8"))
    host = global_v6(cfg["ipv6"])
    if cfg["port"] != PORT:
        raise ValueError("Unexpected cellular port")
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.minimum_version = ssl.TLSVersion.TLSv1_2
    context.load_cert_chain(str(IDENTITY / "server.pem"), str(IDENTITY / "server-key.pem"))
    # Bind only the explicitly provisioned global IPv6 address, not :: or LAN.
    server = await asyncio.start_server(make_handler(host), host=host, port=PORT,
        ssl=context, ssl_handshake_timeout=5, limit=LIMIT, backlog=16)
    async with server:
        print("CELLULAR_TLS_INGRESS_LISTENING", flush=True)
        await server.serve_forever()


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("action", choices=["provision", "serve"])
    parser.add_argument("--address")
    parser.add_argument("--asset")
    args = parser.parse_args()
    if args.action == "provision":
        if not args.address or not args.asset:
            parser.error("provision requires --address and --asset")
        provision(args.address, args.asset)
    else:
        asyncio.run(serve())


if __name__ == "__main__":
    main()
