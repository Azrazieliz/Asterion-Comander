"""Backup-first deployment of the audited 0.9.41 transfer subsystem.

This is maintenance of the ORIGINAL owner-approved Windows API and native
relay, not a new remote-control route. Preserve the running install, paired
credentials, locally modified unrelated features and existing supervision.
Never alter the phone or its permissions. A separate idle-guarded invocation
reloads the existing processes after the originating command has completed.
"""
from __future__ import annotations
import argparse
import ast
import difflib
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time

ROOT=Path("D:/AsterionControlRelease")
SOURCE=Path("D:/AsterionControlCorrective941-4567cc28")
BASE="e5f8e705e624f4eb69da695b258c1c8f2ca2459e"
TARGET="b3dca68a675bc76de8e1820fb1ecea49783cacb5"
STATE=Path(os.environ["LOCALAPPDATA"])/"AsterionControl"
WORK=SOURCE/"_owner_0941"
BACKUP=WORK/"windows-transfer-backup"
STAGE=WORK/"windows-transfer-stage"
RECEIPT=WORK/"windows-transfer-deployment.json"
PROD_PY=ROOT/".venv/Scripts/python.exe"
DELIVERY="947aae9c07764da5a758a85a00e454fc"
FILES=("asterion_remote/native_phone_rpc.py","asterion_remote/native_routes.py",
       "asterion_remote/native_transfer.py","asterion_remote/session_journal.py",
       "asterion_remote/static/app.js","asterion_remote/static/index.html",
       "asterion_remote/static/style.css")
EXPECTED={
 "asterion_remote/native_transfer.py":"f7f5278c8f0cc4732da9606d392cbc57e97c8ba6b39eee93fa33d12aa7cca835",
 "asterion_remote/session_journal.py":"95e95c432aa98c737a862435ddf2b2b67f208085953d9019bf3064fad147c49f",
 "asterion_remote/static/app.js":"d622976ecae95f9f175f0ae79301820461b7c0566cd0f6bca09024cbd4dab3a4",
 "asterion_remote/static/index.html":"bbc378ab007666d333de039cb806b286c41d74a7c6223332f0d5bb229665d0f3",
 "asterion_remote/static/style.css":"d502dad1d4cffc90818b94ba247b486b55af3748563fd93d8001ac04b3e30b6b",
}

def sha(data):return hashlib.sha256(data).hexdigest()
def require(value,message):
    if not value:raise RuntimeError(message)
def emit(stage,**fields):
    print(json.dumps({"stage":stage,**fields},separators=(",",":")),flush=True)
def write_receipt(record):
    temp=RECEIPT.with_suffix(".tmp")
    temp.write_text(json.dumps(record,indent=2),encoding="utf-8")
    os.replace(temp,RECEIPT)
def git(*args):
    env=dict(os.environ,GIT_TERMINAL_PROMPT="0",GCM_INTERACTIVE="Never")
    p=subprocess.run(["git","-C",str(SOURCE),*args],capture_output=True,env=env,timeout=60)
    require(p.returncode==0,"Canonical source lookup failed")
    return p.stdout
def source(ref,file):
    return git("show",ref+":"+file).decode("utf-8").replace("\r\n","\n")
def read(file):
    return (ROOT/file).read_text("utf-8")
def merge(local,base,target):
    with tempfile.TemporaryDirectory(dir=WORK) as d:
        d=Path(d)
        for n,s in (("local",local),("base",base),("target",target)):
            (d/n).write_bytes(s.encode("utf-8"))
        p=subprocess.run(["git","merge-file","-p",str(d/"local"),str(d/"base"),str(d/"target")],
                         capture_output=True,timeout=20)
        require(p.returncode==0,"Unexpected additional local source conflict")
        return p.stdout.decode("utf-8")
def functions(text):
    return {n.name:n for n in ast.parse(text).body if isinstance(n,(ast.ClassDef,ast.FunctionDef,ast.AsyncFunctionDef))}
