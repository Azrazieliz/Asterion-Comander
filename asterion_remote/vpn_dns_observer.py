"""Small authoritative observer for an owner-delegated synthetic test zone.

It is not a recursive resolver. Only fresh HTTPS-issued probe names count as
evidence. Source addresses are the recursive resolver's observed egress.
"""
from __future__ import annotations

import asyncio
import ipaddress
import re
import secrets
import struct
import time
from dataclasses import dataclass, field

CONTRACT = "asterion_vpn_dns_v1"
PATH = "/vpn-dns/v1"
TTL = 45
MAX_ACTIVE = 32


def domain(value: str) -> str:
    name = value.rstrip(".").lower()
    labels = name.split(".")
    if len(labels) < 2 or len(name) > 160 or any(
        not re.fullmatch(r"[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?", label)
        for label in labels
    ):
        raise ValueError("Invalid observer DNS name")
    return name


def public_peer(value: str) -> str:
    address = ipaddress.ip_address(value)
    if isinstance(address, ipaddress.IPv6Address) and address.ipv4_mapped is not None:
        address = address.ipv4_mapped
    if not address.is_global or address.is_multicast or getattr(address, "scope_id", None) is not None:
        raise ValueError("No direct public peer")
    return str(address)


def wire_name(value: str) -> bytes:
    return b"".join(bytes((len(label),))+label.encode("ascii") for label in value.split("."))+b"\x00"


def question(data: bytes):
    if not 17 <= len(data) <= 1232:
        return None
    ident, flags, qd, an, ns, ar = struct.unpack_from("!6H", data)
    if flags & 0xFE00 or qd != 1 or an or ns or ar > 1:
        return None
    end, labels = 12, []
    while True:
        if end >= len(data) or end - 12 >= 254:
            return None
        size = data[end]
        end += 1
        if not size:
            break
        if size > 63 or end + size > len(data):
            return None
        label = data[end:end+size].lower()
        if not re.fullmatch(rb"[a-z0-9-]{1,63}", label):
            return None
        labels.append(label.decode("ascii"))
        end += size
    if not labels or end+4 > len(data):
        return None
    qtype, qclass = struct.unpack_from("!2H", data, end)
    if qclass != 1:
        return None
    return ident, flags, ".".join(labels), qtype, end+4


@dataclass
class Entry:
    client: str
    expires: float
    resolvers: dict[str, set[int]] = field(default_factory=dict)
    truncated: bool = False


class DnsObserver(asyncio.DatagramProtocol):
    def __init__(self, zone: str, nameserver: str):
        self.zone = domain(zone)
        self.nameserver = domain(nameserver)
        # Externally hosted NS name avoids serving glue for the test zone.
        if self.nameserver == self.zone or self.nameserver.endswith("."+self.zone):
            raise ValueError("Observer nameserver must be outside the delegated zone")
        self.entries: dict[str, Entry] = {}
        self.transport = None

    def connection_made(self, transport):
        self.transport = transport

    def _active(self):
        now = time.monotonic()
        for token in [key for key, entry in self.entries.items() if entry.expires <= now]:
            del self.entries[token]
        return now

    def create(self, client: str) -> tuple[str,str] | None:
        now = self._active()
        if len(self.entries) >= MAX_ACTIVE:
            return None
        token = secrets.token_hex(16)
        self.entries[token] = Entry(client,now+TTL)
        return token,token+"."+self.zone

    def observe(self, token: str, client: str) -> dict | None:
        self._active()
        entry = self.entries.get(token)
        if entry is None or entry.client != client:
            return None
        return {"contract":CONTRACT, "challenge":token, "observed_peer":client,
                "untruncated":not entry.truncated,
                "observations":[{"resolver":address,"types":sorted(types)}
                                for address,types in sorted(entry.resolvers.items())]}

    def response(self, data: bytes, source: str) -> bytes | None:
        parsed = question(data)
        if parsed is None:
            return None
        ident, flags, name, qtype, end = parsed
        answers = b""
        count = 0
        if name == self.zone:
            if qtype == 2:  # Authoritative NS record for the delegated apex.
                target = wire_name(self.nameserver)
                answers = b"\xc0\x0c"+struct.pack("!HHIH",2,1,60,len(target))+target
                count = 1
        elif name.endswith("."+self.zone):
            nonce = name[:-(len(self.zone)+1)]
            self._active()
            entry = self.entries.get(nonce)
            if entry is None:
                return None
            if qtype in (1,28):
                try:
                    resolver = public_peer(source)
                except ValueError:
                    return None
                if resolver in entry.resolvers or len(entry.resolvers)<8:
                    entry.resolvers.setdefault(resolver,set()).add(qtype)
                else:
                    entry.truncated = True
        else:
            return None
        # NODATA for the synthetic probe. Nothing is recursively forwarded,
        # no additional section, and probe responses do not amplify packets.
        header = struct.pack("!6H",ident,0x8400|(flags&0x0100),1,count,0,0)
        response=header+data[12:end]+answers
        return response if len(response)<=len(data)+48 else None

    def datagram_received(self, data, addr):
        response = self.response(data,addr[0])
        if response is not None:
            self.transport.sendto(response,addr)
