"""Bidirectional file transfer through the paired Asterion native agent.

The file bytes travel directly between Windows and Android over the user's
private LAN/VPN. No GitHub, cloud, ADB, Desktop Commander or public URL carries
file content. Files are placed in Android Downloads/Asterion Control via
MediaStore only after a matching SHA-256 checksum is verified.
"""
from __future__ import annotations
import hashlib
import hmac
import json
import base64
import os
import re
import stat
import shutil
import threading
import time
import uuid
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import httpx
from fastapi import HTTPException
from pydantic import BaseModel, Field

from .phone_bridge import load as phone_pairing
from . import folder_bundle, folder_operations, session_journal

from .native_phone_rpc import MAX_TRANSFER_BYTES as TRANSFER_LIMIT

_NATIVE_PHONE_RPC = "http://127.0.0.1:8995/phone/rpc"
MAX_PHONE_EXPORTS = 64
CHUNK = 512 * 1024
# Each round tries the current and alternate paired routes. Pause only after
# both fail transiently, allowing the phone's authenticated relay to reconnect.
_EXPORT_RECOVERY_DELAYS = (0, 0.35, 1.2)
_EXPORT_TRANSIENT_HTTP = {502, 503, 504}
_workers = ThreadPoolExecutor(max_workers=2,thread_name_prefix="asterion-wifi-file")
_guard = threading.RLock()
_jobs: dict[str,dict] = {}
_cancels: dict[str,threading.Event] = {}
_active_sources: dict[str,tuple[str,str]] = {}

class TransferRequest(BaseModel):
    pc_path: str = Field(min_length=1,max_length=2048)
    name: str | None = Field(default=None,max_length=180)
    request_id: str | None = Field(default=None,pattern=r"^[a-f0-9]{32}$")
    # Optional only for existing clients; new owner-reviewed phone sends
    # retain the exact original phone/worker pairing before dispatch.
    scope_pin: str | None = Field(default=None,pattern=r"^[a-f0-9]{64}$")

class ResumeTransferRequest(BaseModel):
    pc_path: str = Field(min_length=1,max_length=2048)

class ExportReceiveRequest(BaseModel):
    export_id: str = Field(pattern=r"^[a-f0-9]{32}$")
    pc_path: str = Field(min_length=1,max_length=2048)

class ExportReceiptRequest(ExportReceiveRequest):
    model_config = {"extra": "forbid"}

class ExportReceiveAdmissionRequest(ExportReceiveRequest):
    # Existing clients may omit all three fields. New phone clients resolve
    # the exact canonical receipt identity before sending any mutation.
    expected_id: str | None = Field(default=None,pattern=r"^[a-f0-9]{32}$")
    destination_parent_key: str | None = Field(default=None,pattern=r"^[a-f0-9]{64}$")
    scope_pin: str | None = Field(default=None,pattern=r"^[a-f0-9]{64}$")


def _name(value: str) -> str:
    if not value or len(value)>180 or value in (".","..") or value.startswith(".") or any(
        c in value for c in ("/","\\",":","\0")) or any(ord(c)<32 or ord(c)==127 for c in value):
        raise HTTPException(422,"Unsafe Android destination filename")
    return value

def _require_android_name_extent(name: str) -> None:
    # TransferStore.filename uses Java String.length(), not a code-point
    # count. Apply its limit to new sends, not historical receipt readback.
    try:
        units=len(name.encode("utf-16-le"))//2
    except UnicodeEncodeError as exc:
        raise HTTPException(422,"Invalid character in Android destination filename") from exc
    if units>180:
        raise HTTPException(422,"Shorten the Android filename. Some characters count twice toward the 180-character limit.")

def _pairing_key(paired:dict)->str:
    return hashlib.sha256(paired["token"].encode()).hexdigest()

def _forward_scope_pin(key,pairing_key,worker_key):
    return hashlib.sha256(("phone-transfer-forward-scope/1\0"+key+"\0"+pairing_key+"\0"+worker_key).encode()).hexdigest()


def _require_forward_scope(data,pairing_key,worker_key):
    if data.scope_pin is not None and (data.request_id is None or not isinstance(worker_key,str)
            or not re.fullmatch(r"[a-f0-9]{64}",worker_key)
            or not hmac.compare_digest(data.scope_pin,_forward_scope_pin(data.request_id,pairing_key,worker_key))):
        raise HTTPException(409,"Original reviewed transfer pairing changed; nothing submitted")


def _source_key(source:Path,name:str)->str:
    # Private path binding, not a persisted raw path or credential.
    return hashlib.sha256((os.path.normcase(str(source.resolve()))+"\0"+name).encode("utf-8")).hexdigest()

def _paired_receipt(record:dict,paired:dict)->bool:
    return record.get("pairing_key")==_pairing_key(paired)

def _committed_completion(key,candidate):
    # A storage error can arrive after COMMIT. Never advance an intermediate
    # phase on this path: only recover the exact, already published result.
    if candidate.get("state")!="completed" or candidate.get("id")!=key:
        return False
    try:
        saved=session_journal.get_transfer_receipt(key)
        expected=dict(candidate,worker_active=False,source="durable_transfer_receipt")
        # Python dict equality alone conflates booleans, integers and floats.
        return (json.dumps(saved,sort_keys=True,allow_nan=False)==json.dumps(expected,sort_keys=True,allow_nan=False)
                and _retained_publication_verified(saved,candidate.get("direction","pc_to_phone")))
    except Exception:
        return False


def _update(key: str, **values):
    with _guard:
        row=_jobs[key]
        candidate=dict(row,**values,updated_at=time.time())
        try:
            durable=session_journal.save_transfer_receipt(candidate)
        except Exception:
            if _committed_completion(key,candidate):
                row.update(candidate)
                return
            row.update(state="outcome_unknown",error="Transfer receipt persistence failed")
            raise RuntimeError("Transfer outcome uncertain: receipt persistence failed")
        # Durable monotonic receipt wins if a concurrent observation already
        # committed a more advanced or terminal state.
        if durable.get("state")!=candidate.get("state") or durable.get("bytes_sent")!=candidate.get("bytes_sent"):
            row.update(durable)
            raise RuntimeError("Transfer outcome uncertain: receipt advanced")
        row.update(candidate)
        # Keep local diagnostic context, but never lose durable Stop authority.
        for field in ("stop_requested","stop_requested_at","remote_cancel_dispatched"):
            if field in durable:row[field]=durable[field]
        if durable.get("stop_requested") is True and key in _cancels:
            _cancels[key].set()

class _TransferTransport:
    """Use the existing paired LAN and authenticated native WSS, never GitHub bytes.

    Only read operations may switch paths automatically. After an ambiguous write
    the chunk state machine reads the committed offset before another write.
    """
    def __init__(self,client,base,token, pairing_lookup=None,*,export_cancel=None):
        self.client,self.base,self.token=client,base,token
        self.pairing_lookup=pairing_lookup
        self.export_cancel=export_cancel
        self.route="private-wifi"

    def _check_pairing(self,*,after_dispatch=False):
        if self.pairing_lookup is None:
            return None
        current=self.pairing_lookup()
        if not current or current.get("token")!=self.token:
            if after_dispatch:
                raise RuntimeError("Transfer outcome uncertain: phone authorization changed during request")
            raise ValueError("Phone authorization changed")
        return current

    def _via(self,route,method,url,**kwargs):
        if not url.startswith(self.base+"/"):
            raise ValueError("Invalid transfer endpoint")
        path=url[len(self.base):]
        base=self.base
        current=self._check_pairing()
        if current is not None:
            base=current["base_url"]
        if route=="private-wifi":
            rsp=getattr(self.client,method.lower())(base+path,**kwargs)
            self._check_pairing(after_dispatch=True)
            return rsp
        payload=kwargs.get("json")
        if method=="PUT":
            identity=path.rsplit("/",1)[-1]
            path="/transfer/chunk"
            payload={"transfer_id":identity,"offset":int(kwargs["headers"]["X-Transfer-Offset"]),
                "data":base64.b64encode(kwargs["content"]).decode("ascii")}
            method="POST"
        elif path.startswith("/transfer/") and path!="/transfer/start" and not path.startswith("/transfer/export/"):
            path,identity=path.rsplit("/",1)
            payload={"transfer_id":identity}
            method="POST"
        rsp=self.client.post(_NATIVE_PHONE_RPC,
            json={"path":path,"method":method,"payload":payload,"timeout_seconds":22},
            headers={"Authorization":"Bearer "+self.token},timeout=25)
        self._check_pairing(after_dispatch=True)
        if rsp.status_code>=400:return rsp
        body=rsp.json()
        if body.get("kind")!="json" or not isinstance(body.get("value"),dict):
            raise httpx.RemoteProtocolError("Invalid native transfer receipt")
        return httpx.Response(200,json=body["value"],request=rsp.request)

    def get(self,url,**kwargs):
        preferred=self.route
        alternate="native-wss" if preferred=="private-wifi" else "private-wifi"
        try:
            rsp=self._via(preferred,"GET",url,**kwargs)
            if rsp.status_code not in (502,503,504):return rsp
        except httpx.TransportError:
            pass
        # Safe read fallback; authorization and transfer identity are unchanged.
        rsp=self._via(alternate,"GET",url,**kwargs)
        if rsp.is_success:self.route=alternate
        return rsp

    def _check_export_cancel(self):
        if self.export_cancel is not None and self.export_cancel.is_set():
            raise InterruptedError("Cancelled")

    def export_read(self,path,payload):
        # Both endpoints are strictly read-only; POST merely preserves the
        # Android file-transfer policy. Never apply this to mutations.
        if path not in ("/transfer/export/list","/transfer/export/chunk"):
            raise ValueError("Unsupported export read")
        url=self.base+path
        preferred=self.route
        alternate="native-wss" if preferred=="private-wifi" else "private-wifi"
        kwargs={"json":payload,"headers":{"Authorization":"Bearer "+self.token}}
        terminal_response=terminal_failure=None
        # Discovery outside an admitted receive retains the short two-route
        # budget. Inside the worker, no journal offset advances while waiting.
        delays=_EXPORT_RECOVERY_DELAYS if self.export_cancel is not None else (0,)
        for delay in delays:
            self._check_export_cancel()
            if delay and self.export_cancel.wait(delay):
                raise InterruptedError("Cancelled")
            for candidate in (preferred,alternate):
                self._check_export_cancel()
                try:
                    rsp=self._via(candidate,"POST",url,**kwargs)
                except httpx.TransportError as exc:
                    terminal_response,terminal_failure=None,exc
                    continue
                self._check_export_cancel()
                if rsp.status_code not in _EXPORT_TRANSIENT_HTTP:
                    # In particular, denial, revocation and invalid requests
                    # are authoritative: never switch route or retry them.
                    if rsp.is_success:self.route=candidate
                    return rsp
                terminal_response,terminal_failure=rsp,None
        if terminal_failure is not None:raise terminal_failure
        return terminal_response

    def post(self,url,**kwargs):
        return self._via(self.route,"POST",url,**kwargs)

    def put(self,url,**kwargs):
        return self._via(self.route,"PUT",url,**kwargs)


