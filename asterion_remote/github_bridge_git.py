"""Private Asterion Control Git transport without GitHub REST API limits.
Uses the authorized Windows Control API; Android remains the controller.
"""
from __future__ import annotations
import json,os,subprocess,time,ipaddress,re,urllib.error
import psutil
from collections import OrderedDict
from urllib.parse import urlsplit
from pathlib import Path
from . import github_bridge
from .github_bridge import NAME,local_token,run
from .bridge_worker_lock import worker_process_lock, WorkerAlreadyRunning
from .durable_commands import fingerprint
from .command_intents import SCRIPT_OPS, SCRIPT_BATCH, script_binding, native_command_id, batch_outcome
from .bridge_receipt_history import ReceiptHistory, ReceiptConflict, compatible, read_receipt, fsync_directory, digest

REPO='Azrazieliz/Asterion-Control-Bridge'
URL='https://github.com/'+REPO+'.git'
ROOT=Path(os.environ.get('ASTERION_BRIDGE_GIT_WORKTREE',str(Path(os.environ.get('LOCALAPPDATA',str(Path.home()))) / 'AsterionControl' / 'private-bridge-repo')))
STAMP=ROOT.parent/'git-bridge-migration-v1.done'
# Stable owner-state lock, independent of optional worktree overrides.
WORKER_LOCK=Path(os.environ.get('LOCALAPPDATA',str(Path.home()))) / 'AsterionControl' / 'control-git-bridge-worker.lock'

DISPATCH_LOCK=WORKER_LOCK.with_name('control-git-bridge-dispatch.lock')

# Persistent, sanitized liveness journal. The watchdog must check progress,
# not merely the existence of a python.exe process. Never write credentials,
# request arguments, user files, network endpoints or command stdout here.
HEALTH=ROOT.parent/'control-git-bridge-health.json'
HEALTH_STATE={'phase':'starting','last_sync_utc':None,'last_publish_utc':None,
              'last_dispatch_utc':None,'last_local_receipt_utc':None,
              'inflight_id':None,'pending_count':None,'consecutive_errors':0,
              'windows_api_state':'unknown','git_sync_state':'unknown'}
HEALTH_PHASES={'starting','setup','syncing','idle','processing','publishing',
               'retrying','startup_error'}
def _utc_now():
    from datetime import datetime,timezone
    return datetime.now(timezone.utc).isoformat(timespec='seconds')

def health(phase,**fields):
    if phase not in HEALTH_PHASES:
        raise ValueError('Unsupported transport health phase')
    allowed={'last_sync_utc','last_publish_utc','last_dispatch_utc','last_local_receipt_utc','inflight_id',
             'pending_count','consecutive_errors','error_kind','windows_api_state','git_sync_state'}
    if set(fields)-allowed:
        raise ValueError('Unsupported transport health metadata')
    HEALTH_STATE.update(fields)
    HEALTH_STATE.update(phase=phase,heartbeat_utc=_utc_now(),
                        schema=2,transport='private_git',pid=os.getpid(),
                        process_created=psutil.Process(os.getpid()).create_time())
    HEALTH.parent.mkdir(parents=True,exist_ok=True)
    temp=HEALTH.with_suffix('.tmp')
    try:
        with temp.open('w',encoding='utf8') as target:
            json.dump(HEALTH_STATE,target,sort_keys=True,separators=(',',':'))
            target.flush()
            os.fsync(target.fileno())
        os.replace(temp,HEALTH)
    finally:
        if temp.exists():
            temp.unlink()



def agent_host():
    """Follow the native Control host across private LAN changes."""
    state=Path(os.environ.get('LOCALAPPDATA',str(Path.home()))) / 'AsterionControl'
    address_file=state/'agent-host.txt'
    address=(address_file.read_text('utf8').strip() if address_file.exists()
             else os.environ.get('ASTERION_CONTROL_HOST',''))
    parsed=urlsplit(address)
    try:
        ip=ipaddress.ip_address(parsed.hostname or '')
        port=parsed.port
    except (ValueError,TypeError) as exc:
        raise RuntimeError('Native Control agent endpoint not initialized') from exc
    cgnat=ip in ipaddress.ip_network('100.64.0.0/10')
    if (parsed.scheme!='http' or port!=8911 or parsed.username or
        parsed.password or parsed.path not in ('','/') or parsed.query or
        parsed.fragment or ip.is_unspecified or ip.is_multicast or
        ip.is_link_local or not (ip.is_private or ip.is_loopback or cgnat)):
        raise RuntimeError('Control endpoint is not an authorized private IP')
    host=('['+str(ip)+']') if ip.version==6 else str(ip)
    return 'http://'+host+':8911'

def ensure_agent(key):
    """Do not consume commands until the native Windows Control API answers."""
    github_bridge.PC=agent_host()
    response=github_bridge.pc('/api/v1/health',key)
    if not isinstance(response,dict) or not response.get('ok'):
        raise RuntimeError('Native Control agent is not healthy yet')
    return response

# A long backlog of accepted PC jobs must not starve newly authorized
# commands or require thousands of sequential native status roundtrips.
# Rotate checks without ever reexecuting a submitted side effect.
_RECONCILE_CURSOR = None
RECONCILE_PER_CYCLE = 3
TRANSFER_OPERATIONS=frozenset(("phone_transfer_start","phone_transfer_resume","phone_transfer_batch_start",
                              "phone_export_receive","phone_export_resume"))
RESUME_OPERATIONS=frozenset(("phone_transfer_resume","phone_export_resume"))
PRECOMMITTED_TRANSFER_OPERATIONS=frozenset(("phone_transfer_start","phone_transfer_batch_start"))
FOLDER_OPERATION="pc_folder_operation_start"
PC_COMMAND='pc_command'
COMMAND_OPERATIONS=SCRIPT_OPS|{PC_COMMAND}
TERMINAL_RECEIPTS=frozenset(('complete','error','uncertain','failed','skipped'))
PRECOMMITTED_OPERATIONS=PRECOMMITTED_TRANSFER_OPERATIONS|{FOLDER_OPERATION}|COMMAND_OPERATIONS
FOLDER_STATES=frozenset(("queued","packing","verifying","restoring","completed","failed","cancelled","outcome_unknown"))
REVERSE_OPERATIONS=frozenset(("phone_export_receive","phone_export_resume"))
TRANSFER_STATES=frozenset(("queued","hashing","starting","transferring","verifying","publishing","cancelling",
                           "completed","failed","cancelled","outcome_unknown"))

def _native_id(value):
    return isinstance(value,str) and re.fullmatch(r"[a-f0-9]{32}",value) is not None


