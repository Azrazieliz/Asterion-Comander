"""Read-only phone telemetry and explicit input proxy over private network/VPN."""
import re
import json
import hmac
import hashlib
import time
from typing import Annotated, Literal

from fastapi import APIRouter, Depends, Header, HTTPException, Query, Request
from fastapi.responses import JSONResponse, Response
from starlette.requests import ClientDisconnect
from pydantic import AfterValidator, BaseModel, Field
from .security import configured_token, require_token
from .phone_bridge import PairPhone, PhoneInput, register, request, load, probe_native_wss_roundtrip, request_native_only
from .native_transfer import (TransferRequest, ResumeTransferRequest, ExportReceiveRequest,
    start_transfer, resume_transfer, transfer_status, cancel_transfer, list_phone_exports, start_export_receive, ExportReceiptRequest, lookup_export_receive, ExportReceiveAdmissionRequest, resolve_export_receive_identity, verify_resolved_receive_pair)
from . import native_transfer_batch as batches
from .windows_file_picker import PickerRequest, browse as browse_windows_picker
from . import windows_managed_jobs as managed_jobs
from . import windows_semantic_ui as semantic_ui
from . import windows_desktop_windows as desktop_windows
from . import windows_system_inventory as system_inventory
from . import windows_installed_apps as installed_apps
from . import windows_file_move as file_move
from . import windows_file_preview as file_preview
from . import windows_file_search as file_search
from . import windows_security_scan as durable_scan
from . import folder_operations as folders
from . import vpn_regional_broker as regional_vpn
from .pairing import is_authorized as windows_pairing_authorized

router = APIRouter(prefix='/api/v1', dependencies=[Depends(require_token)])

def _regional_pairing_bearer(header):
    token=header[7:] if header and header.startswith("Bearer ") else ""
    if not regional_vpn.valid_bearer(token) or not windows_pairing_authorized(token):
        raise HTTPException(401,"Current Windows pairing required",headers={"WWW-Authenticate":"Bearer"})
    return token


def _regional_config(paired):
    config=regional_vpn.configured_broker()
    # Even a deployment misconfiguration must not forward a Windows
    # owner/pairing bearer or the currently registered phone credential.
    phone=load()
    agent=phone.get("token") if isinstance(phone,dict) else None
    if (hmac.compare_digest(config.token,paired) or
            hmac.compare_digest(config.token.encode(),configured_token().encode()) or
            windows_pairing_authorized(config.token) or isinstance(agent,str) and
            hmac.compare_digest(config.token.encode(),agent.encode())):
        raise regional_vpn.BrokerUnavailable("Independent enrollment credential required")
    return config


@router.get('/vpn/default-regional')
def regional_vpn_readiness(authorization:str|None=Header(default=None)):
    paired=_regional_pairing_bearer(authorization)
    try:
        # Configuration only: do not contact the relay, allocate a peer,
        # send address evidence, or return the upstream URL or token.
        config=_regional_config(paired)
    except regional_vpn.BrokerUnavailable:
        return JSONResponse({"state":"not_configured"},status_code=503,
                            headers={"Cache-Control":"no-store"})
    _regional_pairing_bearer(authorization)
    return JSONResponse({"state":"configured","country":config.country},
                        headers={"Cache-Control":"no-store"})


@router.post('/vpn/default-regional')
async def regional_vpn_attempt(req:Request,authorization:str|None=Header(default=None)):
    # The normal router dependency is deliberately not sufficient: its
    # administrator key is not the phone's current Windows pairing bearer.
    paired=_regional_pairing_bearer(authorization)
    if req.headers.get("content-type","").split(";")[0].strip().lower()!="application/json" or (
            req.headers.get("content-encoding","identity").strip().lower()!="identity"):
        raise HTTPException(415,"Regional VPN attempt requires JSON")
    try:
        raw=bytearray()
        async for chunk in req.stream():
            if len(raw)+len(chunk)>regional_vpn.MAX_REQUEST_BYTES:
                raise HTTPException(413,"Regional VPN attempt exceeds request budget")
            raw.extend(chunk)
        attempt=regional_vpn.decode_object(raw)
    except (ValueError,UnicodeError,RecursionError,ClientDisconnect):
        raise HTTPException(400,"Invalid regional VPN attempt") from None
    if not regional_vpn.valid_attempt(attempt):
        raise HTTPException(400,"Invalid regional VPN attempt")
    try:
        config=_regional_config(paired)
        status=200
        try:
            lease=await regional_vpn.enroll(config,attempt,authorize=lambda:_regional_pairing_bearer(authorization))
        except regional_vpn.BrokerEnrollmentEnded:
            lease={**attempt,"state":"enrollment_ended"}
            status=410
        _regional_pairing_bearer(authorization)
        if regional_vpn.configured_broker()!=config:
            raise regional_vpn.BrokerUnavailable("Regional VPN enrollment authorization changed")
        return JSONResponse(lease,status_code=status,headers={"Cache-Control":"no-store"})
    except regional_vpn.BrokerUnavailable:
        raise HTTPException(503,"Regional VPN enrollment is not available") from None
    except regional_vpn.BrokerFailure:
        raise HTTPException(502,"Regional VPN broker did not return a valid bound lease") from None