def _post(client: httpx.Client,base: str,token: str,path: str,body: dict):
    response=client.post(base+path,json=body,headers={"Authorization":"Bearer "+token})
    response.raise_for_status()
    return response.json()

class _AndroidReceiptUnverified(RuntimeError):
    """The write may have landed. A bad reply proves neither failure nor success."""


def _byte_count(value):
    # int(4.9), int("4") and even int(True) can invent a valid checkpoint.
    return type(value) is int and 0<=value<=TRANSFER_LIMIT


def _android_publication_receipt(receipt,transfer_id,checksum,size):
    """Same proof for synchronous finish, asynchronous polling and recovery."""
    if (not isinstance(receipt,dict) or receipt.get("ok") is not True
            or receipt.get("verified",True) is not True or receipt.get("id",transfer_id)!=transfer_id
            or receipt.get("sha256")!=checksum or not _byte_count(receipt.get("size"))
            or receipt["size"]!=size or receipt.get("phase","completed")!="completed"
            or ("received" in receipt and (not _byte_count(receipt["received"]) or receipt["received"]!=size))):
        raise _AndroidReceiptUnverified("android_verified_publication_receipt_mismatch")
    _check_download_row(receipt.get("name"),receipt.get("location"),receipt.get("uri"))
    if "verified_before_release" in receipt and type(receipt["verified_before_release"]) is not bool:
        raise _AndroidReceiptUnverified("android_pre_release_proof_receipt_invalid")
    return receipt


def _check_download_row(name,location,uri):
    # MediaStore may have chosen a collision suffix. Check the actual visible
    # name against its exact location, not the originally requested filename.
    if not isinstance(name,str) or location!="Downloads/Asterion Control/"+name:
        raise _AndroidReceiptUnverified("android_unexpected_publication_location")
    try:
        _name(name)
    except HTTPException as exc:
        raise _AndroidReceiptUnverified("android_unexpected_publication_location") from exc
    # TransferStore inserts in MediaStore.Downloads. Keep both historical
    # short row forms, not arbitrary content providers or directory URIs.
    row=isinstance(uri,str) and re.fullmatch(
        r"content://(?:downloads|media(?:/(?:external(?:_primary)?|[0-9a-fA-F]{4}-[0-9a-fA-F]{4})/downloads)?)/([1-9][0-9]{0,18})",
        uri)
    if not row or int(row.group(1))>2**63-1:
        raise _AndroidReceiptUnverified("android_download_uri_not_verified")


def _retained_publication_verified(row,direction):
    """Check a saved publication without contacting a peer or changing the journal.

    Unlike Android wire replies, normalized results record verified + android_uri.
    Older forward entries need no direction, pre-release flag or derivable ID.
    A valid visible name can differ from the requested one after a collision.
    """
    result=row.get("result")
    size=row.get("size")
    digest=row.get("sha256")
    if (not isinstance(result,dict) or result.get("verified") is not True
            or not _byte_count(size) or not _byte_count(row.get("bytes_sent"))
            or not _byte_count(result.get("size")) or result["size"]!=size or row["bytes_sent"]!=size
            or not isinstance(digest,str) or not re.fullmatch(r"[a-f0-9]{64}",digest)
            or result.get("sha256")!=digest or any(row.get(field) not in (None,digest)
                for field in ("expected_sha256","prepared_bundle_sha256","expected_export_sha256"))):
        return False
    name=result.get("name")
    if direction=="phone_to_pc":
        # A recorded intent is not a released file. At a full checkpoint
        # the prefix covers the whole export. Older receipts may omit these
        # bindings; compare supplied source names only to one another, not
        # to a separately chosen Windows destination.
        pending=row.get("publication_pending")
        admitted_size=row.get("expected_export_size")
        if ((pending is not None and pending is not False)
                or row.get("prefix_sha256") not in (None,digest)
                or (admitted_size is not None and (not _byte_count(admitted_size) or admitted_size!=size))
                or (row.get("expected_export_name") is not None and row.get("android_name") is not None
                    and row["expected_export_name"]!=row["android_name"])):
            return False
        return (result.get("direction")==direction and isinstance(name,str)
                and name==row.get("pc_name",row.get("name")) and name not in ("",".","..")
                and "/" not in name and "\\" not in name)
    if (direction!="pc_to_phone" or result.get("direction",direction)!=direction
            or ("verified_before_release" in result and type(result["verified_before_release"]) is not bool)):
        return False
    try:
        _check_download_row(name,result.get("location"),result.get("android_uri"))
    except _AndroidReceiptUnverified:
        return False
    return True


def _missing_android_status(exc: httpx.HTTPStatusError) -> bool:
    # Direct AgentService emits 404. The native adapter instead wraps
    # TransferStore.get's exact error as a 424 shared with policy denials.
    # Neither a generic tool error nor a substring is a missing receipt.
    if exc.response.status_code==404:return True
    if (exc.response.status_code!=424 or exc.request.method!="POST"
            or str(exc.request.url)!=_NATIVE_PHONE_RPC):
        return False
    try:body=exc.response.json()
    except ValueError:return False
    detail=body.get("detail") if isinstance(body,dict) else None
    return (isinstance(detail,dict) and detail.get("state")=="phone_tool_error"
            and detail.get("dispatched") is True
            and detail.get("reason")=="IllegalArgumentException: Unknown or expired transfer ID")


class _AndroidPublicationCancelRequested(RuntimeError):
    """Local abort still needs a single request on the original phone job."""


class _AndroidPublicationCancelled(RuntimeError):
    """Exact Android status independently confirmed terminal cancellation."""


def finalize_verified_android_transfer(
    *, client: httpx.Client, base: str, token: str,
    transfer_id: str, checksum: str, size: int,
    publish_state, cancel: threading.Event,
    max_wait_seconds: float = 900.0, initial_phase: str = 'receiving',
) -> dict:
    """One finalization request, then read-only reconciliation until Android ACK.

    The old Android finished synchronously; new TransferStore ACKs "verifying"
    immediately while a background worker hashes and publishes into MediaStore.
    Never re-send a finalization after uncertain transport. A timeout is
    reconciled by GET status, not another POST.
    """
    headers={"Authorization":"Bearer "+token}
    issued=time.monotonic()
    envelope=None
    if cancel.is_set():
        raise _AndroidPublicationCancelRequested("android_publication_cancel_ambiguous")
    if initial_phase=="receiving":
        try:
            envelope=_post(client,base,token,"/transfer/finish/"+transfer_id,{})
        except (httpx.TimeoutException,httpx.TransportError,json.JSONDecodeError,UnicodeDecodeError):
            publish_state("outcome_unknown")
            # Android might have received the command; ONLY safe reads below.
        except httpx.HTTPStatusError as ex:
            code=ex.response.status_code
            if code not in (408,500,502,503,504):
                raise RuntimeError(f"android_finish_http_{code}") from ex
            publish_state("outcome_unknown")
    elif initial_phase=="outcome_unknown":
        raise RuntimeError("android_publication_outcome_unknown")
    elif initial_phase=="cancelled":
        raise _AndroidPublicationCancelled("android_publication_cancelled")
    elif initial_phase not in ("verifying","publishing","completed","failed"):
        raise RuntimeError("android_unknown_initial_transfer_phase")
    if isinstance(envelope,dict) and envelope.get("ok") is True:
        receipt=envelope
    else:
        receipt=None
        while time.monotonic()-issued<max_wait_seconds:
            if cancel.is_set():
                raise _AndroidPublicationCancelRequested("android_publication_cancel_ambiguous")
            time.sleep(1)
            try:
                probe=client.get(base+"/transfer/status/"+transfer_id,
                                 headers=headers)
                probe.raise_for_status()
            except (json.JSONDecodeError,UnicodeDecodeError) as exc:
                # The native envelope decodes inside get(), before probe.json().
                # As on Wi-Fi, an unreadable status cannot prove publication failed.
                raise _AndroidReceiptUnverified("android_transfer_status_invalid") from exc
            except (httpx.TransportError,httpx.TimeoutException):
                publish_state("outcome_unknown")
                continue
            except httpx.HTTPStatusError as ex:
                code=ex.response.status_code
                if code in (408,429,500,502,503,504):
                    publish_state("outcome_unknown")
                    continue
                if _missing_android_status(ex):
                    # Stop here but keep exact-ID readback possible.
                    raise _AndroidReceiptUnverified(f"android_transfer_receipt_http_{code}") from ex
                raise RuntimeError(f"android_transfer_receipt_http_{code}") from ex
            try:
                state=probe.json()
            except ValueError as exc:
                raise _AndroidReceiptUnverified("android_transfer_status_invalid") from exc
            if (not isinstance(state,dict) or state.get("sha256")!=checksum
                or not _byte_count(state.get("size")) or state["size"]!=size
                or state.get("id",transfer_id)!=transfer_id):
                raise _AndroidReceiptUnverified("android_transfer_identity_changed")
            phase=state.get("phase")
            # Legacy publication status omitted progress. If supplied, it
            # must be an exact count and completion must cover the whole file.
            if "received" in state and (not _byte_count(state["received"]) or state["received"]>size):
                raise _AndroidReceiptUnverified("android_transfer_status_invalid")
            if phase=="completed":
                if state.get("received",size)!=size or state.get("verified",True) is not True:
                    raise _AndroidReceiptUnverified("android_verified_publication_receipt_mismatch")
                receipt=state.get("result")
                break
            if phase=="outcome_unknown":
                raise RuntimeError("android_publication_outcome_unknown")
            if phase=="cancelled":
                if state.get("id")!=transfer_id:
                    raise RuntimeError("android_publication_outcome_unknown")
                raise _AndroidPublicationCancelled("android_publication_cancelled")
            if phase=="failed":
                error=state.get("error_code","android_publication_failed")
                if not isinstance(error,str) or len(error)>100:
                    error="android_publication_failed"
                raise RuntimeError(error)
            if phase not in ("verifying","publishing","receiving"):
                raise _AndroidReceiptUnverified("android_unknown_publication_phase")
            # A status read may overtake the original finish. Android's
            # "receiving" is still a Windows transfer, not a new job state
            # or a reason to interrupt the batch or repeat the finish.
            publish_state("transferring" if phase=="receiving" else phase)
        else:
            raise RuntimeError("android_publication_outcome_unknown")
    return _android_publication_receipt(receipt,transfer_id,checksum,size)


