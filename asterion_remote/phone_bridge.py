"""Explicitly paired Android LAN/VPN agent client, without an ADB dependency.
A bearer secret is never forwarded to the browser; only the Windows host may call the phone.
"""
from __future__ import annotations
import ipaddress
import re
import json
import os
import threading
from pathlib import Path
from urllib.parse import urlparse
import httpx
from fastapi import HTTPException
from pydantic import BaseModel, Field, model_validator
from .diagnostic_core import try_record
import time

_DEFAULT_STATE=(Path(os.getenv('LOCALAPPDATA',str(Path.home()))) / 'AsterionControl' if os.name=='nt' else Path.home()/'.asterion-control')
STATE = Path(os.getenv('ASTERION_CONTROL_STATE', str(_DEFAULT_STATE))).expanduser() / 'phone-pairing.json'
_lock = threading.RLock()
# A single long-lived synchronous pool; httpx.Client supports concurrent requests.
# Avoid a TLS/TCP setup and teardown on every phone status/input command.
_phone_http = httpx.Client(timeout=5.0, trust_env=False, follow_redirects=False,
                           limits=httpx.Limits(max_connections=16, max_keepalive_connections=8,
                                               keepalive_expiry=20.0))

class PairPhone(BaseModel):
    base_url: str = Field(max_length=180, min_length=12)
    token: str = Field(min_length=32, max_length=512)

TARGET_FIELDS=frozenset(("action","expected_package","expected_signer","expected_version_code",
                         "expected_update_ms","view_id","text"))
TARGET_IDENTITY_FIELDS=("expected_package","expected_signer","expected_version_code","expected_update_ms")

class PhoneInput(BaseModel):
    action: str = Field(pattern='^(tap|swipe|long_press|back|home|recents|notifications|type|click_text|click_view|observe_view)$')
    x: float | None = None
    y: float | None = None
    x2: float | None = None
    y2: float | None = None
    duration_ms: int | None = Field(default=None, ge=100, le=5000)
    text: str | None = Field(default=None, max_length=2000)
    preview_width: int | None = Field(default=None,strict=True,ge=1,le=8192)
    preview_height: int | None = Field(default=None,strict=True,ge=1,le=8192)
    expected_package: str | None = Field(default=None,strict=True,max_length=180,
        pattern=r"^[A-Za-z][A-Za-z0-9_]*(\.[A-Za-z][A-Za-z0-9_]*){1,12}$")
    expected_signer: str | None = Field(default=None,strict=True,max_length=519,
        pattern=r"^[a-f0-9]{64}(\+[a-f0-9]{64}){0,7}$")
    expected_version_code: int | None = Field(default=None,strict=True,ge=1,le=(1<<53)-1)
    expected_update_ms: int | None = Field(default=None,strict=True,ge=1,le=(1<<53)-1)
    view_id: str | None = Field(default=None,strict=True,max_length=320)

    @model_validator(mode="before")
    @classmethod
    def exact_target_payload(cls,raw):
        if isinstance(raw,dict) and raw.get("action") in ("click_view","observe_view"):
            if set(raw)!=TARGET_FIELDS or any(raw[k] is None for k in TARGET_FIELDS):
                raise ValueError("Exact signed application and visible resource binding required")
        elif isinstance(raw,dict) and any(k in raw and raw[k] is not None for k in TARGET_FIELDS-{"action","text"}):
            raise ValueError("Target binding is only supported for exact view actions")
        return raw

    @model_validator(mode="after")
    def preview_geometry(self):
        if self.action in ("click_view","observe_view"):
            if (not self.expected_package or not self.view_id or not self.expected_signer or
                not self.expected_version_code or not self.expected_update_ms or not self.text or
                len(self.text)>300 or not self.text.strip() or
                not re.fullmatch(re.escape(self.expected_package)+r":id/[A-Za-z0-9_]{1,120}",self.view_id) or
                self.expected_signer.split("+")!=sorted(set(self.expected_signer.split("+")))):
                raise ValueError("Invalid exact target identity")
        if (self.preview_width is None)!=(self.preview_height is None):
            raise ValueError("Both preview dimensions are required")
        if self.preview_width is not None and self.action not in ("tap","swipe","long_press"):
            raise ValueError("Preview geometry is only valid for a coordinate gesture")
        if self.action in ("tap","swipe","long_press"):
            import math
            points=[self.x,self.y]
            if self.action=="swipe":points.extend((self.x2,self.y2))
            if any(v is None or not math.isfinite(v) or v<0 for v in points):
                raise ValueError("Explicit finite gesture coordinates required")
            if self.preview_width is not None and any(
                v>=self.preview_width if i%2==0 else v>=self.preview_height
                for i,v in enumerate(points)):
                raise ValueError("Gesture outside preview")
        return self