def same(a,b):return ast.dump(a,include_attributes=False)==ast.dump(b,include_attributes=False)
def patch_routes(local,new):
    tree=ast.parse(local)
    imports=[n for n in tree.body if isinstance(n,ast.ImportFrom) and n.module=="native_transfer" and n.level==1]
    require(len(imports)==1,"Unexpected live transfer route import")
    new_import=next(n for n in ast.parse(new).body if isinstance(n,ast.ImportFrom) and n.module=="native_transfer" and n.level==1)
    old=imports[0]
    lines=local.splitlines(keepends=True)
    lines[old.lineno-1:old.end_lineno]=[ast.get_source_segment(new,new_import)+"\n"]
    local="".join(lines)
    require(not any(x in functions(local) for x in ("phone_transfer_resume","phone_exports","receive_phone_export","resume_phone_export")),
            "Live reverse route already present; do not duplicate")
    if "import re" not in local.splitlines():
        # This older production route module did not need regex validation.
        # Add only the standard-library dependency used by reverse resume.
        tree=ast.parse(local)
        anchor=next(n for n in tree.body if isinstance(n,(ast.Import,ast.ImportFrom)) and not (isinstance(n,ast.ImportFrom) and n.module=="__future__"))
        lines=local.splitlines(keepends=True)
        lines.insert(anchor.lineno-1,"import re\n")
        local="".join(lines)
    begin=new.index("@router.post('/phone/transfers/{key}/resume')")
    end=new.index("# A session executes",begin)
    marker="# A session executes"
    require(local.count(marker)==1,"Live native session marker changed")
    result=local.replace(marker,new[begin:end]+marker,1)
    prior=functions(read("asterion_remote/native_routes.py"));now=functions(result)
    require(all(k in now and same(v,now[k]) for k,v in prior.items()),"Unrelated existing native routes changed")
    return result

def plan():
    require(os.name=="nt" and PROD_PY.is_file(),"Original Windows runtime required")
    require(git("cat-file","-t",TARGET).strip()==b"commit","Verified candidate missing")
    reviewed=json.loads((WORK/"worker-conflicts.json").read_text("utf-8"))
    old={f:(ROOT/f).read_bytes() for f in FILES}
    new={}
    for f in FILES:
        local=old[f].decode("utf-8").replace("\r\n","\n")
        b=source(BASE,f);t=source(TARGET,f)
        if f in EXPECTED:
            require(sha(local.encode())==EXPECTED[f],"Live source changed since reviewed preflight: "+f)
        if f in reviewed:
            delta="\n".join(difflib.unified_diff(b.splitlines(),local.splitlines(),n=1))
            require(delta==reviewed[f]["local_delta"],"Live conflict changed: "+f)
        if f.endswith("native_phone_rpc.py"):
            require(local==b,"Live relay adapter differs from reviewed baseline")
            out=t
        elif f.endswith("native_transfer.py"):
            # Production has an older revision of this same engine; reviewed
            # AST inventory established it has no extra production-only APIs.
            require(set(functions(local))<=set(functions(t)),"Live transfer APIs would be lost")
            out=t
        elif f.endswith("session_journal.py"):
            a,z=functions(local),functions(b)
            require(all(k in z and same(n,z[k]) for k,n in a.items()),"Unexpected local journal functions")
            marker="# Transfer receipts share the existing private diagnostics database"
            require(marker not in local and marker in t,"Unexpected durable ledger state")
            out=local.rstrip()+"\n\n\n"+t[t.index(marker):]
        elif f.endswith("native_routes.py"):
            out=patch_routes(local,t)
        elif f.endswith("style.css"):
            marker="/* Functional paired-transfer workspace."
            require(marker in t and marker not in local,"Unexpected CSS workspace state")
            out=local.rstrip()+"\n\n"+t[t.index(marker):]
        else:
            out=merge(local,b,t)
        if f.endswith(".py"):ast.parse(out,filename=f)
        new[f]=out.replace("\n","\r\n" if b"\r\n" in old[f] else "\n").encode("utf-8")
    require("id=\"transfers\"" in new[FILES[5]].decode() and
            "BEGIN paired transfer workspace" in new[FILES[4]].decode(),"Transfer workspace missing")
    return old,new

