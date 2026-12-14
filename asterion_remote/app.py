"""Asterion Control: standalone Windows + connected Android REST API and PWA.

Not affiliated with, or dependent on, Desktop Commander.
For devices owned by the operator or explicitly authorized for remote access.
"""
from __future__ import annotations

import io
import hmac
import json
import os
import platform
import re
import shutil
import subprocess
import tempfile
import time
import uuid
from pathlib import Path
from threading import Lock
from typing import Annotated, Literal

from fastapi import Depends, FastAPI, HTTPException, Query, Request, Header
from fastapi.responses import FileResponse, Response
from fastapi.staticfiles import StaticFiles
from pydantic import BaseModel, Field

from .command_contract import PC_COMMAND_MAX_CHARS
from .durable_commands import (DurableJobs, JobConflict, JobCapacity, JobMissing,
                               JobUnavailable, command_fingerprint)
from .bridge_worker_lock import worker_process_lock, WorkerAlreadyRunning
from .restart_guard import RestartGate, RestartAdmission, DRAIN, RELEASE
from .security import configured_token, require_token
from .lan_renewal import Renewal, renew
from .native_routes import router as phone_router
from .nexus_inspection import router as nexus_inspection_router
from .diagnostic_routes import router as diagnostic_router
from .control_v2_routes import router as control_v2_router
from . import workflow_automation
from .control_ai_routes import router as control_ai_router
from .recovery import router as recovery_router
from .browser_crawler import router as browser_crawler_router
from .owner_apk_delivery import router as owner_apk_delivery_router
from .pairing import router as pairing_router, start_discovery, stop_discovery, create_code
from .live_stream import install_stream
from .control_services import ScriptRun, BatchRequest, script_command, script_list, host_health
from .command_intents import script_intent, script_batch_intent, script_fingerprint

ROOT = Path(os.getenv('ASTERION_REMOTE_ROOT', str(Path.home()))).expanduser().resolve()
EXTRA_ROOTS = [Path(x).expanduser().resolve() for x in os.getenv('ASTERION_ALLOWED_ROOTS', '').split(os.pathsep) if x.strip()]
RUNTIME = Path(os.getenv('ASTERION_REMOTE_RUNTIME', str(Path.home() / '.asterion-remote'))).expanduser()
ALLOW_SHELL = os.getenv('ASTERION_ALLOW_SHELL', '0') == '1'
ALLOW_ADB_SHELL = os.getenv('ASTERION_ALLOW_ANDROID_SHELL', '0') == '1'
ADB_EXE = os.getenv('ASTERION_ADB', 'adb')
MAX_READ = 2_000_000
MAX_UPLOAD = int(os.getenv('ASTERION_UPLOAD_LIMIT_BYTES', '0'))  # 0 disables size limit; streamed to disk
COMMAND_LOCK = Lock()
_COMMAND_STORE = None
_API_OWNERSHIP = None
_API_EPOCH = None
_API_DESCRIPTOR = None
RESTART_GATE = RestartGate()
API_STATE = Path(os.getenv('ASTERION_CONTROL_STATE', str(Path.home()/'.asterion-control'))).resolve()
STATIC = Path(__file__).parent / 'static'

app = FastAPI(title='Asterion Control', version='0.8.0', docs_url='/docs', redoc_url=None)
app.add_middleware(RestartAdmission, gate=RESTART_GATE)
app.mount('/static', StaticFiles(directory=STATIC), name='static')
app.include_router(phone_router)
app.include_router(nexus_inspection_router)
app.include_router(diagnostic_router)
app.include_router(control_v2_router)
app.include_router(control_ai_router)
app.include_router(recovery_router)
app.include_router(browser_crawler_router)
app.include_router(owner_apk_delivery_router)
app.include_router(pairing_router)


def _publish_api_descriptor():
    API_STATE.mkdir(parents=True,exist_ok=True)
    target=API_STATE/'command-api-owner.json'
    temp=target.with_name(target.name+'.'+uuid.uuid4().hex+'.incoming')
    try:
        with temp.open('x',encoding='utf-8') as out:
            json.dump(_API_DESCRIPTOR,out,separators=(',',':'),allow_nan=False)
            out.flush()
            os.fsync(out.fileno())
        os.replace(temp,target)
    finally:
        if temp.exists():temp.unlink()


def _publish_restart_lease(lease):
    previous=_API_DESCRIPTOR["restart_lease"]
    _API_DESCRIPTOR["restart_lease"]=lease
    try:_publish_api_descriptor()
    except Exception:
        _API_DESCRIPTOR["restart_lease"]=previous
        raise


def _restart_blockers():
    # Parent producers precede their children. Gate closure prevents new
    # roots; existing background parents are not mistaken for idle children.
    from . import native_transfer_batch, folder_operations, interaction_sessions, native_transfer
    pending=[]
    db=workflow_automation._db()
    try:
        if db.execute("SELECT 1 FROM workflow_automations WHERE state IN ('dispatching','running') LIMIT 1").fetchone():
            pending.append("workflow_occurrence")
    finally:db.close()
    for module, attribute, name in (
            (native_transfer_batch,"_active","transfer_batch"),
            (folder_operations,"_active","folder_operation"),
            (interaction_sessions,"_cancels","interaction_session"),
            (native_transfer,"_cancels","file_transfer")):
        if not module._guard.acquire(blocking=False):
            pending.append(name+"_busy")
            continue
        try:
            if getattr(module,attribute):pending.append(name)
        finally:module._guard.release()
    inventory=_COMMAND_STORE.inventory(limit=1)
    if inventory["reserved_slots"] or inventory["unresolved"]:
        pending.append("unresolved_native_command")
    return pending


