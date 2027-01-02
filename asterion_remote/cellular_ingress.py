"""Owner-provisioned address-bound TLS ingress for the native phone relay."""
from __future__ import annotations

import argparse
import asyncio
import base64
import hmac
import ipaddress
import json
import os
from pathlib import Path
import re
import shutil
import socket
import ssl
import subprocess
import tempfile

from .phone_bridge import STATE as PAIRING, load as load_registered_phone
from .desktop_view_continuity import HEADER as DESKTOP_VIEW_HEADER, parse as parse_desktop_view

PORT = 8996
LIMIT = 16384
IDENTITY = PAIRING.parent / "cellular-tls"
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


def global_v4(value: str) -> str:
    ip=ipaddress.IPv4Address(value)
    if not ip.is_global or ip.is_multicast or ip.is_reserved:
        raise ValueError("A globally routable owner IPv4 address is required")
    return ip.compressed


def allow_ipv4(config: dict) -> bool:
    enabled=config.get("allow_ipv4",False)
    if type(enabled) is not bool or (enabled and config.get("version")!=2):
        raise ValueError("IPv4 requires an explicitly enabled owner DNS identity")
    return enabled


_NAT_PREFIXES=tuple(ipaddress.IPv4Network(prefix) for prefix in ("10.0.0.0/8","172.16.0.0/12","192.168.0.0/16"))


def exact_nat_binding(value):
    ip=ipaddress.IPv4Address(value)
    if not any(ip in prefix for prefix in _NAT_PREFIXES):
        raise ValueError("A NAT listener requires one exact owner-authorized RFC1918 address")
    return ip.compressed


def configured_nat_binding(config):
    if "windows_ipv4_bind" not in config:return None
    if not allow_ipv4(config) or not isinstance(config["windows_ipv4_bind"],str):
        raise ValueError("A NAT listener requires an explicitly enabled owner DNS identity")
    return exact_nat_binding(config["windows_ipv4_bind"])


def local_bind_addresses(public_addresses,nat_bind=None):
    if nat_bind is None:return tuple(public_addresses)
    addresses=[address for address in public_addresses if ":" in address]
    # A host-only binding is eligible only while the owner DNS has a
    # globally admitted A record. It is not a new TLS authority.
    if any(":" not in address for address in public_addresses):addresses.append(nat_bind)
    return tuple(addresses)


def pairing_token() -> str:
    record = load_registered_phone()
    token = record.get("token") if record else None
    if not isinstance(token, str) or not 32 <= len(token) <= 512:
        raise ValueError("Existing phone pairing unavailable")
    return token


def owner_name(value: str) -> str:
    labels = value.lower().split(".")
    if (len(value) > 253 or len(labels) < 2 or not labels[-1].isalpha()
        or not all(re.fullmatch(r"[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?", label)
                   for label in labels)):
        raise ValueError("An owner-controlled DNS name is required")
    return value.lower()


def configured_host(config: dict) -> str:
    if config["port"] != PORT:
        raise ValueError("Invalid cellular port")
    allow_ipv4(config)
    configured_nat_binding(config)
    if config["version"] == 1:
        return global_v6(config["ipv6"])
    if config["version"] == 2:
        return owner_name(config["hostname"])
    raise ValueError("Unknown cellular endpoint format")


def check_authority(authority: str, host: str) -> bool:
    if ":" not in host:
        return authority.lower() == f"{host}:{PORT}"
    if not authority.startswith("[") or not authority.endswith(f"]:{PORT}"):
        return False
    address = authority[1:authority.rfind("]")]
    return global_v6(address) == host