def validate_stage(new):
    require(not STAGE.exists(),"Stage already exists; inspect prior result rather than overwrite")
    STAGE.mkdir()
    shutil.copytree(ROOT/"asterion_remote",STAGE/"asterion_remote",ignore=shutil.ignore_patterns("__pycache__","*.pyc"))
    for f,b in new.items():(STAGE/f).write_bytes(b)
    tests=STAGE/"tests";tests.mkdir()
    for f in ("test_v6_native_transfer_finalization.py","test_bidirectional_native_transfer.py"):
        (tests/f).write_text(source(TARGET,"tests/"+f),encoding="utf-8")
    # Real installed dependencies, but disposable state and mock authenticated
    # export; never touch actual paired media or production SQLite in testing.
    env={k:v for k,v in os.environ.items() if not k.startswith("ASTERION_")}
    env.update(ASTERION_CONTROL_STATE=str(STAGE/"state"),ASTERION_DIAGNOSTIC_ROOT=str(STAGE/"diag"),
       ASTERION_REMOTE_ROOT=str(STAGE),ASTERION_REMOTE_RUNTIME=str(STAGE/"runtime"),
       ASTERION_API_TOKEN="test-only-transfer-deployment-token-"+("x"*40),
       ASTERION_ENABLE_DISCOVERY="0",ASTERION_ALLOW_SHELL="0",PYTHONPATH=str(STAGE))
    smoke=r'''
import hashlib,threading,os,base64,json
from pathlib import Path
import httpx
from fastapi.testclient import TestClient
from asterion_remote.app import app
from asterion_remote import native_transfer as t
from asterion_remote.native_phone_rpc import resolved_tool
from asterion_remote import session_journal as j
paths={r.path for r in app.routes}
assert {"/api/v1/phone/transfers","/api/v1/phone/transfers/{key}/resume","/api/v1/phone/exports","/api/v1/phone/exports/receive","/api/v1/phone/exports/{key}/resume"}<=paths
assert resolved_tool("POST","/transfer/export/list",{})[0]=="control_phone_transfer_export_list"
token=os.environ["ASTERION_API_TOKEN"]
with TestClient(app) as c:
 assert c.get("/api/v1/health",headers={"Authorization":"Bearer "+token}).status_code==200
 assert c.get("/api/v1/phone/exports").status_code in (401,403)
 ident="1"*32;payload=bytes(range(256))*4099+b"tail"
 digest=hashlib.sha256(payload).hexdigest()
 meta={"id":ident,"name":"fixture.bin","size":len(payload),"sha256":digest,"state":"ready","expires_at_ms":9000000000000,"chunk_max":512*1024}
 real=httpx.Client
 def peer(req):
  body=json.loads(req.content);native=req.url.host=="127.0.0.1"
  assert req.headers["authorization"]=="Bearer "+"x"*64
  path=body["path"] if native else req.url.path;args=body.get("payload") if native else body
  if path=="/transfer/export/list":v={"ok":True,"exports":[meta]}
  elif path=="/transfer/export/chunk":
   off,n=args["offset"],args["length"];part=payload[off:off+n]
   v={**meta,"offset":off,"length":n,"chunk_sha256":hashlib.sha256(part).hexdigest(),"data":base64.b64encode(part).decode()}
  else:raise AssertionError(path)
  return httpx.Response(200,json={"kind":"json","value":v} if native else v)
 t.httpx.Client=lambda **kw:real(transport=httpx.MockTransport(peer),**kw)
 t.phone_pairing=lambda:{"base_url":"http://192.168.10.8:8973","token":"x"*64}
 class Immediate:
  def submit(self,fn,*a):fn(*a)
 t._workers=Immediate()
 dest=Path(os.environ["ASTERION_REMOTE_ROOT"])/"verified-fixture.bin"
 assert t.list_phone_exports()["exports"][0]["id"]==ident
 row=t.start_export_receive(t.ExportReceiveRequest(export_id=ident,pc_path=str(dest)),lambda x:Path(x).resolve())
 receipt=t.transfer_status(row["id"])
 assert receipt["state"]=="completed" and receipt["result"]["verified"] is True
 assert dest.read_bytes()==payload and j.get_transfer_receipt(row["id"])["sha256"]==digest
 print("STAGED_HTTP_AUTH_AND_REAL_MULTICHUNK_FILESYSTEM_TEST_PASSED")
'''
    script=STAGE/"smoke.py";script.write_text(smoke,encoding="utf-8")
    log=WORK/"windows-transfer-stage-test.log"
    with log.open("wb") as out:
        r=subprocess.run([str(PROD_PY),str(script)],cwd=STAGE,env=env,stdout=out,stderr=subprocess.STDOUT,timeout=180)
    require(r.returncode==0,"Staged production import/transfer test failed; see stage test log")
    # Old finalization behavior remains supported; run existing tests without
    # needing to install pytest or alter the production virtualenv.
    with log.open("ab") as out:
        r=subprocess.run([str(PROD_PY),"-m","unittest","discover","-s","tests","-p","test_v6_native_transfer_finalization.py"],cwd=STAGE,env=env,stdout=out,stderr=subprocess.STDOUT,timeout=120)
    require(r.returncode==0,"Staged forward finalization tests failed")
    emit("staged_actual_windows_runtime_verified")