@router.post('/phone/register')
def register_phone(data:PairPhone): return register(data)

@router.get('/phone')
def phone_status():
    pairing=load()
    if not pairing: return {'paired':False}
    device=pairing.get('device','Android')
    started=time.perf_counter()
    try:
        response=request('/health',expected_pairing=pairing)
        h=response.json()
        if not isinstance(h,dict) or h.get('ok') is not True:
            raise HTTPException(502,'Invalid authenticated phone health receipt')
        if device!='Android' and h.get('device')!=device:
            raise HTTPException(409,'Authenticated phone health identity changed')
        transport=response.extensions.get('asterion_transport')
        if transport not in ('native_wss','private_lan'):
            transport='unknown'
        return {'paired':True,'reachable':True,'device':device,'info':h,
                'transport':transport,
                'observed_unix_ms':round(time.time()*1000),
                'roundtrip_ms':round((time.perf_counter()-started)*1000,1)}
    except HTTPException as exc:
        # Report the actual authenticated probe failure, never the private token.
        return {'paired':True,'reachable':False,'device':device,
                'reason':str(exc.detail)[:180], 'status_code':exc.status_code}
    except Exception as exc:
        return {'paired':True,'reachable':False,'device':device,
                'reason':'Phone probe failed: '+type(exc).__name__}

class AppBridgeAction(BaseModel):
    package: str = Field(min_length=3,max_length=180)
    action: str = Field(min_length=1,max_length=80)
    request_id: str = Field(min_length=8,max_length=100)
    payload: dict = Field(default_factory=dict)

class AppBridgeOperation(BaseModel):
    package: str = Field(min_length=3,max_length=180)
    request_id: str = Field(min_length=8,max_length=100)
    cancel: bool = False

class AppCapabilityRead(BaseModel):
    package: str = Field(min_length=3,max_length=180)

class NativeIntentRequest(BaseModel):
    intent: str = Field(min_length=1,max_length=80)
    request_id: str = Field(min_length=8,max_length=100)
    package: str = Field(default="",max_length=180)
    module: str = Field(default="",max_length=80,pattern=r"^([a-z][a-z0-9_.-]*)?$")
    payload: dict = Field(default_factory=dict)

@router.post('/phone/app-bridge/capabilities')
def app_bridge_capabilities(data:AppCapabilityRead):
    # Read the approved actual partner's own versioned action contract.
    # No engine in Control and no invented actions.
    return request('/app-bridge/capabilities','POST',data.model_dump(),timeout=8).json()

class NativeAiSubmit(BaseModel):
    request_id: str = Field(min_length=8,max_length=100)
    prompt: str = Field(min_length=1,max_length=1800)

class NativeAiTicket(BaseModel):
    request_id: str = Field(min_length=8,max_length=100)

@router.get('/phone/ai/model/status')
def native_ai_model_status():
    # No optimistic inference claims: this queries the original Android model
    # library and private GGUF's actual runtime state over authenticated WSS.
    return request_native_only('/ai/model/status').json()

@router.post('/phone/ai/jobs/submit')
def native_ai_submit(data:NativeAiSubmit):
    # Background job returns a receipt before decoding. No per-token HTTP/WSS
    # timeout and no duplicated inference server.
    return request_native_only('/ai/jobs/submit','POST',
                               data.model_dump(),timeout=8).json()

@router.post('/phone/ai/jobs/status')
def native_ai_job_status(data:NativeAiTicket):
    return request_native_only('/ai/jobs/status','POST',
                               data.model_dump(),timeout=8).json()

@router.post('/phone/ai/jobs/cancel')
def native_ai_job_cancel(data:NativeAiTicket):
    return request_native_only('/ai/jobs/cancel','POST',
                               data.model_dump(),timeout=8).json()

@router.post('/phone/intent/dispatch')
def phone_direct_intent(data:NativeIntentRequest):
    # Deterministic Android native routing; AI inference not in critical path.
    # AppBridge owner-signer approval + idempotent receipt still enforced there.
    return request('/intent/dispatch','POST',data.model_dump(),timeout=13).json()

@router.post('/phone/app-bridge/operation')
def app_bridge_operation(data:AppBridgeOperation):
    return request('/app-bridge/operation','POST',data.model_dump(),timeout=11).json()

@router.get('/phone/app-bridge/apps')
def app_bridges():return request('/app-bridge/apps').json()