def allowed_upgrade(raw: bytes, token: str, host: str) -> bytes:
    """Reconstruct only the exact authenticated native WebSocket upgrades."""
    if len(raw) > LIMIT or not raw.endswith(b"\r\n\r\n"):
        raise ValueError("Invalid upgrade")
    lines = raw[:-4].decode("ascii").split("\r\n")
    request_line=lines.pop(0)
    if request_line not in ("GET /phone/live HTTP/1.1", "GET /phone/desktop HTTP/1.1",
                            "GET /phone/display HTTP/1.1"):
        raise ValueError("Only native Control upgrades are allowed")
    headers = {}
    for line in lines:
        if ":" not in line or line[:1].isspace():
            raise ValueError("Invalid header")
        key, value = line.split(":", 1)
        key = key.lower()
        value = value.strip()
        permitted = key in ALLOWED or (key == DESKTOP_VIEW_HEADER and request_line == "GET /phone/desktop HTTP/1.1")
        if not permitted or key in headers or not value or any(ord(c)<32 or ord(c)>126 for c in value):
            raise ValueError("Invalid header")
        headers[key] = value
    if not ALLOWED <= set(headers):
        raise ValueError("Missing header")
    desktop_view = headers.get(DESKTOP_VIEW_HEADER)
    if desktop_view is not None:
        parse_desktop_view(desktop_view)
    if headers["upgrade"].lower() != "websocket" or headers["connection"].lower() != "upgrade" or headers["sec-websocket-version"] != "13":
        raise ValueError("Invalid upgrade")
    if not check_authority(headers["host"], host):
        raise ValueError("Wrong endpoint")
    nonce = headers["sec-websocket-key"]
    if len(nonce) != 24 or len(base64.b64decode(nonce, validate=True)) != 16:
        raise ValueError("Invalid WebSocket nonce")
    auth = headers["authorization"]
    if not auth.startswith("Bearer ") or not hmac.compare_digest(auth[7:].encode(), token.encode()):
        raise PermissionError("Existing phone pairing rejected")
    return (request_line+"\r\n"
            "Host: 127.0.0.1:8995\r\n"
            "Upgrade: websocket\r\n"
            "Connection: Upgrade\r\n"
            "Sec-WebSocket-Key: " + nonce + "\r\n"
            "Sec-WebSocket-Version: 13\r\n"
            "Authorization: " + auth + "\r\n"
            + ("X-Asterion-Desktop-View: " + desktop_view + "\r\n" if desktop_view is not None else "")
            + "\r\n").encode("ascii")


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


def tls_context(path: Path) -> ssl.SSLContext:
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.minimum_version = ssl.TLSVersion.TLSv1_2
    context.load_cert_chain(str(path / "server.pem"), str(path / "server-key.pem"))
    return context


def write_config(path: Path, config: dict) -> None:
    with tempfile.NamedTemporaryFile(mode="w", encoding="utf-8",
                                    dir=path.parent, delete=False) as stream:
        pending = Path(stream.name)
        try:
            json.dump(config, stream)
            stream.close()
            pending.replace(path)
        finally:
            pending.unlink(missing_ok=True)


def provision(locator, asset, *, hostname=False, ipv4=None, ipv4_bind=None, clear_ipv4_bind=False):
    if ipv4 is not None and (type(ipv4) is not bool or not hostname):
        raise ValueError("IPv4 requires an owner DNS identity")
    if (ipv4_bind is not None or clear_ipv4_bind) and not hostname:
        raise ValueError("A NAT listener requires an owner DNS identity")
    if ipv4_bind is not None:
        if ipv4 is not True:raise ValueError("Explicitly enable IPv4 before configuring its private bind address")
        ipv4_bind=exact_nat_binding(ipv4_bind)
    host = owner_name(locator) if hostname else global_v6(locator)
    asset = Path(asset)
    if asset.name != "control-cellular-endpoint.json":
        raise ValueError("Use the designated signed Android asset")
    pairing_token()  # No new pairing or regenerated credentials.
    if IDENTITY.exists():
        config = json.loads((IDENTITY / "endpoint.json").read_text(encoding="utf-8"))
        if configured_host(config) != host:
            raise RuntimeError("Configured cellular identity differs from the requested identity")
        tls_context(IDENTITY)
        public_der = ssl.PEM_cert_to_DER_cert((IDENTITY / "server.pem").read_text(encoding="ascii"))
        if not hmac.compare_digest(base64.b64encode(public_der).decode("ascii"),
                                   config["certificate_der_b64"]):
            raise RuntimeError("Pinned cellular certificate differs from the stored certificate")
        previous=dict(config)
        if ipv4 is not None:config["allow_ipv4"]=ipv4
        if clear_ipv4_bind or ipv4 is False:config.pop("windows_ipv4_bind",None)
        if ipv4_bind is not None:config["windows_ipv4_bind"]=ipv4_bind
        configured_host(config)
        if config!=previous:write_config(IDENTITY/"endpoint.json",config)
    else:
        with tempfile.TemporaryDirectory(dir=IDENTITY.parent, prefix=".cellular-provision-") as work:
            pending = Path(work) / "identity"
            pending.mkdir(mode=0o700)
            cert = pending / "server.pem"
            san = ("DNS:" if hostname else "IP:") + host
            subprocess.run([openssl_path(), "req", "-x509", "-newkey", "rsa:3072",
                            "-sha256", "-days", "730", "-nodes", "-subj",
                            "/CN=Asterion-Control-Cellular", "-keyout", str(pending / "server-key.pem"),
                            "-out", str(cert), "-addext", "subjectAltName=" + san,
                            "-addext", "basicConstraints=critical,CA:FALSE",
                            "-addext", "keyUsage=critical,digitalSignature,keyEncipherment",
                            "-addext", "extendedKeyUsage=serverAuth"],
                           check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                           creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0), timeout=30)
            tls_context(pending)
            public_der = ssl.PEM_cert_to_DER_cert(cert.read_text(encoding="ascii"))
            config = {"version": 2 if hostname else 1, "port": PORT,
                      "hostname" if hostname else "ipv6": host,
                      "certificate_der_b64": base64.b64encode(public_der).decode("ascii")}
            if ipv4 is not None:config["allow_ipv4"]=ipv4
            if ipv4_bind is not None:config["windows_ipv4_bind"]=ipv4_bind
            write_config(pending / "endpoint.json", config)
            pending.rename(IDENTITY)
    asset.parent.mkdir(parents=True, exist_ok=True)
    write_config(asset,{key:value for key,value in config.items() if key!="windows_ipv4_bind"})
    print("OWNER_CELLULAR_IDENTITY_PROVISIONED")