def _owner_supervisor(authorization: str | None = Header(default=None)):
    supplied=(authorization or "")
    supplied=supplied[7:] if supplied.startswith("Bearer ") else ""
    if not hmac.compare_digest(supplied.encode(),configured_token().encode()):
        raise HTTPException(401,"Owner-local supervisor authorization required")


class CompactCommandHistory(BaseModel):
    before: float = Field(ge=0,allow_inf_nan=False)
    limit: int = Field(default=20,ge=1,le=200)


@app.post('/api/v1/supervision/compact-command-logs',dependencies=[Depends(_owner_supervisor)])
def compact_command_logs(data: CompactCommandHistory):
    if _COMMAND_STORE is None:raise HTTPException(503,'Native command store unavailable')
    try:return _COMMAND_STORE.compact_logs(data.before,data.limit)
    except (JobUnavailable,OSError) as exc:raise HTTPException(503,'Command archive unavailable') from exc


class RestartRequest(BaseModel):
    epoch: str = Field(pattern=r"^[a-f0-9]{32}$")
    lease: str = Field(pattern=r"^[a-f0-9]{32}$")


@app.post(DRAIN,dependencies=[Depends(_owner_supervisor)])
def drain_for_restart(data: RestartRequest):
    if data.epoch!=_API_EPOCH or _API_DESCRIPTOR is None:
        raise HTTPException(409,"Native process identity changed")
    result=RESTART_GATE.drain(data.lease,_restart_blockers,_publish_restart_lease)
    return {"epoch":_API_EPOCH,"lease":data.lease,"pid":os.getpid(),
            "process_created":_API_DESCRIPTOR["process_created"],**result}


@app.post(RELEASE,dependencies=[Depends(_owner_supervisor)])
def release_restart(data: RestartRequest):
    if data.epoch!=_API_EPOCH or _API_DESCRIPTOR is None:
        raise HTTPException(409,"Native process identity changed")
    try:
        # The supervisor retains this OS lock across verification and kill.
        # Release cannot reopen admission while termination is authorized.
        with worker_process_lock(API_STATE/'command-api-restart.lock'):
            released=RESTART_GATE.release(data.lease,_publish_restart_lease)
    except WorkerAlreadyRunning as exc:
        raise HTTPException(409,"Exact restart termination is in progress") from exc
    return {"released":released,"epoch":_API_EPOCH,"lease":data.lease}


@app.on_event('startup')
def check_config():
    global _API_OWNERSHIP, _COMMAND_STORE, _API_EPOCH, _API_DESCRIPTOR
    configured_token()
    if not ROOT.is_dir():
        raise RuntimeError(f'ASTERION_REMOTE_ROOT not a directory: {ROOT}')
    # Claim the owner-state API lifetime before changing pairing or publishing
    # a process descriptor. A losing launch cannot replace live identity.
    ownership=worker_process_lock(API_STATE/'command-api.lock')
    try:
        ownership.__enter__()
    except WorkerAlreadyRunning as exc:
        raise RuntimeError('Another native command API owns this state') from exc
    try:
        import psutil
        _API_EPOCH=uuid.uuid4().hex
        _API_DESCRIPTOR={"schema":2,"id":_API_EPOCH,"pid":os.getpid(),
                    "process_created":psutil.Process(os.getpid()).create_time(),
                    "runtime":str(RUNTIME.resolve()),"state":str(API_STATE),
                    "admission_started":False,"restart_lease":None}
        with worker_process_lock(API_STATE/'command-api-startup.lock'):
            _publish_api_descriptor()
        _COMMAND_STORE=DurableJobs(RUNTIME)
        # A supervisor holding this same lock may terminate only before
        # admission begins. Never infer startup safety from a missing socket.
        with worker_process_lock(API_STATE/'command-api-startup.lock'):
            _API_DESCRIPTOR["admission_started"]=True
            _publish_api_descriptor()
        if os.getenv('ASTERION_ENABLE_DISCOVERY') == '1':
            create_code()
            start_discovery()
        workflow_automation.start_worker(safe_path, admission=RESTART_GATE)
        _API_OWNERSHIP=ownership
    except BaseException:
        ownership.__exit__(None,None,None)
        raise


def safe_path(value: str) -> Path:
    p = Path(value).expanduser()
    resolved = (p if p.is_absolute() else ROOT / p).resolve()
    if not any(resolved.is_relative_to(root) for root in [ROOT, *EXTRA_ROOTS]):
        raise HTTPException(403, 'Path outside configured roots')
    return resolved


def relative(path: Path) -> str:
    return path.relative_to(ROOT).as_posix() if path.is_relative_to(ROOT) else str(path)


def api_error(e: Exception, feature: str) -> HTTPException:
    return HTTPException(503, f'{feature} unavailable: {type(e).__name__}')


def run_external(args: list[str], timeout: int = 20, raw: bool = False):
    try:
        cp = subprocess.run(args, capture_output=True, timeout=timeout, check=False,
                            creationflags=getattr(subprocess, 'CREATE_NO_WINDOW', 0))
    except (FileNotFoundError, subprocess.TimeoutExpired, PermissionError) as exc:
        raise HTTPException(503, detail=f'Tool unavailable or timed out: {type(exc).__name__}') from exc
    if cp.returncode:
        detail = cp.stderr.decode('utf-8', 'replace')[-1200:] or cp.stdout.decode('utf-8', 'replace')[-1200:]
        raise HTTPException(502, detail=f'Command failed ({cp.returncode}): {detail}')
    return cp.stdout if raw else cp.stdout.decode('utf-8', errors='replace')


@app.get('/')
def home():
    return FileResponse(STATIC / 'index.html', headers={'Cache-Control': 'no-store',
        'X-Content-Type-Options': 'nosniff', 'Content-Security-Policy':
        "default-src 'self'; script-src 'self'; style-src 'self'; connect-src 'self'; img-src 'self' blob: data:; media-src 'self' blob:; object-src 'none'; base-uri 'none'; frame-ancestors 'none'"})


