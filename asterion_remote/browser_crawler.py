"""Asterion Browser public-page crawler and evidence extractor.

Purposefully separate from the interactive Android WebView browser and every
specialist app parser. A crawl is read-only, robots-aware, bounded and explicitly
marked as static HTML (not proof that JavaScript was rendered). Connections are
TLS-verified and pinned to a prevalidated PUBLIC IP to reject local-network
and DNS-rebinding SSRF targets. No cookies, credentials or paid service.
"""
from __future__ import annotations

import hashlib
import codecs
import http.client
import ipaddress
import re
import socket
import ssl
import threading
import time
from dataclasses import dataclass
from concurrent.futures import ThreadPoolExecutor, as_completed
from datetime import datetime, timezone
from html.parser import HTMLParser
from urllib.parse import parse_qsl, quote, urljoin, urlsplit, urlunsplit

from .robots_policy import parse_policy

from fastapi import APIRouter, Depends, HTTPException
from pydantic import BaseModel, Field

from .security import require_token

router = APIRouter(prefix="/api/v1/browser", dependencies=[Depends(require_token)])
USER_AGENT = "AsterionBrowser/1.0 (+owner-requested-public-research)"
MAX_BODY = 1_500_000
MAX_ROBOTS = 262_144
_MIN_HOST_INTERVAL = 1.0
_rate_lock = threading.Lock()
_last_request: dict[str, float] = {}
_host_intervals: dict[str, tuple[float, float]] = {}
_MAX_RATE_WAIT = 12.0


class CaptureRequest(BaseModel):
    url: str = Field(min_length=8, max_length=2048)
    text_limit: int = Field(default=20_000, ge=1000, le=50_000)


class ResearchRequest(BaseModel):
    urls: list[str] = Field(min_length=1, max_length=4)
    terms: list[str] = Field(default_factory=list, max_length=12)
    text_limit: int = Field(default=20_000, ge=1000, le=50_000)


@dataclass(frozen=True)
class Fetched:
    status: int
    content: bytes
    headers: dict[str, str]


class _PinnedHttps(http.client.HTTPSConnection):
    """Dial a validated numeric address while TLS verifies the original host."""
    def __init__(self, host: str, ip: str, timeout: float):
        super().__init__(host, port=443, timeout=timeout,
                         context=ssl.create_default_context())
        self._verified_ip = ip

    def connect(self):
        plain = socket.create_connection((self._verified_ip, 443), self.timeout)
        try:
            self.sock = self._context.wrap_socket(plain, server_hostname=self.host)
        except Exception:
            plain.close()
            raise


_CREDENTIAL_PARAMETERS = frozenset({
    "access_token", "id_token", "refresh_token", "api_key", "apikey",
    "authorization", "password", "passwd", "client_secret", "session_id",
    "sessionid", "signature", "x-amz-signature", "x-goog-signature",
    "token", "auth_token", "session_token", "sig", "oauth_token",
})
_TRANSITION_NETWORKS = tuple(ipaddress.ip_network(x) for x in (
    "2002::/16", "2001::/32", "64:ff9b::/96", "64:ff9b:1::/48"
))


def _public_address(value: str) -> bool:
    try:
        addr = ipaddress.ip_address(value)
    except ValueError:
        return False
    if isinstance(addr, ipaddress.IPv6Address):
        if addr.ipv4_mapped is not None or any(addr in net for net in _TRANSITION_NETWORKS):
            return False
    return addr.is_global and not addr.is_multicast and not addr.is_reserved