def _send_verified_chunk(client,base,headers,transfer_id,checksum,size,offset,payload,cancel):
    """Retry an ambiguous PUT only after a successful identity/offset read."""
    end=offset+len(payload)
    for attempt in range(6):
        if cancel.is_set():raise InterruptedError("Cancelled by user")
        try:
            response=client.put(base+"/transfer/chunk/"+transfer_id,
                content=payload,headers={**headers,"Content-Type":"application/octet-stream",
                "X-Transfer-Offset":str(offset)})
            response.raise_for_status()
            receipt=response.json()
            if (not isinstance(receipt,dict) or type(receipt.get("received")) is not int
                or receipt["received"]!=end or receipt.get("id",transfer_id)!=transfer_id
                or type(receipt.get("total",size)) is not int or receipt.get("total",size)!=size):
                raise RuntimeError("Phone acknowledged an unexpected chunk identity or length")
            return end
        except (httpx.HTTPError,ValueError,TypeError,RuntimeError) as exc:
            last=exc
        # A failed status GET must never loop back into PUT. Resolve the
        # original write outcome using bounded READ-only retries first.
        for probe_attempt in range(6):
            if cancel.is_set():raise InterruptedError("Cancelled by user")
            time.sleep(min(2.0,0.2*(probe_attempt+1)))
            try:
                probe=client.get(base+"/transfer/status/"+transfer_id,headers=headers)
                probe.raise_for_status()
                state=probe.json()
            except (httpx.TransportError,ValueError) as exc:
                last=exc
                continue
            except httpx.HTTPStatusError as exc:
                last=exc
                if exc.response.status_code in (408,429,500,502,503,504):continue
                raise RuntimeError("Transfer offset outcome uncertain: status HTTP "+
                                   str(exc.response.status_code)) from exc
            if (not isinstance(state,dict) or state.get("sha256")!=checksum or
                type(state.get("size")) is not int or state["size"]!=size or
                state.get("id",transfer_id)!=transfer_id):
                raise RuntimeError("Transfer identity changed during recovery")
            phase=state.get("phase","receiving")
            if phase=="outcome_unknown":
                raise RuntimeError("Transfer offset outcome uncertain: Android checkpoint not verified")
            current=state.get("received")
            if type(current) is not int:
                raise RuntimeError("Transfer offset outcome uncertain: invalid receipt progress")
            if not offset<=current<=end:
                raise RuntimeError("Transfer advanced outside expected chunk")
            if current==end and phase in ("receiving","verifying","publishing","completed"):return end
            if phase!="receiving":
                raise RuntimeError("Transfer not accepting remaining bytes")
            payload=payload[current-offset:]
            offset=current
            break
        else:
            raise RuntimeError("Transfer offset outcome uncertain: status unavailable") from last
    raise RuntimeError("Transfer offset outcome uncertain: retry limit") from last


def _source_signature(info):
    if not stat.S_ISREG(info.st_mode):
        raise ValueError("Source is not a regular file")
    return (info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns)

def _require_source_unchanged(file, expected):
    actual=_source_signature(os.fstat(file.fileno()))
    if actual!=expected:
        raise RuntimeError("Source changed during transfer")
    return actual

def _admit_source(path):
    # Verify read permission before allocating a durable job or dispatching a
    # network operation. Never elevate, change ACLs, or retry a denied source.
    try:
        signature=_source_signature(path.stat(follow_symlinks=False))
        if signature[2]>TRANSFER_LIMIT:
            raise HTTPException(422,"File exceeds the exact wire-size range")
        with path.open("rb") as file:
            _require_source_unchanged(file,signature)
        return signature
    except PermissionError as exc:
        raise HTTPException(403,"Source read access denied") from exc
    except (FileNotFoundError,NotADirectoryError,ValueError) as exc:
        raise HTTPException(404,"Source is not an authorized regular file") from exc
    except RuntimeError as exc:
        raise HTTPException(409,"Source changed during transfer admission") from exc
    except OSError as exc:
        raise HTTPException(503,"Source file unavailable") from exc

def _resume_remote(client,base,headers,receipt,checksum,size):
    # A resumed job never requests a second Android transfer identity.
    if checksum!=receipt.get("sha256") or not _byte_count(receipt.get("size")) or size!=receipt["size"]:
        raise ValueError("Selected source does not match the retained transfer")
    ident=receipt["phone_transfer_id"]
    reply=client.get(base+"/transfer/status/"+ident,headers=headers)
    reply.raise_for_status()
    init=reply.json()
    if (not isinstance(init,dict) or init.get("id")!=ident or init.get("name")!=receipt.get("android_name") or
        init.get("sha256")!=checksum or not _byte_count(init.get("size")) or init["size"]!=size):
        raise RuntimeError("Retained Android transfer identity does not match")
    offset=init.get("received")
    retained=receipt.get("bytes_sent",0)
    if not _byte_count(offset) or not _byte_count(retained) or not retained<=offset<=size:
        raise RuntimeError("Retained Android transfer offset is inconsistent")
    phase=init.get("phase")
    if phase not in ("receiving","verifying","publishing","completed","cancelled"):
        raise RuntimeError("Retained Android transfer is not resumable")
    # Older installs may not expose an idempotent publication phase. Require
    # a real phase for recovery and never reissue a lost initial start.
    if phase not in ("receiving","cancelled") and offset!=size:
        raise RuntimeError("Retained Android transfer has incomplete publication")
    return init

