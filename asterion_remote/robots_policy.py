"""Bounded robots exclusion matching for the credential-free public crawler.

Match product-token groups, merge repeated groups, use longest applicable
literal pattern and honor wildcard/terminal anchors. Invalid or unrecognized
response formats are not permission. This policy does not grant authorization
or override site terms, authentication, rate or address checks.
"""
from __future__ import annotations

from dataclasses import dataclass
import math
import re
from urllib.parse import urlsplit

_UNRESERVED = frozenset(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~")
_HEX = frozenset(b"0123456789abcdefABCDEF")


def _octets(value: str) -> bytes:
    raw = value.encode("utf-8")
    out = bytearray()
    i = 0
    while i < len(raw):
        c = raw[i]
        if c == 37 and i + 2 < len(raw) and raw[i+1] in _HEX and raw[i+2] in _HEX:
            n = int(raw[i+1:i+3], 16)
            if n in _UNRESERVED:
                out.append(n)
            else:
                out.extend(b"%%%02X" % n)
            i += 3
        else:
            if c >= 128 or c <= 32 or c == 127:
                out.extend(b"%%%02X" % c)
            else:
                out.append(c)
            i += 1
    return bytes(out)


def _matches(pattern: bytes, path: bytes) -> bool:
    # Sequential literal searches are bounded by the request path and rule
    # bytes; no regex backtracking on a hostile robots file.
    anchored = pattern.endswith(b"$")
    if anchored:
        pattern = pattern[:-1]
    parts = pattern.split(b"*")
    if len(parts) == 1:
        return path == pattern if anchored else path.startswith(pattern)
    if not path.startswith(parts[0]):
        return False
    cursor = len(parts[0])
    if anchored:
        suffix = parts[-1]
        if not path.endswith(suffix):
            return False
        end = len(path) - len(suffix)
        if end < cursor:
            return False
        parts = parts[:-1]
    else:
        end = len(path)
    for part in parts[1:]:
        if part:
            position = path.find(part, cursor, end)
            if position < 0:
                return False
            cursor = position + len(part)
    return True


def _specificity(pattern: bytes) -> int:
    # Escaped octets count once; wildcard/end marker are syntax, not bytes
    # of the resource path. Equal-specificity allow wins.
    p = pattern[:-1] if pattern.endswith(b"$") else pattern
    p = p.replace(b"*", b"")
    return len(re.sub(rb"%[0-9A-F]{2}", b"x", p))


@dataclass(frozen=True)
class Policy:
    rules: tuple[tuple[bool, bytes], ...]
    delay_seconds: float

    def allows(self, url: str) -> bool:
        parsed = urlsplit(url)
        path = _octets((parsed.path or "/") + ("?" + parsed.query if parsed.query else ""))
        best = -1
        allowed = True
        for allow, pattern in self.rules:
            size = _specificity(pattern)
            if size >= best and _matches(pattern, path):
                allowed = allow if size > best else allowed or allow
                best = size
        return allowed


def parse_policy(raw: bytes, product: str) -> Policy:
    text = raw.decode("utf-8-sig", "strict")
    if text.lstrip().startswith("<"):
        raise ValueError("robots response is markup")
    groups: list[tuple[list[str], list[tuple[bool, bytes]], list[float]]] = []
    agents: list[str] = []
    rules: list[tuple[bool, bytes]] = []
    delays: list[float] = []
    seen_directive = False
    for line in text.splitlines():
        line = line.partition("#")[0].strip()
        if not line or ":" not in line:
            continue
        key, val = (s.strip() for s in line.split(":", 1))
        key = key.casefold()
        if key == "user-agent":
            if seen_directive:
                groups.append((agents, rules, delays))
                agents, rules, delays, seen_directive = [], [], [], False
            if val:
                agents.append(val.casefold())
        elif key in ("allow", "disallow", "crawl-delay", "request-rate") and agents:
            seen_directive = True
            if key in ("allow", "disallow"):
                if val:
                    if not val.startswith("/"):
                        # Nonstandard selected rules must not become an
                        # accidental permission by being silently discarded.
                        rules.append((False, b"/"))
                    else:
                        rules.append((key == "allow", _octets(val)))
            elif key == "crawl-delay":
                try:
                    delay = float(val)
                    delays.append(delay if math.isfinite(delay) and delay >= 0 else math.inf)
                except ValueError:
                    delays.append(math.inf)
            else:
                match = re.fullmatch(r"([0-9]{1,9})\s*/\s*([0-9]{1,9})", val)
                if match and int(match[1]) > 0 and int(match[2]) > 0:
                    delays.append(int(match[2]) / int(match[1]))
                else:
                    delays.append(math.inf)
    if agents:
        groups.append((agents, rules, delays))
    product = product.casefold()
    # Exact product-token matches override generic groups. A versioned
    # variant for our product is interpreted conservatively as relevant.
    specific = [g for g in groups if any(a == product or a.startswith(product + "/") for a in g[0])]
    active = specific or [g for g in groups if "*" in g[0]]
    return Policy(tuple(rule for _, rs, _ in active for rule in rs),
                  max((d for _, _, ds in active for d in ds), default=0.0))