@app.get('/manifest.webmanifest')
def manifest():
    return FileResponse(STATIC / 'manifest.webmanifest', media_type='application/manifest+json')


@app.get('/api/v1/discovery')
def private_discovery(request: Request):
    # Return no credentials, file listings or system paths.
    from .pairing import private_peer
    if not request.client or not private_peer(request.client.host):
        raise HTTPException(403, 'Discovery requires a private LAN or VPN peer')
    return {'service':'asterion-control','version':1,'port':8911,'name':platform.node()}

@app.post('/api/v1/pair/renew-address')
def renew_phone_address(data: Renewal, request: Request):
    return renew(data, request)


@app.get('/api/v1/health', dependencies=[Depends(require_token)])
def health():
    return {'ok': True, 'app': 'Asterion Control', 'version': '0.8.0', 'os': platform.system(),
            'host': platform.node(), 'root': str(ROOT), 'shell': ALLOW_SHELL,
            'android_shell': ALLOW_ADB_SHELL, 'durable_command_contract': 1, 'durable_script_contract': 1,
            'command_api_epoch': _API_EPOCH, 'restart_contract': 2,
            'restart_state': RESTART_GATE.snapshot(),
            'capabilities': ['files', 'commands', 'processes', 'system', 'desktop_screen',
                             'desktop_input', 'android_adb', 'android_screen', 'android_input', 'native_android_agent', 'live_websocket_stream']}


@app.get('/api/v1/system', dependencies=[Depends(require_token)])
def system():
    try:
        import psutil
        p = psutil.virtual_memory()
        drives = []
        for disk in psutil.disk_partitions(all=False):
            try:
                usage = psutil.disk_usage(disk.mountpoint)
                drives.append({'mount': disk.mountpoint, 'total': usage.total, 'free': usage.free})
            except (OSError, PermissionError):
                pass
        return {'host': platform.node(), 'os': platform.platform(), 'cpu_percent': psutil.cpu_percent(interval=None),
                'memory': {'total': p.total, 'available': p.available, 'percent': p.percent},
                'disks': drives, 'uptime': int(time.time() - psutil.boot_time())}
    except ImportError:
        raise HTTPException(503, 'Install psutil for system monitoring')


@app.get('/api/v1/processes', dependencies=[Depends(require_token)])
def processes(limit: int = Query(100, ge=1, le=500)):
    try:
        import psutil
        rows = []
        for proc in psutil.process_iter(['pid', 'name', 'cpu_percent', 'memory_info', 'status']):
            try:
                v = proc.info
                rows.append({'pid': v['pid'], 'name': v['name'], 'cpu': v['cpu_percent'],
                             'memory': v['memory_info'].rss if v['memory_info'] else 0,
                             'status': v['status']})
            except (psutil.NoSuchProcess, psutil.AccessDenied):
                pass
        rows.sort(key=lambda x: x['memory'], reverse=True)
        return {'items': rows[:limit], 'total': len(rows)}
    except ImportError:
        raise HTTPException(503, 'Install psutil for process management')


@app.post('/api/v1/processes/{pid}/terminate', dependencies=[Depends(require_token)])
def terminate_process(pid: int):
    if pid <= 1 or pid == os.getpid():
        raise HTTPException(403, 'Cannot terminate protected server PID')
    try:
        import psutil
        proc = psutil.Process(pid)
        proc.terminate()
        return {'ok': True, 'pid': pid}
    except psutil.NoSuchProcess:
        raise HTTPException(404, 'Process not found')
    except psutil.AccessDenied:
        raise HTTPException(403, 'OS denied process termination')


@app.get('/api/v1/files', dependencies=[Depends(require_token)])
def list_files(path: str = '.'):
    p = safe_path(path)
    if not p.is_dir():
        raise HTTPException(404, 'Directory not found')
    items = []
    try:
        for entry in sorted(p.iterdir(), key=lambda e: (not e.is_dir(), e.name.lower()))[:1000]:
            resolved = entry.resolve()
            if not any(resolved.is_relative_to(root) for root in [ROOT, *EXTRA_ROOTS]):
                continue
            items.append({'name': entry.name, 'path': relative(resolved), 'directory': entry.is_dir(),
                          'size': entry.stat().st_size if entry.is_file() else None})
    except PermissionError:
        raise HTTPException(403, 'Directory access denied')
    return {'path': relative(p), 'items': items}


@app.get('/api/v1/files/read', dependencies=[Depends(require_token)])
def read_file(path: str):
    p = safe_path(path)
    if not p.is_file():
        raise HTTPException(404, 'File not found')
    if p.stat().st_size > MAX_READ:
        raise HTTPException(413, 'Text file exceeds 2 MB')
    try:
        return {'path': relative(p), 'content': p.read_text('utf-8')}
    except (UnicodeError, PermissionError):
        raise HTTPException(422, 'Cannot read file as UTF-8')


@app.get('/api/v1/files/download', dependencies=[Depends(require_token)])
def download_file(path: str):
    p = safe_path(path)
    if not p.is_file():
        raise HTTPException(404, 'File not found')
    return FileResponse(p, filename=p.name, headers={'Cache-Control': 'no-store'})


class FileWrite(BaseModel):
    path: str = Field(min_length=1, max_length=4096)
    content: str = Field(max_length=MAX_READ)
    overwrite: bool = False


@app.put('/api/v1/files/write', dependencies=[Depends(require_token)])
def write_file(data: FileWrite):
    p = safe_path(data.path)
    if not p.parent.is_dir():
        raise HTTPException(404, 'Parent directory missing')
    if p.exists() and (not data.overwrite or not p.is_file()):
        raise HTTPException(409, 'Exists, set overwrite=true for file')
    try:
        p.write_text(data.content, encoding='utf-8') if data.overwrite else _exclusive_write(p, data.content)
    except FileExistsError:
        raise HTTPException(409, 'File already exists')
    return {'ok': True, 'path': relative(p)}