@router.post('/phone/app-bridge/invoke')
def app_bridge_invoke(data:AppBridgeAction):
    return request('/app-bridge/invoke','POST',data.model_dump(),timeout=11).json()

@router.get('/phone/diagnostics/vpn')
def phone_vpn_status():
    return request('/diagnostics/vpn').json()

@router.get('/phone/diagnostics/security')
def phone_security_status():
    return request('/diagnostics/security').json()

@router.get('/phone/diagnostics/permissions')
def phone_permission_matrix():
    return request('/diagnostics/permissions').json()

@router.get('/phone/diagnostics/events')
def phone_diagnostic_events(since: int = 0, limit: int = 100):
    if not 0 <= since < 2**62 or not 1 <= limit <= 200:
        raise HTTPException(422,'Invalid phone diagnostic cursor or limit')
    return request('/diagnostics/events','POST',{'since':since,'limit':limit},timeout=6).json()

@router.get('/phone/diagnostics/exit-history')
def phone_exit_history():
    return request('/diagnostics/exit-history',timeout=5).json()

@router.get('/phone/logcat')
def phone_own_logcat():
    return request('/diagnostics/logcat',timeout=5).json()

@router.get('/phone/health')
def phone_health():return request('/health').json()

@router.get('/phone/ui')
def phone_ui():return request('/ui').json()

@router.post('/phone/input')
def phone_input(data:PhoneInput):
    # Android's input ticket can wait up to seven seconds. Shorter outer
    # deadlines abandon valid five-second swipes before Android answers.
    return request('/input','POST',data.model_dump(exclude_none=True),timeout=9).json()

@router.get('/phone/screen')
def phone_screen():return Response(request('/screen').content,media_type='image/jpeg',headers={'Cache-Control':'no-store'})


@router.get('/phone/screen/status')
def phone_screen_status(verify_frame: bool=False):
    if not verify_frame:
        return request('/stream/status').json()
    # Optional recovery evidence: read an actual currently authorized frame
    # and decode it locally. Return only geometry and transport, never pixels.
    # A MediaProjection flag or a historical frame counter is insufficient.
    pairing=load()
    if not pairing:
        raise HTTPException(503,'Phone agent not registered')
    status=request('/stream/status',expected_pairing=pairing).json()
    if not isinstance(status,dict):
        raise HTTPException(502,'Invalid native screen status')
    out=dict(status)
    def unavailable(reason):
        out['frame_verification']={'verified':False,'reason':reason}
        return out
    if status.get('capture_authorized') is not True:
        return unavailable('capture_not_authorized')
    age=status.get('last_frame_age_ms')
    width,height=status.get('frame_width'),status.get('frame_height')
    if (status.get('ok') is not True or status.get('stream_ready') is not True
            or type(age) is not int or not 0<=age<=5000
            or type(width) is not int or type(height) is not int
            or not 1<=width<=8192 or not 1<=height<=8192
            or width*height>32_000_000):
        return unavailable('fresh_frame_not_available')
    from PIL import Image
    import io
    try:
        frame=request('/screen',timeout=5,expected_pairing=pairing)
        transport=frame.extensions.get('asterion_transport')
        if transport not in ('native_wss','private_lan'):
            return unavailable('frame_transport_unverified')
        if (frame.headers.get('content-type','').split(';',1)[0]!='image/jpeg'
                or not 0<len(frame.content)<=4_000_000):
            return unavailable('invalid_frame_payload')
        with Image.open(io.BytesIO(frame.content)) as im:
            if im.format!='JPEG' or im.size!=(width,height):
                return unavailable('frame_geometry_changed_or_invalid')
            im.load()
    except (HTTPException,OSError,ValueError,TypeError,Image.DecompressionBombError) as exc:
        return unavailable('frame_read_or_decode_failed')
    out['frame_verification']={'verified':True,'transport':transport,
        'width':width,'height':height,'observed_unix_ms':round(time.time()*1000)}
    return out


@router.get('/phone/screen/detail')
def phone_screen_detail(left:int,top:int,width:int,height:int):
    from .native_phone_rpc import screen_detail_path
    response=request(screen_detail_path(left,top,width,height),timeout=8)
    # A transport or peer error is not an image. Check the real returned
    # format, dimensions and decode the pixels before passing them onward.
    from PIL import Image
    import io
    raw=response.content
    if response.headers.get('content-type','').split(';',1)[0]!='image/png' or not 0<len(raw)<=640*1024:
        raise HTTPException(502,'Invalid native screen detail response')
    try:
        with Image.open(io.BytesIO(raw)) as im:
            if im.format!='PNG' or im.size!=(width,height):
                raise ValueError('native detail geometry mismatch')
            im.load()
    except (OSError,ValueError,Image.DecompressionBombError) as exc:
        raise HTTPException(502,'Native screen detail pixels could not be decoded') from exc
    return Response(raw,media_type='image/png',headers={'Cache-Control':'no-store'})