def _normalized_url(url: str, *, https_only: bool = True) -> str:
    """Normalize network identity without DNS or weakening the exact query."""
    if (not isinstance(url, str) or not 8 <= len(url) <= 2048
            or "\\" in url or any(ord(x) <= 32 or ord(x) == 127 for x in url)):
        raise HTTPException(422, "Invalid public URL")
    try:
        parsed = urlsplit(url)
        host = parsed.hostname
        port = parsed.port
        if parsed.scheme.lower() not in (("https",) if https_only else ("https", "http")) or not host:
            raise HTTPException(422, "Only credential-free HTTPS websites are crawlable")
        # Empty userinfo is still userinfo. Percent-encoded hostname
        # delimiters and IPv6 zone identifiers are not public DNS names.
        if parsed.username is not None or parsed.password is not None or "%" in host:
            raise HTTPException(422, "Credential-bearing or scoped URL is not crawlable")
        default_port = 443 if parsed.scheme.lower() == "https" else 80
        if port not in (None, default_port):
            raise HTTPException(422, "Nonstandard website ports are not crawlable")
        try:
            literal = ipaddress.ip_address(host)
        except ValueError:
            host = host.rstrip(".").encode("idna").decode("ascii").lower()
            if (not host or len(host) > 253 or not all(
                re.fullmatch(r"[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?", label)
                for label in host.split(".")
            )):
                raise HTTPException(422, "Malformed public hostname")
            netloc = host
        else:
            if not _public_address(str(literal)):
                raise HTTPException(403, "Private, reserved or transition addresses are not crawlable")
            netloc = "[" + literal.compressed + "]" if literal.version == 6 else literal.compressed
        if host == "onion" or host.endswith(".onion"):
            raise HTTPException(403, "Onion services require separate Tor Browser routing")
        # Signed, credentialed and session-bearing URLs belong to the
        # separately authorized browser/download path, never public research.
        if any(key.casefold() in _CREDENTIAL_PARAMETERS for key, _ in
               parse_qsl(parsed.query, keep_blank_values=True, max_num_fields=256)):
            raise HTTPException(422, "Credential-bearing URL is not public research")
        # Request-target encoding is UTF-8 percent encoding, without decoding
        # existing escapes or changing query order/semantics.
        if re.search(r"%(?![0-9a-fA-F]{2})", parsed.path + parsed.query):
            raise HTTPException(422, "Malformed percent escape in public URL")
        path = quote(parsed.path or "/", safe="/!$&'()*+,;=:@-._~%")
        query = quote(parsed.query, safe="/?!$&'()*+,;=:@-._~%")
        normalized = urlunsplit((parsed.scheme.lower(), netloc, path, query, ""))
        if len(normalized) > 2048:
            raise HTTPException(422, "Normalized public URL exceeds input budget")
        return normalized
    except (ValueError, UnicodeError) as exc:
        raise HTTPException(422, "Malformed public URL") from exc


def validated_public_https(url: str) -> tuple[str, str, str]:
    parsed = urlsplit(_normalized_url(url))
    host = parsed.hostname
    try:
        addresses = socket.getaddrinfo(host, 443, type=socket.SOCK_STREAM)
    except OSError as exc:
        raise HTTPException(502, "Public website DNS lookup failed") from exc
    resolved = [row[4][0] for row in addresses]
    if not resolved or not all(_public_address(ip) for ip in resolved):
        raise HTTPException(403, "Private, reserved or mixed-address hosts are not crawlable")
    path = urlunsplit(("", "", parsed.path or "/", parsed.query, ""))
    return host, resolved[0], path


def _rate(host: str) -> None:
    deadline = time.monotonic() + _MAX_RATE_WAIT
    while True:
        with _rate_lock:
            now = time.monotonic()
            interval, expiry = _host_intervals.get(host, (_MIN_HOST_INTERVAL, 0.0))
            if expiry <= now:
                interval = _MIN_HOST_INTERVAL
                _host_intervals.pop(host, None)
            delay = interval - (now - _last_request.get(host, now - interval))
            if delay <= 0:
                _last_request[host] = now
                # Remove expired inactive origin records; no unbounded
                # lifetime accumulation of every domain ever researched.
                for stale in [k for k, last in _last_request.items() if now - last > 3600]:
                    _last_request.pop(stale, None)
                    _host_intervals.pop(stale, None)
                return
        if time.monotonic() + delay > deadline:
            raise HTTPException(429, "Public origin rate wait exceeds request budget")
        time.sleep(delay)