def validate_base(base: str) -> str:
    u = urlparse(base)
    if u.scheme != 'http' or u.username or u.password or u.path not in ('', '/') or u.query or u.fragment:
        raise HTTPException(422, 'Phone agent URL must be an HTTP IP address on the private LAN/VPN')
    try:
        ip = ipaddress.ip_address(u.hostname or '')
        port = u.port
    except (ValueError, TypeError):
        raise HTTPException(422, 'Use a private IPv4/IPv6 address and explicit port')
    cgnat = ip in ipaddress.ip_network('100.64.0.0/10')
    if ip.is_loopback or ip.is_link_local or ip.is_multicast or ip.is_unspecified or not (ip.is_private or cgnat):
        raise HTTPException(422, 'Only private/VPN IP addresses allowed for direct pairing')
    if not port or not 1024 <= port <= 65535:
        raise HTTPException(422, 'Invalid agent port')
    host='['+str(ip)+']' if ip.version==6 else str(ip)
    return f'http://{host}:{port}'

def load() -> dict | None:
    with _lock:
        if not STATE.exists(): return None
        try:
            p = json.loads(STATE.read_text('utf-8'))
            p['base_url'] = validate_base(p['base_url'])
            return p if len(p.get('token','')) >= 32 else None
        except (ValueError, OSError, KeyError, HTTPException): return None

def _read_only_phone_operation(path,method,payload):
    # Several observations use POST only to carry an exact bound or identity.
    # Re-route only the literal, non-mutating contracts.
    if method=="GET":return True
    if method=="POST" and path=="/diagnostics/events":
        if not isinstance(payload,dict) or set(payload)!={"since","limit"}:
            return False
        since,limit=payload["since"],payload["limit"]
        return (type(since) is int and 0<=since<2**62 and
                type(limit) is int and 1<=limit<=200)
    if method=="POST" and path=="/app-bridge/capabilities":
        pkg=payload.get("package") if isinstance(payload,dict) and set(payload)=={"package"} else None
        return isinstance(pkg,str) and len(pkg)<=180 and re.fullmatch(
            r"[A-Za-z][A-Za-z0-9_]*(?:\.[A-Za-z][A-Za-z0-9_]*){1,12}",pkg) is not None
    if (method!="POST" or path!="/app-bridge/operation" or not isinstance(payload,dict) or
        set(payload)!={"package","request_id","cancel"} or payload["cancel"] is not False):
        return False
    package,request_id=payload["package"],payload["request_id"]
    return (isinstance(package,str) and len(package)<=180 and
            re.fullmatch(r"[A-Za-z][A-Za-z0-9_]*(?:\.[A-Za-z][A-Za-z0-9_]*){1,12}",package) is not None and
            isinstance(request_id,str) and re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.:-]{7,99}",request_id) is not None)