# Local folder bundles share the existing authenticated PC root authority.
# The resulting archive uses the ordinary verified transfer protocol.
@router.post('/phone/folder-operations')
def submit_folder_operation(data: folders.FolderRequest):
    from .app import safe_path
    return folders.start(data,safe_path)

@router.get('/phone/folder-operations/{key}')
def folder_operation_status(key: str):
    from .app import safe_path
    return folders.status(key,safe_path)

@router.post('/phone/folder-operations/{key}/cancel')
def cancel_folder_operation(key: str):
    from .app import safe_path
    return folders.cancel(key,safe_path)

# Direct private-Wi-Fi file transfer. Source paths are confined to the authorized PC root.
@router.post('/phone/transfers')
def submit_phone_transfer(data: TransferRequest,authorization:str|None=Header(default=None)):
    from .app import safe_path
    return start_transfer(data,safe_path,worker_key=_export_worker_key(authorization),authority=lambda:require_token(authorization))

@router.post('/phone/file-safety/scans')
def submit_windows_security_scan(data:durable_scan.ScanRequest,authorization:str|None=Header(default=None)):
    from .app import safe_path,RUNTIME
    from .durable_commands import JobConflict,JobMissing,JobCapacity,JobUnavailable
    require_token(authorization)
    try:return durable_scan.submit(durable_scan.store_for(RUNTIME),data,authorization,safe_path)
    except JobConflict as exc:raise HTTPException(409,str(exc)) from exc
    except JobMissing as exc:raise HTTPException(404,str(exc)) from exc
    except JobCapacity as exc:raise HTTPException(429,str(exc)) from exc
    except JobUnavailable as exc:raise HTTPException(503,str(exc)) from exc


@router.get('/phone/file-safety/scans/{ident}')
def windows_security_scan_status(ident:str,authorization:str|None=Header(default=None)):
    from .app import safe_path,RUNTIME
    from .durable_commands import JobConflict,JobMissing,JobUnavailable
    require_token(authorization)
    if not re.fullmatch(r"[a-f0-9]{32}",ident):raise HTTPException(404,"Unknown security scan")
    try:return durable_scan.status(durable_scan.store_for(RUNTIME),ident,authorization,safe_path)
    except JobConflict as exc:raise HTTPException(409,str(exc)) from exc
    except JobMissing as exc:raise HTTPException(404,str(exc)) from exc
    except JobUnavailable as exc:raise HTTPException(503,str(exc)) from exc


@router.post('/phone/file-safety/scans/{ident}/cancel')
def cancel_windows_security_scan(ident:str,data:durable_scan.ScanCancel,authorization:str|None=Header(default=None)):
    from .app import safe_path,RUNTIME
    from .durable_commands import JobConflict,JobMissing,JobUnavailable
    require_token(authorization)
    if not re.fullmatch(r"[a-f0-9]{32}",ident):raise HTTPException(404,"Unknown security scan")
    try:return durable_scan.cancel(durable_scan.store_for(RUNTIME),ident,data,authorization,safe_path)
    except JobConflict as exc:raise HTTPException(409,str(exc)) from exc
    except JobMissing as exc:raise HTTPException(404,str(exc)) from exc
    except JobUnavailable as exc:raise HTTPException(503,str(exc)) from exc


@router.post('/phone/windows-ui/observe')
def observe_windows_semantics(data:semantic_ui.Observe,authorization:str|None=Header(default=None)):
    require_token(authorization)
    result=semantic_ui.observe(data,authorization)
    require_token(authorization)
    return result


@router.post('/phone/windows-ui/action')
def act_windows_semantics(data:semantic_ui.Action,authorization:str|None=Header(default=None)):
    from .app import _DESKTOP_INPUT_LOCK
    if not _DESKTOP_INPUT_LOCK.acquire(blocking=False):
        raise HTTPException(429,"Another Windows input is in progress; inspect the foreground first")
    try:
        require_token(authorization)
        result=semantic_ui.action(data,authorization)
        require_token(authorization)
        return result
    finally:_DESKTOP_INPUT_LOCK.release()


@router.post('/phone/windows-system/snapshot')
def observe_windows_system(data:system_inventory.Selection,authorization:str|None=Header(default=None)):
    return system_inventory.start(data,authorization,lambda:require_token(authorization))


@router.post('/phone/windows-system/page')
def page_windows_system(data:system_inventory.Page,authorization:str|None=Header(default=None)):
    return system_inventory.page(data,authorization,lambda:require_token(authorization))


@router.post('/phone/windows-tasks/observe')
def observe_windows_tasks(data:desktop_windows.WindowPage,authorization:str|None=Header(default=None)):
    require_token(authorization)
    result=desktop_windows.observe(data,authorization)
    require_token(authorization)
    return result


