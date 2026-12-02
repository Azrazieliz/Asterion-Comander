"""Use the existing Windows agent from the paired phone's native socket."""
from __future__ import annotations

import base64
import json
import re

import httpx


_API = "/api/v1/"
_READ = frozenset({
    "health", "device-health", "phone", "phone/ui", "phone/screen", "screen",
    "diagnostics/coverage", "diagnostics/triage", "v2/models", "v2/skills",
    "intelligence/capabilities", "performance/jobs", "recovery/status",
    "maintenance/storage",
})
_WRITE = frozenset({
    "input", "phone/input", "performance/jobs", "recovery/start", "phone/transfers",
    "maintenance/storage/analyze", "maintenance/storage/cache/plan",
    "maintenance/storage/cache/clean",
})
_TRANSFER = re.compile(r"phone/transfers/[a-f0-9]{32}")
_MAX_JSON = 500_000
_MAX_IMAGE = 3_000_000


def admitted(method: str, url: str) -> bool:
    if not url.startswith(_API):
        return False
    path = url[len(_API):]
    if method == "GET":
        return path in _READ or _TRANSFER.fullmatch(path) is not None
    if method == "POST":
        match = re.fullmatch(r"(phone/transfers/[a-f0-9]{32})/(resume|cancel)", path)
        return path in _WRITE or match is not None
    return False


def rejection(status: int, code: str) -> dict:
    return {"status": status, "kind": "json", "value": {"detail": code}}


async def windows_request(frame: dict) -> dict:
    if not isinstance(frame, dict) or set(frame) != {"method", "path", "token", "body"}:
        return rejection(400, "invalid_windows_request")
    method, path, token, body = (frame[key] for key in ("method", "path", "token", "body"))
    if not isinstance(method, str) or not isinstance(path, str) or not admitted(method, path):
        return rejection(404, "windows_operation_unavailable_over_cellular")
    if (not isinstance(token, str) or not 32 <= len(token) <= 512
            or not re.fullmatch(r"[a-zA-Z0-9._~+/-]+={0,2}", token)):
        return rejection(401, "windows_authorization_required")
    if ((method == "GET" and body is not None) or
            (body is not None and (not isinstance(body, dict) or len(json.dumps(body)) > 8192))):
        return rejection(400, "invalid_windows_arguments")
    # Resolve the original agent's validated private endpoint, never a URL
    # supplied by the cellular request. The Windows API rechecks its bearer.
    from .github_bridge_git import agent_host
    try:
        endpoint = agent_host()
    except (RuntimeError, ValueError, OSError):
        return rejection(503, "windows_worker_endpoint_unavailable")
    try:
        async with httpx.AsyncClient(timeout=httpx.Timeout(8.0, connect=2.0),
                                     trust_env=False, follow_redirects=False) as client:
            async with client.stream(method, endpoint + path,
                                     headers={"Authorization": "Bearer " + token},
                                     json=body) as response:
                status = response.status_code
                if 300 <= status < 400:
                    return rejection(502, "unexpected_windows_redirect")
                kind = response.headers.get("content-type", "").split(";", 1)[0].lower()
                jpeg = kind == "image/jpeg" and method == "GET" and path in (
                    "/api/v1/screen", "/api/v1/phone/screen")
                if not jpeg and kind != "application/json":
                    return rejection(502, "unexpected_windows_response")
                limit = _MAX_IMAGE if jpeg else _MAX_JSON
                content = bytearray()
                async for part in response.aiter_bytes(chunk_size=65536):
                    if len(content) + len(part) > limit:
                        return rejection(502, "windows_response_too_large")
                    content.extend(part)
                if jpeg:
                    return {"status": status, "kind": kind, "data": base64.b64encode(content).decode("ascii")}
                parsed = json.loads(content)
                if not isinstance(parsed, dict):
                    return rejection(502, "unexpected_windows_response")
                return {"status": status, "kind": "json", "value": parsed}
    except httpx.ConnectError:
        return rejection(503, "windows_worker_unreachable")
    except (httpx.TimeoutException, httpx.TransportError):
        return rejection(504, "windows_response_unknown")
    except (ValueError, UnicodeError):
        return rejection(502, "invalid_windows_response")