def _honor_delay(host: str, delay: float) -> None:
    if delay > _MAX_RATE_WAIT:
        raise HTTPException(429, "Website crawl delay exceeds bounded research budget")
    with _rate_lock:
        now = time.monotonic()
        previous, expiry = _host_intervals.get(host, (0.0, 0.0))
        _host_intervals[host] = (max(_MIN_HOST_INTERVAL, delay, previous if expiry > now else 0.0), now + 3600)


def _fetch(url: str, limit: int) -> Fetched:
    host, ip, path = validated_public_https(url)
    _rate(host)
    conn = _PinnedHttps(host, ip, timeout=9.0)
    try:
        conn.request("GET", path, headers={
            "Host": "[" + host + "]" if ":" in host else host, "User-Agent": USER_AGENT,
            "Accept": "text/html,application/xhtml+xml,text/plain;q=0.8,*/*;q=0.1",
            "Accept-Encoding": "identity",
        })
        response = conn.getresponse()
        pairs = response.getheaders()
        headers = {k.lower(): v for k, v in pairs}
        lengths = [v.strip() for k, v in pairs if k.lower() == "content-length"]
        if lengths and (len(set(lengths)) != 1 or not re.fullmatch(r"[0-9]+", lengths[0]) or len(lengths[0]) > 18):
            raise HTTPException(502, "Ambiguous public response extent")
        declared = int(lengths[0]) if lengths else None
        if response.status in (301, 302, 303, 307, 308):
            # The redirect's body is not evidence and is not needed to
            # validate the next public destination.
            return Fetched(response.status, b"", headers)
        encodings = [v.strip().lower() for k, v in pairs if k.lower() == "content-encoding"]
        if any(v not in ("", "identity") for v in encodings):
            raise HTTPException(415, "Unexpected encoded response; static capture declined")
        transfers = [v.strip().lower() for k, v in pairs if k.lower() == "transfer-encoding"]
        if transfers and transfers != ["chunked"]:
            raise HTTPException(502, "Unsupported public response transfer framing")
        if declared is not None and declared > limit:
            raise HTTPException(413, "Public page exceeds bounded capture size")
        if lengths and "transfer-encoding" in headers:
            raise HTTPException(502, "Ambiguous public response framing")
        deadline = time.monotonic() + 18.0
        body = bytearray()
        while len(body) <= limit:
            if time.monotonic() >= deadline:
                raise HTTPException(504, "Public response body deadline exceeded")
            block = response.read1(min(65536, limit + 1 - len(body)))
            if time.monotonic() >= deadline:
                raise HTTPException(504, "Public response body deadline exceeded")
            if not block:
                break
            body.extend(block)
        if len(body) > limit:
            raise HTTPException(413, "Public page exceeds bounded capture size")
        if declared is not None and len(body) != declared:
            raise HTTPException(502, "Public response ended before its declared extent")
        return Fetched(response.status, bytes(body), headers)
    except (OSError, ssl.SSLError, http.client.HTTPException) as exc:
        raise HTTPException(502, "Verified public website request failed: "
                            + type(exc).__name__) from exc
    finally:
        conn.close()