def _exclusive_write(p: Path, content: str):
    with p.open('x', encoding='utf-8') as f:
        f.write(content)


class PathRequest(BaseModel):
    path: str = Field(min_length=1, max_length=4096)


@app.post('/api/v1/files/mkdir', dependencies=[Depends(require_token)])
def make_directory(data: PathRequest):
    p = safe_path(data.path)
    p.mkdir(parents=True, exist_ok=True)
    return {'ok': True, 'path': relative(p)}


class MoveRequest(BaseModel):
    source: str
    destination: str


@app.post('/api/v1/files/move', dependencies=[Depends(require_token)])
def move_file(data: MoveRequest):
    src, dest = safe_path(data.source), safe_path(data.destination)
    if not src.exists():
        raise HTTPException(404, 'Source not found')
    if dest.exists():
        raise HTTPException(409, 'Destination exists')
    if not dest.parent.is_dir():
        raise HTTPException(404, 'Destination parent missing')
    src.rename(dest)
    return {'ok': True, 'path': relative(dest)}


@app.delete('/api/v1/files', dependencies=[Depends(require_token)])
def remove_file(path: str):
    p = safe_path(path)
    if p == ROOT or not p.exists():
        raise HTTPException(403, 'Cannot delete root or missing path')
    if p.is_dir():
        p.rmdir()  # nonempty directories intentionally cannot be deleted recursively
    else:
        p.unlink()
    return {'ok': True}


@app.put('/api/v1/files/upload', dependencies=[Depends(require_token)])
async def upload_file(request: Request, path: str, overwrite: bool = False):
    p = safe_path(path)
    if not p.parent.is_dir():
        raise HTTPException(404, 'Parent directory missing')
    if p.exists() and not overwrite:
        raise HTTPException(409, 'Destination exists')
    size = 0
    tmp = None
    try:
        with tempfile.NamedTemporaryFile(delete=False, dir=p.parent) as f:
            tmp = Path(f.name)
            async for chunk in request.stream():
                size += len(chunk)
                if MAX_UPLOAD and size > MAX_UPLOAD:
                    raise HTTPException(413, 'Configured upload size limit exceeded')
                f.write(chunk)
        if p.exists() and p.is_dir():
            raise HTTPException(409, 'Destination is a directory')
        if not overwrite and p.exists():
            raise HTTPException(409, 'Destination appeared during upload')
        tmp.replace(p)
        return {'ok': True, 'path': relative(p), 'bytes': size}
    finally:
        if tmp and tmp.exists():
            tmp.unlink()


@app.get('/api/v1/files/search', dependencies=[Depends(require_token)])
def search_files(q: str = Query(min_length=1, max_length=120), path: str = '.', limit: int = Query(100, ge=1, le=500)):
    base = safe_path(path)
    if not base.is_dir():
        raise HTTPException(404, 'Directory not found')
    hits = []
    scanned = 0
    for directory, dirs, files in os.walk(base, followlinks=False):
        dirs[:] = [d for d in dirs if any((Path(directory) / d).resolve().is_relative_to(root) for root in [ROOT, *EXTRA_ROOTS])]
        for name in dirs + files:
            scanned += 1
            if q.casefold() in name.casefold():
                entry = (Path(directory) / name).resolve()
                if any(entry.is_relative_to(root) for root in [ROOT, *EXTRA_ROOTS]):
                    hits.append({'path': relative(entry), 'directory': entry.is_dir()})
                    if len(hits) >= limit:
                        break
        if len(hits) >= limit or scanned >= 50000:
            break
    return {'items': hits, 'scanned': scanned, 'truncated': len(hits) >= limit or scanned >= 50000}


class CommandRequest(BaseModel):
    command: str = Field(min_length=1, max_length=PC_COMMAND_MAX_CHARS)
    cwd: str = '.'
    request_id: str | None = Field(default=None, pattern=r'^[a-f0-9]{32}$')


def _command_store():
    global _COMMAND_STORE
    if _COMMAND_STORE is None or _COMMAND_STORE.root != RUNTIME.resolve():
        _COMMAND_STORE=DurableJobs(RUNTIME)
    return _COMMAND_STORE


def _command_call(operation):
    try:
        return operation(_command_store())
    except JobMissing as exc:
        raise HTTPException(404,str(exc)) from exc
    except JobConflict as exc:
        raise HTTPException(409,str(exc)) from exc
    except JobCapacity as exc:
        raise HTTPException(429,str(exc),headers={'Retry-After':'10'}) from exc
    except JobUnavailable as exc:
        raise HTTPException(503,str(exc)) from exc


@app.post('/api/v1/commands', dependencies=[Depends(require_token)])
def launch_command(data: CommandRequest):
    if not ALLOW_SHELL:
        raise HTTPException(403, 'Shell disabled: set ASTERION_ALLOW_SHELL=1')
    cwd=safe_path(data.cwd)
    if not cwd.is_dir():
        raise HTTPException(404, 'Working directory not found')
    return _command_call(lambda store:store.submit(
        {"kind":"shell","command":data.command,"cwd":str(cwd)},
        data.request_id,command_fingerprint(data.command,data.cwd)))


@app.get('/api/v1/commands', dependencies=[Depends(require_token)])
def list_commands(limit: int = Query(200, ge=1, le=1000),
                  before: str | None = Query(None, pattern=r'^[a-f0-9]{32}$')):
    return _command_call(lambda store:store.inventory(limit,before))


@app.get('/api/v1/commands/{jobid}', dependencies=[Depends(require_token)])
def command_status(jobid: str):
    return _command_call(lambda store:store.status(jobid))