# The phone maintains an existing outbound authenticated WSS connection on
# both Wi-Fi and cellular. Prefer it for normal RPC; use private LAN only when
# the loopback WSS relay has verifiably NOT dispatched a command.
# This does not create a new public phone listener or an MCP gateway.
def _request_via_outbound_wss(path: str, method: str, payload: dict | None,
                               timeout: float, token: str) -> httpx.Response | None:
    import base64
    read_only=_read_only_phone_operation(path,method,payload)
    envelope = {'path': path, 'method': method, 'payload': payload,
                'timeout_seconds': min(22.0, max(0.5, timeout))}
    try:
        resp = _phone_http.post('http://127.0.0.1:8995/phone/rpc', json=envelope,
                                headers={'Authorization': 'Bearer ' + token},
                                timeout=min(25.0, timeout + 2.0))
    except httpx.ConnectError:
        return None  # No local relay: the phone action was not dispatched.
    except httpx.HTTPError as exc:
        if read_only: return None  # Idempotent reads may use direct LAN.
        raise HTTPException(503, 'Phone command outcome unknown over native WSS: '
                            + type(exc).__name__) from exc
    if resp.status_code in (404, 503, 504):
        try: detail = resp.json().get('detail', {})
        except (ValueError, AttributeError): detail = {}
        if isinstance(detail, dict):
            # A definitely undispatched operation may use the existing LAN.
            if detail.get('dispatched') is False and detail.get('state') in (
                    'no_session','unsupported_route'):
                return None
            # A read-only native query may also recover via LAN when the
            # old socket timed out AFTER dispatch. Never replay a mutation,
            # authorization failure, or genuine Android tool error.
            if (read_only and resp.status_code in (503,504) and
                    detail.get('dispatched') is True and
                    detail.get('state') in ('outcome_unknown','relay_error')):
                return None
    if read_only and resp.status_code in (401,403):
        # The authenticated relay explicitly refused this read. Do not mask
        # denial as route unavailability or try the same read on another path.
        raise HTTPException(resp.status_code,"Phone read authorization denied")
    if not 200 <= resp.status_code < 300:
        try: detail = resp.json().get('detail', {})
        except (ValueError, AttributeError): detail = {}
        reason = detail.get('state', 'native_rpc_failure') if isinstance(detail, dict) else 'native_rpc_failure'
        # A dispatched tool error, malformed receipt, or relay failure may
        # follow an actual side effect. Never report a proven rejection or
        # allow a subsequent mutation after this ambiguous result.
        if not read_only and (not isinstance(detail,dict) or detail.get('dispatched') is not False):
            raise HTTPException(503,'Phone command outcome unknown over native WSS: '+str(reason))
        raise HTTPException(503, 'Native phone RPC ' + str(reason))
    try:
        item = resp.json()
        if item['kind'] == 'json':
            return httpx.Response(200, json=item['value'])
        if item['kind'] in ('image/jpeg','image/png'):
            expected='image/png' if path.startswith('/screen/detail/') else 'image/jpeg'
            if item['kind']!=expected:raise ValueError('Unexpected screen encoding')
            raw = base64.b64decode(item['data'], validate=True)
            if len(raw) > (640*1024 if expected=='image/png' else 4_000_000):
                raise ValueError('Image exceeds limit')
            return httpx.Response(200, content=raw, headers={'content-type':expected})
    except (ValueError, KeyError, TypeError) as exc:
        if not read_only:raise HTTPException(503,'Phone command outcome unknown: invalid native receipt') from exc
        raise HTTPException(502, 'Invalid authenticated native phone RPC response') from exc
    if not read_only:raise HTTPException(503,'Phone command outcome unknown: unsupported native receipt')
    raise HTTPException(502, 'Unsupported native phone response')


def request_native_only(path: str, method: str='GET',
                        payload: dict | None=None, timeout: float=6.0) -> httpx.Response:
    """The ORIGINAL authenticated Android WSS, strictly no private-Wi-Fi fallback.

    Native model jobs can take time after their initial submission. If dispatch
    becomes ambiguous, the same request_id can only return a durable receipt,
    never trigger a duplicate operation. No new tunnel or phone listener.
    """
    if path not in {'/ai/model/status','/ai/jobs/submit','/ai/jobs/status',
                    '/ai/jobs/cancel'} or method not in {'GET','POST'}:
        raise HTTPException(404, 'Unsupported native-only path')
    if path=='/ai/model/status' and method!='GET':
        raise HTTPException(405, 'Incorrect native model method')
    if path!='/ai/model/status' and method!='POST':
        raise HTTPException(405, 'Incorrect native model job method')
    paired=load()
    if paired is None:
        raise HTTPException(409,'Original Android pairing unavailable')
    response=_request_via_outbound_wss(path,method,payload,timeout,paired['token'])
    if response is None:
        raise HTTPException(503,'Real native WSS has not connected; no LAN fallback')
    return response


