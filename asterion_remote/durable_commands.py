"""Independent, durable completion recorders for the existing command API.

An admitted identity is never re-executed after an uncertain launch. State is
owner-local; only sanitized lifecycle receipts and the existing output tail
leave this store. SQLite transactions reserve actual slots across processes.
"""
from __future__ import annotations

import gzip
import hashlib
import json
import os
import re
import signal
import sqlite3
import subprocess
import sys
import threading
import time
import uuid
from contextlib import contextmanager, ExitStack
from pathlib import Path

from .bridge_worker_lock import worker_process_lock, WorkerAlreadyRunning

ID = re.compile(r"[a-f0-9]{32}")
TERMINAL = ("finished", "failed", "cancelled")
CLAIM_GRACE = 30.0
CAPACITY = 4


class JobConflict(RuntimeError):
    pass


class JobCapacity(RuntimeError):
    pass


class JobMissing(RuntimeError):
    pass


class JobUnavailable(RuntimeError):
    pass


def canonical(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True,
                      separators=(",", ":"), allow_nan=False)


def fingerprint(value):
    return hashlib.sha256(canonical(value).encode("utf-8")).hexdigest()


def _source_pin_from_open(path,stream):
    """Fingerprint one resolved regular file through the actual open handle."""
    path=Path(path)
    if path.resolve(strict=True)!=path or not path.is_file():
        raise ValueError("Saved script path changed")
    before=os.fstat(stream.fileno())
    digest=hashlib.sha256()
    for block in iter(lambda:stream.read(1024*1024),b""):digest.update(block)
    after=os.fstat(stream.fileno())
    latest=path.stat()
    identity=lambda value:(value.st_dev,value.st_ino,value.st_size,value.st_mtime_ns)
    if path.resolve(strict=True)!=path or identity(before)!=identity(after) or identity(after)!=identity(latest):
        raise ValueError("Saved script changed while reading")
    return {"path":str(path),"sha256":digest.hexdigest(),"size":before.st_size}


def script_source_pin(path):
    """Fingerprint one resolved saved-script revision, not its surrounding directory."""
    path=Path(path)
    if path.resolve(strict=True)!=path or not path.is_file():
        raise ValueError("Saved script path changed")
    with path.open("rb") as stream:
        return _source_pin_from_open(path,stream)


@contextmanager
def _windows_script_read(path):
    """Keep write/delete sharing denied while the exact interpreter reads it.

    CreateFileW's FILE_SHARE_READ mode allows ordinary interpreter reads but
    fails if an existing writer/delete handle is incompatible. The sharing
    contract remains active until this non-inheritable owner handle closes.
    See Microsoft's CreateFileW sharing-mode documentation.
    """
    import ctypes
    import msvcrt
    from ctypes import wintypes as w
    api=ctypes.WinDLL("kernel32",use_last_error=True)
    create=api.CreateFileW
    create.argtypes=[w.LPCWSTR,w.DWORD,w.DWORD,ctypes.c_void_p,w.DWORD,w.DWORD,w.HANDLE]
    create.restype=w.HANDLE
    close=api.CloseHandle
    close.argtypes=[w.HANDLE];close.restype=w.BOOL
    handle=create(str(path),0x80000000,1,None,3,0x80,None)
    if handle is None or handle==ctypes.c_void_p(-1).value:
        raise ctypes.WinError(ctypes.get_last_error())
    try:
        # The resulting descriptor owns the original Win32 handle.
        fd=msvcrt.open_osfhandle(int(handle),os.O_RDONLY|os.O_BINARY|getattr(os,"O_NOINHERIT",0))
    except BaseException:
        close(handle);raise
    try:
        stream=os.fdopen(fd,"rb")
    except BaseException:
        os.close(fd);raise
    with stream:
        yield stream


@contextmanager
def script_execution_guard(pin):
    """Verify and hold the exact saved-script handle for execution.

    Non-Windows verification remains a checked read, not a mandatory lock
    against other writers. On Windows, use the sharing contract throughout
    interpreter lifetime; do not stage a different filename or alter cwd.
    """
    path=Path(pin["path"])
    if path.resolve(strict=True)!=path:
        raise ValueError("Saved script path changed")
    opener=_windows_script_read(path) if os.name=="nt" else path.open("rb")
    with opener as stream:
        if _source_pin_from_open(path,stream)!=pin:
            raise ValueError("Saved script source changed")
        yield


def command_fingerprint(command, cwd):
    return fingerprint({"kind": "shell", "command": command, "cwd": cwd})


def execution_host_executable():
    # Windows venv python.exe may be a redirector with a different child PID.
    # Gate and Job Object ownership must refer to the actual interpreter.
    if os.name!="nt":return sys.executable
    executable=Path(getattr(sys,"_base_executable",None) or sys.executable)
    if not executable.is_file():raise JobUnavailable("Exact Python execution host unavailable")
    return str(executable)


