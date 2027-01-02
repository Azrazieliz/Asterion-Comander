"""Narrow, authenticated reverse RPC for the existing phone-originated TLS session.

Only Windows worker operations already accessible to a paired Android client.
The session bearer authenticates the registered phone; the existing Windows
pairing bearer is still independently enforced by the actual worker. No
arbitrary destinations, public listener, HTTP proxy or credential substitution.
"""
from __future__ import annotations

import asyncio
import json
import re
from typing import Any

import httpx

from . import vpn_regional_broker as regional_vpn

WORKER = "http://127.0.0.1:8911"
MAX_REQUEST = 128 * 1024
MAX_REPLY = 500_000
MAX_IN_FLIGHT = 4
MAX_SESSION_IDS = 65536
REQUEST_ID = re.compile(r"[a-f0-9]{32}\Z")

_EXACT = {
    ("GET", "/api/v1/device-health"),
    ("GET", "/api/v1/performance/jobs"),
    ("POST", "/api/v1/performance/jobs"),
    ("GET", "/api/v1/monitors"),
    ("GET", "/api/v1/recovery/status"),
    ("POST", "/api/v1/recovery/start"),
    ("GET", "/api/v1/phone"),
    ("GET", "/api/v1/phone/exports"),
    ("GET", "/api/v1/v2/skills?limit=100"),
    ("GET", "/api/v1/v2/intelligence/capabilities"),
    ("POST", "/api/v1/v2/intelligence/read"),
    ("POST", "/api/v1/v2/intelligence/skills/draft"),
    ("POST", "/api/v1/v2/intelligence/skills/run"),
    ("POST", "/api/v1/v2/intelligence/native-skills/draft"),
    ("POST", "/api/v1/v2/intelligence/native-skills/load-approved"),
    ("POST", "/api/v1/v2/laboratory/artifacts/inspect"),
    ("POST", "/api/v1/v2/laboratory/artifacts/inventory"),
    ("POST", "/api/v1/v2/laboratory/artifacts/dependency-fit"),
    ("POST", "/api/v1/v2/laboratory/artifacts/control-flow"),
    ("POST", "/api/v1/v2/laboratory/artifacts/compatibility"),
    ("POST", "/api/v1/phone/file-picker"),
    ("POST", "/api/v1/phone/windows-files/search"),
    ("POST", "/api/v1/phone/windows-files/search-page"),
    ("POST", "/api/v1/phone/windows-files/search-close"),
    ("POST", "/api/v1/phone/windows-files/text-preview"),
    ("POST", "/api/v1/phone/windows-files/text-page"),
    ("POST", "/api/v1/phone/windows-files/move-review"),
    ("POST", "/api/v1/phone/windows-files/move-apply"),
    ("POST", "/api/v1/phone/windows-files/move-status"),
    ("POST", "/api/v1/phone/file-safety/scans"),
    ("POST", "/api/v1/phone/windows-ui/observe"),
    ("POST", "/api/v1/phone/windows-ui/action"),
    ("POST", "/api/v1/phone/windows-system/snapshot"),
    ("POST", "/api/v1/phone/windows-system/page"),
    ("POST", "/api/v1/phone/windows-tasks/observe"),
    ("POST", "/api/v1/phone/windows-tasks/action"),
    ("POST", "/api/v1/phone/windows-apps/observe"),
    ("POST", "/api/v1/phone/windows-apps/review"),
    ("POST", "/api/v1/phone/windows-apps/activate"),
    ("POST", "/api/v1/phone/transfers"),
    ("POST", "/api/v1/phone/transfer-batches"),
    ("POST", "/api/v1/phone/exports/receive"),
    ("POST", "/api/v1/phone/exports/identity"),
    ("POST", "/api/v1/phone/exports/receipt"),
    ("POST", "/api/v1/phone/folder-operations"),
    ("POST", regional_vpn.API_PATH),
    ("GET", regional_vpn.API_PATH),
}
_SCOPED = {
    "GET": (
        r"/api/v1/recovery/status\?request_id=[a-f0-9]{32}",
        r"/api/v1/phone/file-safety/scans/[a-f0-9]{32}",
        r"/api/v1/phone/managed-jobs\?scope=(?:active|history)(?:&before=[a-f0-9]{32})?",
        r"/api/v1/phone/managed-jobs/[a-f0-9]{32}(?:\?output=1)?",
        r"/api/v1/phone/transfers/[a-f0-9]{32}",
        r"/api/v1/phone/folder-operations/[a-f0-9]{32}",
        r"/api/v1/v2/skills/[a-z][a-z0-9_:-]{3,71}",
        r"/api/v1/v2/skills/[a-z][a-z0-9_:-]{3,71}/runs\?limit=100(?:&request_id=phone-workflow-[a-f0-9]{32})?",
        r"/api/v1/sessions/[a-f0-9]{32}",
    ),
    "POST": (
        r"/api/v1/phone/file-safety/scans/[a-f0-9]{32}/cancel",
        r"/api/v1/phone/managed-jobs/[a-f0-9]{32}/stop",
        r"/api/v1/phone/transfers/[a-f0-9]{32}/(?:resume|cancel)",
        r"/api/v1/phone/exports/[a-f0-9]{32}/resume",
        r"/api/v1/phone/folder-operations/[a-f0-9]{32}/cancel",
        r"/api/v1/v2/skills/[a-z][a-z0-9_:-]{3,71}/run",
        r"/api/v1/v2/skills/[a-z][a-z0-9_:-]{3,71}/runs/phone-workflow-[a-f0-9]{32}/cancel",
        r"/api/v1/sessions/[a-f0-9]{32}/partner-status/(?:[0-9]|[1-7][0-9])",
    ),
}


