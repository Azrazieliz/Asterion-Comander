"""Private Windows-to-broker adapter for one disclosed regional VPN attempt.

Deployment config is absent by default. No caller-supplied broker URL, country,
or upstream credential, no retry/fallback, and no private WireGuard material.
"""
from __future__ import annotations

import asyncio
import base64
import binascii
import ipaddress
import json
import os
import re
import threading
import time
from dataclasses import dataclass, field
from urllib.parse import urlsplit

import httpx

API_PATH = "/api/v1/vpn/default-regional"
URL_ENV = "ASTERION_VPN_BROKER_URL"
TOKEN_ENV = "ASTERION_VPN_BROKER_TOKEN"
COUNTRY_ENV = "ASTERION_VPN_BROKER_COUNTRY"
MAX_REQUEST_BYTES = 1024
MAX_REPLY_BYTES = 4096
MAX_DNS = 4
MIN_TTL_MS = 5_000
MAX_TTL_MS = 24 * 60 * 60 * 1_000
_IN_FLIGHT = threading.BoundedSemaphore(4)
_REQUEST_FIELDS = {"attempt_id", "public_key"}
_REPLY_FIELDS = _REQUEST_FIELDS | {
    "country", "peer_public_key", "endpoint", "client_ipv4", "client_ipv6", "dns", "expires_at_ms",
}
_RFC1918 = tuple(ipaddress.ip_network(cidr) for cidr in ("10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16"))
_ULA = ipaddress.ip_network("fc00::/7")
_GLOBAL_UNICAST_V6 = ipaddress.ip_network("2000::/3")
_TRANSITION_V6 = ipaddress.ip_network("2002::/16")


class BrokerUnavailable(RuntimeError):
    """Deployment disabled, invalid, or temporarily at its capacity."""


class BrokerEnrollmentEnded(RuntimeError):
    """Authenticated terminal receipt for the exact submitted key and attempt."""


class BrokerFailure(RuntimeError):
    """The broker did not return a usable bound lease."""


@dataclass(frozen=True)
class BrokerConfig:
    url: str = field(repr=False)
    token: str = field(repr=False)
    country: str


def valid_bearer(value):
    return isinstance(value, str) and 32 <= len(value) <= 512 and all(33 <= ord(c) <= 126 for c in value)


def configured_broker():
    url, token, country = (os.environ.get(name, "") for name in (URL_ENV, TOKEN_ENV, COUNTRY_ENV))
    if (not valid_bearer(token) or not re.fullmatch(r"[A-Z]{2}", country)
            or not 1 <= len(url) <= 1024 or any(ord(c) <= 32 or ord(c) >= 127 for c in url)
            or any(c in url for c in ("\\", "?", "#"))):
        raise BrokerUnavailable("Regional VPN enrollment is not configured")
    try:
        parts = urlsplit(url)
        if (parts.scheme != "https" or not parts.hostname or parts.username is not None
                or parts.password is not None or not 1 <= (443 if parts.port is None else parts.port) <= 65_535):
            raise ValueError("invalid admin broker URL")
        # Use the same HTTPS URL parser as the actual transport as well.
        target = httpx.URL(url)
        if target.scheme != "https" or not target.host or target.username or target.password:
            raise ValueError("invalid transport broker URL")
    except (ValueError, httpx.InvalidURL):
        raise BrokerUnavailable("Regional VPN enrollment is not configured") from None
    return BrokerConfig(url, token, country)


def _public_key(value):
    if not isinstance(value, str) or re.fullmatch(r"[A-Za-z0-9+/]{43}=", value) is None:
        return False
    try:
        raw = base64.b64decode(value, validate=True)
    except (ValueError, binascii.Error):
        return False
    return len(raw) == 32 and any(raw) and base64.b64encode(raw).decode("ascii") == value


def valid_attempt(value):
    return (isinstance(value, dict) and set(value) == _REQUEST_FIELDS and
            isinstance(value["attempt_id"], str) and re.fullmatch(r"[a-f0-9]{32}", value["attempt_id"]) is not None
            and _public_key(value["public_key"]))


def decode_object(raw):
    def pairs(items):
        result = {}
        for key, value in items:
            if key in result:
                raise ValueError("duplicate JSON field")
            result[key] = value
        return result

    def nonfinite(_value):
        raise ValueError("nonfinite JSON value")

    value = json.loads(raw.decode("utf-8"), object_pairs_hook=pairs, parse_constant=nonfinite)
    if not isinstance(value, dict):
        raise ValueError("JSON object required")
    return value


def _literal_ip(value):
    if not isinstance(value, str) or not 1 <= len(value) <= 45 or "%" in value:
        raise ValueError("invalid IP literal")
    addr = ipaddress.ip_address(value)
    if str(addr) != value or getattr(addr, "ipv4_mapped", None) is not None:
        raise ValueError("noncanonical IP literal")
    return addr