def atomic(path,data):
    fd,tmp=tempfile.mkstemp(prefix=".control-0941-",dir=path.parent)
    try:
        with os.fdopen(fd,"wb") as f:f.write(data);f.flush();os.fsync(f.fileno())
        os.replace(tmp,path)
    finally:
        if os.path.exists(tmp):os.unlink(tmp)

def apply():
    require(not BACKUP.exists() and not RECEIPT.exists(),"Prior deployment receipt exists; refuse duplicate")
    old,new=plan()
    validate_stage(new)
    BACKUP.mkdir()
    for f,b in old.items():
        p=BACKUP/f;p.parent.mkdir(parents=True,exist_ok=True)
        with p.open("xb") as h:h.write(b);h.flush();os.fsync(h.fileno())
    record={"source":TARGET,"phase":"staged","files":{f:{"old":sha(old[f]),"new":sha(new[f])} for f in FILES},"pairing_changed":False,"dependencies_changed":False}
    write_receipt(record)
    done=[]
    try:
        for f in FILES:
            p=ROOT/f
            require(p.read_bytes()==old[f],"Source changed during staging")
        for f in FILES:
            atomic(ROOT/f,new[f]);done.append(f)
            require(sha((ROOT/f).read_bytes())==sha(new[f]),"Installed file checksum mismatch")
    except BaseException:
        for f in reversed(done):atomic(ROOT/f,old[f])
        record["phase"]="rolled_back";write_receipt(record);raise
    record["phase"]="installed_awaiting_reload";write_receipt(record)
    emit("windows_source_installed",files=len(done),backup=str(BACKUP),pairing_changed=False)