class _Extract(HTMLParser):
    _INERT = frozenset(("script", "style", "noscript", "template"))
    _BLOCKS = frozenset(("address", "article", "aside", "blockquote", "caption",
        "dd", "div", "dl", "dt", "figcaption", "footer", "form", "h1", "h2",
        "h3", "h4", "h5", "h6", "header", "li", "main", "nav", "p", "pre",
        "section", "td", "th", "tr"))

    def __init__(self, origin: str):
        super().__init__(convert_charrefs=True)
        self.origin = origin
        self.title: list[str] = []
        self.words: list[str] = []
        self.links: list[dict] = []
        self.media: list[dict] = []
        self.published: str | None = None
        self.modified: str | None = None
        self._title = False
        self._inert: list[str] = []
        self._head = False
        self._block_stack: list[str] = []
        self._span_start = 0
        self._chars = 0
        self._span_kind = "text"
        self.spans: list[dict] = []
        self.links_omitted = 0
        self.media_omitted = 0

    def _boundary(self):
        if self._chars > self._span_start:
            self.spans.append({"kind": self._span_kind, "start": self._span_start, "end": self._chars})
        self._span_start = self._chars + (1 if self.words else 0)

    def _kind(self):
        return self._block_stack[-1] if self._block_stack else "text"

    def _reference(self, value: str) -> str | None:
        try:
            return _normalized_url(urljoin(self.origin, value), https_only=False)
        except (HTTPException, ValueError, UnicodeError):
            return None

    def handle_starttag(self, tag, attrs):
        attrs = {key: value or "" for key, value in attrs}
        if tag in self._INERT:
            self._inert.append(tag)
            return
        if self._inert:
            return
        if tag == "head":
            self._head = True
        if tag == "title":
            self._title = True
        if tag == "meta":
            prop = attrs.get("property", "").lower()
            if prop == "article:published_time":
                self.published = self.published or attrs.get("content")
            if prop == "article:modified_time":
                self.modified = self.modified or attrs.get("content")
        if tag in self._BLOCKS and not self._head:
            self._boundary()
            self._block_stack.append(tag)
            self._span_kind = tag
        if tag == "a" and attrs.get("href"):
            url = self._reference(attrs["href"])
            if url is not None and len(self.links) < 60:
                self.links.append({"url": url, "label": (attrs.get("title") or "")[:120]})
            else:
                self.links_omitted += 1
        if tag in ("img", "video", "audio", "source"):
            raw = attrs.get("src") or attrs.get("data-src")
            if raw:
                url = self._reference(raw)
                if url is not None and len(self.media) < 50:
                    self.media.append({"kind": tag, "url": url, "alt": (attrs.get("alt") or "")[:160]})
                else:
                    self.media_omitted += 1

    def handle_endtag(self, tag):
        if tag in self._INERT and self._inert and tag == self._inert[-1]:
            self._inert.pop()
            return
        if self._inert:
            return
        if tag == "title":
            self._title = False
        if tag == "head":
            self._head = False
        if tag in self._BLOCKS and tag in self._block_stack:
            self._boundary()
            while self._block_stack:
                if self._block_stack.pop() == tag:
                    break
            self._span_kind = self._kind()

    def handle_data(self, data):
        if self._inert:
            return
        val = " ".join(data.split())
        if not val:
            return
        if self._title:
            self.title.append(val)
        elif not self._head:
            self._chars += len(val) + (1 if self.words else 0)
            self.words.append(val)

    def close(self):
        super().close()
        self._boundary()


def _media_type(value: str) -> tuple[str, str]:
    from email.message import Message
    msg = Message()
    msg["content-type"] = value
    mime = value.split(";", 1)[0].strip().lower()
    if mime not in ("text/html", "application/xhtml+xml", "text/plain"):
        raise HTTPException(415, "Non-document media belongs to the partner app or Download Manager")
    charset = msg.get_content_charset() or "utf-8"
    try:
        charset = codecs.lookup(charset).name
        # Registered binary transforms are not character encodings.
        b"x".decode(charset, "replace")
    except (LookupError, UnicodeError):
        charset = "utf-8"
    return mime, charset


def _robots(url: str) -> str:
    parsed = urlsplit(url)
    robots_url = urlunsplit(("https", parsed.netloc, "/robots.txt", "", ""))
    response = _fetch(robots_url, MAX_ROBOTS)
    if response.status in (404, 410):
        return "not_present"
    if response.status != 200:
        raise HTTPException(403, "Robots policy not readable; crawl declined")
    try:
        policy = parse_policy(response.content, "AsterionBrowser")
    except (ValueError, UnicodeError):
        raise HTTPException(403, "Robots policy not interpretable; crawl declined") from None
    if not policy.allows(url):
        raise HTTPException(403, "Website robots policy disallows this crawler")
    _honor_delay(parsed.hostname, policy.delay_seconds)
    return "allowed"