@router.post('/phone/windows-tasks/action')
def act_windows_task(data:desktop_windows.WindowAction,authorization:str|None=Header(default=None)):
    from .app import _DESKTOP_INPUT_LOCK
    if not _DESKTOP_INPUT_LOCK.acquire(blocking=False):
        raise HTTPException(429,"Another Windows input is in progress; refresh the task list")
    try:
        require_token(authorization)
        return desktop_windows.action(data,authorization,authority=lambda:require_token(authorization))
    finally:_DESKTOP_INPUT_LOCK.release()


@router.post('/phone/windows-apps/observe')
def observe_windows_apps(data:installed_apps.AppPage,authorization:str|None=Header(default=None)):
    require_token(authorization)
    result=installed_apps.observe(data,authorization)
    require_token(authorization)
    return result


@router.post('/phone/windows-apps/review')
def review_windows_app(data:installed_apps.AppSelection,authorization:str|None=Header(default=None)):
    require_token(authorization)
    result=installed_apps.review(data,authorization)
    require_token(authorization)
    return result


@router.post('/phone/windows-apps/activate')
def activate_windows_app(data:installed_apps.AppSelection,authorization:str|None=Header(default=None)):
    from .app import _DESKTOP_INPUT_LOCK
    if not _DESKTOP_INPUT_LOCK.acquire(blocking=False):
        raise HTTPException(429,"Another Windows operation is in progress; review again")
    try:
        require_token(authorization)
        return installed_apps.activate(data,authorization,authority=lambda:require_token(authorization))
    finally:_DESKTOP_INPUT_LOCK.release()


@router.get('/phone/managed-jobs')
def managed_windows_jobs(scope:Literal["active","history"]="active",
                         before:Annotated[str|None,Query(pattern=r"^[a-f0-9]{32}$")]=None):
    from .app import _command_call
    return _command_call(lambda store:managed_jobs.inventory(store,scope,before))


@router.get('/phone/managed-jobs/{job_id}')
def managed_windows_job_status(job_id:str,output:bool=False):
    from .app import _command_call
    if not re.fullmatch(r"[a-f0-9]{32}",job_id):raise HTTPException(404,"Unknown Windows job")
    return _command_call(lambda store:managed_jobs.status(store,job_id,output))


@router.post('/phone/managed-jobs/{job_id}/stop')
def managed_windows_job_stop(job_id:str,data:managed_jobs.JobStop):
    from .app import _command_call
    if not re.fullmatch(r"[a-f0-9]{32}",job_id):raise HTTPException(404,"Unknown Windows job")
    return _command_call(lambda store:managed_jobs.stop(store,job_id,data))


@router.post('/phone/windows-files/search')
def search_windows_files(data:file_search.SearchRequest,authorization:str|None=Header(default=None)):
    from .app import safe_path,relative
    return file_search.start(data,authorization,safe_path,relative,lambda:require_token(authorization))


@router.post('/phone/windows-files/search-page')
def search_windows_files_page(data:file_search.SearchPage,authorization:str|None=Header(default=None)):
    from .app import safe_path,relative
    return file_search.page(data,authorization,safe_path,relative,lambda:require_token(authorization))


@router.post('/phone/windows-files/search-close')
def close_windows_file_search(data:file_search.SearchClose,authorization:str|None=Header(default=None)):
    return file_search.close(data,authorization,lambda:require_token(authorization))


@router.post('/phone/windows-files/text-preview')
def start_windows_text_preview(data:file_preview.PreviewRequest,authorization:str|None=Header(default=None)):
    from .app import safe_path,relative
    return file_preview.start(data,authorization,safe_path,relative,lambda:require_token(authorization))


@router.post('/phone/windows-files/text-page')
def read_windows_text_page(data:file_preview.PageRequest,authorization:str|None=Header(default=None)):
    from .app import safe_path,relative
    return file_preview.page(data,authorization,safe_path,relative,lambda:require_token(authorization))


@router.post('/phone/windows-files/move-review')
def review_windows_file_move(data:file_move.MoveReview,authorization:str|None=Header(default=None)):
    from .app import safe_path,relative
    return file_move.review(data,authorization,safe_path,relative,lambda:require_token(authorization))


@router.post('/phone/windows-files/move-apply')
def apply_windows_file_move(data:file_move.MoveTicket,authorization:str|None=Header(default=None)):
    from .app import safe_path,relative
    from .worker_restart_admission import admission
    # Hold the activity inside the actual worker thread, even if the request
    # transport disconnects. Recovery may not stop an in-flight rename.
    return admission.call("windows_file_move",file_move.execute,data,authorization,safe_path,relative,
                          lambda:require_token(authorization))