@app.post('/api/v1/commands/{jobid}/stop', dependencies=[Depends(require_token)])
def stop_command(jobid: str):
    result=_command_call(lambda store:store.stop(jobid))
    if result.get("ok") is not True:
        raise HTTPException(409,"Stop retained; exact terminal receipt not yet available")
    return result



# Internal-facing operations. These routes are deliberately not presented in
# the normal phone UI. Both endpoints require the same authorized bearer token.
@app.get('/api/v1/internal/scripts', dependencies=[Depends(require_token)])
def internal_scripts():
    return {'items': script_list()}


@app.post('/api/v1/internal/scripts/run', dependencies=[Depends(require_token)])
def run_saved_script(data: ScriptRun):
    if not ALLOW_SHELL:
        raise HTTPException(403, 'Shell disabled: set ASTERION_ALLOW_SHELL=1')
    cwd=safe_path(data.cwd)
    if not cwd.is_dir():
        raise HTTPException(404, 'Working directory not found')
    try:intent=script_intent(data.model_dump(exclude={'request_id'}))
    except ValueError as exc:raise HTTPException(422,str(exc)) from exc
    return _command_call(lambda store:store.submit(
        {"kind":"argv","command":script_command(data.script_id,data.arguments),"cwd":str(cwd)},
        data.request_id,script_fingerprint(intent)))


@app.post('/api/v1/internal/scripts/batch', dependencies=[Depends(require_token)])
def run_saved_scripts(data: BatchRequest):
    if not ALLOW_SHELL:
        raise HTTPException(403, 'Shell disabled: set ASTERION_ALLOW_SHELL=1')
    if any(job.request_id is not None for job in data.jobs):
        raise HTTPException(422,'Child identities are owned by the exact batch')
    try:intent=script_batch_intent({'mode':data.mode,'jobs':[job.model_dump(exclude={'request_id'}) for job in data.jobs]})
    except ValueError as exc:raise HTTPException(422,str(exc)) from exc
    cmds=[]
    for job in data.jobs:
        cwd=safe_path(job.cwd)
        if not cwd.is_dir():
            raise HTTPException(404, 'Working directory not found')
        cmds.append({"kind":"argv","command":script_command(job.script_id,job.arguments),
                     "cwd":str(cwd)})
    return _command_call(lambda store:store.submit_batch(cmds,data.mode,data.request_id,script_fingerprint(intent,True)))


@app.get('/api/v1/internal/scripts/batch/{batch_id}', dependencies=[Depends(require_token)])
def saved_batch_status(batch_id: str):
    return _command_call(lambda store:store.batch_status(batch_id))


@app.post('/api/v1/internal/scripts/batch/{batch_id}/stop', dependencies=[Depends(require_token)])
def saved_batch_stop(batch_id: str):
    return _command_call(lambda store:store.stop_batch(batch_id))


def _launch_argv(argv: list[str], cwd: Path, request_id=None) -> dict:
    return _command_call(lambda store:store.submit(
        {"kind":"argv","command":argv,"cwd":str(cwd)},request_id))


# Real Windows performance actions only touch jobs launched and tracked by Control.
# Arbitrary user processes, system services and foreground games are never killed.
class ManagedJobPriority(BaseModel):
    mode: Literal['favor_foreground','restore']


@app.get('/api/v1/performance/jobs', dependencies=[Depends(require_token)])
def managed_performance_status():
    inventory=_command_call(lambda store:store.inventory())
    rows=[{"id":row["id"],"pid":row["pid"],"running":True,
           "priority_reduced_by_control":row["priority_reduced_by_control"]}
          for row in inventory["items"] if row["phase"]=="running"]
    return {"ok":True,"managed_jobs_running":len(rows),"jobs":rows,
            "adjustment_supported":os.name=="nt",
            "scope":"control_started_jobs_only","unrelated_apps_changed":False}


@app.post('/api/v1/performance/jobs', dependencies=[Depends(require_token)])
def manage_performance_priority(data: ManagedJobPriority):
    if os.name!="nt":
        raise HTTPException(503,"Job priority adjustment is available only on Windows")
    return _command_call(lambda store:store.request_priority(data.mode))


@app.get('/api/v1/device-health', dependencies=[Depends(require_token)])
def device_health():
    from . import operational_evidence
    return {**host_health(),'operational_evidence':operational_evidence.collect(API_STATE,_COMMAND_STORE)}

@app.get('/api/v1/screen', dependencies=[Depends(require_token)])
def screenshot(monitor: Annotated[int, Query(ge=0, le=16)] = 1,
               quality: Annotated[int, Query(ge=25, le=95)] = 75,
               format: Annotated[Literal["jpeg", "png"], Query()] = "jpeg",
               left: Annotated[int | None, Query(ge=0, le=32768)] = None,
               top: Annotated[int | None, Query(ge=0, le=32768)] = None,
               width: Annotated[int | None, Query(ge=1, le=16384)] = None,
               height: Annotated[int | None, Query(ge=1, le=16384)] = None):
    return _capture_desktop(monitor,quality,format,(left,top,width,height))


class _BoundDesktopFrameOverflow(Exception):
    pass


def _encode_bound_desktop_jpeg(image,quality,limit=4_000_000):
    # The existing Android client binds encoded width and height exactly.
    # Limit wire bytes with JPEG quality; don't silently change its geometry.
    class BoundedBytes(io.BytesIO):
        def write(self,data):
            if self.tell()+len(data)>limit:raise _BoundDesktopFrameOverflow()
            return super().write(data)
    for candidate in (quality,40,22,10):
        if candidate>quality:continue
        with BoundedBytes() as output:
            try:image.save(output,format="JPEG",quality=candidate,subsampling=2)
            except _BoundDesktopFrameOverflow:continue
            return output.getvalue()
    raise HTTPException(503,"Frame cannot be encoded within the bound desktop transport budget")