def identity(value=None):
    if value is None:
        return uuid.uuid4().hex
    if not isinstance(value, str) or not ID.fullmatch(value):
        raise JobConflict("Invalid exact job identity")
    return value


class DurableJobs:
    def __init__(self, runtime):
        self.root = Path(runtime).resolve()
        self.root.mkdir(parents=True, exist_ok=True)
        self.logs = self.root / "processes"
        self.logs.mkdir(exist_ok=True)
        self.locks = self.root / "command-locks"
        self.locks.mkdir(exist_ok=True)
        self.database = self.root / "commands-v1.sqlite3"
        if not self.database.exists() and (any(self.locks.glob("*.lock")) or any(
                Path(str(self.database)+suffix).exists() for suffix in ("-wal","-shm","-journal"))):
            raise JobUnavailable("Command ledger missing with retained ownership evidence")
        with self.transaction() as db:
            version = db.execute("PRAGMA user_version").fetchone()[0]
            tables = db.execute("SELECT name FROM sqlite_master WHERE type='table'").fetchall()
            if version == 0 and not tables:
                db.execute("""CREATE TABLE jobs(
                    id TEXT PRIMARY KEY,digest TEXT NOT NULL,spec TEXT NOT NULL,
                    phase TEXT NOT NULL,created REAL NOT NULL,updated REAL NOT NULL,
                    stop INTEGER NOT NULL DEFAULT 0,pid INTEGER,process_created REAL,
                    recorder_pid INTEGER,exit_code INTEGER,error TEXT,batch_id TEXT,ordinal INTEGER,
                    priority_request TEXT,priority_saved INTEGER,priority_result TEXT)""")
                db.execute("CREATE INDEX job_history ON jobs(created DESC,id DESC)")
                db.execute("CREATE INDEX job_active ON jobs(phase,batch_id)")
                db.execute("CREATE INDEX batch_children ON jobs(batch_id,ordinal)")
                db.execute("""CREATE TABLE batches(
                    id TEXT PRIMARY KEY,digest TEXT NOT NULL,mode TEXT NOT NULL,
                    phase TEXT NOT NULL,created REAL NOT NULL,updated REAL NOT NULL,
                    stop INTEGER NOT NULL DEFAULT 0)""")
                db.execute("PRAGMA user_version=1")
                version=1
            if version == 1:
                db.execute("ALTER TABLE jobs ADD COLUMN execution_contract INTEGER NOT NULL DEFAULT 1")
                db.execute("PRAGMA user_version=2")
                version=2
            if version != 2:
                raise JobUnavailable("Unsupported durable command ledger version")
            db.execute("SELECT id,digest,spec,phase,stop,pid,process_created,recorder_pid,exit_code,error,batch_id,ordinal,priority_request,priority_saved,priority_result,execution_contract FROM jobs LIMIT 0")
            db.execute("SELECT id,digest,mode,phase,stop FROM batches LIMIT 0")

    @contextmanager
    def transaction(self, write=True):
        db = None
        try:
            db = sqlite3.connect(str(self.database), timeout=5, isolation_level=None)
            db.row_factory = sqlite3.Row
            db.execute("PRAGMA synchronous=FULL")
            db.execute("BEGIN IMMEDIATE" if write else "BEGIN")
            yield db
            db.commit()
        except sqlite3.Error as exc:
            if db is not None:
                db.rollback()
            raise JobUnavailable("Durable command ledger unavailable") from exc
        except BaseException:
            if db is not None:
                db.rollback()
            raise
        finally:
            if db is not None:
                db.close()

    def lock(self, key):
        return worker_process_lock(self.locks / (identity(key)+".lock"))

    def row(self, db, key, batch=False):
        table = "batches" if batch else "jobs"
        row = db.execute("SELECT * FROM "+table+" WHERE id=?", (identity(key),)).fetchone()
        if row is None:
            raise JobMissing("Unknown batch" if batch else "Unknown job")
        return row

    def slots(self, db):
        singles = db.execute("""SELECT count(*) FROM jobs j WHERE
            phase IN ('claimed','recording','running','outcome_unknown')
            AND (batch_id IS NULL OR NOT EXISTS(
                SELECT 1 FROM batches b WHERE b.id=j.batch_id AND b.mode='sequential'))""").fetchone()[0]
        sequences = db.execute("""SELECT count(*) FROM batches WHERE mode='sequential'
            AND phase IN ('claimed','running','outcome_unknown')""").fetchone()[0]
        return singles+sequences

    def insert(self, db, key, digest, spec, phase, batch=None, ordinal=None):
        now = time.time()
        db.execute("""INSERT INTO jobs(id,digest,spec,phase,created,updated,batch_id,ordinal,execution_contract)
            VALUES(?,?,?,?,?,?,?,?,2)""", (key,digest,canonical(spec),phase,now,now,batch,ordinal))

    def submit(self, spec, request_id=None, digest=None):
        key = identity(request_id)
        digest = digest or fingerprint(spec)
        with self.transaction() as db:
            old = db.execute("SELECT * FROM jobs WHERE id=?", (key,)).fetchone()
            if old:
                if old["digest"] != digest or old["spec"] != canonical(spec) or old["batch_id"]:
                    raise JobConflict("Job identity belongs to a different request")
                new = False
            else:
                if db.execute("SELECT 1 FROM batches WHERE id=?", (key,)).fetchone():
                    raise JobConflict("Job identity belongs to a batch")
                if self.slots(db) >= CAPACITY:
                    raise JobCapacity("Managed command capacity occupied")
                self.insert(db,key,digest,spec,"claimed")
                new = True
        if new:
            self.spawn("job",key)
        return self.status(key)

    def submit_batch(self, specs, mode, request_id=None, digest=None):
        if mode not in ("parallel","sequential") or not specs:
            raise JobConflict("Invalid batch")
        key = identity(request_id)
        digest = digest or fingerprint({"mode":mode,"jobs":specs})
        with self.transaction() as db:
            old = db.execute("SELECT * FROM batches WHERE id=?", (key,)).fetchone()
            if old:
                retained=db.execute("SELECT spec FROM jobs WHERE batch_id=? ORDER BY ordinal",(key,)).fetchall()
                if old["digest"] != digest or old["mode"]!=mode or [x["spec"] for x in retained]!=[canonical(spec) for spec in specs]:
                    raise JobConflict("Batch identity belongs to a different request or resolved spec")
                new = False
            else:
                if db.execute("SELECT 1 FROM jobs WHERE id=?", (key,)).fetchone():
                    raise JobConflict("Batch identity belongs to a job")
                if self.slots(db)+(len(specs) if mode=="parallel" else 1)>CAPACITY:
                    raise JobCapacity("Batch needs more managed command slots")
                now = time.time()
                db.execute("INSERT INTO batches(id,digest,mode,phase,created,updated) VALUES(?,?,?,?,?,?)",
                           (key,digest,mode,"claimed",now,now))
                for i,spec in enumerate(specs):
                    child=fingerprint({"batch":key,"ordinal":i})[:32]
                    self.insert(db,child,fingerprint(spec),spec,
                                "claimed" if mode=="parallel" else "waiting",key,i)
                new=True
        if new:
            self.spawn("batch",key)
        return self.batch_status(key)

    def spawn(self, kind, key):
        flags = ((getattr(subprocess,"DETACHED_PROCESS",0) |
                  getattr(subprocess,"CREATE_NEW_PROCESS_GROUP",0)) if os.name=="nt" else 0)
        try:
            recorder=subprocess.Popen([sys.executable,"-m","asterion_remote.durable_commands",
                              str(self.root),kind,key],cwd=str(Path(__file__).resolve().parent.parent),
                             stdin=subprocess.DEVNULL,stdout=subprocess.DEVNULL,
                             stderr=subprocess.DEVNULL,close_fds=True,
                             start_new_session=os.name!="nt",creationflags=flags)
            # Keep the local Popen object until exit without tying the
            # independent recorder's lifetime to the API process.
            threading.Thread(target=recorder.wait,name="command-recorder-reaper",daemon=True).start()
        except (OSError,ValueError):
            with self.transaction() as db:
                if kind=="job":
                    db.execute("""UPDATE jobs SET phase='failed',error='Recorder launch failed',updated=?
                        WHERE id=? AND phase='claimed'""",(time.time(),key))
                else:
                    db.execute("UPDATE batches SET phase='failed',updated=? WHERE id=? AND phase='claimed'",
                               (time.time(),key))
                    db.execute("""UPDATE jobs SET phase='failed',error='Batch recorder launch failed',updated=?
                        WHERE batch_id=? AND phase IN ('claimed','waiting')""",(time.time(),key))

    def reconcile(self,key,batch=False):
        table="batches" if batch else "jobs"
        with self.transaction(False) as db:
            row=self.row(db,key,batch)
            if row["phase"] not in ("claimed","recording","running"):
                return
            if row["phase"]=="claimed" and time.time()-row["updated"]<CLAIM_GRACE:
                return
            observed=row["phase"],row["updated"]
        try:
            with self.lock(key):
                with self.transaction() as db:
                    current=self.row(db,key,batch)
                    if (current["phase"],current["updated"])!=observed:
                        return
                    phase="outcome_unknown"
                    reason="Recorder ownership lost; no replay"
                    code=None
                    if not batch and current["execution_contract"]==2:
                        if current["phase"] in ("claimed","recording"):
                            phase="cancelled" if current["stop"] else "failed"
                            reason="Recorder lost before execution admission"
                        elif current["phase"]=="running":
                            receipt=self.execution_result(key,current)
                            if receipt is not None and self.execution_host_exited(current):
                                code=receipt["exit_code"]
                                rejected=not receipt["executed"] and receipt.get("reason")=="script_source_changed"
                                phase=("failed" if rejected else "cancelled" if current["stop"] or not receipt["executed"]
                                       else "finished")
                                reason="Saved script revision could not be verified and held for execution" if rejected else "Recovered exact execution-host receipt"
                    if batch:
                        changed=db.execute("UPDATE batches SET phase=?,updated=? WHERE id=? AND phase=? AND updated=?",
                            (phase,time.time(),key,*observed)).rowcount
                    else:
                        changed=db.execute("UPDATE jobs SET phase=?,updated=?,error=?,exit_code=? WHERE id=? AND phase=? AND updated=?",
                            (phase,time.time(),reason,code,key,*observed)).rowcount
                    if batch and changed:
                        db.execute("""UPDATE jobs SET phase='cancelled',stop=1,
                            error='Batch coordinator lost before dispatch',updated=?
                            WHERE batch_id=? AND phase='waiting'""",(time.time(),key))
        except WorkerAlreadyRunning:
            pass

    def public(self,row,output=False):
        phase=row["phase"]
        status=("running" if phase in ("claimed","recording","running","waiting")
                else "finished" if phase in ("finished","cancelled") and type(row["exit_code"]) is int
                else phase)
        result={"id":row["id"],"pid":row["pid"],"status":status,"phase":phase,
                "request_fingerprint":row["digest"],"exit_code":row["exit_code"],
                "stop_requested":bool(row["stop"]),"started":row["created"],"updated":row["updated"],
                "error":row["error"],"durable_contract":1,
                "priority_reduced_by_control":row["priority_saved"] is not None,
                "priority_result":row["priority_result"]}
        if output:
            try:
                with (self.logs/(row["id"]+".log")).open("rb") as stream:
                    stream.seek(max(0,os.fstat(stream.fileno()).st_size-64000))
                    result["output"]=stream.read(64000).decode("utf-8","replace")
            except FileNotFoundError:
                try:
                    result["output"]=(self.logs/(row["id"]+".tail")).read_bytes().decode("utf-8","replace")
                    result["log_archived"]=True
                except FileNotFoundError:
                    result["output"]=""
                except OSError:
                    result["output"]=""
                    result["output_unavailable"]=True
            except OSError:
                result["output"]=""
                result["output_unavailable"]=True
        return result

    def status(self,key):
        self.reconcile(key)
        with self.transaction(False) as db:
            return self.public(self.row(db,key),True)

    def inventory(self,limit=200,before=None):
        with self.transaction(False) as db:
            ids=[r[0] for r in db.execute("SELECT id FROM jobs WHERE phase IN ('claimed','recording','running')")]
            batches=[r[0] for r in db.execute("SELECT id FROM batches WHERE phase IN ('claimed','running')")]
        for key in ids:
            self.reconcile(key)
        for key in batches:
            self.reconcile(key,True)
        with self.transaction(False) as db:
            active=db.execute("""SELECT * FROM jobs WHERE phase NOT IN ('finished','failed','cancelled')
                ORDER BY created DESC,id DESC""").fetchall()
            sql="SELECT * FROM jobs WHERE phase IN ('finished','failed','cancelled')"
            args=[]
            if before:
                cursor=self.row(db,before)
                sql+=" AND (created<? OR (created=? AND id<?))"
                args=[cursor["created"],cursor["created"],before]
            history=db.execute(sql+" ORDER BY created DESC,id DESC LIMIT ?",(*args,limit+1)).fetchall()
            return {"items":[self.public(x) for x in active+history[:limit]],
                    "next_before":history[limit-1]["id"] if len(history)>limit else None,
                    "reserved_slots":self.slots(db),"unresolved":len(active),"durable_contract":1}

    def stop(self,key,timeout=8):
        with self.transaction() as db:
            row=self.row(db,key)
            if row["phase"] not in TERMINAL:
                db.execute("UPDATE jobs SET stop=1,updated=? WHERE id=?",(time.time(),key))
        deadline=time.monotonic()+timeout
        while True:
            result=self.status(key)
            if result["phase"] in TERMINAL:
                return {"ok":True,**result}
            if result["phase"]=="outcome_unknown" or time.monotonic()>=deadline:
                return {"ok":False,**result}
            time.sleep(.1)

    def batch_status(self,key):
        self.reconcile(key,True)
        with self.transaction(False) as db:
            batch=self.row(db,key,True)
            rows=db.execute("SELECT * FROM jobs WHERE batch_id=? ORDER BY ordinal",(key,)).fetchall()
        for row in rows:
            self.reconcile(row["id"])
        with self.transaction(False) as db:
            rows=db.execute("SELECT * FROM jobs WHERE batch_id=? ORDER BY ordinal",(key,)).fetchall()
            batch=self.row(db,key,True)
            return {"id":key,"kind":"command_batch","mode":batch["mode"],"phase":batch["phase"],
                    "request_fingerprint":batch["digest"],
                    "stop_requested":bool(batch["stop"]),"jobs":[self.public(x) for x in rows],
                    "durable_contract":1}

    def stop_batch(self,key):
        with self.transaction() as db:
            batch=self.row(db,key,True)
            if batch["phase"] not in TERMINAL:
                db.execute("UPDATE batches SET stop=1,updated=? WHERE id=?",(time.time(),key))
                db.execute("""UPDATE jobs SET stop=1,updated=? WHERE batch_id=?
                    AND phase NOT IN ('finished','failed','cancelled')""",(time.time(),key))
        return self.batch_status(key)

    def request_priority(self,mode):
        with self.transaction() as db:
            ids=[r[0] for r in db.execute("SELECT id FROM jobs WHERE phase='running'")]
            db.execute("""UPDATE jobs SET priority_request=?,priority_result=NULL
                WHERE phase='running'""",(mode,))
        deadline=time.monotonic()+2
        while time.monotonic()<deadline:
            with self.transaction(False) as db:
                rows=[self.row(db,key) for key in ids]
            if all(row["priority_request"] is None or row["phase"]!="running" for row in rows):
                break
            time.sleep(.1)
        with self.transaction(False) as db:
            rows=[self.row(db,key) for key in ids]
            applied=[{"id":r["id"],"pid":r["pid"],"action":r["priority_result"]} for r in rows
                     if r["priority_result"] in ("lowered","restored")]
            skipped=[{"id":r["id"],"reason":r["priority_result"] or "not_confirmed"} for r in rows
                     if r["priority_result"] not in ("lowered","restored")]
        return {"ok":True,"mode":mode,"applied":applied,"skipped":skipped,
                "scope":"control_started_jobs_only","unrelated_apps_changed":False}

    def finish(self,key,phase,code=None,error=None):
        with self.transaction() as db:
            row=self.row(db,key)
            if row["phase"] in TERMINAL+("outcome_unknown",):
                return
            if row["stop"] and phase=="finished":
                phase="cancelled"
            db.execute("UPDATE jobs SET phase=?,exit_code=?,error=?,updated=? WHERE id=?",
                       (phase,code,error,time.time(),key))

    def record_job(self,key):
        try:
            with self.lock(key):
                self.record_owned(key)
        except WorkerAlreadyRunning:
            return

    def record_owned(self,key):
        with self.transaction() as db:
            row=self.row(db,key)
            if row["phase"]!="claimed":
                return
            if row["execution_contract"]!=2:
                db.execute("UPDATE jobs SET phase='outcome_unknown',error='Legacy claim requires review',updated=? WHERE id=?", (time.time(),key))
                return
            if row["stop"]:
                db.execute("UPDATE jobs SET phase='cancelled',updated=? WHERE id=?",(time.time(),key))
                return
            spec=json.loads(row["spec"])
            db.execute("UPDATE jobs SET phase='recording',recorder_pid=?,updated=? WHERE id=?",
                       (os.getpid(),time.time(),key))
        proc=None
        win=None
        admission_failed=False
        try:
            with (self.logs/(key+".log")).open("xb") as log:
                # A child created before the running checkpoint cannot
                # execute: both platforms require one-use pipe admission.
                if os.name=="nt":
                    win=WindowsJob()
                proc=subprocess.Popen([execution_host_executable(),"-m","asterion_remote.durable_commands",
                    str(self.root),"execute",key],cwd=str(Path(__file__).resolve().parent.parent),
                    stdin=subprocess.PIPE,stdout=log,stderr=subprocess.STDOUT,
                    start_new_session=os.name!="nt",
                    creationflags=getattr(subprocess,"CREATE_NO_WINDOW",0) if win else 0)
                if win:win.assign(proc)
                created=None
                try:
                    import psutil
                    created=psutil.Process(proc.pid).create_time()
                except Exception:
                    pass
                with self.transaction() as db:
                    db.execute("UPDATE jobs SET phase='running',pid=?,process_created=?,updated=? WHERE id=?",
                               (proc.pid,created,time.time(),key))
                proc.stdin.write(b"GO\n")
                proc.stdin.flush()
                proc.stdin.close()
                stopping=False
                while proc.poll() is None:
                    with self.transaction(False) as db:
                        row=self.row(db,key)
                    if row["priority_request"] and win:
                        self.apply_priority(key,win,row)
                    if row["stop"] and not stopping:
                        stopping=True
                        stop_deadline=time.monotonic()+2
                        if win:
                            win.terminate()
                        else:
                            try:
                                os.killpg(proc.pid,signal.SIGTERM)
                            except ProcessLookupError:
                                pass
                    if stopping and time.monotonic()>=stop_deadline and proc.poll() is None:
                        if win:
                            win.terminate()
                        else:
                            try:
                                os.killpg(proc.pid,signal.SIGKILL)
                            except ProcessLookupError:
                                pass
                    time.sleep(.1)
                code=proc.wait()
                if not stopping:
                    with self.transaction(False) as db:current=self.row(db,key)
                    result=self.execution_result(key,current)
                    if result is None:
                        self.finish(key,"outcome_unknown",error="Execution result unavailable")
                        return
                    code=result["exit_code"]
                    if not result["executed"]:
                        admission_failed=result.get("reason")=="script_source_changed"
                        stopping=not admission_failed
                if win:
                    # No detached descendants silently outlive the exact job.
                    win.terminate()
                log.flush()
                os.fsync(log.fileno())
                self.finish(key,"failed" if admission_failed else "cancelled" if stopping else "finished",code,
                            error="Saved script revision could not be verified and held for execution" if admission_failed else None)
        except Exception as exc:
            if proc is not None:
                try:
                    if proc.stdin and not proc.stdin.closed:
                        proc.stdin.close()
                    if win:
                        win.terminate()
                    elif proc.poll() is None:
                        os.killpg(proc.pid,signal.SIGTERM)
                except (OSError,RuntimeError):
                    pass
            self.finish(key,"outcome_unknown" if proc is not None else "failed",error=type(exc).__name__)
        finally:
            if win:
                win.close()

    def apply_priority(self,key,win,row):
        request=row["priority_request"]
        saved=row["priority_saved"]
        try:
            saved,result=win.priority(request,saved)
        except OSError:
            result="priority_unavailable"
        with self.transaction() as db:
            db.execute("""UPDATE jobs SET priority_saved=?,priority_result=?,priority_request=NULL
                WHERE id=? AND priority_request=?""",(saved,result,key,request))

    def execution_result(self,key,expected):
        try:
            row=json.loads((self.logs/(key+".exit.json")).read_text("utf-8"))
            if (row.get("id")==key and row.get("request_fingerprint")==expected["digest"]
                    and row.get("execution_host_pid")==expected["pid"]
                    and type(row.get("executed")) is bool
                    and ((row["executed"] and type(row.get("exit_code")) is int)
                         or (not row["executed"] and row.get("exit_code") is None
                             and row.get("reason") in ("stop_before_admission","script_source_changed")))):
                return row
        except (OSError,ValueError,AttributeError,TypeError):
            pass
        return None

    def execution_host_exited(self,row):
        if not row["pid"] or row["process_created"] is None:
            return False
        try:import psutil
        except ImportError:return False
        try:
            process=psutil.Process(row["pid"])
            if abs(process.create_time()-row["process_created"])<.001 and process.status()!=psutil.STATUS_ZOMBIE:
                return False
        except psutil.NoSuchProcess:
            pass
        except Exception:
            return False
        if os.name!="nt":
            try:os.killpg(row["pid"],0)
            except ProcessLookupError:return True
            except OSError:return False
            return False
        return True

    def execute_gated(self,key):
        if sys.stdin.buffer.readline(16)!=b"GO\n":
            return
        with self.transaction(False) as db:
            row=self.row(db,key)
            if row["phase"]!="running" or row["pid"]!=os.getpid() or row["execution_contract"]!=2:
                return
            spec=json.loads(row["spec"])
        executed=not bool(row["stop"])
        reason="stop_before_admission" if not executed else None
        code=None
        with ExitStack() as guards:
            if executed and "source_pin" in spec:
                try:guards.enter_context(script_execution_guard(spec["source_pin"]))
                except (OSError,ValueError,TypeError,KeyError):
                    executed=False;reason="script_source_changed"
            if executed:
                # The final stop decision and Popen have a single admission
                # order in the durable ledger. A stop before this transaction
                # cannot be lost while hashing or acquiring the script handle.
                with self.transaction() as db:
                    latest=self.row(db,key)
                    if latest["phase"]!="running" or latest["pid"]!=os.getpid() or latest["digest"]!=row["digest"] or latest["execution_contract"]!=2:
                        return
                    if latest["stop"]:
                        executed=False;reason="stop_before_admission"
                    else:
                        proc=subprocess.Popen(spec["command"],shell=spec["kind"]=="shell",cwd=spec["cwd"],
                                              stdin=subprocess.DEVNULL)
                if executed:code=proc.wait()
        result={"id":key,"request_fingerprint":row["digest"],"execution_host_pid":os.getpid(),
                "executed":executed,"exit_code":code}
        if not executed:result["reason"]=reason
        target=self.logs/(key+".exit.json")
        temporary=target.with_name(target.name+"."+uuid.uuid4().hex+".incoming")
        try:
            with temporary.open("x",encoding="utf-8") as out:
                json.dump(result,out,separators=(",",":"))
                out.flush()
                os.fsync(out.fileno())
            if target.exists():raise JobConflict("Execution receipt already exists")
            os.replace(temporary,target)
        finally:
            if temporary.exists():temporary.unlink()

    def compact_logs(self,before,limit=20):
        # Only terminal, unlocked logs are eligible. Full content is retained
        # compressed and verified; immutable DB identity and tail stay readable.
        with self.transaction(False) as db:
            rows=db.execute("""SELECT id FROM jobs WHERE phase IN ('finished','failed','cancelled')
                AND updated<=? ORDER BY updated,id""",(before,)).fetchall()
        archived=[]
        for row in rows:
            key=row["id"]
            original=self.logs/(key+".log")
            if not original.is_file():continue
            if len(archived)>=limit:break
            try:
                with self.lock(key):
                    if not original.is_file():continue
                    target=self.logs/(key+".log.gz")
                    tail=self.logs/(key+".tail")
                    token=uuid.uuid4().hex
                    staged=target.with_name(target.name+"."+token+".incoming")
                    tail_staged=tail.with_name(tail.name+"."+token+".incoming")
                    try:
                        digest=hashlib.sha256()
                        size=0
                        with original.open("rb") as source, staged.open("xb") as dest:
                            with gzip.GzipFile(fileobj=dest,mode="wb",mtime=0) as compressed:
                                while True:
                                    data=source.read(1024*1024)
                                    if not data:break
                                    digest.update(data)
                                    size+=len(data)
                                    compressed.write(data)
                            dest.flush()
                            os.fsync(dest.fileno())
                            source.seek(max(0,size-64000))
                            output=source.read(64000)
                        with tail_staged.open("xb") as out:
                            out.write(output)
                            out.flush()
                            os.fsync(out.fileno())
                        verified=hashlib.sha256()
                        with gzip.open(staged,"rb") as stream:
                            while True:
                                data=stream.read(1024*1024)
                                if not data:break
                                verified.update(data)
                        if digest.digest()!=verified.digest():raise JobUnavailable("Archive verification failed")
                        os.replace(staged,target)
                        os.replace(tail_staged,tail)
                        if os.name!="nt":
                            fd=os.open(self.logs,os.O_RDONLY)
                            try:os.fsync(fd)
                            finally:os.close(fd)
                        # Complete archive and tail precede source removal.
                        original.unlink()
                        archived.append({"id":key,"bytes":size,"sha256":digest.hexdigest()})
                    finally:
                        for item in (staged,tail_staged):
                            if item.exists():item.unlink()
            except WorkerAlreadyRunning:continue
        return {"archived":archived,"retained_terminal_receipts":True}

    def record_batch(self,key):
        try:
            with self.lock(key):
                with self.transaction() as db:
                    batch=self.row(db,key,True)
                    if batch["phase"]!="claimed":
                        return
                    db.execute("UPDATE batches SET phase='running',updated=? WHERE id=?",(time.time(),key))
                    children=[r[0] for r in db.execute(
                        "SELECT id FROM jobs WHERE batch_id=? ORDER BY ordinal",(key,))]
                if batch["mode"]=="parallel":
                    for child in children:
                        self.spawn("job",child)
                    while True:
                        results=[self.status(child) for child in children]
                        if all(x["phase"] in TERMINAL+("outcome_unknown",) for x in results):
                            break
                        time.sleep(.15)
                else:
                    blocked=False
                    for child in children:
                        with self.transaction() as db:
                            stopped=self.row(db,key,True)["stop"]
                            row=self.row(db,child)
                            if blocked or stopped or row["stop"]:
                                db.execute("""UPDATE jobs SET phase='cancelled',stop=1,
                                    error='Predecessor failed or batch stopped',updated=?
                                    WHERE id=? AND phase='waiting'""",(time.time(),child))
                                blocked=True
                                continue
                            db.execute("UPDATE jobs SET phase='claimed',updated=? WHERE id=? AND phase='waiting'",
                                       (time.time(),child))
                        self.record_job(child)
                        result=self.status(child)
                        blocked=result["phase"]!="finished" or result["exit_code"]!=0
                    results=[self.status(child) for child in children]
                with self.transaction() as db:
                    stopped=self.row(db,key,True)["stop"]
                    phase=("outcome_unknown" if any(x["phase"]=="outcome_unknown" for x in results)
                           else "cancelled" if stopped else
                           "finished" if all(x["phase"]=="finished" and x["exit_code"]==0 for x in results)
                           else "failed")
                    db.execute("UPDATE batches SET phase=?,updated=? WHERE id=? AND phase='running'",
                               (phase,time.time(),key))
        except WorkerAlreadyRunning:
            return