def _global(addr):
    if not addr.is_global or addr.is_reserved or addr.is_multicast or addr.is_loopback or addr.is_link_local:
        return False
    return addr.version == 4 or (
        addr in _GLOBAL_UNICAST_V6 and addr not in _TRANSITION_V6 and addr.teredo is None
    )


def _endpoint(value):
    if not isinstance(value, str) or len(value) > 54:
        raise ValueError("invalid literal endpoint")
    match = re.fullmatch(r"(?:\[([a-f0-9:]+)\]|([0-9.]+)):([1-9][0-9]{0,4})", value)
    if match is None:
        raise ValueError("invalid literal endpoint")
    addr = _literal_ip(match[1] or match[2])
    if not _global(addr) or addr.version != (6 if match[1] else 4) or int(match[3]) > 65_535:
        raise ValueError("endpoint must be a global literal address")


def _client_address(value, version):
    if not isinstance(value, str) or len(value) > 50 or "/" not in value or "%" in value:
        raise ValueError("invalid interface address")
    iface = ipaddress.ip_interface(value)
    if str(iface) != value or iface.version != version:
        raise ValueError("noncanonical interface address")
    choices = _RFC1918 if version == 4 else (_ULA,)
    if not any(iface.network.subnet_of(net) for net in choices):
        raise ValueError("client prefix extends outside private tunnel space")
    if version == 4 and iface.network.prefixlen < 31 and iface.ip in (iface.network.network_address, iface.network.broadcast_address):
        raise ValueError("client IPv4 must be a usable interface address")


def _validate_reply(value, request, country, now_ms):
    if set(value) != _REPLY_FIELDS or value["country"] != country or value["attempt_id"] != request["attempt_id"] or value["public_key"] != request["public_key"]:
        raise ValueError("unbound regional lease")
    if not _public_key(value["peer_public_key"]) or value["peer_public_key"] == request["public_key"]:
        raise ValueError("invalid peer key")
    _endpoint(value["endpoint"])
    _client_address(value["client_ipv4"], 4)
    _client_address(value["client_ipv6"], 6)
    dns = value["dns"]
    if not isinstance(dns, list) or not 1 <= len(dns) <= MAX_DNS:
        raise ValueError("invalid DNS count")
    seen = set()
    for item in dns:
        addr = _literal_ip(item)
        if addr in seen or not (_global(addr) or
                (addr.version == 4 and any(addr in net for net in _RFC1918)) or
                (addr.version == 6 and addr in _ULA)):
            raise ValueError("invalid tunnel DNS address")
        seen.add(addr)
    expiry = value["expires_at_ms"]
    if type(expiry) is not int or not now_ms + MIN_TTL_MS <= expiry <= now_ms + MAX_TTL_MS:
        raise ValueError("lease outside admitted lifetime")
    return value


async def enroll(config, request, *, authorize):
    if not valid_attempt(request):
        raise ValueError("invalid regional VPN attempt")
    if not _IN_FLIGHT.acquire(blocking=False):
        raise BrokerUnavailable("Regional VPN enrollment is busy")
    async def perform():
        outbound = {**request, "country": config.country}
        headers = {"Authorization": "Bearer " + config.token, "Accept": "application/json",
                   "Accept-Encoding": "identity"}
        async with httpx.AsyncClient(trust_env=False, follow_redirects=False,
                                    timeout=httpx.Timeout(6.0, connect=3.0)) as client:
            authorize()
            async with client.stream("POST", config.url, headers=headers, json=outbound) as response:
                if response.status_code not in (200, 410) or response.headers.get("content-type", "").split(";")[0].strip().lower() != "application/json":
                    raise ValueError("unexpected broker response")
                if response.headers.get("content-encoding", "identity").strip().lower() != "identity":
                    raise ValueError("unexpected broker response encoding")
                raw = bytearray()
                async for chunk in response.aiter_raw(chunk_size=1024):
                    if len(raw) + len(chunk) > MAX_REPLY_BYTES:
                        raise ValueError("broker response exceeds budget")
                    raw.extend(chunk)
                payload = decode_object(raw)
                if response.status_code == 410:
                    if payload != {**request, "state": "enrollment_ended"}:
                        raise ValueError("unbound terminal enrollment receipt")
                    raise BrokerEnrollmentEnded("Regional VPN enrollment ended")
                return _validate_reply(payload, request, config.country, time.time_ns() // 1_000_000)
    try:
        return await asyncio.wait_for(perform(), timeout=8.0)
    except (httpx.HTTPError, asyncio.TimeoutError, ValueError, UnicodeError, RecursionError):
        raise BrokerFailure("Regional VPN broker did not return a valid bound lease") from None
    finally:
        _IN_FLIGHT.release()
