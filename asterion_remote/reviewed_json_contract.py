"""One reviewed, credential-free public GET, limited to a JSON object at the exact URI.
This is not an API discovery, scanning, or automatic endpoint-invocation facility.
"""
import hashlib
import json
from urllib.parse import urlsplit
from fastapi import HTTPException
from . import browser_crawler

def _distinct(pairs):
    out = {}
    for key, val in pairs:
        if key in out:
            raise ValueError("ambiguous response key")
        out[key] = val
    return out

def _invalid(_):
    raise ValueError("nonfinite JSON value")

def one_read(a):
    url, origin = a.url, a.same_origin
    if (browser_crawler.canonical_origin(origin) != origin or browser_crawler.canonical_origin(url) != origin
            or urlsplit(url).fragment or not url.isascii() or any(ord(c) < 33 or ord(c) > 126 or c == '\\' for c in url)):
        raise ValueError("exact credential-free public origin and URI required")
    # Detached worker also verifies which exact method, URI and origin the approval pins.
    if hashlib.sha256(("GET\n" + origin + "\n" + url).encode()).hexdigest() != a.request_digest:
        raise ValueError("approved public GET identity changed")
    browser_crawler.validated_public_https(url)
    policy = browser_crawler._robots(url)
    got = browser_crawler._fetch(url, 65536)
    if got.status != 200:
        raise HTTPException(422, "No original JSON document was admitted; redirects are not followed")
    mime = got.headers.get("content-type", "").split(";", 1)[0].strip().lower()
    if mime != "application/json" and not (mime.startswith("application/") and mime.endswith("+json")):
        raise ValueError("expected an original JSON response")
    if got.headers.get("content-encoding", "identity").lower() != "identity":
        raise ValueError("unexpected content encoding")
    raw = got.content.decode("utf-8", "strict")
    try:
        data = json.loads(raw, object_pairs_hook=_distinct, parse_constant=_invalid)
        if not isinstance(data, dict):
            raise ValueError("object response required")
        # Reject huge integer exponents that JSON parsing maps to infinity. Do
        # not return a second projection: the native stage parses the exact bytes.
        json.dumps(data, ensure_ascii=True, allow_nan=False)
    except (ValueError, RecursionError, OverflowError) as exc:
        raise ValueError("unsupported or ambiguous original JSON object") from exc
    return {"schema": "asterion.control.reviewed-get-original/1", "method": "GET", "url": url, "origin": origin,
            "requestSha256": a.request_digest, "responseText": raw,
            "responseSha256": hashlib.sha256(got.content).hexdigest(),
            "observedOnly": True, "robots": policy, "redirectsFollowed": False, "credentialsSent": False,
            "furtherReadsAuthorized": False, "externalEffectsAuthorized": False}
