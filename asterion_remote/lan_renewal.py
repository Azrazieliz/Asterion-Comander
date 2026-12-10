"""Refresh only the callback address of the existing paired phone on its private LAN."""
import hashlib
import hmac
import ipaddress
import secrets
import threading
import time
from urllib.parse import urlsplit

from fastapi import HTTPException, Request
from pydantic import BaseModel, ConfigDict, Field

from . import pairing, phone_bridge
from .security import configured_token


class Renewal(BaseModel):
    model_config = ConfigDict(extra="forbid")
    grant: str = Field(pattern=r"^[a-f0-9]{64}$")
    nonce: str = Field(pattern=r"^[a-f0-9]{32}$")
    proof: str = Field(pattern=r"^[a-f0-9]{64}$")
    challenge: str | None = Field(default=None, pattern=r"^[a-f0-9]{32}$")


_lock = threading.Lock()
_pending: dict[str, tuple[float, str, str, str]] = {}
_lan = tuple(ipaddress.ip_network(net) for net in (
    "10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16", "100.64.0.0/10", "fc00::/7"))


def _proof(key: bytes, role: str, host: str, nonce: str, challenge: str) -> str:
    message = "\n".join(("Asterion Control LAN v1", role, host, nonce, challenge))
    return hmac.digest(key, message.encode("ascii"), "sha256").hex()


def _key(grant: str, phone_secret: str) -> bytes:
    hashes = [hashlib.sha256(configured_token().encode()).hexdigest(), *pairing.authorized_hashes()]
    for saved in hashes:
        if hmac.compare_digest(hashlib.sha256(saved.encode("ascii")).hexdigest(), grant):
            return hmac.digest(bytes.fromhex(saved), phone_secret.encode("utf-8"), "sha256")
    raise HTTPException(403, "Saved Windows authorization unavailable")


def renew(data: Renewal, request: Request):
    try:
        peer = ipaddress.ip_address(request.client.host if request.client else "")
    except ValueError:
        raise HTTPException(403, "Private LAN required")
    # A dual-stack Windows listener can represent a genuine IPv4 peer as
    # ::ffff:a.b.c.d. Canonicalize the socket address before LAN admission
    # and proof construction, not a caller-controlled header or payload.
    if isinstance(peer, ipaddress.IPv6Address) and peer.scope_id is None and peer.ipv4_mapped is not None:
        peer = peer.ipv4_mapped
    if not any(peer in net for net in _lan) or "%" in str(peer):
        raise HTTPException(403, "Private LAN required")
    host = peer.packed.hex()
    challenge = data.challenge or ""
    # Validate both owner grants for both messages. The callback address comes
    # from the connection, never a caller-provided URL, proxy header or port.
    with _lock, phone_bridge._lock:
        paired = phone_bridge.load()
        if not paired:
            raise HTTPException(409, "Existing phone pairing required")
        key = _key(data.grant, paired["token"])
        role = "confirm" if challenge else "hello"
        if not hmac.compare_digest(data.proof, _proof(key, role, host, data.nonce, challenge)):
            raise HTTPException(403, "Pairing proof rejected")
        now = time.monotonic()
        for token, (deadline, *_) in list(_pending.items()):
            if deadline <= now:
                del _pending[token]
        identity = (data.grant, host, data.nonce)
        if not challenge:
            if len(_pending) >= 64:
                raise HTTPException(429, "Too many pending renewals")
            challenge = secrets.token_hex(16)
            _pending[challenge] = (now + 30, *identity)
            return {"challenge": challenge, "proof": _proof(key, "challenge", host, data.nonce, challenge)}
        issued = _pending.get(challenge)
        if not issued or issued[1:] != identity:
            raise HTTPException(409, "Renewal expired or already used")
        # A previous network's outstanding confirmations cannot undo a handover.
        _pending.clear()
        port = urlsplit(paired["base_url"]).port
        url_host = f"[{peer}]" if peer.version == 6 else str(peer)
        new_base = phone_bridge.validate_base(f"http://{url_host}:{port}")
        if new_base != paired["base_url"]:
            phone_bridge.save_pairing({**paired, "base_url": new_base})
        return {"proof": _proof(key, "accepted", host, data.nonce, challenge)}