def _copy(key: str, path: Path, name: str, paired: dict, cancel: threading.Event, signature=None, resume=None):
    transfer_id=None
    start_dispatched=False
    resume_admitted=False
    headers={"Authorization":"Bearer "+paired["token"]}
    base=paired["base_url"]
    try:
        if cancel.is_set():raise InterruptedError("Cancelled by user")
        _update(key,state="hashing")
        expected=hashlib.sha256()
        size=0
        with path.open("rb") as file:
            admitted=signature if signature is not None else _source_signature(path.stat(follow_symlinks=False))
            _require_source_unchanged(file,admitted)
            while data:=file.read(1024*1024):
                if cancel.is_set():raise InterruptedError("Cancelled by user")
                expected.update(data);size+=len(data)
                if size>TRANSFER_LIMIT:raise ValueError("File exceeds Android transfer limit")
            _require_source_unchanged(file,admitted)
            if size!=admitted[2]:raise RuntimeError("Source changed during transfer")
            checksum=expected.hexdigest()
            with _guard:
                prepared_digest=_jobs.get(key,{}).get("prepared_bundle_sha256")
            if prepared_digest is not None and checksum!=prepared_digest:
                raise ValueError("Selected bytes do not match the previously verified folder archive")
            if resume is not None and (checksum!=resume.get("sha256") or size!=resume.get("size")):
                raise ValueError("Selected source does not match the retained transfer")
            with httpx.Client(timeout=httpx.Timeout(30.0,connect=5.0),
                              trust_env=False,follow_redirects=False) as http:
                client=_TransferTransport(http,base,paired["token"],phone_pairing)
                # Select a working authenticated route with a read before any write.
                if cancel.is_set():raise InterruptedError("Cancelled by user")
                health=client.get(base+"/health",headers=headers)
                health.raise_for_status()
                capabilities=health.json()
                if not isinstance(capabilities,dict) or capabilities.get("ok") is not True:
                    raise RuntimeError("Phone health response was not verified")
                _require_source_unchanged(file,admitted)
                if cancel.is_set():raise InterruptedError("Cancelled by user")
                _update(key,state="starting",size=size,sha256=checksum)
                if resume is None:
                    start={"name":name,"size":size,"sha256":checksum}
                    if capabilities.get("transfer_client_identity_v2") is True:
                        start["request_id"]=key
                        # Commit the precise Android ID BEFORE the only start
                        # request. Lost start ACKs now permit read-only recovery.
                        _update(key,phone_transfer_id=key,transfer_protocol=2)
                    if cancel.is_set():raise InterruptedError("Cancelled by user")
                    start_dispatched=True
                    init=_post(client,base,paired["token"],"/transfer/start",start)
                    if "request_id" in start and (init.get("id")!=key or init.get("name")!=name):
                        raise RuntimeError("Transfer outcome uncertain: client identity acknowledgement mismatch")
                else:
                    init=_resume_remote(client,base,headers,resume,checksum,size)
                    resume_admitted=True
                transfer_id=init["id"]
                if not isinstance(transfer_id,str) or not transfer_id or len(transfer_id)>64 or not all(
                    character.isalnum() or character in "_-" for character in transfer_id):
                    raise _AndroidReceiptUnverified("Phone returned invalid transfer identifier")
                limit=init.get("chunk_max",CHUNK)
                if not _byte_count(limit) or limit<4096:
                    raise _AndroidReceiptUnverified("Phone refused safe transfer chunk size")
                chunk_size=min(CHUNK,limit)
                if init.get("sha256")!=checksum or not _byte_count(init.get("size")) or init["size"]!=size:
                    raise _AndroidReceiptUnverified("Phone resumed a different file; refusing transmission")
                offset=init.get("received")
                # Only a fresh legacy start may omit its initial zero. Never
                # infer an offset for a resumed or client-bound transfer.
                if (resume is None and "request_id" not in start and "received" not in init
                        and init.get("resumed",False) is False and init.get("phase","receiving")=="receiving"):
                    offset=0
                if not _byte_count(offset) or offset>size:
                    raise _AndroidReceiptUnverified("Phone returned invalid transfer offset")
                _update(key,state="transferring",size=size,bytes_sent=offset,
                        recovered_bytes=offset,transport=client.route,phone_transfer_id=transfer_id)
                if init.get("phase")=="cancelled":
                    _update(key,state="cancelled",error=None)
                    return
                if cancel.is_set():raise InterruptedError("Cancelled by user")
                if init.get("phase","receiving")!="receiving" and offset!=size:
                    raise RuntimeError("Android transfer no longer accepts incomplete file")
                while offset<size:
                    if cancel.is_set():raise InterruptedError("Cancelled by user")
                    _require_source_unchanged(file,admitted)
                    file.seek(offset)
                    payload=file.read(min(chunk_size,size-offset))
                    if not payload:
                        raise RuntimeError("Source changed during transfer")
                    offset=_send_verified_chunk(client,base,headers,transfer_id,
                        checksum,size,offset,payload,cancel)
                    _update(key,bytes_sent=offset,transport=client.route)
                _require_source_unchanged(file,admitted)
                if cancel.is_set():raise InterruptedError("Cancelled by user")
                _update(key,state="verifying")
                # _resume_remote has already read the exact ID, original name,
                # digest and full extent. An explicitly verified final status
                # can expire before a redundant second lookup. Validate its
                # actual Downloads result with the normal publication checks.
                if (resume is not None and init.get("phase")=="completed"
                        and init.get("verified") is True and init.get("ok",True) is True
                        and init.get("cancellation_requested",False) is False
                        and init.get("error_code") is None and isinstance(init.get("result"),dict)):
                    done=_android_publication_receipt(init["result"],transfer_id,checksum,size)
                else:
                    done=finalize_verified_android_transfer(
                        client=client,base=base,token=paired["token"],
                        transfer_id=transfer_id,checksum=checksum,size=size,
                        publish_state=lambda phase: _update(key,state=phase),
                        cancel=cancel,initial_phase=init.get("phase","receiving"),
                    )
                result={
                    "name":done["name"],"size":done["size"],"sha256":done["sha256"],
                    "location":done["location"],"android_uri":done["uri"],
                    "transport":client.route,"verified":True}
                if "verified_before_release" in done:
                    result["verified_before_release"]=done["verified_before_release"]
                _update(key,state="completed",result=result)
    except Exception as e:
        aborted=isinstance(e,(InterruptedError,_AndroidPublicationCancelRequested))
        cancelled=isinstance(e,_AndroidPublicationCancelled)
        # A disconnected sender cannot assume the phone did not accept data.
        # Keep partial bytes until explicit cancellation or Android TTL cleanup;
        # the same SHA/name can resume without a second media publication.
        unknown=isinstance(e,(httpx.TransportError,httpx.TimeoutException,_AndroidReceiptUnverified)) or \
            "outcome uncertain" in str(e).lower() or \
            "outcome_unknown" in str(e).lower() or \
            "cancel_ambiguous" in str(e).lower()
        # A dispatched start with no validated identity acknowledgement is
        # never a proven cancellation or failure, even for an old peer.
        if start_dispatched and transfer_id is None:unknown=True
        label=("cancelled" if cancelled or (aborted and transfer_id is None and not start_dispatched)
               else "outcome_unknown" if unknown or aborted else "failed")
        if resume is not None and not resume_admitted:
            # Hash mismatch, temporarily unavailable device, or cancelled local
            # hashing must not erase the existing partial Android receipt.
            label="outcome_unknown"
        cancellation_pending=False
        if aborted:
            with _guard:
                durable=session_journal.request_transfer_stop(key)
                if durable is not None:_jobs[key].update(durable)
        if transfer_id and aborted and not cancelled:
            try:
                with httpx.Client(timeout=4,trust_env=False,follow_redirects=False) as c:
                    route=_TransferTransport(c,base,paired["token"],phone_pairing)
                    route.get(base+"/health",headers=headers).raise_for_status()
                    claim=session_journal.request_transfer_stop(key,claim_remote_cancel=True)
                    if claim is None or claim.get("phone_transfer_id")!=transfer_id or not _paired_receipt(claim,paired):
                        raise RuntimeError("No exact new cancellation claim")
                    with _guard:_jobs[key].update(claim)
                    reply=route.post(base+"/transfer/cancel/"+transfer_id,json={},headers=headers)
                    reply.raise_for_status()
                    receipt=reply.json()
                    if isinstance(receipt,dict) and receipt.get("id")==transfer_id:
                        if receipt.get("cancelled") is True:
                            label="cancelled"
                        elif receipt.get("cancellation_requested") is True:
                            cancellation_pending=True
            except Exception:pass
        detail=("Source read access denied" if isinstance(e,PermissionError) else
                "Source file unavailable" if isinstance(e,OSError) and not aborted else str(e)[:160])
        if cancellation_pending:
            _update(key,state="outcome_unknown",cancellation_requested=True,
                    error="Android cancellation requested; awaiting exact cleanup receipt")
        else:
            _update(key,state=label,error=None if label=="cancelled" else type(e).__name__+": "+detail)

def _release_worker(key):
    with _guard:
        _cancels.pop(key,None)
        _active_sources.pop(key,None)
        # A lost checkpoint acknowledgement can leave the journal's raw
        # in-progress phase in memory after the worker stops. Drop only that
        # stale cache entry. The next lookup reads the exact durable offset
        # as an interrupted receipt, just as it would after a process restart.
        row=_jobs.get(key)
        if row is not None and row.get("state") not in ("completed","failed","cancelled","outcome_unknown"):
            _jobs.pop(key,None)


def _run_copy(key,path,name,paired,cancel,signature=None,resume=None):
    try:
        _copy(key,path,name,paired,cancel,signature,resume)
    finally:
        _release_worker(key)


def start_transfer(data: TransferRequest,safe_path,*,expected_signature=None,expected_pairing_key=None,
                   expected_source_key=None,expected_bundle_sha256=None,require_new=False,
                   worker_stop: threading.Event | None=None,batch_parent_id=None,worker_key=None,authority=None):
    if data.scope_pin is not None:
        initial_pair=phone_pairing()
        if not initial_pair:raise HTTPException(503,"Phone not paired")
        _require_forward_scope(data,_pairing_key(initial_pair),worker_key)
        if authority is not None:authority()
    try:
        source=safe_path(data.pc_path)
        signature=_admit_source(source)
        prepared_digest=folder_operations.prepared_bundle_binding(source,data.pc_path,safe_path,signature)
    except PermissionError as exc:
        raise HTTPException(403,"Source path access denied") from exc
    paired=phone_pairing()
    if not paired:raise HTTPException(503,"Phone not paired")
    name=_name(data.name or source.name)
    key=data.request_id or uuid.uuid4().hex
    source_key=_source_key(source,name)
    pairing_key=_pairing_key(paired)
    _require_forward_scope(data,pairing_key,worker_key)
    if ((expected_signature is not None and signature!=expected_signature) or
        (expected_source_key is not None and source_key!=expected_source_key) or
        (expected_bundle_sha256 is not None and prepared_digest!=expected_bundle_sha256)):
        raise HTTPException(409,"Batch source changed before dispatch")
    if expected_pairing_key is not None and pairing_key!=expected_pairing_key:
        raise HTTPException(409,"Batch phone authorization changed")
    with _guard:
        if data.scope_pin is not None:
            current=phone_pairing()
            if not current or _pairing_key(current)!=pairing_key:
                raise HTTPException(409,"Original reviewed transfer pairing changed; nothing submitted")
            _require_forward_scope(data,_pairing_key(current),worker_key)
            if authority is not None:authority()
            paired=current
        prior=_jobs.get(key) or session_journal.get_transfer_receipt(key)
        if prior is not None:
            _require_resolved_receive_pair(prior,worker_key)
            if require_new:
                raise HTTPException(409,"Child receipt already exists; no batch dispatch")
            if (prior.get("direction")!="pc_to_phone" or prior.get("source_key")!=source_key
                    or prior.get("pairing_key")!=pairing_key):
                raise HTTPException(409,"Transfer request identity is bound to another source or pairing")
            # Same submission ID is a receipt lookup, never new work.
            return {"id":key,"status":prior["state"],"direction":"pc_to_phone"}
        _require_android_name_extent(name)
        # Keep the active queue bounded; old results do not occupy worker slots.
        identity=(str(source.resolve()),name)
        for existing,active in _active_sources.items():
            if active==identity:
                if data.request_id is not None:
                    raise HTTPException(409,"Source already has an active transfer; check its receipt")
                return {"id":existing,"status":"queued","transport":"PC-to-Android paired LAN / native WSS"}
            if active[1]==name:
                raise HTTPException(409,"Destination filename already has an active transfer")
        if len(_cancels)>=3:
            raise HTTPException(429,"Asterion Control transfer queue full",headers={"Retry-After":"10"})
        record={"id":key,"state":"queued","direction":"pc_to_phone",
                    "source_key":source_key,"pairing_key":pairing_key,
                    "pc_name":source.name,"android_name":name,
                    "bytes_sent":0,"size":signature[2],
                    "created_at":time.time(),"updated_at":time.time(),"result":None,"error":None}
        if data.scope_pin is not None:record["admission_worker_key"]=worker_key
        if prepared_digest is not None:
            record["prepared_bundle_sha256"]=prepared_digest
        if batch_parent_id is not None:record["batch_parent_id"]=batch_parent_id
        try:
            saved=session_journal.save_transfer_receipt(record)
            if saved.get("state")!="queued" or saved.get("stop_requested") is True or saved.get("source_key")!=source_key or saved.get("pairing_key")!=pairing_key or saved.get("admission_worker_key")!=record.get("admission_worker_key"):
                raise RuntimeError("Transfer receipt already exists")
        except session_journal.BatchStopConflict as exc:
            raise HTTPException(409,"Transfer batch was stopped; nothing submitted") from exc
        except Exception as exc:
            raise HTTPException(503,"Transfer receipt storage unavailable; nothing submitted") from exc
        _jobs[key]=record
        cancel=worker_stop if worker_stop is not None else threading.Event()
        _cancels[key]=cancel
        _active_sources[key]=identity
    try:
        _workers.submit(_run_copy,key,source,name,paired,cancel,signature)
    except Exception:
        with _guard:
            _cancels.pop(key,None);_active_sources.pop(key,None)
            _update(key,state='failed',error='Transfer worker unavailable')
        raise HTTPException(503,'Transfer worker unavailable')
    return {"id":key,"status":"queued","transport":"PC-to-Android paired LAN / native WSS"}