async def resolve_addresses(host: str, *, ipv4=False) -> tuple[str, ...]:
    if ":" in host:
        return (global_v6(host),)
    rows = await asyncio.wait_for(asyncio.get_running_loop().getaddrinfo(
        host, PORT, family=socket.AF_UNSPEC if ipv4 else socket.AF_INET6, type=socket.SOCK_STREAM), 5)
    addresses = {}
    for family,_,_,_,sockaddr in rows:
        try:
            if family==socket.AF_INET6:
                addresses[global_v6(sockaddr[0])] = None
            elif family==socket.AF_INET and ipv4:
                addresses[global_v4(sockaddr[0])] = None
        except ValueError:
            continue
    return tuple(addresses)


def _address_family(address):
    return socket.AF_INET6 if ":" in address else socket.AF_INET


def _identity_revision():
    # The local provisioning directory is the existing authority. Check its
    # revision, but never export certificates, private keys or endpoint values.
    return tuple((p.stat().st_size,p.stat().st_mtime_ns,p.stat().st_ino)
                 for p in (IDENTITY/"endpoint.json",IDENTITY/"server.pem",IDENTITY/"server-key.pem"))


def _read_listener_identity():
    config=json.loads((IDENTITY/"endpoint.json").read_text(encoding="utf-8"))
    host=configured_host(config)
    certificate=ssl.PEM_cert_to_DER_cert((IDENTITY/"server.pem").read_text(encoding="ascii"))
    pin=config.get("certificate_der_b64")
    if not isinstance(pin,str) or not hmac.compare_digest(base64.b64encode(certificate).decode("ascii"),pin):
        raise ValueError("stored_cellular_pin_mismatch")
    return host,tls_context(IDENTITY),allow_ipv4(config),configured_nat_binding(config)


def _address_assigned(address: str) -> bool:
    # Binding an ephemeral socket without listening proves that the OS still
    # owns the address, even when DNS and an old asyncio.Server remain green.
    # No extra ingress, routing change or packet is sent by this probe.
    try:
        with socket.socket(_address_family(address),socket.SOCK_STREAM) as probe:
            probe.bind((address,0))
        return True
    except OSError:
        return False


async def _probe_listener(address: str, host: str) -> bool:
    """Prove the exact admitted socket accepts a pinned TLS handshake.

    asyncio's is_serving() and an assigned address do not establish that
    Windows still accepts connections after a network transition. This is
    a local handshake only: no bearer, RPC, HTTP or user data is sent.
    """
    writer = None
    try:
        pem = (IDENTITY / "server.pem").read_text(encoding="ascii")
        expected = ssl.PEM_cert_to_DER_cert(pem)
        client = ssl.create_default_context(cadata=pem)
        client.minimum_version = ssl.TLSVersion.TLSv1_2
        _, writer = await asyncio.wait_for(
            asyncio.open_connection(address, PORT, family=_address_family(address),
                                    ssl=client, server_hostname=host,
                                    ssl_handshake_timeout=2, limit=1024), 3)
        tls = writer.get_extra_info("ssl_object")
        return tls is not None and hmac.compare_digest(
            tls.getpeercert(binary_form=True) or b"", expected)
    except (OSError, ValueError, TimeoutError, ssl.SSLError):
        return False
    finally:
        if writer is not None:
            await close(writer)