@router.post('/phone/windows-files/move-status')
def check_windows_file_move(data:file_move.MoveTicket,authorization:str|None=Header(default=None)):
    from .app import relative
    return file_move.status(data,authorization,relative,lambda:require_token(authorization))


@router.post('/phone/file-picker')
def windows_file_picker(data: PickerRequest):
    from .app import safe_path, relative, ROOT, EXTRA_ROOTS
    return browse_windows_picker(data,safe_path,relative,[ROOT,*EXTRA_ROOTS])

@router.post('/phone/transfer-batches')
def submit_transfer_batch(data: batches.BatchRequest,authorization: str | None=Header(default=None)):
    from .app import safe_path, MAX_UPLOAD
    return batches.start(data,safe_path,MAX_UPLOAD,worker_key=_export_worker_key(authorization),
                         authority=lambda:require_token(authorization))

@router.get('/phone/transfers/{key}')
def phone_transfer_status(key: str,authorization: str | None=Header(default=None)):
    worker_key=_export_worker_key(authorization)
    batch=batches.status(key,worker_key=worker_key)
    if batch is not None:
        require_token(authorization)
        return batch
    verify_resolved_receive_pair(key,worker_key)
    result=transfer_status(key)
    verify_resolved_receive_pair(key,worker_key)
    # The durable binding remains private; status exposes no bearer hash.
    return {k:v for k,v in result.items() if k not in ("receive_worker_key","admission_worker_key")}

@router.post('/phone/transfers/{key}/cancel')
def phone_transfer_cancel(key: str,authorization: str | None=Header(default=None)):
    worker_key=_export_worker_key(authorization)
    batch=batches.cancel(key,worker_key=worker_key)
    return batch if batch is not None else cancel_transfer(key,worker_key=worker_key)

@router.post('/phone/transfers/{key}/resume')
def phone_transfer_resume(key: str,data: ResumeTransferRequest,authorization: str | None=Header(default=None)):
    if batches.status(key,worker_key=_export_worker_key(authorization)) is not None:
        raise HTTPException(409,"Inspect individual receipts; resume an interrupted file by its child identity")
    from .app import safe_path
    return resume_transfer(key,data,safe_path,worker_key=_export_worker_key(authorization),authority=lambda:require_token(authorization))


# Reverse direction: the source is selected and authorized on Android.
# No Windows-supplied phone filesystem paths or arbitrary content URIs.
@router.get('/phone/exports')
def phone_exports():
    return list_phone_exports()

def _export_worker_key(authorization):
    require_token(authorization)
    return hashlib.sha256(authorization[7:].encode()).hexdigest()

@router.post('/phone/exports/receive')
def receive_phone_export(data: ExportReceiveAdmissionRequest,authorization: str | None=Header(default=None)):
    from .app import safe_path, MAX_UPLOAD
    return start_export_receive(data,safe_path,MAX_UPLOAD,worker_key=_export_worker_key(authorization))

@router.post('/phone/exports/identity')
def resolve_phone_export_identity(data: ExportReceiptRequest,authorization: str | None=Header(default=None)):
    from .app import safe_path
    return resolve_export_receive_identity(data,safe_path,_export_worker_key(authorization))

@router.post('/phone/exports/receipt')
def lookup_phone_export_receipt(data: ExportReceiptRequest,authorization: str | None=Header(default=None)):
    # Use a body so the private Windows destination is not in routing logs.
    from .app import safe_path
    return lookup_export_receive(data,safe_path,_export_worker_key(authorization))


@router.post('/phone/exports/{key}/resume')
def resume_phone_export(key: str,data: ExportReceiveRequest,authorization: str | None=Header(default=None)):
    from .app import safe_path, MAX_UPLOAD
    if not re.fullmatch(r"[a-f0-9]{32}",key):
        raise HTTPException(422,"Invalid retained transfer identity")
    return start_export_receive(data,safe_path,MAX_UPLOAD,expected_id=key,worker_key=_export_worker_key(authorization))


# A session executes explicitly authorized UI steps locally without a ChatGPT turn per gesture.
from .interaction_sessions import (SessionRequest,start as start_session,status as session_status,
                                   cancel as cancel_session,reconcile_partner_reference)
from . import session_journal

@router.get('/sessions/recent')
def recent_control_sessions(limit:int=30):
    if not 1<=limit<=100:
        raise HTTPException(422,'Invalid session history limit')
    return {'ok':True,'items':session_journal.recent(limit),
            'durable':True,'replay_prevented':True}

