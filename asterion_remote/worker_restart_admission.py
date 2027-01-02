"""Exclusive worker admission fence for one original owner-confirmed force repair.

The old worker must be idle and refuse every new operation before its exact
process may be stopped. Unlike a health or inventory snapshot, this lease holds
across the external fixed-script restart. It is not a restart endpoint.
"""
from __future__ import annotations

from contextlib import contextmanager
import ctypes
from ctypes import wintypes
from dataclasses import dataclass
import json
import os
from pathlib import Path
import secrets
import threading
import time

from fastapi import HTTPException
from starlette.responses import JSONResponse

EXEMPT={("GET","/api/v1/health"),("GET","/api/v1/recovery/status"),
        ("POST","/api/v1/recovery/restart-fence/acquire"),
        ("POST","/api/v1/recovery/restart-fence/commit"),
        ("POST","/api/v1/recovery/restart-fence/release")}


@dataclass(frozen=True)
class ProcessIdentity:
    pid:int
    stamp:str


@dataclass
class _Lease:
    ticket:str
    scope:str
    owner:ProcessIdentity
    token:str
    state:str


class RestartAdmission:
    def __init__(self,liveness=None,worker_identity=None):
        self._lock=threading.RLock()
        self._active={}
        self._lease=None
        self._last_owner_check=0.0
        self._liveness=liveness or owner_liveness
        self._worker_identity=worker_identity or current_worker_identity

    def _refresh(self):
        # A dead finalizer cannot newly stop this worker. Before commit its
        # proven exit can reopen admission. After commit it might already
        # have issued asynchronous termination; never reopen on that
        # uncertainty, timeout or inability to inspect its liveness.
        if self._lease is not None and time.monotonic()-self._last_owner_check>=0.25:
            self._last_owner_check=time.monotonic()
            try:alive=self._liveness(self._lease.owner)
            except Exception:alive=None
            if alive is False and self._lease.state!="committed":self._lease=None

    def enter(self,kind):
        with self._lock:
            self._refresh()
            if self._lease is not None:return False
            self._active[kind]=self._active.get(kind,0)+1
            return True

    def leave(self,kind):
        with self._lock:
            count=self._active.get(kind,0)
            if count<=0:raise RuntimeError("Worker admission accounting mismatch")
            if count==1:self._active.pop(kind)
            else:self._active[kind]=count-1

    @contextmanager
    def activity(self,kind):
        if not self.enter(kind):raise HTTPException(503,"Worker force-recovery admission is closed")
        try:yield
        finally:self.leave(kind)

    def call(self,kind,fn,*args,**kwargs):
        # Acquired INSIDE the OS thread, not merely around its asyncio
        # waiter, so a detached/cancelled waiter cannot hide active effects.
        with self.activity(kind):return fn(*args,**kwargs)

    def _busy(self):
        return [{"component":k,"state":"active","count":v} for k,v in sorted(self._active.items()) if v]

    def _reply(self,lease):
        worker=self._worker_identity()
        return {"ok":True,"state":lease.state,"repair_id":lease.ticket,"lease":lease.token,
                "worker_pid":worker.pid,"worker_started":worker.stamp,
                "admission_closed":True,"replay_allowed":False}

    def _inspect(self,lease,probe,next_state):
        # No gate lock held across storage probes. The exact lease is
        # already installed so no request, stream or background tick can enter.
        try:
            blockers=probe()
            if not isinstance(blockers,list):raise RuntimeError("Invalid idle evidence")
        except Exception:blockers=[{"component":"worker_activity","state":"unknown"}]
        with self._lock:
            self._refresh()
            if self._lease is not lease:
                return {"ok":False,"state":"withdrawn","blockers":[{"component":"finalizer","state":"unknown"}]}
            blockers=blockers+self._busy()
            # Verify liveness again at the actual transition, not just at
            # lookup. Unknown is not proof of an authorized live finalizer.
            try:alive=self._liveness(lease.owner)
            except Exception:alive=None
            if alive is not True:blockers.append({"component":"finalizer","state":"unknown"})
            if blockers:
                self._lease=None
                return {"ok":False,"state":"not_idle","blockers":blockers,"admission_closed":False}
            try:
                lease.state=next_state
                return self._reply(lease)
            except Exception:
                self._lease=None
                return {"ok":False,"state":"not_idle","blockers":[{"component":"worker_identity","state":"unknown"}],"admission_closed":False}

    def acquire(self,ticket,scope,owner,probe):
        with self._lock:
            self._refresh()
            if self._lease is not None:
                lease=self._lease
                if (lease.ticket,lease.scope,lease.owner)==(ticket,scope,owner) and lease.state=="held":
                    return self._reply(lease)
                return {"ok":False,"state":"not_idle","blockers":[{"component":"other_recovery_fence","state":"active"}],"admission_closed":True}
            if self._active:
                return {"ok":False,"state":"not_idle","blockers":self._busy(),"admission_closed":False}
            lease=_Lease(ticket,scope,owner,secrets.token_hex(16),"probing")
            self._lease=lease;self._last_owner_check=0.0
        return self._inspect(lease,probe,"held")

    def commit(self,ticket,scope,owner,token,probe):
        with self._lock:
            self._refresh();lease=self._lease
            if lease is None or (lease.ticket,lease.scope,lease.owner,lease.token)!=(ticket,scope,owner,token) or lease.state!="held":
                return {"ok":False,"state":"withdrawn","blockers":[{"component":"original_fence","state":"unknown"}]}
            lease.state="probing"
        # Recheck durable/external activity immediately before allowing the
        # fixed finalizer to stop this exact process.
        return self._inspect(lease,probe,"committed")

    def status(self,ticket):
        with self._lock:
            self._refresh();lease=self._lease
            if lease is None or lease.ticket!=ticket:return None
            try:alive=self._liveness(lease.owner)
            except Exception:alive=None
            return {"state":lease.state,"admission_closed":True,
                    "finalizer":"alive" if alive is True else "ended" if alive is False else "unknown",
                    "replay_allowed":False}

    def release(self,ticket,scope,owner,token):
        with self._lock:
            self._refresh();lease=self._lease
            if lease is None or (lease.ticket,lease.scope,lease.owner,lease.token)!=(ticket,scope,owner,token):
                return {"ok":False,"state":"withdrawn"}
            # A committed finalizer may be about to stop this process, or
            # may already have issued the stop. No release RPC can reopen it.
            if lease.state!="held":return {"ok":False,"state":lease.state,"admission_closed":True}
            self._lease=None
            return {"ok":True,"state":"released","admission_closed":False}