def allowed(method: Any, path: Any) -> bool:
    return (
        isinstance(method, str) and isinstance(path, str)
        and len(path) <= 168 and
        ((method, path) in _EXACT or
         any(re.fullmatch(pattern, path) for pattern in _SCOPED.get(method, ())))
    )


def receipt(status: int, detail: str) -> dict:
    return {"status": status, "body": {"detail": detail}}


def _bound_workflow_mutation(path: str, body: Any) -> bool:
    if not isinstance(body,dict):
        return False
    identity="request_id" if path.endswith("/run") else "session_id"
    if set(body)!={"version","approval_ms","sha256",identity}:
        return False
    pattern=r"phone-workflow-[a-f0-9]{32}" if identity=="request_id" else r"[a-f0-9]{32}"
    sha,value=body["sha256"],body[identity]
    return (type(body["version"]) is int and 0<body["version"]<=2**31-1
            and type(body["approval_ms"]) is int and 0<body["approval_ms"]<=2**63-1
            and isinstance(sha,str) and re.fullmatch(r"[a-f0-9]{64}",sha) is not None
            and isinstance(value,str) and re.fullmatch(pattern,value) is not None)


async def dispatch(command: Any, *, authorized) -> dict:
    if not isinstance(command, dict) or set(command) != {"method", "path", "bearer", "body"}:
        return receipt(400, "Invalid Windows operation envelope")
    method, path, bearer, body = (command[key] for key in ("method", "path", "bearer", "body"))
    if not allowed(method, path):
        return receipt(404, "Unsupported paired Windows operation")
    if (not isinstance(bearer, str) or not 32 <= len(bearer) <= 512
            or not bearer.isascii() or any(ord(ch) <= 32 or ord(ch) >= 127 for ch in bearer)):
        return receipt(401, "Existing Windows pairing credential required")
    if (method == "GET" and body is not None) or (method == "POST" and body is not None and not isinstance(body, dict)):
        return receipt(400, "Invalid Windows operation body")
    if method=="POST" and path=="/api/v1/recovery/start":
        # Only the existing automatic, scope-bound repair is reachable over
        # reverse WSS. Force maintenance retains its previous verified-LAN
        # route until all active worker classes have a real restart barrier.
        if (not isinstance(body,dict) or set(body)!={"mode","request_id","scope_pin"} or body["mode"]!="auto"
                or not isinstance(body["request_id"],str) or not re.fullmatch(r"[a-f0-9]{32}",body["request_id"])
                or not isinstance(body["scope_pin"],str) or not re.fullmatch(r"[a-f0-9]{64}",body["scope_pin"])):
            return receipt(403,"Exact original automatic repair scope required; force requires verified LAN")
    if method=="POST" and path.startswith("/api/v1/v2/skills/") and not _bound_workflow_mutation(path,body):
        return receipt(400, "Exact workflow approval and run identity required")
    if method=="POST" and "/partner-status/" in path and body!={}:
        return receipt(400, "Partner status never accepts a mutation body")
    if method=="POST" and (path=="/api/v1/phone/file-safety/scans" or
                           re.fullmatch(r"/api/v1/phone/file-safety/scans/[a-f0-9]{32}/cancel",path)):
        from .windows_security_scan import ScanRequest,ScanCancel
        from pydantic import ValidationError
        try:(ScanCancel if path.endswith("/cancel") else ScanRequest).model_validate(body)
        except ValidationError:return receipt(400,"Exact original file scan request required")
    if method=="POST" and path in ("/api/v1/phone/windows-ui/observe","/api/v1/phone/windows-ui/action"):
        from .windows_semantic_ui import Observe,Action
        from pydantic import ValidationError
        try:(Observe if path.endswith("/observe") else Action).model_validate(body)
        except ValidationError:return receipt(400,"Exact Windows semantic request required")
    if method=="POST" and path in ("/api/v1/v2/laboratory/artifacts/inventory","/api/v1/v2/laboratory/artifacts/dependency-fit"):
        from .control_v2_routes import ArtifactInventoryRequest,ArtifactDependencyRequest
        from pydantic import ValidationError
        try:(ArtifactInventoryRequest if path.endswith("/inventory") else ArtifactDependencyRequest).model_validate(body)
        except ValidationError:return receipt(400,"Exact owner-reviewed artifact source required")
    if method=="POST" and path in ("/api/v1/phone/windows-tasks/observe","/api/v1/phone/windows-tasks/action"):
        from .windows_desktop_windows import WindowPage,WindowAction
        from pydantic import ValidationError
        try:(WindowPage if path.endswith("/observe") else WindowAction).model_validate(body)
        except ValidationError:return receipt(400,"Exact observed Windows task required")
    if method=="POST" and path in ("/api/v1/phone/windows-apps/observe","/api/v1/phone/windows-apps/review","/api/v1/phone/windows-apps/activate"):
        from .windows_installed_apps import AppPage,AppSelection
        from pydantic import ValidationError
        try:(AppPage if path.endswith("/observe") else AppSelection).model_validate(body)
        except ValidationError:return receipt(400,"Exact installed Windows application review required")
    if method=="POST" and path=="/api/v1/performance/jobs" and (
            not isinstance(body,dict) or set(body)!={"mode"} or body["mode"] not in ("favor_foreground","restore")):
        return receipt(400,"Only existing Windows managed-job priority modes are supported")
    if method=="POST" and re.fullmatch(r"/api/v1/phone/managed-jobs/[a-f0-9]{32}/stop",path) and (
            not isinstance(body,dict) or set(body)!={"request_fingerprint"} or
            not isinstance(body["request_fingerprint"],str) or not re.fullmatch(r"[a-f0-9]{64}",body["request_fingerprint"])):
        return receipt(400,"Exact selected Windows job fingerprint required")
    if method == "POST" and path == regional_vpn.API_PATH and not regional_vpn.valid_attempt(body):
        return receipt(400, "Exact regional VPN attempt and device public key required")
    try:
        if len(json.dumps(command, ensure_ascii=False, allow_nan=False).encode("utf-8")) > MAX_REQUEST:
            return receipt(413, "Windows operation exceeds request budget")
    except (ValueError, TypeError, UnicodeError):
        return receipt(400, "Invalid Windows operation JSON")
    if not authorized():
        return receipt(401, "Registered phone session no longer authorized")

    async def perform():
        async with httpx.AsyncClient(trust_env=False, follow_redirects=False,
                                    timeout=httpx.Timeout(12.0, connect=3.0)) as client:
            kwargs = {"headers": {"Authorization": "Bearer " + bearer,
                                  "Accept": "application/json"}}
            if method == "POST" and body is not None:
                kwargs["json"] = body
            # Recheck the exact registered session immediately before dispatch.
            if not authorized():
                return receipt(401, "Registered phone session no longer authorized")
            async with client.stream(method, WORKER + path, **kwargs) as response:
                if 300 <= response.status_code < 400:
                    return receipt(502, "Unexpected Windows redirect; outcome unknown")
                if not 200 <= response.status_code <= 599:
                    return receipt(502, "Invalid Windows response; outcome unknown")
                if response.headers.get("content-type", "").split(";")[0].strip().lower() != "application/json":
                    return receipt(502, "Unexpected Windows response type; outcome unknown")
                raw = bytearray()
                limit = MAX_REPLY if path == "/api/v1/device-health" else 256 * 1024
                async for chunk in response.aiter_bytes(chunk_size=16384):
                    if len(raw) + len(chunk) > limit:
                        return receipt(502, "Windows response exceeds budget; outcome unknown")
                    raw.extend(chunk)
                value = json.loads(raw)
                if not isinstance(value, dict):
                    return receipt(502, "Invalid Windows receipt; outcome unknown")
                # Reject NaN/Infinity and non-serializable values before relay send.
                json.dumps(value, allow_nan=False)
                return {"status": response.status_code, "body": value}

    try:
        result = await asyncio.wait_for(perform(), 14.0)
    except (httpx.HTTPError, asyncio.TimeoutError, ValueError, UnicodeError, RecursionError):
        return receipt(504, "Windows operation outcome unknown; do not replay")
    if not authorized():
        return receipt(503, "Registered phone session changed; outcome unknown")
    return result