def _capture_desktop(monitor,quality,format,region,expected_binding=None):
    try:
        import mss
        from PIL import Image
        if format not in ("jpeg","png"):
            raise HTTPException(422,'Unsupported screen format')
        left,top,width,height=region
        if any(value is not None for value in region) and not all(type(value) is int for value in region):
            raise HTTPException(422,'Provide all four monitor-relative region bounds')
        with mss.mss() as sct:
            if not 0 <= monitor < len(sct.monitors):
                raise HTTPException(422, 'Monitor does not exist')
            bounds=dict(sct.monitors[monitor])
            if expected_binding is not None:
                actual={"index":monitor,**{key:bounds[key] for key in ("left","top","width","height")}}
                if actual!=expected_binding:
                    raise HTTPException(409,'Selected Windows monitor changed before capture')
            if left is not None:
                if (left<0 or top<0 or width<1 or height<1 or
                        left+width>bounds["width"] or top+height>bounds["height"]):
                    raise HTTPException(422,'Screen region outside selected monitor')
                bounds={"left":bounds["left"]+left,"top":bounds["top"]+top,
                        "width":width,"height":height}
            if bounds["width"]*bounds["height"]>32_000_000:
                raise HTTPException(413,'Select a smaller native screen region')
            shot = sct.grab(bounds)
            im = Image.frombytes('RGB', shot.size, shot.rgb)
            if expected_binding is not None:
                body=_encode_bound_desktop_jpeg(im,quality)
                return Response(body,media_type="image/jpeg",headers={"Cache-Control":"no-store"})
            buffer = io.BytesIO()
            if format=="png":
                im.save(buffer,format="PNG",compress_level=3)
            else:
                im.save(buffer, format='JPEG', quality=quality,subsampling=0 if quality>=90 else 2)
        return Response(buffer.getvalue(), media_type='image/'+format, headers={'Cache-Control': 'no-store'})
    except HTTPException:
        raise
    except Exception as exc:
        raise api_error(exc, 'Desktop screen capture')

@app.get('/api/v1/monitors', dependencies=[Depends(require_token)])
def monitors():
    try:
        import mss
        with mss.mss() as sct:
            return {'items': [{'index': i, 'left': m['left'], 'top': m['top'],
                               'width': m['width'], 'height': m['height']}
                              for i,m in enumerate(sct.monitors)]}
    except Exception as exc:
        raise api_error(exc, 'Monitor enumeration')


class DesktopMonitorBinding(BaseModel):
    index: int = Field(strict=True,ge=0,le=16)
    left: int = Field(strict=True)
    top: int = Field(strict=True)
    width: int = Field(strict=True,ge=1,le=16384)
    height: int = Field(strict=True,ge=1,le=16384)


class DesktopInput(BaseModel):
    action: Literal['click', 'double_click', 'right_click', 'move', 'drag', 'scroll',
                    'type', 'hotkey', 'press', 'mouse_down', 'mouse_up']
    monitor: int = Field(default=1, ge=0, le=16)
    x: int = 0
    y: int = 0
    to_x: int = 0
    to_y: int = 0
    seconds: float = Field(default=0.4, ge=0, le=5)
    amount: int = Field(default=0, ge=-100, le=100)
    text: str = Field(default='', max_length=131072)
    keys: list[str] = Field(default_factory=list, max_length=6)
    expected_monitor: DesktopMonitorBinding | None = None


_DESKTOP_INPUT_LOCK=Lock()


@app.post('/api/v1/input', dependencies=[Depends(require_token)])
def desktop_input(data: DesktopInput):
    return _serialized_desktop_input(data)


def _serialized_desktop_input(data: DesktopInput, preflight=None):
    # All callers share one dispatch lane. A drag and a key sequence must
    # never interleave merely because they arrived on REST and WSS.
    if not _DESKTOP_INPUT_LOCK.acquire(blocking=False):
        raise HTTPException(429,"Another Windows input is in progress; inspect the desktop before retrying")
    try:
        if preflight is not None:preflight()
        return _dispatch_desktop_input(data,preflight)
    finally:_DESKTOP_INPUT_LOCK.release()