def _uncertain_resume(marker):
    # The retained transfer predates this command. Its previous state alone
    # cannot prove a new resume was acknowledged, so do not poll or replay it.
    return dict(marker,ok=False,status="uncertain",
                error="Resume acknowledgement unverified; inspect the original transfer, no replay")


def reconcile_slice(pending):
    """Rotate paths, never indexes into the next poll's differently sorted list.

    Newly admitted receipts join behind existing waiters, even if they sort
    before every pending name. Only the current snapshot can supply a status
    binding. No request or receipt body is retained by this in-memory queue.
    """
    global _RECONCILE_CURSOR
    if not pending:
        _RECONCILE_CURSOR=None
        return []
    if not _RECONCILE_CURSOR:
        _RECONCILE_CURSOR=OrderedDict()
    waiting=_RECONCILE_CURSOR
    current={item[0]:item for item in pending}
    for path in waiting.keys()-current.keys():
        del waiting[path]
    for path in current:
        waiting.setdefault(path,None)
    batch=[]
    for _ in range(min(RECONCILE_PER_CYCLE,len(waiting))):
        path=next(iter(waiting))
        batch.append(current[path])
        waiting.move_to_end(path)
    return batch


_HISTORY_ROOT=None
_HISTORY=None

def receipt_history():
    global _HISTORY_ROOT,_HISTORY
    root=ROOT.resolve()
    if _HISTORY is None or _HISTORY_ROOT!=root:
        _HISTORY=ReceiptHistory(root)
        _HISTORY_ROOT=root
    return _HISTORY


def outstanding_jobs():
    history=receipt_history()
    history.recover_pending()
    history.restore_unresolved()
    return history.scan()


def _batch_summary(job,expected):
    """Return bounded, independently checked child metadata; never file bytes."""
    if job.get("kind")!="batch" or job.get("direction")!=expected.get("direction"):
        raise ValueError("Unexpected batch kind or direction")
    files=job.get("children")
    count=expected.get("files_total")
    if (type(count) is not int or not 1<=count<=64 or not isinstance(files,list) or
        len(files)!=count or job.get("files_total")!=count):
        raise ValueError("Unexpected batch manifest size")
    total=sent=verified=0;seen=set();children=[]
    for row in files:
        if not isinstance(row,dict):raise ValueError("Invalid child receipt")
        ident,name,size,received,phase=(row.get(k) for k in ("id","name","size","bytes_sent","state"))
        if (not isinstance(ident,str) or not re.fullmatch(r"[a-f0-9]{32}",ident) or ident in seen
            or not isinstance(name,str) or not 1<=len(name)<=180 or any(c in name for c in ('/','\\',':'))
            or name.startswith(".") or any(ord(c)<32 or ord(c)==127 for c in name)
            or type(size) is not int or type(received) is not int or not 0<=received<=size<2**53
            or phase not in ("completed","failed","cancelled","outcome_unknown","not_submitted")
            or type(row.get("verified")) is not bool):
            raise ValueError("Invalid child receipt")
        seen.add(ident);total+=size;sent+=received
        summary={"id":ident,"name":name,"size":size,"bytes_sent":received,"state":phase,"verified":False}
        if row["verified"]:
            result=row.get("result")
            digest=row.get("sha256")
            if (phase!="completed" or received!=size or not isinstance(result,dict)
                or result.get("verified") is not True or type(result.get("size")) is not int or result["size"]!=size
                or not isinstance(digest,str) or not re.fullmatch(r"[a-f0-9]{64}",digest)
                or result.get("sha256")!=digest):
                raise ValueError("Unverified child completion")
            actual=result.get("name")
            if (not isinstance(actual,str) or not 1<=len(actual)<=180 or actual.startswith(".") or
                any(c in actual for c in ('/','\\',':')) or any(ord(c)<32 or ord(c)==127 for c in actual)):
                raise ValueError("Invalid published filename")
            if expected["direction"]=="phone_to_pc":
                if actual!=name or result.get("direction")!="phone_to_pc":raise ValueError("Wrong Windows destination")
            else:
                uri=result.get("android_uri")
                if (result.get("location")!="Downloads/Asterion Control/"+actual or
                    not isinstance(uri,str) or not uri.startswith("content://") or len(uri)>512):
                    raise ValueError("Wrong Android destination")
            summary.update(verified=True,sha256=digest,published_name=actual)
            verified+=1
        elif phase=="completed":raise ValueError("Missing completion verification")
        children.append(summary)
    if (total>=2**53 or type(job.get("size")) is not int or total!=job["size"] or
        type(job.get("bytes_sent")) is not int or sent!=job["bytes_sent"] or
        type(job.get("files_verified")) is not int or verified!=job["files_verified"] or
        ((job.get("state")=="completed")!=(verified==count))):
        raise ValueError("Inconsistent batch totals")
    return {"files_total":count,"files_verified":verified,"size":total,"bytes_sent":sent,"children":children}