@router.post('/sessions')
def submit_control_session(data: SessionRequest):
    if data.request_id is not None and (data.request_id.startswith("automation-") or
            re.fullmatch(r"skill-[a-f0-9]{32}",data.request_id)):
        raise HTTPException(403,"Reserved internal Control session identity")
    try:
        # Keep request bindings independent of JSON key order. Only the
        # keyed commitment is durable, not action data or private input text.
        plan=json.dumps(data.model_dump(mode="json",exclude={"request_id"}),sort_keys=True,
                        ensure_ascii=True,separators=(",",":"),allow_nan=False).encode("ascii")
    except (ValueError,TypeError) as exc:
        raise HTTPException(422,"Interaction plan is not valid finite JSON") from exc
    if len(plan)>256*1024:raise HTTPException(413,"Interaction plan exceeds admitted size")
    mac=(hmac.digest(configured_token().encode(),b"Asterion Control session plan v1\x00"+plan,"sha256").hex()
         if data.request_id is not None else None)
    return start_session(data,plan_mac=mac)

@router.get('/sessions/{key}')
def get_control_session(key: str):
    return session_status(key)

@router.post('/sessions/{key}/partner-status/{step_index}')
def observe_retained_partner_operation(key:str,step_index:int):
    return reconcile_partner_reference(key,step_index)


@router.post('/sessions/{key}/cancel')
def stop_control_session(key: str):
    return cancel_session(key)

# Checkpoint messages are stored and sent by the Android head, never by PC AI.
class ContinuationRequest(BaseModel):
    project: str = Field(min_length=3,max_length=70)
    checkpoint_id: str = Field(min_length=3,max_length=100)
    priority_tier: Literal['5*','6*','7*']
    spec_reference: str = Field(min_length=3,max_length=250)
    message: str = Field(min_length=1,max_length=3800)

@router.get('/phone/continuation/status')
def phone_continuation_status():
    return request('/continuation/status').json()

@router.post('/phone/continuation/queue')
def phone_continuation_queue(data:ContinuationRequest):
    return request('/continuation/queue','POST',data.model_dump(),timeout=6.0).json()

@router.post('/phone/continuation/dispatch')
def phone_continuation_dispatch():
    return request('/continuation/dispatch','POST',{},timeout=15.0).json()

_VOICE_TAG=re.compile(r"([a-z]{2,3})(?:-([a-z]{4}))?(?:-([a-z]{2}|[0-9]{3}))?",re.I|re.ASCII)


def canonical_voice_locale(tag: str) -> str:
    """Match Android VoiceReplyPolicy's language, optional script and region."""
    match=_VOICE_TAG.fullmatch(tag)
    if not match or match[1].lower()=="und":
        raise ValueError("Invalid speech language tag")
    language,script,region=match.groups()
    language=language.lower()
    language={"iw":"he","in":"id","ji":"yi"}.get(language,language)
    parts=[language]
    if script:
        parts.append(script.title())
    if region:
        parts.append(region.upper())
    return "-".join(parts)


VoiceLocale=Annotated[str,AfterValidator(canonical_voice_locale)]


class CycleRequest(BaseModel):
    project: str = Field(min_length=3,max_length=70)
    priority_tier: Literal['5*','6*','7*']
    spec_reference: str = Field(min_length=3,max_length=250)
    message: str = Field(min_length=1,max_length=3000)
    cycle_id: str = Field(min_length=3,max_length=66)
    conversation: Literal['same','new'] = 'same'
    voice_locale: VoiceLocale | None = None
    max_cycles: int = Field(default=0,ge=0,le=1000000)

class NewChatVerification(BaseModel):
    verification: str = Field(min_length=8,max_length=512)

class PerformanceMode(BaseModel):
    mode: Literal['automatic','foreground','full','quiet']

@router.get('/phone/performance/status')
def phone_performance_status():
    return request('/performance/status').json()

@router.post('/phone/performance/mode')
def phone_performance_mode(data: PerformanceMode):
    return request('/performance/mode','POST',data.model_dump(),timeout=7).json()

@router.post('/phone/performance/optimize')
def phone_performance_optimize():
    return request('/performance/optimize','POST',{},timeout=7).json()

@router.get('/phone/network/status')
def phone_network_status():
    return request('/network/status').json()

@router.get('/phone/cycles/status')
def phone_cycle_status():
    return request('/cycles/status').json()

@router.post('/phone/cycles/start')
def phone_cycle_start(data: CycleRequest):
    return request('/cycles/start','POST',data.model_dump(exclude_none=True),timeout=6).json()

@router.post('/phone/cycles/pause')
def phone_cycle_pause():
    return request('/cycles/pause','POST',{},timeout=6).json()

@router.post('/phone/cycles/resume')
def phone_cycle_resume():
    return request('/cycles/resume','POST',{},timeout=6).json()

@router.post('/phone/cycles/stop')
def phone_cycle_stop():
    return request('/cycles/stop','POST',{},timeout=6).json()

@router.post('/phone/cycles/confirm-new-chat')
def phone_cycle_confirm_new_chat(data: NewChatVerification):
    return request('/cycles/confirm-new-chat','POST',data.model_dump(),timeout=6).json()

@router.get('/phone/observation/status')
def phone_observation_status():
    return request('/observation/status').json()