async def maintain_listener(state: dict) -> None:
    servers={}
    sessions={}
    failed_probes={}
    revision=None
    host,context,handler=None,None,None
    ipv4=False
    nat_bind=None

    def connection_callback(address,cohort,selected_handler):
        async def route(reader,writer):
            if sessions.get(address) is not cohort:
                await close(writer)
                return
            task=asyncio.current_task()
            cohort.add(task)
            try:await selected_handler(reader,writer)
            finally:cohort.discard(task)
        return route

    async def close_listeners(addresses):
        addresses=tuple(addresses)
        for address in addresses:failed_probes.pop(address,None)
        retired=[servers.pop(address) for address in addresses if address in servers]
        tasks=[task for address in addresses for task in sessions.pop(address,())]
        for server in retired:server.close()
        for task in tasks:task.cancel()
        if retired or tasks:
            await asyncio.gather(*(s.wait_closed() for s in retired),*tasks,return_exceptions=True)

    def retired_addresses(addresses=None):
        return [address for address,server in servers.items()
                if not server.is_serving() or not _address_assigned(address)
                or (addresses is not None and address not in addresses)]

    async def qualify_listeners():
        # A first failed check is immediately reflected in health. Rebinding
        # requires two consecutive failures and an idle cohort so temporary
        # CPU pressure does not destroy a valid in-flight native operation.
        candidates=tuple(servers)
        outcomes=await asyncio.gather(*(_probe_listener(address,host)
                                        for address in candidates))
        verified=False
        unhealthy=False
        for address,ok in zip(candidates,outcomes):
            if ok:
                failed_probes.pop(address,None)
                verified=True
                continue
            unhealthy=True
            failed_probes[address]=failed_probes.get(address,0)+1
            if failed_probes[address]>=2 and not sessions.get(address):
                await close_listeners((address,))
        return verified,unhealthy

    try:
        while True:
            try:
                # Missing or temporarily inconsistent provisioning is a
                # recoverable state, not permanent termination of the supervisor.
                observed=await asyncio.to_thread(_identity_revision)
                if observed!=revision:
                    next_host,next_context,next_ipv4,next_bind=await asyncio.to_thread(_read_listener_identity)
                    if await asyncio.to_thread(_identity_revision)!=observed:
                        raise ValueError("cellular_identity_changed_during_read")
                    await close_listeners(tuple(servers))
                    host,context,ipv4,nat_bind=next_host,next_context,next_ipv4,next_bind
                    handler=make_handler(host)
                    revision=observed
            except FileNotFoundError:
                await close_listeners(tuple(servers))
                revision=None
                state.update(state="unprovisioned" if not IDENTITY.exists() else "identity_invalid",
                             listener_active=False)
                await asyncio.sleep(10)
                continue
            except (OSError,KeyError,ValueError,TypeError):
                await close_listeners(tuple(servers))
                revision=None
                state.update(state="identity_invalid",listener_active=False)
                await asyncio.sleep(10)
                continue
            try:
                addresses=await (resolve_addresses(host,ipv4=True) if ipv4 else resolve_addresses(host))
            except (OSError,TimeoutError):
                await close_listeners(retired_addresses())
                verified,unhealthy=await qualify_listeners()
                state.update(state="listening_dns_unverified" if verified else
                             "listener_probe_failed" if unhealthy else "lookup_failed",
                             listener_active=verified)
            else:
                candidates=local_bind_addresses(addresses,nat_bind)
                await close_listeners(retired_addresses(candidates))
                # Retain healthy bindings across address changes. There is
                # never a wildcard listener; a NAT binding is separately
                # approved and driven by the existing public DNS name.
                # All listeners share the same handshake admission budget.
                serving_families={_address_family(address) for address in servers}
                for address in candidates:
                    family=_address_family(address)
                    if family in serving_families or not _address_assigned(address):continue
                    cohort=sessions[address]=set()
                    try:
                        servers[address]=await asyncio.start_server(
                            connection_callback(address,cohort,handler),host=address,port=PORT,family=family,
                            ssl=context,ssl_handshake_timeout=5,limit=LIMIT,backlog=16)
                    except OSError:
                        await close_listeners((address,))
                        continue
                    serving_families.add(family)
                verified,unhealthy=await qualify_listeners()
                state.update(state="listening" if verified else
                             "listener_probe_failed" if unhealthy else "bind_unavailable",
                             listener_active=verified)
            await asyncio.sleep(10)
    finally:
        await close_listeners(tuple(sessions))
        state.update(state="stopped",listener_active=False)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("action", choices=["provision"])
    locator = parser.add_mutually_exclusive_group(required=True)
    locator.add_argument("--address")
    locator.add_argument("--hostname")
    parser.add_argument("--asset", required=True)
    family=parser.add_mutually_exclusive_group()
    family.add_argument("--allow-ipv4",dest="ipv4",action="store_true")
    family.add_argument("--ipv6-only",dest="ipv4",action="store_false")
    parser.set_defaults(ipv4=None)
    nat=parser.add_mutually_exclusive_group()
    nat.add_argument("--ipv4-bind")
    nat.add_argument("--clear-ipv4-bind",action="store_true")
    args = parser.parse_args()
    try:
        provision(args.hostname or args.address, args.asset,
                  hostname=args.hostname is not None,ipv4=args.ipv4,ipv4_bind=args.ipv4_bind,
                  clear_ipv4_bind=args.clear_ipv4_bind)
    except (KeyError, OSError, TypeError, ValueError, RuntimeError, subprocess.SubprocessError) as exc:
        parser.exit(1, f"Cellular provisioning failed ({type(exc).__name__})\n")


if __name__ == "__main__":
    main()