class WindowsJob:
    """An owned Windows Job Object, never a cached PID/tree kill."""
    def __init__(self):
        import ctypes
        from ctypes import wintypes as w
        self.ctypes=ctypes
        self.api=ctypes.WinDLL("kernel32",use_last_error=True)
        for name,args,result in [
            ("CreateJobObjectW",[ctypes.c_void_p,w.LPCWSTR],w.HANDLE),
            ("AssignProcessToJobObject",[w.HANDLE,w.HANDLE],w.BOOL),
            ("TerminateJobObject",[w.HANDLE,w.UINT],w.BOOL),
            ("CloseHandle",[w.HANDLE],w.BOOL),
            ("SetInformationJobObject",[w.HANDLE,ctypes.c_int,ctypes.c_void_p,w.DWORD],w.BOOL),
            ("QueryInformationJobObject",[w.HANDLE,ctypes.c_int,ctypes.c_void_p,w.DWORD,ctypes.c_void_p],w.BOOL)]:
            function=getattr(self.api,name)
            function.argtypes=args
            function.restype=result

        class Basic(ctypes.Structure):
            _fields_=[("PerProcessUserTimeLimit",ctypes.c_longlong),("PerJobUserTimeLimit",ctypes.c_longlong),
                      ("LimitFlags",w.DWORD),("MinimumWorkingSetSize",ctypes.c_size_t),
                      ("MaximumWorkingSetSize",ctypes.c_size_t),("ActiveProcessLimit",w.DWORD),
                      ("Affinity",ctypes.c_size_t),("PriorityClass",w.DWORD),("SchedulingClass",w.DWORD)]

        class Io(ctypes.Structure):
            _fields_=[(name,ctypes.c_ulonglong) for name in
                ("ReadOperationCount","WriteOperationCount","OtherOperationCount",
                 "ReadTransferCount","WriteTransferCount","OtherTransferCount")]

        class Extended(ctypes.Structure):
            _fields_=[("BasicLimitInformation",Basic),("IoInfo",Io),
                      ("ProcessMemoryLimit",ctypes.c_size_t),("JobMemoryLimit",ctypes.c_size_t),
                      ("PeakProcessMemoryUsed",ctypes.c_size_t),("PeakJobMemoryUsed",ctypes.c_size_t)]

        self.Extended=Extended
        self.handle=self.api.CreateJobObjectW(None,None)
        if not self.handle:
            raise OSError("Job object creation failed")
        info=Extended()
        info.BasicLimitInformation.LimitFlags=0x2000
        if not self.api.SetInformationJobObject(self.handle,9,ctypes.byref(info),ctypes.sizeof(info)):
            self.close()
            raise OSError("Job object lifetime could not be established")

    def assign(self,proc):
        if not self.api.AssignProcessToJobObject(self.handle,int(proc._handle)):
            raise OSError("Execution host could not join owned job object")

    def terminate(self):
        if not self.api.TerminateJobObject(self.handle,1):
            raise OSError("Owned command tree termination failed")

    def priority(self,mode,saved):
        # Apply the limit to this exact kernel-owned tree; never touch an
        # unrelated/reused PID. No inherited external priority is overwritten.
        c=self.ctypes
        info=self.Extended()
        if not self.api.QueryInformationJobObject(self.handle,9,c.byref(info),c.sizeof(info),None):
            raise OSError("Owned priority unavailable")
        basic=info.BasicLimitInformation
        if mode=="favor_foreground":
            if basic.LimitFlags&0x20:
                return saved,"already_managed" if saved is not None else "external_limit"
            basic.LimitFlags|=0x20
            basic.PriorityClass=0x4000
            new,result=0,"lowered"
        else:
            if saved is None:
                return saved,"not_managed"
            if not basic.LimitFlags&0x20 or basic.PriorityClass!=0x4000:
                return saved,"priority_changed_elsewhere"
            basic.LimitFlags&=~0x20
            basic.PriorityClass=0
            new,result=None,"restored"
        if not self.api.SetInformationJobObject(self.handle,9,c.byref(info),c.sizeof(info)):
            raise OSError("Owned priority adjustment failed")
        return new,result

    def close(self):
        if self.handle:
            self.api.CloseHandle(self.handle)
            self.handle=None


def main():
    if len(sys.argv)!=4 or sys.argv[2] not in ("job","batch","execute"):
        raise SystemExit(2)
    store=DurableJobs(sys.argv[1])
    key=identity(sys.argv[3])
    if sys.argv[2]=="job":
        store.record_job(key)
    elif sys.argv[2]=="batch":
        store.record_batch(key)
    else:
        store.execute_gated(key)


if __name__=="__main__":
    main()