def reconcile_jobs(key,pending,*,publish_now=True):
    """Preserve uncertain execution without replaying side-effecting commands."""
    changed=[]
    def record(identity,response):
        if write_result(identity,response,publish_now=publish_now):
            changed.append(Path('results')/(identity+'.json'))
    for path,receipt in pending:
        identity=path.stem
        if receipt.get("operation")==FOLDER_OPERATION:
            expected=github_bridge.folder_operation_request_id({"id":identity})
            binding=receipt.get("result")
            if (not isinstance(binding,dict) or binding.get("id")!=expected or
                binding.get("action") not in ("prepare","restore")):
                record(identity,dict(receipt,ok=False,status="uncertain",error="Original folder operation binding unavailable"))
                continue
            try:
                job=run({"op":"pc_folder_operation_status","params":{"operation_id":expected}},key)
            except Exception as exc:
                if "404" in str(exc):
                    record(identity,dict(receipt,ok=False,status="uncertain",
                        error="Original folder receipt unavailable; no replay"))
                continue
            if (not isinstance(job,dict) or job.get("id")!=expected or job.get("action")!=binding["action"]):
                record(identity,dict(receipt,ok=False,status="uncertain",error="Folder receipt identity mismatch"));continue
            state=job.get("state")
            if state not in ("completed","failed","cancelled","outcome_unknown") or job.get("worker_active") is not False:
                continue
            evidence=job.get("result")
            verified=False
            if state=="completed" and isinstance(evidence,dict) and evidence.get("verified") is True:
                from pathlib import PureWindowsPath, PurePosixPath
                from .folder_bundle import segment
                try:
                    root=segment(evidence["root"])
                    files,dirs,size=(evidence[k] for k in ("files","directories","bytes"))
                    if (any(type(x) is not int for x in (files,dirs,size)) or files<0 or dirs<1 or
                        files+dirs>4097 or not 0<=size<=(1<<53)-1 or job.get("phase_bytes")!=size):
                        raise ValueError("Invalid folder counts")
                    field="bundle_path" if binding["action"]=="prepare" else "restored_path"
                    output=evidence[field]
                    if not isinstance(output,str) or not 1<=len(output)<=4096 or any(ord(c)<32 or ord(c)==127 for c in output):
                        raise ValueError("Invalid folder output")
                    path_type=PureWindowsPath if PureWindowsPath(output).drive else PurePosixPath
                    target=path_type(output)
                    if not target.is_absolute() or ".." in target.parts:
                        raise ValueError("Output must be an absolute authorized path")
                    if binding["action"]=="prepare":
                        bundle_digest=evidence.get("bundle_sha256")
                        if (target.name!="Control-"+expected+".control-folder.zip" or
                            type(evidence.get("bundle_bytes")) is not int or
                            not max(1,size)<=evidence["bundle_bytes"]<=(1<<53)-1 or
                            not isinstance(bundle_digest,str) or not re.fullmatch(r"[a-f0-9]{64}",bundle_digest)):
                            raise ValueError("Prepared archive identity differs")
                    elif target.name!=root:
                        raise ValueError("Restored root differs")
                    verified=True
                except (KeyError,TypeError,ValueError):
                    verified=False
            terminal="complete" if verified else "error" if state in ("failed","cancelled") else "uncertain"
            record(identity,dict(receipt,ok=verified,status=terminal,
                result={"id":expected,"action":binding["action"],"state":state,
                        "receipt":evidence if verified else None},
                error="" if verified else "Folder publication not verified; inspect original destination"))
            continue
        if receipt.get("operation") in COMMAND_OPERATIONS:
            operation=receipt["operation"]
            binding=receipt.get("result")
            expected=native_command_id(identity,operation)
            if (not isinstance(binding,dict) or binding.get("id")!=expected or
                    not isinstance(binding.get("request_fingerprint"),str) or
                    not re.fullmatch(r"[a-f0-9]{64}",binding["request_fingerprint"])):
                record(identity,dict(receipt,ok=False,status="uncertain",
                    error="Original native command binding unavailable; no replay"))
                continue
            try:
                probe=({"op":"pc_script_batch_status","params":{"batch_id":expected}} if operation==SCRIPT_BATCH
                       else {"op":"pc_job_status","params":{"job_id":expected}})
                job=run(probe,key)
            except urllib.error.HTTPError as exc:
                if exc.code==404:
                    # Exact claim may not have reached the API. Do not retry
                    # the original mutation or invent a completed result.
                    record(identity,dict(receipt,ok=False,status="uncertain",
                        error="Original native command receipt unavailable; no replay"))
                continue
            except Exception:
                continue
            if (not isinstance(job,dict) or job.get("id")!=expected or
                    job.get("durable_contract")!=1 or
                    job.get("request_fingerprint")!=binding["request_fingerprint"]):
                record(identity,dict(receipt,ok=False,status="uncertain",
                    error="Native command identity or fingerprint mismatch"))
                continue
            if operation==SCRIPT_BATCH:
                terminal,children=batch_outcome(binding,job)
                if terminal=="pending":continue
                verified=terminal=="complete"
                record(identity,dict(receipt,ok=verified,status=terminal,
                    result={**binding,"phase":job.get("phase"),"children":children},
                    error="" if verified else "Native batch did not establish all child completions"))
                continue
            phase=job.get("phase")
            if phase in ("claimed","recording","running"):
                continue
            code=job.get("exit_code")
            verified=(phase=="finished" and job.get("status")=="finished" and
                      type(code) is int and code==0 and job.get("stop_requested") is False)
            known_failure=(phase in ("failed","cancelled") or
                           phase=="finished" and type(code) is int and code!=0)
            terminal="complete" if verified else "error" if known_failure else "uncertain"
            record(identity,dict(receipt,ok=verified,status=terminal,
                result={**binding,"phase":phase,"exit_code":code if type(code) is int else None,
                        "output_tail":str(job.get("output",""))[-1600:]},
                error="" if verified else "Native command did not establish successful completion"))
            continue
        if receipt.get('status')=='running':
            if receipt.get('operation') in RESUME_OPERATIONS:
                record(identity,_uncertain_resume(receipt))
                continue
            # Only precommitted transfer protocols have exact native IDs
            # before dispatch. Other interrupted operations are never replayed.
            operation=receipt.get('operation')
            expected=(github_bridge.batch_transfer_request_id({"id":identity})
                if operation=="phone_transfer_batch_start" else
                github_bridge.forward_transfer_request_id({"id":identity}))
            remote=receipt.get('result',{})
            if (operation not in PRECOMMITTED_TRANSFER_OPERATIONS or not isinstance(remote,dict)
                    or remote.get('id')!=expected):
                record(identity,dict(receipt,ok=False,status='uncertain',
                    error='Previous Control worker stopped before a durable job receipt'))
                continue
        remote=receipt.get('result',{})
        ident=remote.get('id','') if isinstance(remote,dict) else ''
        # For an existing accepted single-file receipt use its actual native
        # ID. Re-deriving it with a newer worker can lose a legacy delivery.
        if not _native_id(ident):
            record(identity,dict(receipt,ok=False,status='uncertain',
                error='Native job identifier unavailable'))
            continue
        if receipt.get("operation")=="phone_transfer_batch_start" and (
            ident!=github_bridge.batch_transfer_request_id({"id":identity}) or remote.get("kind")!="batch" or
            remote.get("direction") not in ("pc_to_phone","phone_to_pc") or
            type(remote.get("files_total")) is not int or not 1<=remote["files_total"]<=64):
            record(identity,dict(receipt,ok=False,status="uncertain",error="Original batch binding unavailable"))
            continue
        transfer=receipt.get('operation') in TRANSFER_OPERATIONS
        try:
            if transfer:
                job=run({'op':'phone_transfer_status','params':{'transfer_id':ident}},key)
            else:
                job=run({'op':'pc_job_status','params':{'job_id':ident}},key)
        except Exception as exc:
            # A native ID or timeout description can itself contain "404".
            # Only a real HTTP 404 proves that a transfer lookup failed.
            missing=(isinstance(exc,urllib.error.HTTPError) and exc.code==404
                     if transfer else '404' in str(exc) or 'Unknown job' in str(exc))
            if missing:
                record(identity,dict(receipt,ok=False,status='uncertain',
                    error=('Original native transfer receipt unavailable; no new transfer dispatched'
                           if transfer else
                           'Agent restarted and lost job state; inspect saved build artifacts')))
                continue
            # A transient query failure for an old job must not starve fresh
            # commands. Keep its accepted receipt and revisit on rotation.
            print('Native job reconciliation deferred:',type(exc).__name__,flush=True)
            continue
        if transfer:
            if not isinstance(job,dict) or job.get("id")!=ident:
                # A status for some other job is not progress. Preserve only
                # a well-formed conflicting ID as evidence, never its body.
                conflict=dict(receipt,ok=False,status="uncertain",
                    error="Native transfer status identity mismatch; no replay")
                if isinstance(job,dict) and _native_id(job.get("id")):
                    conflict["unverified_status_id"]=job["id"]
                record(identity,conflict)
                continue
            state=job.get('state')
            if receipt.get("operation")=="phone_transfer_batch_start":
                if job.get("worker_active") is not False or state not in ("completed","failed","cancelled","outcome_unknown"):continue
                try:summary=_batch_summary(job,remote)
                except (TypeError,ValueError,KeyError):
                    record(identity,dict(receipt,ok=False,status="uncertain",
                        error="Batch receipt inconsistent; no verified aggregate completion"))
                    continue
                verified=state=="completed"
                terminal="complete" if verified else "error" if state in ("failed","cancelled") else "uncertain"
                record(identity,dict(receipt,ok=verified,status=terminal,
                    result={"id":ident,"kind":"batch","direction":remote["direction"],"state":state,**summary},
                    error="" if verified else "Batch stopped before every file was verified; inspect child receipts"))
                continue
            if state=='outcome_unknown' and job.get('worker_active') is not False:continue
            if state not in ('completed','failed','cancelled','outcome_unknown'):continue
            result=job.get('result')
            common=(state=='completed' and isinstance(result,dict) and
                result.get('verified') is True and type(result.get('size')) is int and
                type(job.get('size')) is int and type(job.get('bytes_sent')) is int and
                0<=result['size']==job['size']==job['bytes_sent'] and
                isinstance(result.get('sha256'),str) and
                re.fullmatch('[a-f0-9]{64}',result['sha256']) is not None)
            reverse=receipt.get('operation') in REVERSE_OPERATIONS
            if reverse:
                verified=bool(common and job.get('direction')=='phone_to_pc' and
                    result.get('direction')=='phone_to_pc' and
                    result.get('sha256')==job.get('sha256') and
                    isinstance(result.get('name'),str) and result['name']==job.get('pc_name') and
                    result['name'] not in ('','.','..') and not re.search(r'[/\\\\:\x00-\x1f]',result['name']))
            else:
                verified=bool(common and job.get('direction')=='pc_to_phone' and
                    result.get('direction','pc_to_phone')=='pc_to_phone' and
                    result.get('sha256')==job.get('sha256') and
                    isinstance(result.get('name'),str) and result['name'] not in ('','.','..') and
                    not any(c in result['name'] for c in ('/','\\',':')) and
                    not any(ord(c)<32 or ord(c)==127 for c in result['name']) and
                    result.get('location')=='Downloads/Asterion Control/'+result['name'] and
                    isinstance(result.get('android_uri'),str) and result['android_uri'].startswith('content://'))
            terminal='complete' if verified else ('error' if state in ('failed','cancelled') else 'uncertain')
            record(identity,dict(receipt,ok=verified,status=terminal,
                result={'id':ident,'state':state,'receipt':result if verified else None},
                error='' if verified else 'Native transfer '+state+'; no verified publication'))
            continue
        if not isinstance(job,dict) or job.get('status')!='finished':continue
        if job.get('id')!=ident:
            record(identity,dict(receipt,ok=False,status='uncertain',error='Native command status identity mismatch'))
            continue
        code=job.get('exit_code')
        if type(code) is not int:
            record(identity,dict(receipt,ok=False,status='uncertain',error='Native command exit code unverified'))
            continue
        good=code==0 and job.get('phase')!='cancelled' and job.get('stop_requested') is not True
        record(identity,dict(receipt,ok=good,
            status='complete' if good else 'error',
            result={'id':ident,'exit_code':code,
                    'output_tail':str(job.get('output',''))[-1600:]},
            error='' if good else 'Native Control command exited unsuccessfully'))
    return changed