def _dispatch_desktop_input(data: DesktopInput, preflight):
    try:
        import pyautogui as pg
        pg.FAILSAFE = True  # mouse upper-left corner aborts
        offset_x=offset_y=0
        pointer_action=data.action in ('click','double_click','right_click','move','drag','mouse_down','mouse_up')
        positioned_scroll=data.expected_monitor is not None and data.action=='scroll'
        if pointer_action or positioned_scroll or data.expected_monitor is not None:
            import mss
            with mss.mss() as sct:
                displays=sct.monitors
                if data.monitor >= len(displays):
                    raise HTTPException(422, 'Monitor does not exist')
                selected=displays[data.monitor]
                offset_x,offset_y=selected['left'],selected['top']
                if data.expected_monitor is not None:
                    observed={'index':data.monitor,**{k:selected[k] for k in ('left','top','width','height')}}
                    if observed!=data.expected_monitor.model_dump():
                        raise HTTPException(409,'Selected Windows monitor changed before input')
                points=[(data.x,data.y)] if pointer_action or positioned_scroll else []
                if data.action=='drag':points.append((data.to_x,data.to_y))
                for px,py in points:
                    if not (0<=px<selected['width'] and 0<=py<selected['height']):
                        raise HTTPException(422, 'Screen coordinate outside selected monitor')
                    absolute=(px+offset_x,py+offset_y)
                    # The virtual desktop's bounding rectangle may include
                    # gaps between staggered or differently sized displays.
                    if data.monitor==0 and not any(
                        m['left']<=absolute[0]<m['left']+m['width'] and
                        m['top']<=absolute[1]<m['top']+m['height'] for m in displays[1:]):
                        raise HTTPException(422, 'Screen coordinate is between physical monitors')
        if preflight is not None:preflight()
        x,y=data.x+offset_x,data.y+offset_y
        to_x,to_y=data.to_x+offset_x,data.to_y+offset_y
        if data.action in ('click', 'double_click', 'right_click', 'move', 'drag', 'mouse_down', 'mouse_up'):
            if data.action == 'click': pg.click(x, y)
            elif data.action == 'double_click': pg.doubleClick(x, y)
            elif data.action == 'right_click': pg.click(x, y, button='right')
            elif data.action == 'move': pg.moveTo(x, y)
            elif data.action == 'drag': pg.moveTo(x, y); pg.dragTo(to_x, to_y, duration=data.seconds)
            elif data.action == 'mouse_down': pg.mouseDown(x, y)
            elif data.action == 'mouse_up': pg.mouseUp(x, y)
        elif data.action == 'scroll':
            if positioned_scroll:pg.moveTo(x,y)
            pg.scroll(data.amount)
        elif data.action == 'type':
            from .windows_text_input import insert_text
            return {'ok': True, **insert_text(data.text)}
        elif data.action in ('press', 'hotkey'):
            keys=[key.lower() for key in data.keys]
            if (not keys or (data.action=='press' and len(keys)!=1) or
                    len(set(keys))!=len(keys) or any(not re.fullmatch(r'[a-z0-9_]+',key) or
                    not pg.isValidKey(key) for key in keys)):
                raise HTTPException(422, 'Windows keyboard action contains invalid or unsupported keys')
            if preflight is not None:preflight()
            if data.action == 'press':pg.press(keys[0])
            else:pg.hotkey(*keys)
        return {'ok': True}
    except HTTPException:
        raise
    except Exception as exc:
        raise api_error(exc, 'Desktop input')


# Android requires a trusted ADB pairing with the user's device; never bypass Android authorization.
SERIAL_RE = re.compile(r'^[A-Za-z0-9][A-Za-z0-9:._-]{0,127}$')


def adb(serial: str | None, *args: str, timeout: int = 20, raw: bool = False):
    cmd = [ADB_EXE]
    if serial:
        if not SERIAL_RE.fullmatch(serial):
            raise HTTPException(422, 'Invalid Android device ID')
        cmd.extend(['-s', serial])
    cmd.extend(args)
    return run_external(cmd, timeout, raw)


@app.get('/api/v1/android/devices', dependencies=[Depends(require_token)])
def android_devices():
    data = adb(None, 'devices', '-l')
    devices = []
    for line in data.splitlines()[1:]:
        parts = line.split()
        if len(parts) >= 2:
            devices.append({'serial': parts[0], 'state': parts[1], 'description': ' '.join(parts[2:])})
    return {'items': devices}


class WifiTarget(BaseModel):
    address: str = Field(min_length=3, max_length=255)


def validate_adb_target(addr: str):
    # ADB accepts private-IP or host:port endpoints; no shell or whitespace.
    if not re.fullmatch(r'[A-Za-z0-9.:-]+', addr) or addr.startswith('-'):
        raise HTTPException(422, 'Invalid wireless ADB address')


@app.post('/api/v1/android/connect', dependencies=[Depends(require_token)])
def connect_android(data: WifiTarget):
    validate_adb_target(data.address)
    return {'output': adb(None, 'connect', data.address, timeout=30)}


class PairTarget(WifiTarget):
    code: str = Field(min_length=6, max_length=12, pattern=r'^[0-9]+$')


@app.post('/api/v1/android/pair', dependencies=[Depends(require_token)])
def pair_android(data: PairTarget):
    validate_adb_target(data.address)
    return {'output': adb(None, 'pair', data.address, data.code, timeout=30)}


@app.get('/api/v1/android/{serial}/info', dependencies=[Depends(require_token)])
def android_info(serial: str):
    model = adb(serial, 'shell', 'getprop', 'ro.product.model').strip()
    version = adb(serial, 'shell', 'getprop', 'ro.build.version.release').strip()
    battery = adb(serial, 'shell', 'dumpsys', 'battery', timeout=15)[-2000:]
    dimensions = adb(serial, 'shell', 'wm', 'size').strip()
    return {'serial': serial, 'model': model, 'android_version': version,
            'size': dimensions, 'battery': battery}


@app.get('/api/v1/android/{serial}/screen', dependencies=[Depends(require_token)])
def android_screen(serial: str):
    png = adb(serial, 'exec-out', 'screencap', '-p', timeout=20, raw=True)
    if not png.startswith(b'\x89PNG\r\n\x1a\n'):
        raise HTTPException(502, 'Device did not return a PNG screenshot')
    return Response(png, media_type='image/png', headers={'Cache-Control': 'no-store'})


class AndroidInput(BaseModel):
    action: Literal['tap', 'swipe', 'key', 'text', 'long_press']
    x: int = Field(default=0, ge=0, le=10000)
    y: int = Field(default=0, ge=0, le=10000)
    to_x: int = Field(default=0, ge=0, le=10000)
    to_y: int = Field(default=0, ge=0, le=10000)
    duration_ms: int = Field(default=400, ge=100, le=10000)
    key: str = Field(default='KEYCODE_BACK', max_length=60)
    text: str = Field(default='', max_length=1000)