def resume_transfer(key: str,data: ResumeTransferRequest,safe_path,*,worker_key=None,authority=None):
    verify_resolved_receive_pair(key,worker_key)
    if authority is not None:authority()
    try:
        source=safe_path(data.pc_path)
        signature=_admit_source(source)
        prepared_digest=folder_operations.prepared_bundle_binding(source,data.pc_path,safe_path,signature)
    except PermissionError as exc:
        raise HTTPException(403,"Source path access denied") from exc
    paired=phone_pairing()
    if not paired:raise HTTPException(503,"Phone not paired")
    with _guard:
        if key in _cancels:
            raise HTTPException(409,"Transfer already has an active worker")
        record=_jobs.get(key) or session_journal.get_transfer_receipt(key)
        if record is None:raise HTTPException(404,"Unknown transfer")
        _require_resolved_receive_pair(record,worker_key)
        if authority is not None:authority()
        if not _paired_receipt(record,paired):
            raise HTTPException(409,"Original transfer pairing cannot be verified; no resume dispatched")
        if record.get("stop_requested") is True:
            raise HTTPException(409,"Transfer was stopped; only receipt review is allowed")
        identity=record.get("phone_transfer_id")
        digest=record.get("sha256")
        if (record.get("direction")=="phone_to_pc" or record.get("state")!="outcome_unknown" or not isinstance(identity,str)
            or not identity or len(identity)>64 or not all(c.isalnum() or c in "_-" for c in identity)
            or not isinstance(digest,str) or len(digest)!=64
            or any(c not in "0123456789abcdef" for c in digest)):
            raise HTTPException(409,"No unambiguous resumable Android transfer identity")
        if signature[2]!=record.get("size"):
            raise HTTPException(409,"Selected source size does not match retained transfer")
        name=_name(record["android_name"])
        if record.get("admission_worker_key") is not None and _source_key(source,name)!=record.get("source_key"):
            raise HTTPException(409,"Resume requires the original reviewed Windows file")
        if record.get("prepared_bundle_sha256") is not None and (
            prepared_digest!=record["prepared_bundle_sha256"] or _source_key(source,name)!=record.get("source_key")):
            raise HTTPException(409,"Resume requires the original verified folder bundle")
        if any(active[1]==name for active in _active_sources.values()):
            raise HTTPException(409,"Destination filename already has an active transfer")
        if len(_cancels)>=3:
            raise HTTPException(429,"Asterion Control transfer queue full",headers={"Retry-After":"10"})
        saved=dict(record)
        candidate=dict(saved,state="queued",error=None,updated_at=time.time())
        try:
            persisted=session_journal.save_transfer_receipt(candidate)
        except Exception as exc:
            raise HTTPException(503,"Transfer receipt storage unavailable; nothing resumed") from exc
        if persisted.get("state")!="queued" or persisted.get("stop_requested") is True:
            raise HTTPException(409,"Transfer receipt advanced; refresh its status")
        _jobs[key]=persisted
        cancel=threading.Event()
        _cancels[key]=cancel
        _active_sources[key]=(str(source.resolve()),name)
    try:
        _workers.submit(_run_copy,key,source,name,paired,cancel,signature,saved)
    except Exception:
        with _guard:
            _cancels.pop(key,None);_active_sources.pop(key,None)
            _update(key,state="outcome_unknown",error="Resume worker unavailable")
        raise HTTPException(503,"Transfer worker unavailable; retained receipt preserved")
    return {"id":key,"status":"queued","resuming":True,"phone_transfer_id":identity}

def _reconcile_receipt(job: dict, *, fresh_status: dict | None = None) -> dict:
    """Read only: an interrupted transfer must never dispatch a new start/finish."""
    if job.get("direction")=="phone_to_pc":return job
    identity=job.get("phone_transfer_id")
    checksum=job.get("sha256")
    if job.get("state")!="outcome_unknown" or not identity or not checksum:
        return job
    paired=phone_pairing()
    if not paired:return job
    if not _paired_receipt(job,paired):
        # Older unbound receipts are kept for manual inspection; never probe
        # their old Android identities on a replacement registration.
        return dict(job,error="Original transfer pairing cannot be verified; no phone status dispatched")
    try:
        base=paired["base_url"]
        headers={"Authorization":"Bearer "+paired["token"]}
        with httpx.Client(timeout=httpx.Timeout(5.0,connect=2.0),trust_env=False,follow_redirects=False) as http:
            route=_TransferTransport(http,base,paired["token"],phone_pairing)
            probe=route.get(base+"/transfer/status/"+identity,headers=headers)
            probe.raise_for_status()
            state=probe.json()
        if (not isinstance(state,dict) or state.get("id")!=identity or state.get("sha256")!=checksum
                or not _byte_count(job.get("size")) or not _byte_count(state.get("size"))
                or state["size"]!=job["size"] or state.get("name")!=job["android_name"]):
            return job
        offset=state.get("received")
        retained=job.get("bytes_sent",0)
        if not _byte_count(offset) or not _byte_count(retained) or not retained<=offset<=job["size"]:
            return job
        observed=dict(job,bytes_sent=offset,updated_at=time.time())
        phase=state.get("phase")
        # A pending cancellation or a concurrent publication claim is not
        # an unambiguous negative terminal receipt. Preserve the prior row.
        if phase in ("cancelled","failed") and (state.get("result") is not None
                or state.get("verified",False) is not False
                or state.get("cancellation_requested",False) is not False):
            return job
        if phase=="completed":
            if offset!=job["size"] or state.get("verified",True) is not True:return job
            done=_android_publication_receipt(state.get("result"),identity,checksum,job["size"])
            result={
                "name":done["name"],"size":done["size"],"sha256":checksum,
                "location":done["location"],"android_uri":done["uri"],
                "transport":route.route,"verified":True}
            if "verified_before_release" in done:
                result["verified_before_release"]=done["verified_before_release"]
            observed.update(state="completed",error=None,cancellation_requested=False,result=result)
        elif phase=="failed":
            observed.update(state="failed",error="Android reported publication failure",cancellation_requested=False)
        elif phase=="cancelled":
            observed.update(state="cancelled",error=None,cancellation_requested=False)
        elif state.get("cancellation_requested") is True:
            observed.update(cancellation_requested=True,error="Android cancellation requested; awaiting exact cleanup receipt")
        else:
            observed["error"]="Android phase: "+phase if phase in ("receiving","verifying","publishing","outcome_unknown") else "Android outcome unverified"
        with _guard:
            current=_jobs.get(job["id"])
            if job["id"] in _cancels:
                return dict(current,worker_active=True)
            if current is not None and current.get("updated_at")!=job.get("updated_at"):
                return dict(current,worker_active=False)
            durable=session_journal.save_transfer_receipt(observed)
            # Windows may have restarted while Android is still publishing.
            # Forward only a current, fully matched observation. Do not retain
            # this hint in the job or journal, or expose diagnostic text.
            if (fresh_status is not None and phase in ("verifying","publishing")
                    and offset==job["size"] and state.get("result") is None
                    and state.get("verified",False) is False
                    and state.get("cancellation_requested",False) is False
                    and durable.get("state")=="outcome_unknown" and durable.get("result") is None
                    and durable.get("direction","pc_to_phone")=="pc_to_phone"
                    and durable.get("cancellation_requested",False) is False
                    and durable.get("publication_pending",False) is False
                    and all(durable.get(key)==observed.get(key) for key in
                            ("id","phone_transfer_id","android_name","sha256","size","bytes_sent","updated_at"))
                    and isinstance(checksum,str) and re.fullmatch(r"[a-f0-9]{64}",checksum)):
                fresh_status["android_publication_phase"]=phase
            return dict(durable,worker_active=False,source='durable_transfer_receipt')
    except Exception:
        return job

def _require_resolved_receive_pair(row,worker_key):
    # New canonical singles and reviewed batch children keep their original
    # authenticated worker identity, even after the parent ceases to be latest.
    # Truly legacy records retain the original protocol.
    expected=row.get("receive_worker_key") or row.get("admission_worker_key")
    parent_id=row.get("batch_parent_id")
    if parent_id is not None:
        parent=session_journal.read_transfer_batch(parent_id)
        if parent is None:
            raise HTTPException(404,"Original transfer batch unavailable")
        parent_key=parent[1].get("worker_key")
        if parent[1].get("pairing_key")!=row.get("pairing_key") or expected is not None and parent_key is not None and expected!=parent_key:
            raise HTTPException(404,"Original transfer batch pairing unavailable")
        expected=expected or parent_key
    if expected is None:return
    paired=phone_pairing()
    if (not isinstance(worker_key,str) or expected!=worker_key
            or not paired or not _paired_receipt(row,paired)):
        raise HTTPException(404,"Original resolved transfer pairing unavailable")


def verify_resolved_receive_pair(key,worker_key):
    with _guard:
        row=_jobs.get(key) or session_journal.get_transfer_receipt(key)
        if row is not None:_require_resolved_receive_pair(row,worker_key)


def transfer_status(key: str):
    with _guard:
        job=_jobs.get(key)
        if job is not None:
            snapshot=dict(job,worker_active=key in _cancels)
        else:
            snapshot=session_journal.get_transfer_receipt(key)
    if snapshot is None:raise HTTPException(404,"Unknown transfer")
    if snapshot["worker_active"]:return snapshot
    if snapshot.get("state")=="completed":
        # A conflicting terminal record is not a request for recovery.
        # Return only a projected status; preserve the original for review.
        if snapshot.get("id")!=key or not _retained_publication_verified(snapshot,snapshot.get("direction","pc_to_phone")):
            return dict(snapshot,state="outcome_unknown",result=None,error="Stored publication evidence inconsistent")
        return snapshot
    # Never hold the worker lock during network reads.
    fresh_status={}
    observed=_reconcile_receipt(snapshot,fresh_status=fresh_status)
    with _guard:
        if key in _cancels:
            return dict(_jobs[key],worker_active=True)
        if key in _jobs and key not in _cancels:
            if _jobs[key]["state"] not in ("completed","failed","cancelled") and _jobs[key].get("updated_at")==snapshot.get("updated_at"):
                _jobs[key].update(observed)
            else:
                return dict(_jobs[key],worker_active=False)
    return dict(observed,**fresh_status) if fresh_status and observed.get("id")==key else observed