def git(*args,timeout=60,env=None):
    p=subprocess.run(['git',*args],cwd=ROOT if ROOT.is_dir() else None,
        text=True,capture_output=True,timeout=timeout,check=False,env=env)
    if p.returncode:
        raise RuntimeError('Git transport error '+str(p.returncode)+': '+(p.stderr or p.stdout)[-450:])
    return p.stdout.strip()

def preserve_dirty_receipts():
    """Preserve local result journals before a fetch/rebase, never reset them.

    A finished Windows job can update an already-tracked accepted receipt. If
    the process restarts before publishing it, git rebase otherwise refuses
    to start and the supervisor repeatedly launches an unusable worker.
    """
    # The shared git() helper strips leading whitespace. Porcelain's first
    # column can be a space (e.g. " M results/foo.json"), so read raw output.
    probe=subprocess.run(['git','status','--porcelain','--untracked-files=all'],
        cwd=ROOT,text=True,capture_output=True,timeout=60,check=False)
    if probe.returncode:
        raise RuntimeError('Unable to inspect local bridge receipts: '+probe.stderr[-300:])
    status=probe.stdout
    candidates=[]
    for row in status.splitlines():
        flags,path=row[:2],row[3:]
        # Unrelated untracked files do not need intervention.
        # Keep incomplete atomic journal markers (.pending) and other
        # untracked auxiliary files untouched; only JSON receipts are synced.
        if flags=='??' and not (path.startswith('results/') and path.endswith('.json')):
            continue
        if (flags not in (' M','M ','MM','??','A ','AM') or
            not path.startswith('results/') or not path.endswith('.json') or
            not NAME.fullmatch(Path(path).stem)):
            raise RuntimeError('Unsafe local bridge change; left untouched: '+path[:160])
        candidate=ROOT/path
        try:
            value=json.loads(candidate.read_text(encoding='utf8'))
            if value.get('id')!=candidate.stem or not isinstance(value.get('status'),str):
                raise ValueError('Result identity/status mismatch')
        except (OSError,ValueError,AttributeError) as exc:
            raise RuntimeError('Invalid local result; left untouched: '+path) from exc
        candidates.append((path,candidate))
    if not candidates:return 0
    # The existing Git object store is the durable journal. Do not duplicate
    # receipts into an extra PC directory; commit before moving any ref.
    git('add','--',*[path for path,_ in candidates])
    git('-c','user.name=Asterion Control',
        '-c','user.email=asterion-control@users.noreply.github.com',
        'commit','--quiet','-m','Recover durable local Asterion Control result receipts')
    print('Bridge preserved',len(candidates),'dirty receipt(s) before remote sync',flush=True)
    return len(candidates)