def probe_native_wss_roundtrip(timeout: float = 5.0) -> dict:
    """Verify one actual Android RPC over the existing outbound WSS, not LAN.

    The phone's cached `connected` flag can stay true after transport failure.
    Unlike request(), this deliberate diagnostic MUST NOT fall back to Wi-Fi;
    otherwise cellular would be incorrectly certified by a private-LAN reply.
    It never discloses the pairing token or any address.
    """
    paired = load()
    if not paired:
        return {"verified": False, "reason": "phone_not_registered"}
    start = time.perf_counter()
    try:
        reply = _request_via_outbound_wss(
            '/network/status', 'GET', None, timeout, paired['token'])
        if reply is None:
            return {"verified": False, "reason": "native_wss_unavailable"}
        require_current_pairing(paired)
        result = reply.json()
        if not isinstance(result, dict) or not isinstance(result.get('network'), str):
            return {"verified": False, "reason": "invalid_native_network_receipt"}
        return {"verified": True, "transport": "native_wss",
                "network": result['network'],
                "roundtrip_ms": round((time.perf_counter() - start)*1000, 1),
                "observed_unix_ms": round(time.time()*1000)}
    except (HTTPException, httpx.HTTPError, ValueError, KeyError, TypeError) as exc:
        # A failed read-only verification does not grant permission to restart,
        # re-pair, replace the relay, or replay an uncertain phone side effect.
        return {"verified": False, "reason": "native_wss_probe_failed",
                "error_type": type(exc).__name__}


def require_current_pairing(expected:dict) -> dict:
    current=load()
    if not current or current.get('base_url')!=expected.get('base_url') or current.get('token')!=expected.get('token'):
        raise HTTPException(409,'Phone pairing or private callback changed; reconnect before continuing')
    return current