def _cancel_detached_forward(key,stopped):
    """Stop an exact previously admitted Android transfer after worker loss.

    Explicit Stop grants only cancellation of this original transfer, never
    a second start, finish, publication, or retry of an uncertain cancel.
    Resolve current paired status before claiming the one remote mutation.
    """
    if (stopped.get("direction","pc_to_phone")!="pc_to_phone"
            or stopped.get("remote_cancel_dispatched") is True
            or stopped.get("stop_requested") is not True):
        return
    identity=stopped.get("phone_transfer_id")
    checksum=stopped.get("sha256")
    size=stopped.get("size")
    paired=phone_pairing()
    if (not paired or not _paired_receipt(stopped,paired)
            or not isinstance(identity,str) or not re.fullmatch(r"[a-zA-Z0-9_-]{1,64}",identity)
            or not isinstance(checksum,str) or not re.fullmatch(r"[a-f0-9]{64}",checksum)
            or not _byte_count(size)):
        return
    base=paired["base_url"]
    headers={"Authorization":"Bearer "+paired["token"]}
    try:
        with httpx.Client(timeout=httpx.Timeout(5.0,connect=2.0),trust_env=False,follow_redirects=False) as http:
            route=_TransferTransport(http,base,paired["token"],phone_pairing)
            # Select and verify a route with the exact source identity. A
            # terminal/unknown status must never be treated as cancellable.
            current=_resume_remote(route,base,headers,stopped,checksum,size)
            phase=current.get("phase")
            if phase not in ("receiving","verifying","publishing"):
                return
            if (current.get("cancellation_requested",False) is not False
                    or current.get("verified",False) is not False
                    or current.get("result") is not None):
                return
            with _guard:
                if key in _cancels:return
                claim=session_journal.request_transfer_stop(key,claim_remote_cancel=True)
                if (claim is None or claim.get("phone_transfer_id")!=identity
                        or claim.get("sha256")!=checksum or claim.get("size")!=size
                        or claim.get("android_name")!=stopped.get("android_name")
                        or not _paired_receipt(claim,paired)):
                    return
                if key in _jobs:
                    _jobs[key].update(claim,state="outcome_unknown")
            # A committed claim is never repeated, including after a lost
            # reply or another Windows restart. Pairing is checked at send.
            reply=route.post(base+"/transfer/cancel/"+identity,json={},headers=headers)
            reply.raise_for_status()
            receipt=reply.json()
            if isinstance(receipt,dict) and receipt.get("id")==identity:
                if receipt.get("cancelled") is True and receipt.get("cancellation_requested",False) is False:
                    observed=dict(claim,state="cancelled",bytes_sent=current["received"],error=None,
                                  cancellation_requested=False,updated_at=time.time())
                elif receipt.get("cancelled") is False and receipt.get("cancellation_requested") is True:
                    observed=dict(claim,state="outcome_unknown",bytes_sent=current["received"],
                                  cancellation_requested=True,error="Android cancellation requested; awaiting exact cleanup receipt",
                                  updated_at=time.time())
                else:return
                with _guard:
                    durable=session_journal.save_transfer_receipt(observed)
                    if key in _jobs:_jobs[key].update(durable)
                return durable
    except Exception:
        # Keep the durable stop and any single dispatch claim. A subsequent
        # status request may reconcile; no automatic remote mutation replay.
        return


def cancel_transfer(key: str,*,worker_key=None):
    with _guard:
        job=_jobs.get(key)
        if job is None:
            job=session_journal.get_transfer_receipt(key)
            if job is None:raise HTTPException(404,"Unknown transfer")
        _require_resolved_receive_pair(job,worker_key)
        if job["state"] in ("completed","failed","cancelled"):
            return {"ok":False,"state":job["state"]}
        active=key in _cancels
        try:
            stopped=session_journal.request_transfer_stop(key)
        except Exception as exc:
            if active:_cancels[key].set()
            raise HTTPException(503,"Transfer Stop storage unavailable; local execution withdrawn") from exc
        if not stopped:
            if active:_cancels[key].set()
            raise HTTPException(503,"Transfer Stop receipt unavailable")
        if key in _jobs:_jobs[key].update(stopped)
        if active:_cancels[key].set()
        if stopped["state"] in ("completed","failed","cancelled"):
            return {"ok":False,"state":stopped["state"]}
    if not active:
        # Do not hold the Windows worker lock while waiting for the phone.
        # The durable stop already fences every local resume.
        observed=_cancel_detached_forward(key,stopped)
        if observed is not None and observed.get("state")=="cancelled":
            return {"ok":True,"state":"cancelled","stop_requested":True}
        return {"ok":True,"state":"outcome_unknown","stop_requested":True}
    return {"ok":True,"state":"cancelling"}


# Reverse transfer uses the SAME queue, pairing, receipt ledger and transport.
# The phone is the source authority; Windows never supplies an Android path.
def _export_inventory(client):
    response=client.export_read("/transfer/export/list",{})
    response.raise_for_status()
    body=response.json()
    if not isinstance(body,dict) or body.get("ok") is not True:
        raise ValueError("Invalid export list")
    entries=body.get("exports")
    if not isinstance(entries,list) or len(entries)>MAX_PHONE_EXPORTS:
        raise ValueError("Invalid export list")
    seen=set()
    for row in entries:
        if (not isinstance(row,dict) or not re.fullmatch(r"[a-f0-9]{32}",str(row.get("id","")))
            or row.get("state")!="ready" or type(row.get("size")) is not int
            or not 0<=row["size"]<=TRANSFER_LIMIT or not isinstance(row.get("name"),str)
            or not 1<=len(row["name"])<=180 or not re.fullmatch(r"[a-f0-9]{64}",str(row.get("sha256","")))
            or type(row.get("chunk_max")) is not int or not 1<=row["chunk_max"]<=CHUNK
            or ("range_integrity_bound" in row and type(row["range_integrity_bound"]) is not bool)
            or type(row.get("expires_at_ms")) is not int):
            raise ValueError("Invalid prepared export metadata")
        if row["id"] in seen: raise ValueError("Duplicate prepared export identity")
        seen.add(row["id"])
    inventory={"exports":entries}
    # Android omits unreadable records from exports. Only carry its
    # aggregate hint; legacy phones did not report this field.
    if "unavailable_count" in body:
        count=body["unavailable_count"]
        if type(count) is not int or not 0<=count<(1<<31):
            raise ValueError("Invalid unavailable export count")
        inventory["unavailable_count"]=count
    return inventory


def _missing_export_detail(inventory):
    if inventory.get("unavailable_count"):
        return "Selected phone export unavailable. The phone could not list every prepared file."
    return "Selected phone export not listed. It may have expired or been revoked."


def list_phone_exports():
    paired=phone_pairing()
    if not paired:raise HTTPException(503,"Phone not paired")
    try:
        with httpx.Client(timeout=httpx.Timeout(12.0,connect=3.0),trust_env=False,follow_redirects=False) as http:
            client=_TransferTransport(http,paired["base_url"],paired["token"],phone_pairing)
            client.route="native-wss"
            inventory=_export_inventory(client)
            return {"ok":True,**inventory,"transport":client.route}
    except (httpx.HTTPError,ValueError,TypeError) as exc:
        raise HTTPException(503,"Prepared phone exports unavailable: "+type(exc).__name__) from exc