def recover_interrupted_rebase():
    """Preserve committed receipt history before aborting a failed Git rebase.

    An interrupted rebase can leave .git/rebase-merge across worker restarts.
    Until cleared, every new startup fails before command polling begins.
    No original command is rerun; local commits remain under a recovery ref.
    """
    markers=[ROOT/'.git'/'rebase-merge',ROOT/'.git'/'rebase-apply']
    if not any(p.exists() for p in markers):
        return False
    branch_head=git('rev-parse','refs/heads/main')
    git('update-ref','refs/asterion-recovery/aborted-'+branch_head[:16],branch_head)
    git('rebase','--abort')
    if any(p.exists() for p in markers):
        raise RuntimeError('Git rebase metadata still present after safe abort')
    return True


def _compact_unpublished_receipts():
    """Reconcile divergent receipt commits using the existing Git object store.

    Create the complete replacement tree and commit BEFORE moving the worktree.
    The original commit remains under a recovery ref. No external receipt
    directory, checkout, or backup repository is created.
    """
    original=git('rev-parse','HEAD')
    remote=git('rev-parse','origin/main')
    git('update-ref','refs/asterion-recovery/unpublished-'+original[:16],original)
    changes=sorted(set(p.strip() for p in
        git('log','--format=','--name-only',remote+'..'+original).splitlines()
        if p.strip()))
    if not changes or any(not p.startswith('results/') or
                          not p.endswith('.json') or
                          not NAME.fullmatch(Path(p).stem) for p in changes):
        raise RuntimeError('Unpublished non-receipt commit; refusing worktree reset')
    # Unrelated upstream receipts must obey the same fence as a fast-forward.
    # Locally changed paths are validated against the chosen result below.
    verify_upstream_receipts(remote,exclude=changes)
    terminal=TERMINAL_RECEIPTS
    restore={}
    for relative in changes:
        path=ROOT/relative
        if not path.is_file():
            raise RuntimeError('Unpublished receipt missing; refusing reset: '+relative)
        local=read_receipt(path)
        # Compare the worktree to its retained Git object; only the exact
        # committed receipt may enter the replacement tree.
        if digest(local)!=digest(_read_upstream_receipt(original,relative)):
            raise ReceiptConflict("Uncommitted receipt differs from retained object")
        chosen=local
        if git('ls-tree','-r','--name-only',remote,'--',relative)==relative:
            existing=_read_upstream_receipt(remote,relative)
            if existing['status'] in terminal:
                if local['status'] in terminal:
                    compatible(existing,local)
                else:
                    compatible(local,existing)
                chosen=existing
            elif local['status'] not in terminal and (
                    existing['status']=='accepted' and local['status']=='running' or
                    existing['status']==local['status']):
                compatible(local,existing)
                chosen=existing
            else:
                compatible(existing,local)
            receipt_history().check(chosen)
            if chosen is existing:
                continue
        else:
            receipt_history().check(chosen)
        restore[relative]=git('rev-parse',original+':'+relative)
    # Use one transient index INSIDE the existing Git metadata. Its contents
    # are reconstructable; an interrupted run leaves HEAD and receipts intact.
    index=Path(git('rev-parse','--absolute-git-dir'))/'asterion-reconcile-index'
    env=dict(os.environ,GIT_INDEX_FILE=str(index))
    try:
        index.unlink(missing_ok=True)
        index.with_name(index.name+'.lock').unlink(missing_ok=True)
        git('read-tree',remote,env=env)
        for relative,blob in restore.items():
            git('update-index','--add','--cacheinfo','100644,'+blob+','+relative,env=env)
        tree=git('write-tree',env=env)
        if tree==git('rev-parse',remote+'^{tree}'):
            replacement=remote
        else:
            replacement=git('-c','user.name=Asterion Control',
                '-c','user.email=asterion-control@users.noreply.github.com',
                'commit-tree',tree,'-p',remote,'-m','Reconcile preserved Control receipts',env=env)
        # Commit and original recovery ref are both durable before reset.
        git('reset','--hard',replacement)
        receipt_history().scan()
    finally:
        index.unlink(missing_ok=True)
        index.with_name(index.name+'.lock').unlink(missing_ok=True)
    return len(restore)


def _read_upstream_receipt(tree,relative):
    """Validate an exact regular Git blob without trusting its path or extent."""
    from .bridge_receipt_history import MAX_RECEIPT_BYTES, validate
    entry=git('ls-tree','-r',tree,'--',relative)
    try:
        meta,name=entry.split('\t',1)
        mode,kind,oid=meta.split()
        if name!=relative or mode!='100644' or kind!='blob':
            raise ValueError("Unexpected receipt object type")
        if int(git('cat-file','-s',oid))>MAX_RECEIPT_BYTES:
            raise ValueError("Receipt exceeds retained transport extent")
        raw=subprocess.run(['git','cat-file','blob',oid],cwd=ROOT,
                           check=True,capture_output=True,timeout=30).stdout
        if len(raw)>MAX_RECEIPT_BYTES:
            raise ValueError("Receipt exceeds retained transport extent")
        return validate(Path(relative).stem,json.loads(raw))
    except (ValueError,TypeError) as exc:
        raise ReceiptConflict("Malformed or non-regular upstream receipt") from exc


def verify_upstream_receipts(remote,*,exclude=()):
    """Validate changed live-tree receipts before installing an upstream tree.

    Deletions do not authorize replay: the durable local index already holds
    their identities. Conflicting replacements leave the prior HEAD intact.
    """
    excluded=set(exclude)
    for row in git('diff','--name-status','--no-renames','HEAD',remote,'--','results').splitlines():
        fields=row.split('\t')
        if len(fields)!=2:raise ReceiptConflict("Unexpected upstream receipt change")
        kind,relative=fields
        if relative in excluded:
            continue
        if not relative.startswith('results/') or not relative.endswith('.json') or not NAME.fullmatch(Path(relative).stem):
            continue
        target=ROOT/relative
        if kind=='D':continue
        incoming=_read_upstream_receipt(remote,relative)
        if target.is_file() and not compatible(read_receipt(target),incoming):
            if digest(read_receipt(target))!=digest(incoming):
                raise ReceiptConflict("Upstream receipt regressed; retained current HEAD")
        # A previous terminal tombstone also protects a later re-created file.
        receipt_history().check(incoming)