class WorkerAdmissionMiddleware:
    """Track complete ASGI admissions, including streaming bodies and sockets."""
    def __init__(self,app,gate=None):
        self.app=app;self.gate=gate or admission

    async def __call__(self,scope,receive,send):
        kind=scope["type"]
        if kind not in ("http","websocket") or (kind=="http" and (scope.get("method"),scope.get("path")) in EXEMPT):
            return await self.app(scope,receive,send)
        label="desktop_or_phone_stream" if kind=="websocket" else "worker_http"
        if not self.gate.enter(label):
            if kind=="websocket":
                await send({"type":"websocket.close","code":1013,"reason":"Owner force recovery admission closed"})
                return
            return await JSONResponse({"detail":"Owner force recovery admission closed; no operation submitted"},503)(scope,receive,send)
        try:return await self.app(scope,receive,send)
        finally:self.gate.leave(label)


def process_stamp(pid):
    """Exact Windows creation FILETIME; host fixture uses real process start."""
    import psutil
    if os.name!="nt":
        return str(round(psutil.Process(pid).create_time()*1_000_000))
    kernel=ctypes.WinDLL("kernel32",use_last_error=True)
    open_process=kernel.OpenProcess;open_process.argtypes=[wintypes.DWORD,wintypes.BOOL,wintypes.DWORD];open_process.restype=wintypes.HANDLE
    close=kernel.CloseHandle;close.argtypes=[wintypes.HANDLE];close.restype=wintypes.BOOL
    F=ctypes.POINTER(wintypes.FILETIME)
    times=kernel.GetProcessTimes;times.argtypes=[wintypes.HANDLE,F,F,F,F];times.restype=wintypes.BOOL
    handle=open_process(0x1000,False,pid)
    if not handle:
        # Distinguish absence from an unverified/access-denied observation.
        if not psutil.pid_exists(pid):raise psutil.NoSuchProcess(pid)
        raise OSError("Exact process identity unavailable")
    try:
        created,exited,kernel_time,user=(wintypes.FILETIME() for _ in range(4))
        if not times(handle,ctypes.byref(created),ctypes.byref(exited),ctypes.byref(kernel_time),ctypes.byref(user)):
            raise OSError("Exact process creation time unavailable")
        return str((created.dwHighDateTime<<32)|created.dwLowDateTime)
    finally:close(handle)