def capture_public(url: str, text_limit: int = 20_000) -> dict:
    """Bounded public HTTP capture. Does NOT execute JavaScript or submit forms."""
    if not 1000 <= text_limit <= 50_000:
        raise HTTPException(422, "Invalid extraction limit")
    url = _normalized_url(url)
    original = url
    visited: set[str] = set()
    redirects = 0
    for _ in range(5):
        url = _normalized_url(url)
        validated_public_https(url)
        if url in visited:
            raise HTTPException(409, "Website redirect loop")
        visited.add(url)
        robots = _robots(url)
        fetched = _fetch(url, MAX_BODY)
        if fetched.status in (301, 302, 303, 307, 308):
            location = fetched.headers.get("location", "")
            if not location:
                raise HTTPException(502, "Redirect missing destination")
            try:
                url = _normalized_url(urljoin(url, location))
            except ValueError as exc:
                raise HTTPException(422, "Malformed redirect") from exc
            redirects += 1
            continue
        if fetched.status != 200:
            raise HTTPException(502, "Remote HTTP status " + str(fetched.status)
                                + "; not classified as geographic blocking")
        mime, charset = _media_type(fetched.headers.get("content-type", ""))
        decoded = fetched.content.decode(charset, "replace")
        extraction = _Extract(url)
        if mime in ("text/html", "application/xhtml+xml"):
            extraction.feed(decoded)
            extraction.close()
            title = " ".join(extraction.title)[:300]
            full_text = " ".join(extraction.words)
        else:
            title = urlsplit(url).hostname or ""
            full_text = decoded
            extraction.spans = [{"kind": "text", "start": 0, "end": len(full_text)}]
        text = full_text[:text_limit]
        spans = []
        omitted_spans = 0
        tail_start = None
        for span in extraction.spans:
            if span["start"] >= len(text):
                break
            end = min(span["end"], len(text))
            if end > span["start"]:
                if len(spans) < 1000:
                    spans.append({"kind": span["kind"], "start": span["start"], "end": end,
                                  "sha256": hashlib.sha256(text[span["start"]:end].encode()).hexdigest()})
                else:
                    if tail_start is None:
                        tail_start = span["start"]
                    omitted_spans += 1
        if tail_start is not None:
            spans.append({"kind": "mixed", "start": tail_start, "end": len(text),
                          "sha256": hashlib.sha256(text[tail_start:].encode()).hexdigest()})
        raw_digest = hashlib.sha256(fetched.content).hexdigest()
        text_digest = hashlib.sha256(text.encode()).hexdigest()
        return {
            "ok": True,
            "original_url": original,
            "source_url": url,
            "source_host": urlsplit(url).hostname,
            "captured_utc": datetime.now(timezone.utc).isoformat(timespec="seconds"),
            "http_status": fetched.status,
            "redirects": redirects,
            "robots": robots,
            "rendering": "static_http_no_javascript",
            "javascript_required_suspected": bool("<script" in decoded.lower() and len(text) < 120),
            "title": title,
            "text": text,
            "links": extraction.links,
            "media": extraction.media,
            "published_claim": extraction.published,
            "modified_claim": extraction.modified,
            "content_sha256": raw_digest,
            "text_sha256": text_digest,
            "source_bytes": len(fetched.content),
            "extracted_chars": len(full_text),
            "returned_chars": len(text),
            "text_truncated": len(text) < len(full_text),
            "charset": charset,
            "decode_replacement_chars": decoded.count("\ufffd"),
            "spans": spans,
            "span_structure_omitted": omitted_spans,
            "source_offset_unit": "unicode_code_point",
            "link_metadata_omitted": extraction.links_omitted,
            "media_metadata_omitted": extraction.media_omitted,
            "references_network_verified": False,
            "extraction_method": "htmlparser_structured_text_v2",
            "extraction_limit": "static HTML text approximation; CSS visibility not evaluated",
            "identity_authenticated": False,
            "provenance": "observed_http_content_not_verified_truth",
        }
    raise HTTPException(409, "Too many website redirects")