def _read_export_chunk(client,meta,offset,length):
    response=client.export_read("/transfer/export/chunk",
        {"export_id":meta["id"],"offset":offset,"length":length})
    response.raise_for_status()
    row=response.json()
    if (not isinstance(row,dict) or row.get("id")!=meta["id"] or row.get("sha256")!=meta["sha256"]
        or type(row.get("size")) is not int or row["size"]!=meta["size"]
        or row.get("state")!="ready" or type(row.get("offset")) is not int or row["offset"]!=offset
        or type(row.get("length")) is not int or row["length"]!=length
        or (meta.get("range_integrity_bound") is True and row.get("range_integrity_bound") is not True)
        or ("range_integrity_bound" in row and type(row["range_integrity_bound"]) is not bool)):
        raise ValueError("Prepared export identity or range changed")
    encoded=row.get("data")
    if not isinstance(encoded,str) or len(encoded)!=4*((length+2)//3):
        raise ValueError("Invalid export chunk length")
    chunk=base64.b64decode(encoded,validate=True)
    if len(chunk)!=length or hashlib.sha256(chunk).hexdigest()!=row.get("chunk_sha256"):
        raise ValueError("Export chunk checksum mismatch")
    if row.get("range_integrity_bound") is True:
        meta["range_integrity_bound"]=True
    return chunk

def _file_object_key(info):
    """Private, rename-stable identity for a regular staged file."""
    if not stat.S_ISREG(info.st_mode) or info.st_ino<=0:
        raise ValueError("File system cannot identify the staged transfer object")
    key=(info.st_dev,info.st_ino,getattr(info,"st_birthtime_ns",None))
    return hashlib.sha256(repr(key).encode("ascii")).hexdigest()

def _receive_parent_key(parent):
    """Opaque identity of the authorized directory, stable across child writes."""
    info=folder_bundle._safe_info(parent,True)
    if info.st_ino<=0:
        raise ValueError("File system cannot identify the transfer destination directory")
    key=(info.st_dev,info.st_ino,getattr(info,"st_birthtime_ns",None))
    return hashlib.sha256(repr(key).encode("ascii")).hexdigest()

def _digest_file(path,expected_size,cancel,*,file_key=None):
    digest=hashlib.sha256()
    total=0
    before=path.lstat()
    if not stat.S_ISREG(before.st_mode) or before.st_size!=expected_size:
        raise ValueError("Destination is not the expected regular file")
    if file_key is not None and _file_object_key(before)!=file_key:
        raise ValueError("Destination is not the verified staged transfer object")
    with path.open("rb") as f:
        opened=os.fstat(f.fileno())
        if _source_signature(opened)!=_source_signature(before):
            raise ValueError("Destination changed during verification")
        while data:=f.read(1024*1024):
            if cancel.is_set():raise InterruptedError("Cancelled")
            digest.update(data);total+=len(data)
        _require_source_unchanged(f,_source_signature(opened))
    if total!=expected_size or _source_signature(path.lstat())!=_source_signature(before):
        raise ValueError("Destination changed during verification")
    return digest.hexdigest()

def _resume_export_prefix(output,route,meta,row,offset,opened,stage_key,cancel,require_destination):
    """Hash the durable prefix; repair damage in our own staged object only."""
    expected,retained_key=row.get("prefix_sha256"),row.get("staging_file_key")
    if (retained_key is not None or expected is not None) and (
        retained_key!=stage_key or not isinstance(expected,str)
        or not re.fullmatch(r"[a-f0-9]{64}",expected)):
        raise ValueError("Invalid retained staging receipt")
    checksum=hashlib.sha256()
    if expected is None:
        # A legacy receipt has no durable filesystem-object proof. Before
        # adopting this path, validate all existing bytes, including any
        # suffix beyond the committed offset that will later be discarded.
        for start in range(0,opened.st_size,meta["chunk_max"]):
            if cancel.is_set():raise InterruptedError("Cancelled")
            length=min(meta["chunk_max"],opened.st_size-start)
            chunk=_read_export_chunk(route,meta,start,length)
            if cancel.is_set():raise InterruptedError("Cancelled")
            output.seek(start)
            if output.read(length)!=chunk:
                raise ValueError("Legacy partial differs from the original; no repair attempted")
            if start<offset:
                checksum.update(chunk[:offset-start])
        _require_source_unchanged(output,_source_signature(opened))
        return checksum
    remaining=offset
    while remaining:
        if cancel.is_set():raise InterruptedError("Cancelled")
        chunk=output.read(min(1024*1024,remaining))
        if not chunk:raise ValueError("Partial file truncated")
        checksum.update(chunk);remaining-=len(chunk)
    if checksum.hexdigest()==expected:
        return checksum
    if offset==0:
        raise ValueError("Invalid empty-prefix checksum")

    # Only an already-bound object may be repaired in place.
    repaired=False
    checksum=hashlib.sha256()
    for start in range(0,offset,meta["chunk_max"]):
        if cancel.is_set():raise InterruptedError("Cancelled")
        length=min(meta["chunk_max"],offset-start)
        chunk=_read_export_chunk(route,meta,start,length)
        if cancel.is_set():raise InterruptedError("Cancelled")
        output.seek(start)
        if output.read(length)!=chunk:
            require_destination()
            output.seek(start)
            if cancel.is_set():raise InterruptedError("Cancelled")
            output.write(chunk)
            repaired=True
        checksum.update(chunk)
    if checksum.hexdigest()!=expected:
        raise ValueError("Recovered prefix differs from its durable original checksum")
    if repaired:
        output.flush();os.fsync(output.fileno())
    return checksum

def _publish_export(part,dest):
    # No overwrite, including a race after admission. Windows rename fails
    # when the target exists. POSIX link is atomic/no-clobber; both paths are
    # in the same directory. Fail closed if the filesystem lacks support.
    if os.name=="nt":
        os.rename(part,dest)
    else:
        os.link(part,dest)
        part.unlink()

def _receive_export(key,dest,paired,cancel,safe_path,max_upload,expected_export=None):
    part=dest.parent/(".asterion-export-"+key+".part")
    try:
        with httpx.Client(timeout=httpx.Timeout(30.0,connect=5.0),trust_env=False,follow_redirects=False) as http:
            route=_TransferTransport(http,paired["base_url"],paired["token"],phone_pairing,
                                     export_cancel=cancel)
            route.route="native-wss"
            row=dict(_jobs[key])
            parent_key=row["destination_parent_key"]
            def require_destination():
                if safe_path(str(dest))!=dest or _receive_parent_key(dest.parent)!=parent_key:
                    raise ValueError("Windows destination directory changed")
                if (phone_pairing() or {}).get("token")!=paired["token"]:
                    raise ValueError("Phone authorization changed")
            require_destination()
            if "expected_export_sha256" in row:
                retained=(row.get("expected_export_name"),row.get("expected_export_size"),
                          row["expected_export_sha256"])
                if expected_export is not None and retained!=expected_export:
                    raise ValueError("Batch export snapshot binding changed")
                expected_export=retained
            # A durable publication-intent receipt binds the verified bytes
            # AND the exact staged object. Matching content alone cannot prove
            # that finalization published an independently created target.
            # Never initiate a new transfer, overwrite or publish on this path.
            if row.get("publication_pending") is True and (dest.exists() or dest.is_symlink()):
                size,digest,stage_key=row.get("size"),row.get("sha256"),row.get("staging_file_key")
                if (type(size) is not int or not 0<=size<=TRANSFER_LIMIT or
                    row.get("bytes_sent")!=size or not isinstance(digest,str) or
                    not re.fullmatch(r"[a-f0-9]{64}",digest) or
                    not isinstance(stage_key,str) or not re.fullmatch(r"[a-f0-9]{64}",stage_key)):
                    raise ValueError("Invalid publication recovery receipt")
                require_destination()
                verified_signature=_source_signature(dest.lstat())
                if _digest_file(dest,size,cancel,file_key=stage_key)!=digest:
                    raise ValueError("Existing destination checksum differs")
                if cancel.is_set():
                    raise InterruptedError("Cancelled")
                require_destination()
                if _source_signature(dest.lstat())!=verified_signature:
                    raise ValueError("Published Windows file changed before recovery acknowledgement")
                if part.exists() and not part.is_symlink() and part.samefile(dest):
                    part.unlink()
                _update(key,state="completed",error=None,publication_pending=False,bytes_sent=size,result={
                    "name":dest.name,"size":size,"sha256":digest,"verified":True,
                    "direction":"phone_to_pc","transport":row.get("transport","unknown"),
                    "reconciled_local":True})
                return
            inventory=_export_inventory(route)
            meta=next((x for x in inventory["exports"] if x["id"]==row["export_id"]),None)
            if meta is None:raise ValueError(_missing_export_detail(inventory))
            size,digest=meta["size"],meta["sha256"]
            if expected_export is not None and (meta["name"],size,digest)!=expected_export:
                raise ValueError("Prepared export changed since batch admission")
            if max_upload and size>max_upload:
                raise ValueError("Configured Windows upload limit exceeded")
            if row.get("sha256") and (row["sha256"]!=digest or row["size"]!=size):
                raise ValueError("Retained export identity changed")
            require_destination()
            _update(key,state="transferring",size=size,sha256=digest,android_name=meta["name"],transport=route.route)
            # Only the durable publication-intent path above may reconcile
            # an already-published file. Matching bytes alone do not prove
            # that Control published a pre-existing user file.
            if dest.exists() or dest.is_symlink():
                raise FileExistsError("Destination exists without verified publication intent; no overwrite")
            else:
                require_destination()
                flags=os.O_RDWR|os.O_CREAT|os.O_EXCL|getattr(os,"O_BINARY",0)|getattr(os,"O_NOFOLLOW",0)
                if part.exists() or part.is_symlink():
                    if not row.get("sha256"):
                        raise ValueError("Unassociated partial file; no reuse")
                    before=part.lstat()
                    if not stat.S_ISREG(before.st_mode) or before.st_nlink!=1:
                        raise ValueError("Invalid partial file")
                    fd=os.open(part,os.O_RDWR|getattr(os,"O_BINARY",0)|getattr(os,"O_NOFOLLOW",0))
                    opened=os.fstat(fd)
                    if (opened.st_dev,opened.st_ino)!=(before.st_dev,before.st_ino):
                        os.close(fd);raise ValueError("Partial file changed")
                else:
                    if row.get("bytes_sent",0)>0:
                        raise ValueError("Retained partial bytes unavailable")
                    # Destination checks and journal writes can block. Honor
                    # a stop immediately before each staging mutation.
                    if cancel.is_set():raise InterruptedError("Cancelled")
                    fd=os.open(part,flags,0o600)
                with os.fdopen(fd,"r+b") as output:
                    opened=os.fstat(output.fileno())
                    stage_key=_file_object_key(opened)
                    offset=row.get("bytes_sent",0)
                    if not 0<=offset<=opened.st_size<=size:
                        raise ValueError("Retained partial offset changed")
                    if size-opened.st_size>shutil.disk_usage(dest.parent).free:
                        raise OSError("Insufficient Windows storage to finish receiving this file")
                    require_destination()
                    checksum=_resume_export_prefix(output,route,meta,row,offset,opened,stage_key,cancel,
                                                   require_destination)
                    require_destination()
                    _update(key,bytes_sent=offset,recovered_bytes=offset,transport=route.route,
                            staging_file_key=stage_key,prefix_sha256=checksum.hexdigest())
                    # Bytes past the retained checkpoint were not committed
                    # to the journal. Recover from the exact durable offset.
                    if opened.st_size>offset:
                        if cancel.is_set():raise InterruptedError("Cancelled")
                        output.truncate(offset);output.flush();os.fsync(output.fileno())
                    output.seek(offset)
                    while offset<size:
                        if cancel.is_set():raise InterruptedError("Cancelled")
                        length=min(meta["chunk_max"],size-offset)
                        chunk=_read_export_chunk(route,meta,offset,length)
                        if cancel.is_set():raise InterruptedError("Cancelled")
                        require_destination()
                        if cancel.is_set():raise InterruptedError("Cancelled")
                        output.write(chunk);output.flush();os.fsync(output.fileno())
                        checksum.update(chunk);offset+=len(chunk)
                        _update(key,bytes_sent=offset,transport=route.route,prefix_sha256=checksum.hexdigest())
                    if checksum.hexdigest()!=digest:
                        raise ValueError("Complete export checksum mismatch")
                _update(key,state="verifying",bytes_sent=size)
                if cancel.is_set():raise InterruptedError("Cancelled")
                require_destination()
                # Recheck the staged file itself, not just the streamed hash.
                # Pin the exact metadata epoch across the durable intent write:
                # file-object identity alone would accept same-inode edits.
                verified_signature=_source_signature(part.lstat())
                if _digest_file(part,size,cancel,file_key=stage_key)!=digest:
                    raise ValueError("Staged Windows file checksum mismatch")
                # Persist verified intent before the only publication step.
                # A crash at any later instruction can be reconciled without
                # dispatching an additional remote read or overwriting anything.
                _update(key,publication_pending=True,transport=route.route)
                if cancel.is_set():raise InterruptedError("Cancelled")
                require_destination()
                current=part.lstat()
                if _file_object_key(current)!=stage_key or _source_signature(current)!=verified_signature:
                    raise ValueError("Staged Windows file changed before publication")
                # Directory and staging lookups can block. Honor a stop that
                # arrived during either check before making the file visible.
                if cancel.is_set():raise InterruptedError("Cancelled")
                _publish_export(part,dest)
                require_destination()
                # Publication can itself change metadata. Pin the published
                # object through the final destination check, just as on recovery.
                published_signature=_source_signature(dest.lstat())
                if _digest_file(dest,size,threading.Event(),file_key=stage_key)!=digest:
                    raise ValueError("Published Windows checksum mismatch")
                require_destination()
                if _source_signature(dest.lstat())!=published_signature:
                    raise ValueError("Published Windows file changed before acknowledgement")
            _update(key,state="completed",error=None,publication_pending=False,bytes_sent=size,result={
                "name":dest.name,"size":size,"sha256":digest,"verified":True,
                "direction":"phone_to_pc","transport":route.route})
    except Exception as e:
        # Keep committed bytes for an explicit resume. Never replay a
        # publication, delete the original Android file or replace a target.
        if cancel.is_set():
            with _guard:
                durable=session_journal.request_transfer_stop(key)
                if durable is not None:_jobs[key].update(durable)
        _update(key,state="outcome_unknown",error=type(e).__name__+": "+str(e)[:160])
    finally:
        _release_worker(key)

def export_receive_id(export_id,dest):
    destination_key=hashlib.sha256(os.path.normcase(str(dest)).encode()).hexdigest()
    return hashlib.sha256(("phone-export:"+export_id+":"+destination_key).encode()).hexdigest()[:32]


def _export_receive_scope(data,safe_path):
    try:
        dest=safe_path(data.pc_path)
        parent_key=_receive_parent_key(dest.parent)
    except PermissionError as exc:
        raise HTTPException(403,"Destination path access denied") from exc
    except (OSError,ValueError) as exc:
        raise HTTPException(422,"Select a Windows filename in an existing authorized directory") from exc
    if dest.is_dir():raise HTTPException(422,"Select a Windows filename in an existing authorized directory")
    paired=phone_pairing()
    if not paired:raise HTTPException(503,"Phone not paired")
    destination_key=hashlib.sha256(os.path.normcase(str(dest)).encode()).hexdigest()
    pairing_key=hashlib.sha256(paired["token"].encode()).hexdigest()
    key=export_receive_id(data.export_id,dest)
    return dest,parent_key,paired,destination_key,pairing_key,key


def _export_scope_pin(key,parent_key,pairing_key,worker_key):
    # An opaque equality witness, not a credential and not operation authority.
    return hashlib.sha256(("phone-export-receive-scope/1\0"+key+"\0"+parent_key+"\0"+pairing_key+"\0"+worker_key).encode()).hexdigest()


def resolve_export_receive_identity(data:ExportReceiptRequest,safe_path,worker_key):
    """Resolve existing authorized Windows path identity, without creating a
    file/job, contacting the phone, reserving execution or dispatching work."""
    if not isinstance(worker_key,str) or not re.fullmatch(r"[a-f0-9]{64}",worker_key):
        raise HTTPException(401,"Original authenticated Windows bearer required")
    dest,parent_key,paired,destination_key,pairing_key,key=_export_receive_scope(data,safe_path)
    # Do not touch the job ledger at resolution time. Collision and existing
    # receipt checks belong to the independently authorized actual admission.
    current=phone_pairing()
    try:parent_current=_receive_parent_key(dest.parent)==parent_key
    except (OSError,ValueError):parent_current=False
    if not current or current.get("token")!=paired.get("token") or not parent_current:
        raise HTTPException(409,"Selected destination or phone authorization changed")
    return {"id":key,"direction":"phone_to_pc","destination_parent_key":parent_key,
            "scope_pin":_export_scope_pin(key,parent_key,pairing_key,worker_key),"identity_only":True}


def lookup_export_receive(data:ExportReceiptRequest,safe_path,worker_key=None):
    """Find one retained local receive without calling Android or dispatching work."""
    try:
        dest=safe_path(data.pc_path)
        parent_key=_receive_parent_key(dest.parent)
    except PermissionError as exc:
        raise HTTPException(403,"Destination path access denied") from exc
    except (OSError,ValueError) as exc:
        raise HTTPException(422,"Select the original Windows filename") from exc
    if dest.is_dir():
        raise HTTPException(422,"Select the original Windows filename")
    paired=phone_pairing()
    if not paired:raise HTTPException(503,"Phone not paired")
    destination_key=hashlib.sha256(os.path.normcase(str(dest)).encode()).hexdigest()
    pairing_key=hashlib.sha256(paired["token"].encode()).hexdigest()
    key=export_receive_id(data.export_id,dest)
    with _guard:
        row=_jobs.get(key) or session_journal.get_transfer_receipt(key)
        if (row is None or row.get("id")!=key or row.get("direction")!="phone_to_pc"
                or row.get("export_id")!=data.export_id or row.get("destination_key")!=destination_key
                or row.get("pairing_key")!=pairing_key or row.get("destination_parent_key",parent_key)!=parent_key):
            raise HTTPException(404,"Original export receipt unavailable; nothing submitted")
        _require_resolved_receive_pair(row,worker_key)
        state=row.get("state")
        if state not in ("queued","hashing","starting","transferring","verifying","publishing","cancelling",
                         "completed","failed","cancelled","outcome_unknown"):
            raise HTTPException(409,"Retained export state unavailable; nothing submitted")
        return {"id":key,"status":state,"direction":"phone_to_pc","receipt_only":True}


def start_export_receive(data:ExportReceiveRequest,safe_path,max_upload=0,expected_id=None,*,
                         expected_pairing_key=None,expected_export=None,expected_destination_key=None,
                         expected_destination_parent_key=None,require_new=False,
                         worker_stop: threading.Event | None=None,batch_parent_id=None,worker_key=None):
    dest,parent_key,paired,destination_key,pairing_key,key=_export_receive_scope(data,safe_path)
    if expected_destination_parent_key is not None and parent_key!=expected_destination_parent_key:
        raise HTTPException(409,"Batch destination directory changed before dispatch")
    if expected_pairing_key is not None and pairing_key!=expected_pairing_key:
        raise HTTPException(409,"Batch phone authorization changed")
    if expected_destination_key is not None and destination_key!=expected_destination_key:
        raise HTTPException(409,"Batch destination changed before dispatch")
    admitted=(getattr(data,"expected_id",None),getattr(data,"destination_parent_key",None),getattr(data,"scope_pin",None))
    if any(value is not None for value in admitted):
        if (expected_id is not None or not isinstance(worker_key,str) or not re.fullmatch(r"[a-f0-9]{64}",worker_key)
                or admitted!=(key,parent_key,_export_scope_pin(key,parent_key,pairing_key,worker_key))):
            raise HTTPException(409,"Original resolved export identity or scope changed; nothing submitted")
    # Explicit resume must prove the original export and exact destination
    # before any queue entry, path creation or network transfer is possible.
    if expected_id is not None and expected_id!=key:
        raise HTTPException(409,"Choose the original prepared file and exact Windows destination")
    with _guard:
        prior=_jobs.get(key) or session_journal.get_transfer_receipt(key)
        if expected_id is not None and prior is None:
            raise HTTPException(404,"Original export receipt unavailable; no new transfer submitted")
        if prior is not None:
            _require_resolved_receive_pair(prior,worker_key)
            if require_new:
                raise HTTPException(409,"Child receipt already exists; no batch dispatch")
            if (prior.get("direction")!="phone_to_pc" or prior.get("export_id")!=data.export_id
                or prior.get("destination_key")!=destination_key or prior.get("pairing_key")!=pairing_key
                or prior.get("receive_worker_key") is not None and prior.get("destination_parent_key")!=parent_key
                or admitted[0] is not None and prior.get("destination_parent_key",parent_key)!=parent_key):
                raise HTTPException(409,"Retained export authorization changed")
            if key in _cancels or prior.get("state")=="completed" or expected_id is None:
                # A lost acknowledgement followed by the same Receive request
                # is a status lookup, never permission to replay the operation.
                return {"id":key,"status":prior["state"],"direction":"phone_to_pc"}
            if prior.get("stop_requested") is True:
                raise HTTPException(409,"Transfer was stopped; only receipt review is allowed")
            if prior.get("state")!="outcome_unknown":
                raise HTTPException(409,"Retained export cannot resume")
            if prior.get("destination_parent_key",parent_key)!=parent_key:
                raise HTTPException(409,"Choose the original authorized Windows directory")
        elif dest.exists() or dest.is_symlink():
            raise HTTPException(409,"Destination already exists; choose a different filename")
        if len(_cancels)>=3:
            raise HTTPException(429,"Asterion Control transfer queue full")
        for active in _active_sources.values():
            if active[0]=="receive:"+destination_key:
                raise HTTPException(409,"Destination has an active receive")
        record=dict(prior or {"id":key,"direction":"phone_to_pc","export_id":data.export_id,
            "destination_key":destination_key,"pairing_key":pairing_key,"pc_name":dest.name,
            "bytes_sent":0,"size":0,"created_at":time.time(),"result":None},
            destination_parent_key=parent_key,state="queued",error=None,updated_at=time.time())
        if batch_parent_id is not None:record["batch_parent_id"]=batch_parent_id
        if expected_export is not None:
            record.update(expected_export_name=expected_export[0],expected_export_size=expected_export[1],
                          expected_export_sha256=expected_export[2])
        if admitted[0] is not None:
            record["receive_worker_key"]=worker_key
            current=phone_pairing()
            try:parent_current=_receive_parent_key(dest.parent)==parent_key
            except (OSError,ValueError):parent_current=False
            if not current or current.get("token")!=paired.get("token") or not parent_current:
                raise HTTPException(409,"Original resolved export scope changed before admission")
        try:
            saved=session_journal.save_transfer_receipt(record)
            if saved.get("state")!="queued" or saved.get("stop_requested") is True:raise RuntimeError("Retained receipt advanced")
        except session_journal.BatchStopConflict as exc:
            raise HTTPException(409,"Transfer batch was stopped; nothing submitted") from exc
        except Exception as exc:
            raise HTTPException(503,"Transfer receipt storage unavailable; nothing submitted") from exc
        _jobs[key]=record
        cancel=worker_stop if worker_stop is not None else threading.Event()
        _cancels[key]=cancel
        _active_sources[key]=("receive:"+destination_key,"receive:"+key)
    try:
        args=(key,dest,paired,cancel,safe_path,max_upload)
        if expected_export is not None:args+=(expected_export,)
        _workers.submit(_receive_export,*args)
    except Exception:
        with _guard:
            _cancels.pop(key,None);_active_sources.pop(key,None)
            _update(key,state="outcome_unknown",error="Receive worker unavailable")
        raise HTTPException(503,"Receive worker unavailable")
    return {"id":key,"status":"queued","direction":"phone_to_pc"}