def owner_liveness(identity):
    import psutil
    try:
        if os.name!="nt":
            process=psutil.Process(identity.pid)
            if process_stamp(identity.pid)!=identity.stamp:return False
            return process.status()!=psutil.STATUS_ZOMBIE
        # A terminated Windows process may retain its PID until another
        # owner closes a handle. The signalled process handle proves exit
        # even in that case, and the same handle binds creation identity.
        kernel=ctypes.WinDLL("kernel32",use_last_error=True)
        opener=kernel.OpenProcess;opener.argtypes=[wintypes.DWORD,wintypes.BOOL,wintypes.DWORD];opener.restype=wintypes.HANDLE
        close=kernel.CloseHandle;close.argtypes=[wintypes.HANDLE];close.restype=wintypes.BOOL
        wait=kernel.WaitForSingleObject;wait.argtypes=[wintypes.HANDLE,wintypes.DWORD];wait.restype=wintypes.DWORD
        F=ctypes.POINTER(wintypes.FILETIME)
        times=kernel.GetProcessTimes;times.argtypes=[wintypes.HANDLE,F,F,F,F];times.restype=wintypes.BOOL
        handle=opener(0x00100000|0x1000,False,identity.pid)
        if not handle:return False if not psutil.pid_exists(identity.pid) else None
        try:
            created,exited,kernel_time,user=(wintypes.FILETIME() for _ in range(4))
            if not times(handle,ctypes.byref(created),ctypes.byref(exited),ctypes.byref(kernel_time),ctypes.byref(user)):return None
            if str((created.dwHighDateTime<<32)|created.dwLowDateTime)!=identity.stamp:return False
            status=wait(handle,0)
            return False if status==0 else True if status==258 else None
        finally:close(handle)
    except psutil.NoSuchProcess:return False
    except (OSError,psutil.Error):return None


def current_worker_identity():
    return ProcessIdentity(os.getpid(),process_stamp(os.getpid()))


def supervisor_identity(pid,ticket,scope,root):
    """Verify the actual current finalizer process, not a caller PID claim."""
    import psutil
    try:
        before=process_stamp(pid);process=psutil.Process(pid)
        argv=process.cmdline()
        if process.name().casefold()!="powershell.exe" or not argv:raise ValueError()
        def option(name):
            indexes=[i for i,value in enumerate(argv) if value.casefold()==name.casefold()]
            if len(indexes)!=1 or indexes[0]+1>=len(argv):raise ValueError()
            return argv[indexes[0]+1]
        path=Path(option("-File").strip('"')).resolve(strict=True)
        expected=(Path(root)/"scripts/control_finalize_restart.ps1").resolve(strict=True)
        if path!=expected or option("-RepairId")!=ticket or option("-ExpectedScope")!=scope or process_stamp(pid)!=before:
            raise ValueError()
        identity=ProcessIdentity(pid,before)
        if owner_liveness(identity) is not True:raise ValueError()
        return identity
    except (OSError,psutil.Error,ValueError,TypeError) as exc:
        raise HTTPException(403,"Current exact original force-repair finalizer not verified") from exc


@contextmanager
def _observed_lock(lock):
    if not lock.acquire(timeout=.15):raise OSError("Activity registry unavailable")
    try:yield
    finally:lock.release()