def sync_remote():
    """Converge receipts and record the time the origin confirmed a publication.

    The next ordinary heartbeat flushes this field. Do not equate a clean poll,
    a local commit, or yielding to a competing terminal with our publication.
    This is transport evidence, not a native execution or delivery receipt.
    Return whether a merged upstream tree could invalidate a queue snapshot.
    """
    merged=False
    recover_interrupted_rebase()
    history=receipt_history()
    history.recover_pending()
    history.scan()  # index before a fetch can remove or replace a retained receipt
    preserve_dirty_receipts()
    for attempt in range(10):
        git('fetch','--quiet','origin','main')
        unpublished=int(git('rev-list','--count','origin/main..HEAD'))
        if not unpublished:
            verify_upstream_receipts('origin/main')
            git('merge','--ff-only','origin/main')
            history.scan()
            # Only a failed push reaches a subsequent attempt. The fresh
            # fetch now proves the exact previously attempted local tip is
            # already in origin/main; a lost reply needs no second push.
            if attempt:
                HEALTH_STATE["last_publish_utc"]=_utc_now()
            return True  # The fast-forward can include other writers' work.
        # Even fast-forward publication must never upload arbitrary local files.
        changed=git('log','--format=','--name-only','origin/main..HEAD').splitlines()
        paths={p.strip() for p in changed if p.strip()}
        if not paths or any(not p.startswith('results/') or not p.endswith('.json') or
                            not NAME.fullmatch(Path(p).stem) for p in paths):
            raise RuntimeError('Unpublished non-receipt commit; refusing publication')
        # Normal publishing is a fast-forward. Only reconcile if another
        # project actually advanced the remote after our base snapshot.
        if int(git('rev-list','--count','HEAD..origin/main')):
            _compact_unpublished_receipts()
            merged=True
            if int(git('rev-list','--count','origin/main..HEAD'))==0:
                return True
        try:
            git('push','--quiet','origin','HEAD:main')
        except RuntimeError:
            if attempt==9:
                raise
            time.sleep(min(10,1+attempt))
        else:
            HEALTH_STATE["last_publish_utc"]=_utc_now()
            return merged


def setup():
    ROOT.parent.mkdir(parents=True,exist_ok=True)
    if not (ROOT/'.git').exists():
        git('clone','--quiet','--depth','1','--single-branch',
            '--branch','main',URL,str(ROOT),timeout=120)
    remote=git('remote','get-url','origin').rstrip('/')
    if remote.lower()!=URL.lower():
        raise RuntimeError('Unexpected bridge remote: refusing to execute')
    sync_remote()

def publish(paths):
    """Publish receipts through the same conflict-safe convergence as startup.

    A direct git rebase here previously stranded the relay in rebase-merge
    whenever independent Asterion projects published competing receipts.
    Converge via the validated receipt-preserving algorithm instead; no
    command is executed a second time after a failed publication.
    Return whether a merged upstream tree may require a new backlog count.
    """
    git('add','--',*[str(p) for p in paths])
    if not git('diff','--cached','--name-only'):
        return False
    git('-c','user.name=Asterion Control','-c','user.email=asterion-control@users.noreply.github.com',
        'commit','--quiet','-m','Asterion Control private bridge results')
    return sync_remote()

def write_result(identity,response,*,publish_now=True):
    folder=ROOT/'results';folder.mkdir(exist_ok=True)
    target=folder/(identity+'.json')
    if not NAME.fullmatch(identity) or not isinstance(response,dict) or response.get("id")!=identity:
        raise ValueError("Invalid result identity")
    if target.exists():
        if response.get("status")=="running":
            return False
        try:
            previous=json.loads(target.read_text("utf8"))
        except (OSError,ValueError) as exc:
            raise RuntimeError("Corrupt retained receipt; no replacement") from exc
        if not isinstance(previous,dict) or previous.get("id")!=identity:
            raise RuntimeError("Retained receipt identity differs")
        if previous.get("status") in TERMINAL_RECEIPTS:
            return False
        if previous.get("status") not in ("running","accepted"):
            raise RuntimeError("Unrecognized retained receipt; no replacement")
        digest=previous.get("bridge_fingerprint")
        if digest:
            if response.get("bridge_fingerprint",digest)!=digest:
                raise RuntimeError("Bridge request fingerprint differs")
            response=dict(response,bridge_fingerprint=digest)
    if response.get("status") not in TERMINAL_RECEIPTS|{"running","accepted"}:
        raise ValueError("Unrecognized receipt transition")
    # Save a durable local in-flight marker BEFORE the native side effect.
    # Do not publish the intermediate "running" state: that used to require
    # an entire extra GitHub commit, fetch/rebase and push for every action.
    history=receipt_history()
    if response['status']=='running' and identity in history.blocked([identity]):
        return False
    pending=folder/(identity+'.pending')
    with pending.open('x',encoding='utf8') as out:
        out.write(json.dumps(response,ensure_ascii=False,separators=(',',':')))
        out.flush()
        os.fsync(out.fileno())
    fsync_directory(folder)
    if not history.observe(response,reserve=response['status']=='running'):
        # Preserve unexpected competing admission evidence; never dispatch.
        raise ReceiptConflict('Bridge identity already reserved')
    os.replace(pending,target)
    fsync_directory(folder)
    if response.get('status') in TERMINAL_RECEIPTS:
        health(HEALTH_STATE['phase'],last_local_receipt_utc=_utc_now())
    if publish_now:
        publish([Path('results')/(identity+'.json')])
    return True


def recover_unpublished():
    """Publish complete local receipts after a failed push, never replay them.

    Any unfinished local "running" receipt is handled by reconcile_jobs()
    and is marked uncertain without replaying a potentially executed action.
    """
    # Do not use git(): it calls .strip(), which removes the first leading
    # status-column space in porcelain output. A single modified result then
    # becomes "M results/...", and slicing row[3:] silently drops the "r".
    # That strands a completed receipt after a failed publish/restart.
    probe=subprocess.run(
        ['git','status','--porcelain=v1','--untracked-files=all','--','results'],
        cwd=ROOT,text=True,capture_output=True,timeout=60,check=False)
    if probe.returncode:
        raise RuntimeError('Unable to inspect unpublished result receipts: '+
                           (probe.stderr or probe.stdout)[-300:])
    changes=probe.stdout
    ready=[]
    for row in changes.splitlines():
        path=row[3:]
        if not path.startswith('results/') or not path.endswith('.json'):
            continue
        candidate=Path(path)
        if not NAME.fullmatch(candidate.stem):
            continue
        try:
            receipt=json.loads((ROOT/candidate).read_text(encoding='utf8'))
        except (ValueError,OSError):
            continue
        # A modified local filename is not sufficient authorization to
        # publish a result. Require the exact immutable command identity and
        # known terminal status; never turn a malformed/unknown receipt into
        # apparent success or re-execute its originating phone operation.
        if not isinstance(receipt,dict) or receipt.get('id')!=candidate.stem:
            continue
        if receipt.get('status') not in ('complete','error','uncertain',
                                         'failed','skipped'):
            continue
        ready.append(candidate)
    if ready:
        publish(ready)
    return len(ready)