@router.post("/capture")
def public_capture(req: CaptureRequest):
    return capture_public(req.url, req.text_limit)


def _source_excerpt(text: str, terms: list[str]) -> list[dict]:
    """Offsets refer to the bounded extracted text, never invented paraphrases."""
    excerpts = []
    for term in terms:
        match = re.search(re.escape(term), text, flags=re.IGNORECASE)
        if match is None:
            continue
        start = max(0, match.start() - 150)
        end = min(len(text), match.end() + 150)
        excerpts.append({"term": term, "start": start, "end": end,
                         "quote": text[start:end]})
    return excerpts


def research_sources(urls: list[str], terms: list[str], text_limit: int = 20_000) -> dict:
    """Compare only actually captured sources, with independent failures and citations.

    No search-engine scraping, unrestricted crawling, credentialed requests,
    automatic assertion of truth, or additional browser engine.
    """
    if not 1 <= len(urls) <= 4 or not 1000 <= text_limit <= 50_000:
        raise HTTPException(422, "Research batch limits exceeded")
    if len(terms) > 12:
        raise HTTPException(422, "Too many comparison terms")
    cleaned = []
    for value in terms:
        value = value.strip()
        if not value or len(value) > 120 or any(ord(c) < 32 for c in value):
            raise HTTPException(422, "Invalid comparison term")
        if value.casefold() not in {term.casefold() for term in cleaned}:
            cleaned.append(value)
    unique = []
    results = []
    seen = set()
    for url in urls:
        try:
            key = _normalized_url(url)
        except HTTPException as exc:
            # Never return a rejected credential-bearing URL in evidence.
            unique.append(None)
            results.append({"ok": False, "citation_id": "S" + str(len(unique)),
                            "error_code": exc.status_code, "reason": str(exc.detail)[:200],
                            "source_url_withheld": True})
            continue
        if key not in seen:
            seen.add(key)
            unique.append(key)
            results.append(None)
    with ThreadPoolExecutor(max_workers=min(3, len(unique))) as pool:
        pending = {pool.submit(capture_public, url, text_limit): i
                   for i, url in enumerate(unique) if url is not None}
        for future in as_completed(pending):
            i = pending[future]
            citation = "S" + str(i + 1)
            try:
                captured = future.result()
                captured["citation_id"] = citation
                captured["excerpts"] = _source_excerpt(captured["text"], cleaned)
                for excerpt in captured["excerpts"]:
                    excerpt["source_content_sha256"] = captured["content_sha256"]
                    excerpt["source_text_sha256"] = captured.get("text_sha256", hashlib.sha256(captured["text"].encode()).hexdigest())
                results[i] = captured
            except HTTPException as exc:
                results[i] = {"ok": False, "citation_id": citation,
                              "original_url": unique[i], "error_code": exc.status_code,
                              "reason": str(exc.detail)[:200]}
            except Exception as exc:
                results[i] = {"ok": False, "citation_id": citation,
                              "original_url": unique[i], "error_code": 502,
                              "reason": "Capture failed: " + type(exc).__name__}
    successful = [item for item in results if item["ok"]]
    comparisons = []
    for term in cleaned:
        matches = [item["citation_id"] for item in successful
                   if any(excerpt["term"] == term for excerpt in item["excerpts"])]
        comparisons.append({"term": term, "matching_citations": matches,
                            "captured_sources_without_match": [
                                item["citation_id"] for item in successful
                                if item["citation_id"] not in matches],
                            "failed_sources": [item["citation_id"] for item in results
                                               if not item["ok"]]})
    return {"ok": bool(successful), "requested": len(urls), "unique": len(unique),
            "captured": len(successful), "sources": results,
            "comparison": comparisons,
            "coverage": [{"citation_id": item["citation_id"], "text_truncated": item.get("text_truncated"),
                          "absence_is_evidence_of_absence": False} for item in successful],
            "scope": "literal term matches in bounded static captures, not claim verification"}


@router.post("/research")
def public_research(req: ResearchRequest):
    return research_sources(req.urls, req.terms, req.text_limit)