@router.get('/phone/observation/events')
def phone_observation_events():
    return request('/observation/events').json()

@router.get('/phone/observation/frame')
def phone_observation_frame():
    return Response(request('/observation/frame').content,media_type='image/jpeg',
                    headers={'Cache-Control':'no-store'})

class VoiceQuestion(BaseModel):
    text: str = Field(min_length=1,max_length=700)
    question_id: str = Field(default='',max_length=100)
    locale: VoiceLocale | None = None

class VoiceCommand(BaseModel):
    locale: VoiceLocale | None = None

class VoiceSay(BaseModel):
    text: str = Field(min_length=1,max_length=700)
    locale: VoiceLocale | None = None

class VoiceAcknowledgment(BaseModel):
    question_id: str = Field(min_length=3,max_length=100)

class VoiceSettings(BaseModel):
    rate: float = Field(ge=0.85,le=1.15)
    pitch: float = Field(ge=0.90,le=1.10)

@router.get('/phone/voice/settings')
def phone_voice_settings():
    return request('/voice/settings').json()

@router.post('/phone/voice/settings')
def phone_voice_configure(data: VoiceSettings):
    return request('/voice/settings','POST',data.model_dump(),timeout=7).json()

@router.post('/phone/voice/enable')
def phone_voice_enable():
    return request('/voice/enable','POST',{},timeout=8).json()

@router.post('/phone/voice/stop')
def phone_voice_stop():
    return request('/voice/stop','POST',{},timeout=7).json()

@router.post('/phone/voice/ack')
def phone_voice_ack(data: VoiceAcknowledgment):
    return request('/voice/ack','POST',data.model_dump(),timeout=7).json()

@router.get('/phone/voice/status')
def phone_voice_status():
    return request('/voice/status').json()

@router.post('/phone/voice/command')
def phone_voice_command(data:VoiceCommand):
    return request('/voice/command','POST',data.model_dump(exclude_none=True),timeout=10.0).json()

@router.post('/phone/voice/say')
def phone_voice_say(data:VoiceSay):
    return request('/voice/say','POST',data.model_dump(exclude_none=True),timeout=10.0).json()

@router.post('/phone/voice/question')
def phone_voice_question(data:VoiceQuestion):
    return request('/voice/question','POST',data.model_dump(exclude_none=True),timeout=10.0).json()

class DirectChatMessage(BaseModel):
    message: str = Field(min_length=1,max_length=3000)

@router.post('/phone/chat/direct')
def phone_chat_direct(data: DirectChatMessage):
    return request('/chat/direct','POST',data.model_dump(),timeout=15.0).json()

# Generic application transport for authorized Asterion projects.
# The Android app must be foreground before dispatching launch intents.
class AppLaunch(BaseModel):
    package: str = Field(min_length=3,max_length=180,pattern=r'^[A-Za-z][A-Za-z0-9_]*(\.[A-Za-z][A-Za-z0-9_]*){1,12}$')

@router.get('/phone/apps')
def phone_apps():
    return request('/apps').json()

@router.post('/phone/apps/launch')
def phone_app_launch(data:AppLaunch):
    return request('/apps/launch','POST',data.model_dump(),timeout=7.0).json()

class CheckpointAcknowledgment(BaseModel):
    checkpoint_id: str = Field(min_length=3,max_length=100,pattern=r'^[A-Za-z0-9_.-]+$')
    response_receipt: str = Field(min_length=8,max_length=512)

@router.post('/phone/continuation/ack')
def phone_continuation_ack(data:CheckpointAcknowledgment):
    return request('/continuation/ack','POST',data.model_dump(),timeout=6.0).json()

@router.post('/phone/continuation/cancel')
def phone_continuation_cancel():
    return request('/continuation/cancel','POST',{},timeout=6.0).json()

@router.get('/phone/bridge/status')
def phone_bridge_status():
    status = request('/github-bridge/status').json()
    # The Android status may contain an old successful handshake. Expose an
    # independent *current* authenticated Windows-to-phone WSS-only receipt.
    # Keep the prior response fields for compatible installed clients.
    status['windows_native_roundtrip'] = probe_native_wss_roundtrip()
    return status

@router.post('/phone/chat/new')
def phone_chat_new():
    """Request a new ChatGPT conversation; this does not prove navigation."""
    return request('/chat/new','POST',{},timeout=12.0).json()

@router.get('/phone/observation/timeline')
def phone_observation_timeline():
    return request('/observation/timeline').json()

@router.get('/phone/observation/frames/{frame_id}')
def phone_observation_get_frame(frame_id: str):
    # phone_bridge validates the entire URL suffix; no path traversal allowed.
    return Response(request('/observation/frame/'+frame_id).content,
                    media_type='image/jpeg',headers={'Cache-Control':'no-store'})
