"""Admission barrier for an explicitly drained native process.

An idle observation alone is never permission to terminate a process.
Successful drain keeps admission closed until exact release or process exit.
No time-based reopen can race a delayed supervisor kill.
"""
from __future__ import annotations

import json
from contextlib import contextmanager
from threading import RLock, Lock

HEALTH = "/api/v1/health"
DRAIN = "/api/v1/supervision/drain"
RELEASE = "/api/v1/supervision/release"


class RestartGate:
    def __init__(self):
        self._lock = RLock()
        self._control = Lock()
        self._active = 0
        self._lease = None
        self._ready = False

    @contextmanager
    def activity(self):
        with self._lock:
            admitted = self._lease is None
            if admitted:
                self._active += 1
        try:
            yield admitted
        finally:
            if admitted:
                with self._lock:
                    self._active -= 1

    def snapshot(self):
        with self._lock:
            return {"active": self._active, "draining": self._lease is not None,
                    "ready": self._ready}

    def drain(self, lease, blockers, publish):
        # Serialize owner drain/release, not unrelated HTTP/WS handling.
        with self._control:
            with self._lock:
                if self._lease is not None:
                    if self._lease != lease:
                        return {"ready": False, "blockers": ["another_drain"]}
                    return {"ready": self._ready, "blockers": []}
                if self._active:
                    return {"ready": False, "blockers": ["active_requests_or_ticks"]}
                self._lease = lease
            try:
                pending = list(blockers())
                if pending:
                    with self._lock:
                        self._lease = None
                    return {"ready": False, "blockers": pending}
                # The durable descriptor is written before the supervisor may
                # receive ready. If writing fails, do not report permission.
                publish(lease)
            except Exception:
                with self._lock:
                    self._lease = None
                return {"ready": False, "blockers": ["ownership_evidence_unavailable"]}
            with self._lock:
                self._ready = True
            return {"ready": True, "blockers": []}

    def release(self, lease, publish):
        with self._control:
            with self._lock:
                if self._lease != lease:
                    return False
            # Persist withdrawal BEFORE reopening admission.
            publish(None)
            with self._lock:
                self._ready = False
                self._lease = None
            return True


class RestartAdmission:
    def __init__(self, app, *, gate, exempt=None):
        self.app, self.gate = app, gate
        self.exempt = set(exempt or (HEALTH, DRAIN, RELEASE))

    async def __call__(self, scope, receive, send):
        kind = scope.get("type")
        if kind not in ("http", "websocket") or (
                kind == "http" and scope.get("path") in self.exempt):
            await self.app(scope, receive, send)
            return
        with self.gate.activity() as admitted:
            if admitted:
                await self.app(scope, receive, send)
                return
            if kind == "websocket":
                await send({"type": "websocket.close", "code": 1013,
                            "reason": "Control maintenance drain"})
            else:
                body = json.dumps({"detail": "Control maintenance drain"}).encode()
                await send({"type": "http.response.start", "status": 503,
                            "headers": [(b"content-type", b"application/json"),
                                        (b"retry-after", b"5")]})
                await send({"type": "http.response.body", "body": body})