def pending_in(folder,recorded=None):
    """Return only unknown commands; never replay a recorded running/error receipt."""
    results=ROOT/'results'
    results.mkdir(exist_ok=True)
    if not folder.is_dir():return []
    # One directory enumeration rather than a separate filesystem existence
    # lookup for every historical command. Durable receipts still gate replay.
    if recorded is None:recorded={p.name for p in results.glob('*.json')}|{p.stem+'.json' for p in results.glob('*.pending')}
    candidates=[p for p in sorted(folder.glob('*.json'))
                if NAME.fullmatch(p.stem) and p.name not in recorded]
    blocked=receipt_history().blocked(p.stem for p in candidates)
    return [p for p in candidates if p.stem not in blocked]

def entries():
    """Explicit active queue survives first-start legacy-command migration.

    An older REST relay may have left ambiguous root-level commands. New,
    explicitly authorized Control commands use commands/active and are never
    preemptively classified as a pre-migration replay.
    """
    history=receipt_history()
    history.recover_pending()
    history.scan()
    commands=ROOT/'commands'
    chosen=[];seen=set()
    recorded={p.name for p in (ROOT/'results').glob('*.json')}|{p.stem+'.json' for p in (ROOT/'results').glob('*.pending')}
    for file in pending_in(commands/'active',recorded)+pending_in(commands,recorded):
        if file.stem in seen:continue
        chosen.append(file)
        seen.add(file.stem)
    return chosen

def migrate():
    if STAMP.exists():return
    # Never replay unknown previous jobs left by the failing REST relay.
    paths=[]
    # Explicit owner reauthorization in commands/active takes precedence over
    # an older root-level request with the same immutable checkpoint ID.
    authorized={p.stem for p in pending_in(ROOT/'commands'/'active')}
    for request in pending_in(ROOT/'commands'):
        if request.stem in authorized:continue
        if write_result(request.stem,{'id':request.stem,'ok':False,'status':'skipped',
            'error':'Previous relay stalled; resubmit this command.'},publish_now=False):
            paths.append(Path('results')/request.name)
    if paths:publish(paths)
    STAMP.write_text('migrated',encoding='utf8')