def reload():
    import httpx,psutil
    record=json.loads(RECEIPT.read_text("utf-8"))
    require(record["phase"]=="installed_awaiting_reload","Not a staged deployment")
    for f,h in record["files"].items():
        require(sha((ROOT/f).read_bytes())==h["new"],"Installed source changed before restart")
    base=(STATE/"agent-host.txt").read_text("utf-8").strip().rstrip("/")
    token=(STATE/"control-token.txt").read_text("utf-8").strip()
    pair=json.loads((STATE/"phone-pairing.json").read_text("utf-8"))
    def client():
        return httpx.Client(timeout=8,trust_env=False,headers={"Authorization":"Bearer "+token})
    def listeners(port,marker):
        ids={c.pid for c in psutil.net_connections(kind="tcp") if c.laddr and c.laddr.port==port and c.status=="LISTEN"}
        require(len(ids)==1,"Unexpected listener count")
        p=psutil.Process(next(iter(ids)))
        require(p.name().lower()=="python.exe" and marker in p.cmdline() and Path(p.cwd()).resolve()==ROOT.resolve(),"Unknown service owner; no restart")
        return p
    def relay_status():
        with httpx.Client(timeout=4,trust_env=False) as c:
            r=c.get("http://127.0.0.1:8995/healthz");r.raise_for_status()
            return r.json()
    time.sleep(12)
    with client() as c:
        jobs=c.get(base+"/api/v1/commands");jobs.raise_for_status()
        require(not [x for x in jobs.json().get("items",[]) if x.get("status")=="running"],"Active PC commands; no restart")
        phone=c.get(base+"/api/v1/phone");phone.raise_for_status()
        require(phone.json().get("reachable") is True,"Phone not reachable before reload")
        oldtransfer=c.get(base+"/api/v1/phone/transfers/"+DELIVERY)
        require(oldtransfer.status_code==200 and oldtransfer.json().get("state")=="completed","Recent delivery not verified complete")
    oldapi=listeners(8911,"asterion_remote.app:app")
    oldrelay=listeners(8995,"asterion_remote.native_phone_relay:app")
    relay=relay_status()
    require(relay.get("ok") and relay.get("service")=="asterion-native-phone-wss" and not relay.get("phone_connected"),"Native relay in use or unhealthy; defer reload")
    require(any("start_windows.ps1" in " ".join(p.info.get("cmdline") or []) for p in psutil.process_iter(["cmdline"])),"Original Windows supervisor unavailable")
    require(subprocess.run(["schtasks.exe","/Query","/TN","Asterion Control Self-Healing Worker"],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,timeout=15).returncode==0,"Existing watchdog missing")
    record.update(phase="reloading",old_api_pid=oldapi.pid,old_relay_pid=oldrelay.pid);write_receipt(record)
    def stop(p):
        p.terminate()
        try:p.wait(12)
        except psutil.TimeoutExpired:raise RuntimeError("Service stop not confirmed; no force kill")
    # Stop only the exact identified idle services. The existing supervisor
    # and watchdog restart them with the same configuration. No new listeners,
    # credentials, ports, services, tasks or firewall rules are installed.
    stop(oldrelay)
    stop(oldapi)
    subprocess.run(["schtasks.exe","/Run","/TN","Asterion Control Self-Healing Worker"],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,timeout=15)
    deadline=time.monotonic()+120
    failure="Awaiting original supervisor"
    while time.monotonic()<deadline:
        try:
            a=listeners(8911,"asterion_remote.app:app")
            b=listeners(8995,"asterion_remote.native_phone_relay:app")
            require(a.pid!=record["old_api_pid"] and b.pid!=record["old_relay_pid"],"Original processes not reloaded")
            with httpx.Client(timeout=5,trust_env=False) as c:
                r=c.post("http://127.0.0.1:8995/phone/rpc",
                    headers={"Authorization":"Bearer "+pair["token"]},
                    json={"method":"POST","path":"/transfer/export/list","payload":{},"timeout_seconds":2})
                require(r.status_code==503 and r.json().get("detail",{}).get("state")=="no_session" or r.status_code==200,"Reloaded native relay export route unverified")
            with client() as c:
                health=c.get(base+"/api/v1/health");health.raise_for_status()
                p=c.get(base+"/api/v1/phone");p.raise_for_status()
                exports=c.get(base+"/api/v1/phone/exports");exports.raise_for_status()
                ui=c.get(base+"/");ui.raise_for_status()
                require(health.json().get("ok") and p.json().get("reachable") and exports.json().get("ok") and
                    'id="transfers"' in ui.text,"Live phone or transfer workspace unverified")
                info=p.json().get("info") or {}
                record.update(phase="verified",api_pid=a.pid,relay_pid=b.pid,version=info.get("control_version_name"),
                    phone_reachable=True,export_endpoint_http=exports.status_code,prepared_exports=len(exports.json().get("exports",[])),
                    transfer_workspace=True,pairing_preserved=json.loads((STATE/"phone-pairing.json").read_text("utf-8"))==pair)
                write_receipt(record);return
        except Exception as exc:
            failure=type(exc).__name__+": "+str(exc)[:180]
        time.sleep(3)
    record.update(phase="reload_unverified",error=failure);write_receipt(record)

if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("--apply",action="store_true");p.add_argument("--reload",action="store_true")
    args=p.parse_args()
    try:
        if args.apply:apply()
        elif args.reload:reload()
        else:raise RuntimeError("Explicit maintenance mode required")
    except Exception as exc:
        emit("blocked",error=type(exc).__name__,detail=str(exc)[:250])
        if args.reload and RECEIPT.is_file():
            r=json.loads(RECEIPT.read_text("utf-8"));r.update(phase="reload_blocked",error=type(exc).__name__+": "+str(exc)[:180]);write_receipt(r)
        raise SystemExit(1)