def request(path: str, method: str='GET', payload: dict | None=None, timeout: float=5.0,
            *,expected_pairing:dict|None=None) -> httpx.Response:
    if path not in {'/health', '/ui', '/input', '/screen', '/stream/status', '/continuation/status', '/continuation/queue', '/continuation/dispatch', '/observation/status', '/observation/events', '/observation/frame', '/voice/status', '/voice/question', '/voice/ack', '/voice/enable', '/voice/stop', '/voice/settings', '/cycles/status', '/cycles/start', '/cycles/pause', '/cycles/resume', '/cycles/stop', '/cycles/confirm-new-chat', '/network/status', '/github-bridge/status', '/performance/status', '/performance/mode', '/performance/optimize', '/diagnostics/logcat', '/diagnostics/installed-package', '/diagnostics/exit-history', '/diagnostics/events', '/diagnostics/security', '/diagnostics/permissions', '/diagnostics/vpn', '/apps', '/apps/launch', '/app-bridge/apps', '/app-bridge/invoke', '/app-bridge/invoke-pinned', '/app-bridge/operation', '/app-bridge/capabilities', '/intent/dispatch', '/ai/model/status', '/ai/jobs/submit', '/ai/jobs/status', '/ai/jobs/cancel', '/continuation/ack', '/continuation/cancel', '/chat/new' } and not re.fullmatch(r'/observation/frame/frame-[0-9]{10,15}\.jpg',path) and not re.fullmatch(r'/screen/detail/[0-9]{1,5}/[0-9]{1,5}/[0-9]{1,5}/[0-9]{1,5}',path):
        raise HTTPException(400, 'Unsupported phone API call')
    if method not in ('GET','POST'):
        raise HTTPException(400, 'Unsupported method')
    if path.startswith('/screen/detail/'):
        from .native_phone_rpc import screen_detail_path
        if method!='GET' or payload:
            raise HTTPException(405,'Screen detail is a read-only native operation')
        screen_detail_path(*map(int,path.split('/')[3:]))
    p=require_current_pairing(expected_pairing) if expected_pairing is not None else load()
    if not p: raise HTTPException(503, 'Phone agent not registered')
    read_only=_read_only_phone_operation(path,method,payload)
    started=time.perf_counter()
    headers={'Authorization':'Bearer '+p['token']}
    native = _request_via_outbound_wss(path, method, payload, timeout, p['token'])
    if native is not None:
        try:require_current_pairing(p)
        except HTTPException as exc:
            if not read_only:raise HTTPException(503,'Phone command outcome unknown: pairing changed after dispatch') from exc
            raise
        native.extensions["asterion_transport"] = "native_wss"
        return native
    # Never carry a former pairing's bearer to a callback that was replaced
    # while the outbound relay was being tried.
    require_current_pairing(p)
    # Retry only an authenticated read. A transport-level failure of a mutation
    # is an unknown outcome, not permission to issue the request again.
    try:
        r=_phone_http.request(method,p['base_url']+path,json=payload,
                              headers=headers,timeout=timeout)
    except httpx.TransportError as exc:
        try_record("transport_error",component="native_phone_http",severity="error",
                   state="failed",attributes={"stage":"first_attempt",
                       "error_class":type(exc).__name__,
                       "endpoint_kind":path.split('/')[1] if '/' in path[1:] else "phone"})
        if not read_only:
            raise HTTPException(503, "Phone command outcome unknown: "+type(exc).__name__) from exc
        try:
            # Fresh socket rather than replaying over a stale pooled connection.
            require_current_pairing(p)
            with httpx.Client(timeout=timeout,trust_env=False,follow_redirects=False) as retry:
                if method=='GET':r=retry.get(p['base_url']+path,headers=headers)
                else:r=retry.request(method,p['base_url']+path,json=payload,headers=headers)
        except httpx.HTTPError as retry_exc:
            try_record("transport_error",component="native_phone_http",severity="error",
                       state="failed",attributes={"stage":"fresh_connection",
                           "error_class":type(retry_exc).__name__})
            raise HTTPException(503, 'Phone unreachable: '+type(retry_exc).__name__) from retry_exc
    if r.status_code in (401,403):
        try_record("security_failure",component="native_phone_http",severity="error",
                   state="failed",attributes={"status_code":r.status_code,"reason":"pairing_rejected"})
        raise HTTPException(r.status_code if read_only else 502, 'Phone rejected pairing token')
    if not 200<=r.status_code<300:
        try_record("transport_error",component="native_phone_http",severity="error",
                   state="failed",attributes={"status_code":r.status_code,"reason":"phone_http_error"})
        # A non-success input reply without a proven pre-dispatch rejection
        # cannot establish that the accessibility action did not execute.
        # Apply the same uncertain-outcome barrier as native WSS.
        if path=='/input' and method=='POST':
            raise HTTPException(503, f'Phone command outcome unknown: private LAN HTTP {r.status_code}')
        raise HTTPException(503, f'Phone returned {r.status_code}: '+r.text[:300])
    try:require_current_pairing(p)
    except HTTPException as exc:
        if not read_only:raise HTTPException(503,'Phone command outcome unknown: pairing changed after dispatch') from exc
        raise
    r.extensions["asterion_transport"] = "private_lan"
    elapsed=round((time.perf_counter()-started)*1000,1)
    if elapsed>1000:
        try_record("slow_request",component="native_phone_http",severity="warning",
                   state="observed",attributes={"duration_ms":elapsed})
    return r

def register(p: PairPhone) -> dict:
    base = validate_base(p.base_url)
    with httpx.Client(timeout=5,trust_env=False,follow_redirects=False) as c:
        try:
            r=c.get(base+'/health',headers={'Authorization':'Bearer '+p.token})
            if r.status_code!=200: raise HTTPException(502, 'Phone agent rejected pairing')
            info=r.json()
        except httpx.HTTPError as exc:
            raise HTTPException(503, 'Phone agent not reachable at supplied private address') from exc
    obj={'base_url':base,'token':p.token,'device':info.get('device','Android')}
    save_pairing(obj)
    return {'ok':True,'device':obj['device'],'address':base,'capabilities':['health','screen','input','ui']}

def save_pairing(obj: dict) -> None:
    STATE.parent.mkdir(parents=True, exist_ok=True)
    tmp=STATE.with_suffix('.tmp')
    with _lock:
        with os.fdopen(os.open(tmp, os.O_CREAT | os.O_WRONLY | os.O_TRUNC, 0o600), 'w', encoding='utf-8') as out:
            if os.name != 'nt': os.fchmod(out.fileno(),0o600)
            json.dump(obj,out)
            out.flush()
            os.fsync(out.fileno())
        tmp.replace(STATE)