def cycle(key):
    health('syncing',inflight_id=None)
    try:
        sync_remote()
        # Publication recovery can import newer terminal receipts.
        recover_unpublished()
    except Exception:
        # Remote authority unavailable: no new admission. Exact read-only
        # native reconciliation remains independent of Git access, and any
        # terminal receipt stays local until a future acknowledged push.
        try:
            ensure_agent(key)
        except Exception:
            health('retrying',git_sync_state='unavailable',windows_api_state='unavailable')
        else:
            health('retrying',git_sync_state='unavailable',windows_api_state='available')
            reconcile_jobs(key,reconcile_slice(outstanding_jobs()),publish_now=False)
        raise
    tasks=entries()
    unfinished=outstanding_jobs()
    health('syncing',last_sync_utc=_utc_now(),git_sync_state='available',
           pending_count=len(tasks)+len(unfinished))
    api=None
    if tasks or unfinished:
        try:
            api=ensure_agent(key)
        except Exception:
            health('idle',windows_api_state='unavailable')
        else:
            health('idle',windows_api_state='available')
    health('idle',consecutive_errors=0,error_kind=None)
    # Coalesce finished historical jobs with new command results into a single
    # Git publication. A failed publication is still recovered on next sync.
    turn=reconcile_slice(unfinished) if api is not None else []
    batch=reconcile_jobs(key,turn,publish_now=False) if turn else []
    pending_count=len(tasks)+len(unfinished)-len(batch)
    processed=0
    for request in tasks:
        if processed>=12:break
        identity=request.stem
        # Parse one immutable command snapshot before persisting its in-flight
        # marker. No native side effects take place until the marker succeeds.
        marker={'id':identity,'ok':False,'status':'running'}
        task=None
        parse_error=None
        try:
            task=json.loads(request.read_text('utf8'))
            if not isinstance(task,dict) or task.get('id')!=identity or not isinstance(task.get('op'),str):
                raise ValueError('Invalid request identity')
            marker['bridge_fingerprint']=fingerprint(task)
            if task['op']==PC_COMMAND:
                marker.update(operation=PC_COMMAND,result=github_bridge.pc_command_binding(task))
            elif task['op'] in SCRIPT_OPS:
                marker.update(operation=task['op'],result=script_binding(identity,task['op'],task.get("params",{})))
            elif task['op']=='phone_transfer_start':
                native_id=github_bridge.forward_transfer_request_id(task)
                marker.update(operation='phone_transfer_start',result={'id':native_id})
            elif task["op"] in RESUME_OPERATIONS:
                params=task.get("params")
                if not isinstance(params,dict) or not _native_id(params.get("transfer_id")):
                    raise ValueError("Invalid retained transfer identity")
                marker.update(operation=task["op"],result={"id":params["transfer_id"]})
            elif task['op']=="phone_transfer_batch_start":
                body=github_bridge.batch_transfer_body(task)
                marker.update(operation=task['op'],result={"id":body["request_id"],"kind":"batch",
                    "direction":body["direction"],"files_total":len(body.get("paths") or body["export_ids"])})
            elif task['op']==FOLDER_OPERATION:
                body=github_bridge.folder_operation_body(task)
                marker.update(operation=FOLDER_OPERATION,result={"id":body["request_id"],"action":body["action"]})
        except Exception as exc:
            parse_error=exc
        # A dead Windows API cannot claim Windows work. Phone-native routes
        # already use the original paired WSS/LAN transport independently.
        if parse_error is None:
            op=task["op"]
            if api is None and op not in github_bridge.PHONE_NATIVE:
                continue
            if op in COMMAND_OPERATIONS and api.get("durable_command_contract")!=1:
                continue
            if op in SCRIPT_OPS and api.get("durable_script_contract")!=1:
                continue
        health('processing',inflight_id=identity)
        # This receipt prevents replay after crashes but is not a success claim.
        if not write_result(identity,marker,publish_now=False):
            # Even an unexpectedly discovered receipt must suppress dispatch.
            health('idle',inflight_id=None)
            continue
        started=time.monotonic()
        try:
            if parse_error is not None:raise parse_error
            response=run(task,key)
            health('processing',last_dispatch_utc=_utc_now(),inflight_id=identity)
            transfer=task['op'] in TRANSFER_OPERATIONS
            folder=task['op']==FOLDER_OPERATION
            asynchronous=task['op'] in COMMAND_OPERATIONS or transfer or folder
            expected=FOLDER_STATES if folder else TRANSFER_STATES if transfer else frozenset(("running",))
            observed=response.get("id") if isinstance(response,dict) else None
            phase=response.get("state" if folder else "status") if isinstance(response,dict) else None
            accepted=(asynchronous and isinstance(phase,str) and phase in expected and _native_id(observed)
                and (task['op'] not in REVERSE_OPERATIONS or response.get('direction')=='phone_to_pc'))
            if accepted and task["op"] in ("phone_transfer_start","phone_transfer_resume"):
                accepted=response.get("direction","pc_to_phone")=="pc_to_phone"
            if "result" in marker and _native_id(observed) and observed!=marker["result"]["id"]:
                accepted=False
                if transfer:
                    # Do not silently discard a different native ID or trust
                    # it as authority to inspect an unrelated transfer.
                    marker["unverified_ack_id"]=observed
            if task['op'] in COMMAND_OPERATIONS:
                # Even an immediately finished child must be reconciled via
                # its exact independent status, not this submission response.
                binding=marker['result']
                accepted=(isinstance(response,dict) and observed==binding['id'] and
                    response.get('durable_contract')==1 and
                    response.get('request_fingerprint')==binding['request_fingerprint'])
                if accepted:response={**binding,'phase':response.get('phase')}
            if accepted and folder:
                accepted=response.get("action")==marker["result"]["action"]
                if accepted:response={**marker["result"],"state":response["state"]}
            if accepted and marker.get('operation')=="phone_transfer_batch_start":
                accepted=response.get("kind")=="batch" and response.get("direction")==marker["result"]["direction"]
                if accepted:response={**response,**marker["result"]}
            if asynchronous and not accepted:
                if marker.get("operation") in RESUME_OPERATIONS:
                    reply=_uncertain_resume(marker)
                elif marker.get('operation') in PRECOMMITTED_OPERATIONS:
                    reply=dict(marker,error='Start acknowledgement unverified; reconcile original receipt only')
                else:
                    reply={'id':identity,'ok':False,'status':'uncertain',
                           'error':'No durable asynchronous job id from native Control',
                           'result':response}
            else:
                reply={'id':identity,'ok':True,
                       'status':'accepted' if accepted else 'complete',
                       'result':response}
            if accepted and (transfer or folder or task['op'] in COMMAND_OPERATIONS):
                reply['operation']=task['op']
            if not asynchronous and isinstance(response,dict) and response.get('ok') is False:
                reply.update(ok=False,status='error',error='Native operation reported failure')
            reply['elapsed_ms']=round((time.monotonic()-started)*1000)
        except urllib.error.HTTPError as exc:
            reply={'id':identity,'ok':False,'status':'error',
                   'elapsed_ms':round((time.monotonic()-started)*1000),
                   'error':'Native Control HTTP '+str(exc.code),'http_status':exc.code}
            if exc.code in (408,500,502,503,504):
                if marker.get("operation") in RESUME_OPERATIONS:
                    reply=dict(_uncertain_resume(marker),http_status=exc.code,elapsed_ms=reply["elapsed_ms"])
                elif marker.get('operation') in PRECOMMITTED_OPERATIONS:
                    reply=dict(marker,error='Native start response uncertain; reconcile original receipt only',
                               elapsed_ms=reply['elapsed_ms'])
            if exc.code==429:
                # The native capacity check happens before starting the job.
                # Explicit rejection is not an ambiguous transfer or outage.
                reply['retryable']=True
                reply['error_code']='native_capacity_rejected'
        except Exception as exc:
            reply={'id':identity,'ok':False,'status':'error',
                   'elapsed_ms':round((time.monotonic()-started)*1000),
                   'error':str(exc)[:500]}
            if not isinstance(exc,ValueError) or isinstance(exc,json.JSONDecodeError):
                if marker.get("operation") in RESUME_OPERATIONS:
                    reply=dict(_uncertain_resume(marker),elapsed_ms=reply["elapsed_ms"])
                elif marker.get('operation') in PRECOMMITTED_OPERATIONS:
                    reply=dict(marker,error='Native start acknowledgement uncertain; reconcile original receipt only',
                               elapsed_ms=reply['elapsed_ms'])
        if marker.get('bridge_fingerprint'):
            reply['bridge_fingerprint']=marker['bridge_fingerprint']
        # A retained running marker is already durable. Promote it to an
        # accepted-for-observation record (not accepted execution) to allow
        # the same writer's no-overwrite-running contract.
        if reply.get('status')=='running':
            reply=dict(reply,status='accepted',ok=False)
        write_result(identity,reply,publish_now=False)
        health('idle',inflight_id=None)
        batch.append(Path('results')/(identity+'.json'))
        processed+=1
        # Both a confirmed start and an observation-only acknowledgement
        # remain outstanding. Publication is not native completion.
        if reply["status"]!="accepted":pending_count-=1
        print('Asterion Control',identity,reply['status'],flush=True)
    if batch:
        health('publishing',inflight_id=None)
        upstream_merged=publish(batch)
        if upstream_merged:
            # A competing writer advanced the queue during this batch. Show
            # that work now, but dispatch only on the next bounded poll.
            pending_count=len(entries())+len(outstanding_jobs())
        health('idle',pending_count=max(0,pending_count),inflight_id=None)
    return processed

def _run_owned_worker():
    health('starting')
    try:
        health('setup')
        setup()
        migrate()
        secret=local_token()
    except Exception as exc:
        health('startup_error',error_kind=type(exc).__name__)
        # Keep a durable owner-local startup traceback; the Windows launcher
        # reopens stdout/stderr on each retry, erasing previous crash output.
        # Never log tokens, command payloads or phone screenshots.
        try:
            import traceback
            error_file=HEALTH.parent/'control-git-bridge-startup-last-error.log'
            with error_file.open('w',encoding='utf8') as stream:
                stream.write(traceback.format_exc()[-6000:])
        except OSError:
            pass
        raise
    print('Asterion Control private Git transport active; no REST quota',flush=True)
    failures=0
    while True:
        try:
            try:
                with worker_process_lock(DISPATCH_LOCK):
                    processed=cycle(secret)
            except WorkerAlreadyRunning:
                # Supervisor owns admission; never begin a side effect now.
                time.sleep(2)
                continue
            failures=0
            # A short command burst keeps interactive control responsive.
            time.sleep(2 if processed else 3)
        except KeyboardInterrupt:
            health('idle',inflight_id=None)
            return
        except Exception as exc:
            failures+=1
            # Preserve the current inflight_id when an operation is uncertain:
            # the watchdog must never restart/replay a side effect blindly.
            health('retrying',consecutive_errors=failures,
                   error_kind=type(exc).__name__)
            print('Bridge retry:',type(exc).__name__,str(exc)[:180],flush=True)
            time.sleep(min(45,failures*5))

def main():
    try:
        with worker_process_lock(WORKER_LOCK):
            _run_owned_worker()
    except WorkerAlreadyRunning:
        # Never overwrite the real owner's heartbeat or result journal.
        print('Asterion Control relay already owns the queue; duplicate refused',flush=True)

if __name__=='__main__':main()