@app.post('/api/v1/android/{serial}/input', dependencies=[Depends(require_token)])
def android_input(serial: str, data: AndroidInput):
    if data.action == 'tap':
        args = ['shell', 'input', 'tap', str(data.x), str(data.y)]
    elif data.action == 'long_press':
        args = ['shell', 'input', 'swipe', str(data.x), str(data.y), str(data.x), str(data.y), str(data.duration_ms)]
    elif data.action == 'swipe':
        args = ['shell', 'input', 'swipe', str(data.x), str(data.y), str(data.to_x), str(data.to_y), str(data.duration_ms)]
    elif data.action == 'key':
        if not re.fullmatch(r'(KEYCODE_[A-Z0-9_]+|[0-9]{1,3})', data.key):
            raise HTTPException(422, 'Invalid Android key code')
        args = ['shell', 'input', 'keyevent', data.key]
    else:
        if any(ord(c) < 32 or ord(c) > 126 for c in data.text):
            raise HTTPException(422, 'ADB input text supports ASCII only; use clipboard/IME for Unicode')
        # ADB input text treats %s as spaces. Escape shell metacharacters by passing
        # a single shell-quoted string to the Android shell.
        import shlex
        escaped = data.text.replace('%', '%25').replace(' ', '%s')
        args = ['shell', f'input text {shlex.quote(escaped)}']
    adb(serial, *args)
    return {'ok': True}


@app.get('/api/v1/android/{serial}/packages', dependencies=[Depends(require_token)])
def android_packages(serial: str, q: str = ''):
    output = adb(serial, 'shell', 'pm', 'list', 'packages', timeout=35)
    packages = [line.removeprefix('package:').strip() for line in output.splitlines() if line.startswith('package:')]
    return {'items': [p for p in packages if q.casefold() in p.casefold()][:3000], 'total': len(packages)}


class LaunchApp(BaseModel):
    package: str = Field(pattern=r'^[a-zA-Z][a-zA-Z0-9_.]{2,199}$')


@app.post('/api/v1/android/{serial}/launch', dependencies=[Depends(require_token)])
def launch_android_app(serial: str, data: LaunchApp):
    adb(serial, 'shell', 'monkey', '-p', data.package, '-c', 'android.intent.category.LAUNCHER', '1')
    return {'ok': True}


@app.get('/api/v1/android/{serial}/ui', dependencies=[Depends(require_token)])
def android_ui_hierarchy(serial: str):
    # User has authorized USB debugging, so UIAutomator can inspect the active screen.
    adb(serial, 'shell', 'uiautomator', 'dump', '/sdcard/window.xml', timeout=35)
    xml = adb(serial, 'exec-out', 'cat', '/sdcard/window.xml', timeout=20)
    return Response(xml, media_type='application/xml')


class AndroidShell(BaseModel):
    command: str = Field(min_length=1, max_length=2000)


@app.post('/api/v1/android/{serial}/shell', dependencies=[Depends(require_token)])
def android_shell(serial: str, data: AndroidShell):
    if not ALLOW_ADB_SHELL:
        raise HTTPException(403, 'Android shell disabled: set ASTERION_ALLOW_ANDROID_SHELL=1')
    out = adb(serial, 'shell', data.command, timeout=30)
    return {'output': out[-64000:]}


class AndroidTransfer(BaseModel):
    pc_path: str = Field(min_length=1, max_length=4096)
    android_path: str = Field(min_length=1, max_length=4096)


def check_android_path(p: str):
    if '\x00' in p or '\r' in p or '\n' in p or not p.startswith('/'):
        raise HTTPException(422, 'Android path must be absolute')


@app.post('/api/v1/android/{serial}/push', dependencies=[Depends(require_token)])
def android_push(serial: str, data: AndroidTransfer):
    pc_path = safe_path(data.pc_path)
    if not pc_path.is_file():
        raise HTTPException(404, 'Local file not found')
    check_android_path(data.android_path)
    result = adb(serial, 'push', str(pc_path), data.android_path, timeout=120)
    return {'ok': True, 'output': result[-1200:]}


@app.post('/api/v1/android/{serial}/pull', dependencies=[Depends(require_token)])
def android_pull(serial: str, data: AndroidTransfer):
    pc_path = safe_path(data.pc_path)
    if pc_path.exists():
        raise HTTPException(409, 'Destination already exists')
    if not pc_path.parent.is_dir():
        raise HTTPException(404, 'Parent directory missing')
    check_android_path(data.android_path)
    result = adb(serial, 'pull', data.android_path, str(pc_path), timeout=120)
    return {'ok': True, 'output': result[-1200:]}


class AndroidInstall(BaseModel):
    pc_apk: str


@app.post('/api/v1/android/{serial}/install', dependencies=[Depends(require_token)])
def android_install(serial: str, data: AndroidInstall):
    p = safe_path(data.pc_apk)
    if not p.is_file() or p.suffix.lower() != '.apk':
        raise HTTPException(422, 'A valid .apk inside the root is required')
    result = adb(serial, 'install', '-r', str(p), timeout=120)
    return {'ok': True, 'output': result[-1200:]}


# Authenticated continuous frame transport: one WebSocket handshake, not repeated screenshot requests.
def _desktop_jpeg(monitor: int):
    return screenshot(monitor=monitor,quality=67).body

def _desktop_bound_jpeg(monitor:int,binding:dict):
    return _capture_desktop(monitor,67,"jpeg",(None,None,None,None),expected_binding=binding).body


def _desktop_ws_input(payload: dict):
    return desktop_input(DesktopInput(**payload))

def _desktop_ws_bound_input(payload:dict,preflight):
    return _serialized_desktop_input(DesktopInput(**payload),preflight)


install_stream(app,_desktop_jpeg,_desktop_ws_input,monitors,desktop_capture_bound=_desktop_bound_jpeg,
               desktop_input_bound=_desktop_ws_bound_input)

@app.on_event('shutdown')
def stop_lan_discovery():
    global _API_OWNERSHIP
    try:
        workflow_automation.stop_worker()
        stop_discovery()
    finally:
        if _API_OWNERSHIP is not None:
            _API_OWNERSHIP.__exit__(None,None,None)
            _API_OWNERSHIP=None