def activity_probe():
    """Observe all actual local worker admissions and independent receipts.

    Durable unresolved effects remain blockers; no inference from a bounded
    recent-history page, process names alone or a completed HTTP request.
    """
    from . import app,native_transfer,native_transfer_batch,folder_operations,interaction_sessions
    from . import durable_commands,session_journal,skill_studio,windows_security_scan
    blockers=[]
    def record(name,fn):
        try:
            count=fn()
            if type(count) is not int or count<0:raise ValueError()
            if count:blockers.append({"component":name,"state":"active_or_unconfirmed","count":count})
        except Exception:blockers.append({"component":name,"state":"unknown"})

    def registry(module,*fields):
        with _observed_lock(module._guard):
            return max((len(getattr(module,field)) for field in fields),default=0)

    record("native_transfers",lambda:registry(native_transfer,"_cancels","_active_sources"))
    record("native_batches",lambda:registry(native_transfer_batch,"_active","_reconciling"))
    record("folder_operations",lambda:registry(folder_operations,"_active","_recovering"))
    record("native_sessions",lambda:registry(interaction_sessions,"_cancels"))

    def legacy():
        with _observed_lock(app.COMMAND_LOCK):
            return sum(row["proc"].poll() is None for row in app.COMMANDS.values())
    record("legacy_managed_commands",legacy)
    def desktop_input():
        if not app._DESKTOP_INPUT_LOCK.acquire(blocking=False):return 1
        app._DESKTOP_INPUT_LOCK.release();return 0
    record("desktop_input",desktop_input)

    def commands(store):
        with store.transaction(False) as db:
            return sum(db.execute(f"SELECT count(*) FROM {table} WHERE phase IS NULL OR phase NOT IN ('finished','failed','cancelled')").fetchone()[0]
                       for table in ("jobs","batches"))
    record("durable_managed_commands",lambda:commands(durable_commands.DurableJobs(app.RUNTIME)))
    record("durable_security_scans",lambda:commands(windows_security_scan.store_for(app.RUNTIME)))

    def require_retained_database(path):
        # A missing primary with existing transaction evidence is not an
        # empty history. Refuse idle proof before sqlite can create a store.
        if not path.exists() and any(Path(str(path)+suffix).exists() for suffix in ("-wal","-shm","-journal")):
            raise OSError("Original receipt database unavailable")

    def session_receipts():
        with _observed_lock(session_journal._GUARD):
            require_retained_database(session_journal._db_path())
            db=session_journal._connection()
            try:
                tables={r[0] for r in db.execute("SELECT name FROM sqlite_master WHERE type='table'")}
                count=db.execute("SELECT count(*) FROM sessions WHERE state IS NULL OR state NOT IN ('completed','cancelled','failed','timed_out')").fetchone()[0]
                count+=db.execute("SELECT count(*) FROM session_partner_operations WHERE state IS NULL OR state NOT IN ('completed','failed','rejected','cancelled','not_dispatched')").fetchone()[0]
                for table in ("transfer_receipts","transfer_batches","folder_operations"):
                    if table not in tables:continue
                    for (raw,) in db.execute(f"SELECT receipt FROM {table}"):
                        item=json.loads(raw)
                        if not isinstance(item,dict) or not isinstance(item.get("state"),str):raise ValueError()
                        if (item["state"] not in ("completed","failed","cancelled")
                                or item.get("publication_pending") is True or item.get("publication_intent") is not None
                                or item.get("cancellation_requested") is True):count+=1;continue
                        if table=="transfer_batches":
                            children=item.get("children")
                            if not isinstance(children,list) or not children:raise ValueError()
                            if any(not isinstance(child,dict) or child.get("state") not in
                                   ("completed","failed","cancelled","not_submitted") for child in children):count+=1
                return count
            finally:db.close()
    record("durable_native_and_folder_receipts",session_receipts)

    def skills_and_automation():
        with _observed_lock(skill_studio._LOCK):
            skill_root=Path(os.getenv("ASTERION_SKILL_STUDIO_ROOT",str(
                Path(os.getenv("LOCALAPPDATA",str(Path.home())))/"AsterionControl"/"skill-studio")))
            require_retained_database(skill_root/"skills.sqlite3")
            db=skill_studio._db()
            try:
                tables={r[0] for r in db.execute("SELECT name FROM sqlite_master WHERE type='table'")}
                count=0
                for row in db.execute("SELECT * FROM skill_runs"):
                    receipt=skill_studio._bound_session_receipt(row)
                    if receipt is None or receipt.get("state") not in ("completed","failed","cancelled","timed_out"):count+=1
                if "workflow_automations" in tables:
                    count+=db.execute("""SELECT count(*) FROM workflow_automations WHERE state IS NULL OR state NOT IN
                        ('waiting','paused','completed','failed','cancelled','timed_out','expired','revoked')""").fetchone()[0]
                if "service_skill_runs" in tables:
                    for row in db.execute("SELECT * FROM service_skill_runs"):
                        receipt=json.loads(row["receipt"])
                        if (not isinstance(receipt,dict) or row["state"]!=receipt.get("state") or
                                row["claim_token"] or receipt.get("activeStep") is not None
                                or row["state"] not in ("observed","stopped","running")
                                or row["state"]=="running" and receipt.get("resumeState")!="completed-step-boundary"):count+=1
                return count
            finally:db.close()
    record("durable_skills_automation_and_lab",skills_and_automation)
    return blockers


admission=RestartAdmission()
