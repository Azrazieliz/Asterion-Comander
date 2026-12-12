"""Private, read-only Nexus original inspection in the existing Control host.

Use the installed Nexus Gateway and private machine grant. No TeraBox client,
second catalogue, new credentials, public listener, or GitHub pixel export.
One selected original is retained in process memory or explicitly prepared in a
private delete-on-close temporary file for bounded inspection.
"""
from __future__ import annotations

import hashlib
import hmac
import importlib
import importlib.util
import io
import os
import re
import secrets
import shutil
import sys
import threading
import tempfile
import time
import uuid
from pathlib import Path
from urllib.parse import quote

from fastapi import APIRouter, Depends, Header, HTTPException, Request
from fastapi.responses import JSONResponse, Response, StreamingResponse
from pydantic import BaseModel, ConfigDict, Field, StrictBool, StrictInt, ValidationError
from typing import Literal

from .security import configured_token
from .pairing import private_peer

MAX_ORIGINAL=32*1024*1024
MAX_EXACT_EXTENT=(1<<53)-1  # exact JSON/JavaScript integer extent, not a staging quota
STAGING_DISK_RESERVE=128*1024*1024
STAGED_TTL=600  # idle lease, renewed only by an authorized range read
STAGED_ACQUISITION_TTL=900  # idle lease, renewed only after actual progress
STAGED_STEP_BYTES=64*1024*1024
STAGED_STEP_SECONDS=12
ORIGINAL_RANGE=8*1024*1024
MAX_PIXELS=32_000_000
MAX_DETAIL=1_048_576
MAX_FRAME=63
MAX_FRAME_WORK=96_000_000
TTL=180
FORMAT={"image/jpeg":"JPEG","image/png":"PNG","image/webp":"WEBP","image/gif":"GIF","image/bmp":"BMP"}
# Active documents are never embedded. Only explicitly supported local
# browser media decoders receive an original as audio/video.
AUDIO_MIME=frozenset(("audio/mpeg","audio/mp4","audio/aac","audio/ogg","audio/wav","audio/x-wav","audio/flac","audio/webm"))
VIDEO_MIME=frozenset(("video/mp4","video/webm","video/ogg","video/quicktime"))
PINNED_RUNTIME="runtime-006c6134a09e"
NO_STORE={"Cache-Control":"no-store","X-Content-Type-Options":"nosniff","Referrer-Policy":"no-referrer"}


def owner_only(request:Request,authorization:str|None=Header(default=None)):
    # Device-pairing tokens authorize device control, not the owner's Nexus
    # machine grant. Do not silently delegate the corpus to those clients.
    supplied=authorization[7:] if authorization and authorization.startswith("Bearer ") else ""
    if not hmac.compare_digest(supplied.encode(),configured_token().encode()):
        raise HTTPException(401,"Nexus inspection requires the owner's Windows access key")
    private_transport(request)


def private_transport(request:Request):
    if not request.client or not private_peer(request.client.host):
        raise HTTPException(403,"Nexus inspection requires a private peer")
    # Plain HTTP over a LAN is not encrypted. Permit the existing local
    # dashboard only on loopback, or genuine HTTPS on a private peer.
    import ipaddress
    if not ipaddress.ip_address(request.client.host).is_loopback and request.url.scheme!="https":
        raise HTTPException(403,"Use the local Windows dashboard or existing private HTTPS transport")


class RequestModel(BaseModel):
    model_config=ConfigDict(extra="forbid")


class PageRequest(RequestModel):
    account:str=Field(min_length=1,max_length=128)
    root:str=Field(min_length=1,max_length=2048)
    cursor:str|None=Field(default=None,max_length=65536)
    recursive:bool=False
    media:Literal["all","image","video"]="all"
    include_owner_rating:StrictBool=False
    limit:StrictInt=Field(default=30,ge=1,le=50)


class AssetRequest(RequestModel):
    account:str=Field(min_length=1,max_length=128)
    asset_id:str=Field(min_length=1,max_length=256)
    path:str=Field(min_length=1,max_length=2048)
    revision:str=Field(pattern=r"^[a-f0-9]{64}$")


class PixelRequest(RequestModel):
    inspection_id:str=Field(pattern=r"^[a-f0-9]{32}$")
    mode:Literal["overview","detail"]="overview"
    frame:StrictInt=Field(default=0,ge=0,le=MAX_FRAME)
    left:StrictInt|None=Field(default=None,ge=0,le=MAX_PIXELS)
    top:StrictInt|None=Field(default=None,ge=0,le=MAX_PIXELS)
    width:StrictInt|None=Field(default=None,ge=1,le=MAX_DETAIL)
    height:StrictInt|None=Field(default=None,ge=1,le=MAX_DETAIL)


class CloseRequest(RequestModel):
    inspection_id:str=Field(pattern=r"^[a-f0-9]{32}$")


class OriginalRangeRequest(CloseRequest):
    offset:StrictInt=Field(ge=0,le=MAX_EXACT_EXTENT)
    length:StrictInt=Field(ge=1,le=8*1024*1024)


class StreamRequest(CloseRequest):
    mode:Literal["media","download"]


STREAM_BLOCK=1024*1024
STREAM_COOKIE="asterion_nexus_stream"
STREAM_PREFIX="/api/v1/nexus-inspection/stream/"


def stream_extent(header,size):
    """Single exact HTTP byte range. Unsupported multipart ranges fail closed."""
    if header is None:return 0,size-1,200
    invalid=HTTPException(416,"Requested original range is not satisfiable",
        headers={"Content-Range":f"bytes */{size}",**NO_STORE})
    if len(header)>100:raise invalid
    match=re.fullmatch(r"bytes=([0-9]*)-([0-9]*)",header)
    if not match or not any(match.groups()):raise invalid
    a,b=match.groups()
    if not a:
        count=int(b)
        if count<=0:raise invalid
        return max(0,size-count),size-1,206
    start=int(a)
    end=min(size-1,int(b)) if b else size-1
    if start>=size or end<start:raise invalid
    return start,end,206


def stream_identity(value):
    return hashlib.sha256(value.encode("utf-8")).hexdigest()


class LocalBackend:
    """Load exactly the already provisioned Nexus source/runtime, once.

    The default Windows directory and pin correspond to the existing host
    bootstrap and verified local-original runtime. Local deployment may set
    ASTERION_NEXUS_CORPUS_ROOT / ASTERION_NEXUS_RUNTIME_NAME to the exact
    approved newer runtime. No search of credentials or automatic upgrade.
    """
    def __init__(self):
        root=os.getenv("ASTERION_NEXUS_CORPUS_ROOT")
        if not root and os.name=="nt":
            root=r"D:\PrivateNexusCorpus"
        runtime_name=os.getenv("ASTERION_NEXUS_RUNTIME_NAME",PINNED_RUNTIME)
        if not root or not re.fullmatch(r"runtime-[a-f0-9]{12}",runtime_name):
            raise HTTPException(503,"Existing Nexus runtime not configured")
        root=Path(root).resolve(strict=True)
        runtime=root/runtime_name
        package=runtime/"remote_corpus"
        init=package/"__init__.py"
        config=root/"nexus-corpus.json"
        token_file=root/"machine.token"
        if not init.is_file() or not config.is_file() or not token_file.is_file():
            raise HTTPException(503,"Existing Nexus runtime or grant unavailable")
        if package.resolve()!=package or runtime.resolve()!=runtime or init.resolve()!=init:
            raise HTTPException(503,"Nexus runtime identity invalid")
        loaded=sys.modules.get("remote_corpus")
        if loaded is None:
            spec=importlib.util.spec_from_file_location("remote_corpus",init,submodule_search_locations=[str(package)])
            if spec is None or spec.loader is None:
                raise HTTPException(503,"Existing Nexus runtime could not be loaded")
            loaded=importlib.util.module_from_spec(spec)
            sys.modules["remote_corpus"]=loaded
            try:spec.loader.exec_module(loaded)
            except BaseException:
                sys.modules.pop("remote_corpus",None)
                raise
        if Path(loaded.__file__).resolve()!=init:
            raise HTTPException(503,"Different Nexus runtime already loaded; restart required")
        self.provider=importlib.import_module("remote_corpus.provider")
        secure=importlib.import_module("remote_corpus.securefs")
        secure.private_directory(root)
        self.identity=importlib.import_module("remote_corpus.client").asset_identity
        self.gateway=importlib.import_module("remote_corpus.service").Gateway(str(config))
        self.token_file=str(token_file)

    def token(self):
        # Nexus's own opened-file ACL and private-file validation. Never
        # return the token or provider config to Control's HTTP client.
        return self.provider.private_file(self.token_file,512).decode("ascii").strip()

    def authorize(self,token,asset=None):
        config,grant,revision=self.gateway.authenticate(token)
        if asset is not None:
            self.gateway.authorize(config,grant,asset["account"],asset["path"],"read")
        return revision

    def run(self,token,route,body):
        return self.gateway.run(token,route,body)


def _error(error):
    if isinstance(error,HTTPException):return error
    code=getattr(error,"code",None)
    status=getattr(error,"status",503)
    if not isinstance(code,str) or not re.fullmatch(r"[a-z0-9_]{1,100}",code):
        code="nexus_operation_unavailable"
    if type(status) is not int or status not in (400,401,403,404,409,413,416,422,429,500,502,503,504):
        status=503
    retry=getattr(error,"retry_after",None)
    headers={"Retry-After":str(retry)} if type(retry) is int and 0<retry<=86400 else None
    return HTTPException(status,detail=code,headers=headers)


def staging_space():
    """Available space on the actual private temporary-file volume."""
    try:return max(0,shutil.disk_usage(tempfile.gettempdir()).free-STAGING_DISK_RESERVE)
    except OSError:return 0


def preview_kind(mime,size,allow_large=False):
    if type(size) is not int or not 1<=size<=(MAX_EXACT_EXTENT if allow_large else MAX_ORIGINAL):return "metadata"
    if not isinstance(mime,str):return "attachment"
    if mime in FORMAT:return "raster"
    if mime in AUDIO_MIME:return "audio"
    if mime in VIDEO_MIME:return "video"
    return "attachment"


def _rating_evidence(row,page_revision):
    """Project the gateway's manual decision only. Never score or resolve conflicts here."""
    knowledge=row.get("knowledge")
    if not isinstance(knowledge,dict):return None
    status=knowledge.get("knowledge_status")
    if status in ("not_authorized","knowledge_store_unavailable","store_unavailable",
                  "binding_conflict","stale_or_unverified_binding"):
        return {"knowledge_status":status}
    # Live traversal does not freeze the Knowledge publication. Do not mix
    # row evidence from an earlier revision with the page's final revision.
    if (status not in ("indexed_binding","registry_only","not_indexed_in_snapshot") or
        not isinstance(page_revision,str) or not re.fullmatch(r"[a-f0-9]{64}",page_revision) or
        knowledge.get("knowledge_revision")!=page_revision):
        return None
    result={"knowledge_status":status,"knowledge_revision":page_revision}
    ratings=knowledge.get("ratings")
    if not isinstance(ratings,dict):return result
    decision,owner=ratings.get("status"),ratings.get("owner")
    if decision in ("unknown","unrated","owner_rating_conflict") and owner is None:
        result["ratings"]={"status":decision,"owner":None}
        return result
    if decision!="rated" or not isinstance(owner,dict):return result
    score,source,revision=owner.get("score"),owner.get("source"),owner.get("revision")
    if (owner.get("manual") is not True or type(score) is not int or not 0<=score<=100 or
        type(revision) is not int or not 0<=revision<=MAX_EXACT_EXTENT):
        return result
    # Both v1 bindings depend on an exact provider checksum. The registry
    # additionally pins a SHA-256; neither is a local readback receipt.
    if (row.get("provider")!="terabox" or not isinstance(row.get("provider_md5"),str) or
        not re.fullmatch(r"[a-f0-9]{32}",row["provider_md5"])):
        return result
    if source=="fusion.precision_overall":
        if status!="indexed_binding" or ratings.get("core")!=owner:return result
    elif source=="nexus.file_ratings":
        proof=knowledge.get("source_provenance")
        if (ratings.get("registry")!=owner or row.get("verification")!="existing_verified_remote_sha256" or
            not isinstance(proof,dict) or proof.get("proof")!="nexus.remote_content_proofs" or
            not isinstance(row.get("sha256"),str) or not re.fullmatch(r"[a-f0-9]{64}",row["sha256"]) or
            any(proof.get(k)!=row.get(k) for k in ("account","asset_id","provider"))):
            return result
    else:return result
    # Preserve explicit zero. Do not return other nested subjects, scores,
    # classifications, source payloads, or an original verification claim.
    result["ratings"]={"status":decision,"owner":{k:owner[k] for k in ("manual","score","source","revision")}}
    return result


def _matches_original_range(asset,confirmed):
    """Match the pinned source, not a claim that the range proves the whole file."""
    if (not isinstance(confirmed,dict) or type(confirmed.get("size_bytes")) is not int or
        any(confirmed.get(k)!=asset.get(k) for k in (
            "account","asset_id","path","revision","size_bytes","provider_md5","mime",
            "provider","object_id","modified_at_ms","folder"))):
        return False
    if confirmed.get("sha256")==asset.get("sha256"):
        return True
    # In remote_corpus v1, Knowledge.asset enriches /asset with a verified
    # registry SHA-256. /original instead returns the fresh, un-enriched
    # provider entry. Only that explicit pair can omit the registry digest
    # on a range. Keep the pinned SHA-256 AND MD5 for mandatory readback
    # verification before exposing bytes or claiming checksum verification.
    return (asset.get("provider")=="terabox" and asset.get("folder") is False and
            confirmed.get("folder") is False and isinstance(confirmed.get("object_id"),str) and
            type(confirmed.get("modified_at_ms")) is int and
            asset.get("verification")=="existing_verified_remote_sha256" and
            asset.get("sha256") is not None and asset.get("provider_md5") is not None and
            confirmed.get("verification")=="provider_metadata_only" and
            "sha256" in confirmed and confirmed["sha256"] is None)


class _StagedOriginalChanged(HTTPException):
    def __init__(self):
        super().__init__(409,"Staged original no longer matches the admitted bytes; select it again")


class _VerifiedRasterReader(io.RawIOBase):
    """Seekable decoder view. Never give Pillow the mutable staging handle."""
    def __init__(self,original):
        super().__init__()
        self.original=original
        self.position=0

    def readable(self):return True
    def seekable(self):return True
    def tell(self):return self.position

    def seek(self,offset,whence=io.SEEK_SET):
        if whence==io.SEEK_CUR:offset+=self.position
        elif whence==io.SEEK_END:offset+=len(self.original)
        elif whence!=io.SEEK_SET:raise ValueError("Invalid original seek mode")
        if offset<0:raise ValueError("Invalid original seek offset")
        self.position=offset
        return offset

    def readinto(self,target):
        length=min(len(target),len(self.original)-self.position,
                   self.original.block_size-self.position%self.original.block_size)
        if length<=0:return 0
        target[:length]=self.original.read(self.position,length)
        self.position+=length
        return length


class OriginalBuffer:
    """One exact original prefix; large reads never aggregate in host RAM.

    The OS-owned temporary handle is deleted on close, including grant
    revocation, expired partials, failed checks and normal workspace exit.
    No reusable catalogue, path supplied by a client or persisted grant.
    """
    def __init__(self,staged):
        self.staged=staged
        self.file=tempfile.TemporaryFile(mode="w+b",buffering=0,prefix="asterion-nexus-") if staged else None
        self.block_size=min(ORIGINAL_RANGE,STREAM_BLOCK)
        self.commitments=None
        self.memory=None if staged else bytearray()
        self.extent=0
        self.sha=hashlib.sha256();self.md5=hashlib.md5(usedforsecurity=False)

    def __len__(self):return self.extent

    def extend(self,data):
        if self.commitments is not None:raise ValueError("Staged original is sealed")
        if self.file is not None:
            self.file.seek(self.extent)
            if self.file.write(data)!=len(data):raise IOError("Original staging write incomplete")
        else:self.memory.extend(data)
        self.extent+=len(data)
        self.sha.update(data);self.md5.update(data)

    def read(self,offset,length):
        if offset<0 or length<0 or offset+length>self.extent:raise ValueError("Invalid retained original range")
        if self.file is None:return bytes(self.memory[offset:offset+length])
        if not length:return b""
        # Verify exactly the bytes about to be released, not a second read
        # and not a self-reported digest of an already altered range.
        end=offset+length
        start=offset-offset%self.block_size
        parts=[]
        try:
            if self.commitments is None or os.fstat(self.file.fileno()).st_size!=self.extent:
                raise _StagedOriginalChanged()
            self.commitments.seek(32*(start//self.block_size))
            self.file.seek(start)
            for pos in range(start,end,self.block_size):
                count=min(self.block_size,self.extent-pos)
                data=self.file.read(count)
                if len(data)!=count or hashlib.sha256(data).digest()!=self.commitments.read(32):
                    raise _StagedOriginalChanged()
                parts.append(data[max(offset-pos,0):min(count,end-pos)])
        except (OSError,ValueError):
            raise _StagedOriginalChanged() from None
        return b"".join(parts)

    def digest_prefix(self,sha,md5):
        # Seal block commitments during the existing single readback. The
        # full digest must still match ingested bytes and every source pin
        # before this handle can be admitted. Store only 32 bytes per block;
        # very large files spill that index to a second delete-on-close handle.
        if self.file is None:
            sha.update(self.memory);md5.update(self.memory)
            return
        if self.commitments is not None:raise ValueError("Staged original already sealed")
        budget=1024*1024
        index_bytes=32*((self.extent+self.block_size-1)//self.block_size)
        if index_bytes>budget and index_bytes>staging_space():
            raise HTTPException(507,"Insufficient private space for original verification")
        self.commitments=tempfile.SpooledTemporaryFile(max_size=budget,mode="w+b",prefix="asterion-checks-")
        self.file.seek(0)
        if os.fstat(self.file.fileno()).st_size!=self.extent:raise _StagedOriginalChanged()
        for pos in range(0,self.extent,self.block_size):
            count=min(self.block_size,self.extent-pos)
            data=self.file.read(count)
            if len(data)!=count:raise _StagedOriginalChanged()
            sha.update(data);md5.update(data)
            if self.commitments.write(hashlib.sha256(data).digest())!=32:
                raise IOError("Incomplete original verification metadata")

    def image_source(self):
        if self.file is None:return io.BytesIO(self.memory)
        return io.BufferedReader(_VerifiedRasterReader(self),buffer_size=self.block_size)

    def close(self):
        if self.file is not None:self.file.close()
        if self.commitments is not None:self.commitments.close()
        if self.memory is not None:self.memory.clear()


class Inspector:
    def __init__(self,backend_factory=LocalBackend,clock=time.monotonic):
        self.factory=backend_factory
        self.clock=clock
        self.backend=None
        self.lock=threading.Lock()
        self.selected=None
        self.partial=None
        self.expiry_timer=None

    def _clear(self,keep=None):
        if self.expiry_timer is not None:
            self.expiry_timer.cancel()
            self.expiry_timer=None
        for record in (self.selected,self.partial):
            if record is not None:
                raw=record.get("raw")
                if isinstance(raw,OriginalBuffer) and raw is not keep:raw.close()
        self.selected=None
        self.partial=None

    def _expire(self,ident):
        with self.lock:
            retained=self.selected or self.partial
            if retained is not None and retained["id"]==ident and retained["expires"]<=self.clock():
                self._clear()

    def _arm_expiry(self,record):
        if self.expiry_timer is not None:self.expiry_timer.cancel()
        self.expiry_timer=threading.Timer(max(0.01,record["expires"]-self.clock()),self._expire,args=(record["id"],))
        self.expiry_timer.daemon=True;self.expiry_timer.start()

    def _retain_partial(self,body,identity,asset,original,grant_revision,expires,retry_at,allow_large):
        old=self.partial
        ident=old["id"] if old is not None and old["asset"]==body and old["grant_revision"]==grant_revision else uuid.uuid4().hex
        self._clear(keep=original)
        self.partial={"id":ident,"asset":dict(body),"identity":dict(identity),"mime":asset["mime"],
            "raw":original,"grant_revision":grant_revision,"expires":expires,"retry_at":retry_at,
            "allow_large":allow_large}
        self._arm_expiry(self.partial)
        return ident

    def _enter(self,wait=False):
        acquired=self.lock.acquire(timeout=3) if wait else self.lock.acquire(blocking=False)
        if not acquired:
            raise HTTPException(429,"Nexus inspection busy; finish the current operation")
        try:
            if self.backend is None:self.backend=self.factory()
            token=self.backend.token()
            revision=self.backend.authorize(token)
            # Do not let two absent grant identities count as a stable lease.
            if (revision is None or isinstance(revision,bool) or
                isinstance(revision,(str,bytes)) and not revision.strip()):
                raise HTTPException(401,"Nexus grant revision unavailable")
            retained=self.selected or self.partial
            if retained is not None and (retained["expires"]<=self.clock() or
                retained["grant_revision"]!=revision):
                self._clear()
            return self.backend,token,revision
        except Exception as error:
            self._clear();self.lock.release()
            raise _error(error) from None

    def _discovery(self,backend,token,revision,route,body):
        # The gateway still owns authorization. A listing may take long enough
        # for the machine grant to be replaced or revoked while it is running.
        try:
            result=backend.run(token,route,body)
            if backend.authorize(token)!=revision:
                raise HTTPException(401,"Nexus grant changed during discovery")
            return result
        except Exception as error:
            failure=_error(error)
            if failure.status_code in (401,403):self._clear()
            raise failure from None

    def scopes(self):
        backend,token,revision=self._enter()
        try:
            result=self._discovery(backend,token,revision,"/v1/scopes",{})
            roots=[{"account":row["account"],"path":row["path"],"permissions":row["permissions"]}
                for row in result.get("roots",[]) if isinstance(row.get("permissions"),(tuple,list)) and
                "read" in row["permissions"]]
            return {"roots":roots,"knowledge_revision":result.get("knowledge_revision"),
                    "grant_expires_at":result.get("grant_expires_at"),"read_only":True}
        except Exception as error:raise _error(error) from None
        finally:self.lock.release()

    def page(self,request):
        backend,token,revision=self._enter()
        try:
            # Projection is local and opt-in. Never forward a new permission
            # or fetch per-item details to fill in unavailable evidence.
            body=request.model_dump(exclude_none=True,exclude={"include_owner_rating"})
            # Media filtering belongs to the provider traversal, not a local
            # post-filter: the gateway binds it to its signed continuation.
            body["mode"]="live"
            result=self._discovery(backend,token,revision,"/v1/list",body)
            if (not isinstance(result,dict) or result.get("version")!="1" or
                result.get("consistency")!="live_page_checked_not_global_snapshot"):
                raise HTTPException(502,"Nexus did not return a checked live page")
            rows=result.get("items")
            cursor=result.get("next_cursor")
            state=result.get("state")
            retry=result.get("retry_after_seconds")
            # An empty filtered page can have a continuation. A missing cursor
            # field, or a throttled page without its resume point, is not EOF.
            if (not isinstance(rows,list) or len(rows)>request.limit or "next_cursor" not in result or
                cursor is not None and (not isinstance(cursor,str) or not 1<=len(cursor)<=65536) or
                state not in ("page","rate_limited") or state=="page" and retry is not None or
                state=="rate_limited" and (cursor is None or type(retry) is not int or retry<=0)):
                raise HTTPException(502,"Nexus page extent or continuation is invalid")
            # Check only the response against what was requested. Do not
            # reconstruct or widen the gateway's canonical permissions here.
            prefix=request.root.rstrip("/")+"/"
            items=[]
            for row in rows:
                path=row.get("path") if isinstance(row,dict) else None
                if (not isinstance(path,str) or not path.startswith(prefix) or
                    row.get("account")!=request.account or len(path)>2048):
                    raise HTTPException(502,"Nexus page is outside the selected account or folder")
                relative=path[len(prefix):].rstrip("/").split("/")
                if (not request.recursive and len(relative)!=1) or any(part in ("",".","..") for part in relative):
                    raise HTTPException(502,"Nexus page does not match the requested folder depth")
                folder,mime=row.get("folder"),row.get("mime")
                if type(folder) is not bool or request.media!="all" and (
                        folder or not isinstance(mime,str) or not mime.startswith(request.media+"/")):
                    raise HTTPException(502,"Nexus page does not match the requested media")
                if not folder:
                    # Validate the exact selection the original route accepts.
                    # Never resolve a missing pin by fetching the latest path.
                    try:
                        AssetRequest(**{k:row.get(k) for k in AssetRequest.model_fields})
                    except ValidationError:
                        raise HTTPException(502,"Nexus page lacks a pinned source identity") from None
                item={k:row.get(k) for k in ("account","asset_id","path","revision","size_bytes","mime","folder")}
                item["preview_kind"]="folder" if folder else preview_kind(mime,row.get("size_bytes"))
                if request.include_owner_rating and not folder:
                    item["rating_evidence"]=_rating_evidence(row,result.get("knowledge_revision"))
                items.append(item)
            scope=request.model_dump(include={"account","root","recursive","media"})
            return {"scope":scope,"consistency":result["consistency"],"items":items,"next_cursor":cursor,
                    "state":state,"retry_after_seconds":retry,"knowledge_revision":result.get("knowledge_revision")}
        except Exception as error:raise _error(error) from None
        finally:self.lock.release()

    def open(self,request,allow_large=False):
        from PIL import Image
        backend,token,grant_revision=self._enter()
        retained=None
        original=None
        keep_partial=False
        try:
            body=request.model_dump()
            if self.partial is not None and self.partial["asset"]==body and self.partial.get("allow_large",False)==allow_large:
                retained=self.partial
                delay=retained["retry_at"]-self.clock()
                if delay>0:
                    import math
                    keep_partial=True
                    raise HTTPException(429,"Original provider retry deadline has not elapsed",
                                        headers={"Retry-After":str(max(1,math.ceil(delay)))})
            else:self._clear()
            try:asset=backend.run(token,"/v1/asset",body)
            except Exception as failure:
                error=_error(failure)
                if retained is not None and error.status_code in (429,502,503,504) and retained["expires"]>self.clock() and backend.authorize(token,body)==grant_revision:
                    delay=1
                    if error.headers:
                        try:delay=max(1,min(86400,int(error.headers.get("Retry-After","1"))))
                        except (ValueError,TypeError):pass
                    retained["retry_at"]=self.clock()+delay
                    keep_partial=True
                raise error from None
            if any(asset.get(k)!=v for k,v in body.items()):
                raise HTTPException(409,"Selected original identity or path changed")
            identity=backend.identity(asset)
            # A normalized identifier supplies the acquisition and verification
            # receipt. It must describe the selected metadata, not a second asset.
            if (not isinstance(identity,dict) or
                any(identity.get(k)!=body[k] for k in ("asset_id","revision")) or
                any(k in identity and identity[k]!=asset.get(k) for k in ("account","path","mime"))):
                raise HTTPException(502,"Nexus identity conflicts with the selected original")
            size=identity.get("size_bytes")
            if (type(size) is not int or not 0<=size<=MAX_EXACT_EXTENT or
                type(asset.get("size_bytes")) is not int or asset["size_bytes"]!=size):
                raise HTTPException(502,"Original size is not a valid exact extent")
            for key,width in (("provider_md5",32),("sha256",64)):
                digest=identity.get(key)
                if digest!=asset.get(key) or digest is not None and (not isinstance(digest,str) or
                        len(digest)!=width or not re.fullmatch(r"[a-f0-9]+",digest)):
                    raise HTTPException(502,"Original checksum declaration is inconsistent")
            if (asset.get("verification")=="existing_verified_remote_sha256" and
                (identity.get("sha256") is None or identity.get("provider_md5") is None)):
                raise HTTPException(502,"Nexus registry proof lacks required checksum declarations")
            if retained is not None and retained["expires"]<=self.clock():
                raise HTTPException(408,"Original prefix expired during metadata retrieval")
            mime=asset.get("mime")
            if not isinstance(mime,str) or not re.fullmatch(r"[A-Za-z0-9.+-]{1,80}/[A-Za-z0-9.+-]{1,100}",mime):
                mime="application/octet-stream"
            kind=preview_kind(mime,size,allow_large)
            # Metadata and existing registry knowledge remain accessible for
            # every listed asset, including originals outside the memory cap.
            # No bytes, checksum, or playback are claimed for that branch.
            if kind=="metadata":
                if backend.authorize(token,asset)!=grant_revision:
                    raise HTTPException(401,"Nexus grant changed during metadata retrieval")
                return self._admit(body,identity,asset,grant_revision,mime,kind,None,None,None,None,False,0)
            if retained is not None and (retained["identity"]!=identity or retained["mime"]!=asset["mime"]):
                raise HTTPException(409,"Original identity changed before resumed range")
            staged=size>MAX_ORIGINAL
            original=retained["raw"] if retained is not None else OriginalBuffer(staged)
            resumed=len(original)
            if resumed>size or original.staged!=staged:raise HTTPException(409,"Retained original prefix extent changed")
            if staged and size-resumed>staging_space():
                raise HTTPException(507,"Insufficient private staging space on the Windows host")
            expires=retained["expires"] if retained is not None else self.clock()+(STAGED_ACQUISITION_TTL if staged else TTL)
            step_started=self.clock()
            while len(original)<size:
                if (staged or retained is not None) and self.clock()>=expires:
                    raise HTTPException(408,"Private acquisition idle deadline elapsed")
                offset=len(original);length=min(ORIGINAL_RANGE,size-offset)
                if staged and length>staging_space():
                    raise HTTPException(507,"Private staging space exhausted during acquisition")
                if backend.authorize(token,asset)!=grant_revision:
                    raise HTTPException(401,"Nexus grant changed during original acquisition")
                try:
                    data,confirmed,actual=backend.run(token,"/v1/original",dict(body,offset=offset,length=length))
                except Exception as failure:
                    error=_error(failure)
                    # Preserve only an independently checkable source prefix
                    # after a provider read interruption, never after local
                    # validation failure or authorization refusal.
                    if error.status_code in (429,502,503,504) and expires>self.clock() and backend.authorize(token,asset)==grant_revision:
                        delay=1
                        if error.headers:
                            try:delay=max(1,min(86400,int(error.headers.get("Retry-After","1"))))
                            except (ValueError,TypeError):pass
                        if not (identity.get("provider_md5") or identity.get("sha256")):
                            original.close();original=OriginalBuffer(staged)
                        self._retain_partial(body,identity,asset,original,grant_revision,expires,self.clock()+delay,allow_large)
                        keep_partial=True
                    raise error from None
                if (type(actual) is not int or actual!=offset or not isinstance(data,bytes) or len(data)!=length or
                    not _matches_original_range(asset,confirmed)):
                    raise HTTPException(502,"Original range identity or extent mismatch")
                if backend.authorize(token,asset)!=grant_revision:
                    raise HTTPException(401,"Nexus grant changed during range retrieval")
                if (staged or retained is not None) and self.clock()>=expires:
                    raise HTTPException(408,"Original prefix expired during range retrieval")
                original.extend(data)
                if staged:
                    expires=self.clock()+STAGED_ACQUISITION_TTL
                    if len(original)<size and (len(original)-resumed>=STAGED_STEP_BYTES or
                                               self.clock()-step_started>=STAGED_STEP_SECONDS):
                        ident=self._retain_partial(body,identity,asset,original,grant_revision,expires,self.clock(),allow_large)
                        keep_partial=True
                        return {"inspection_id":ident,"asset_id":identity["asset_id"],"revision":identity["revision"],
                            "account":body["account"],"path":body["path"],
                            "bytes":size,"acquired_bytes":len(original),"original_ready":False,
                            "delivery_mode":"acquiring","sha256":None,"provider_checksum_verified":False,
                            "registry_checksum_verified":False,"independent_checksum_verified":False,
                            "phone_relay_used":False,"expires_in_seconds":STAGED_ACQUISITION_TTL}
            # Verify the retained file itself, not just hashes of incoming chunks.
            # Only one full readback is needed, regardless of continuation count.
            sha=hashlib.sha256();md5=hashlib.md5(usedforsecurity=False)
            original.digest_prefix(sha,md5)
            if (sha.digest()!=original.sha.digest() or md5.digest()!=original.md5.digest() or
                identity.get("provider_md5") and md5.hexdigest()!=identity["provider_md5"] or
                identity.get("sha256") and sha.hexdigest()!=identity["sha256"]):
                raise HTTPException(502,"Original checksum mismatch")
            raw=original if staged else original.read(0,len(original))
            w=h=None;animated=False
            if kind=="raster":
                with original.image_source() as source, Image.open(source) as image:
                    if image.format!=FORMAT[mime]:
                        raise HTTPException(422,"Original format disagrees with Nexus metadata")
                    w,h=image.size
                    if w<1 or h<1 or w*h>MAX_PIXELS:
                        raise HTTPException(413,"Selected raster exceeds inspection pixel budget")
                    image.load()  # full decode of the first frame; not header-only proof
                    animated=bool(getattr(image,"is_animated",False))
            if backend.authorize(token,asset)!=grant_revision:
                raise HTTPException(401,"Nexus grant changed during original retrieval")
            return self._admit(body,identity,asset,grant_revision,mime,kind,raw,sha.hexdigest(),w,h,animated,resumed)
        except Exception as error:
            if not keep_partial:self._clear()
            raise _error(error) from None
        finally:
            # Successful staged admission and retry transfer ownership of the
            # same handle; all other paths close the temporary file.
            retained_now=self.selected or self.partial
            if original is not None and (retained_now is None or retained_now.get("raw") is not original):
                original.close()
            self.lock.release()

    def _admit(self,body,identity,asset,grant_revision,mime,kind,raw,digest,w,h,animated,resumed):
        ident=uuid.uuid4().hex
        knowledge=asset.get("knowledge")
        if not isinstance(knowledge,dict):knowledge={"knowledge_status":"not_available"}
        ready=raw is not None
        staged=isinstance(raw,OriginalBuffer) and raw.staged
        ttl=STAGED_TTL if staged else TTL
        # A move can retain both provider ID and revision. Keep the exact
        # authorized cloud path alongside the content identity in the receipt.
        result={"inspection_id":ident,"asset_id":identity["asset_id"],"revision":identity["revision"],
                "account":body["account"],"path":body["path"],"bytes":identity["size_bytes"],
                "sha256":digest,"width":w,"height":h,"animated":animated,
                "mime":mime,"preview_kind":kind,"original_ready":ready,
                "original_limit_bytes":MAX_ORIGINAL,"staged_limit_bytes":None,
                "staging_space_available_bytes":staging_space() if not ready else None,
                "staged_original_available":not ready and MAX_ORIGINAL<identity["size_bytes"]<=MAX_EXACT_EXTENT and identity["size_bytes"]<=staging_space(),
                "delivery_mode":"bounded_ranges" if staged else "inline" if ready else "metadata",
                "resumed_from_bytes":resumed,
                "provider_checksum_verified":ready and identity.get("provider_md5") is not None,
                "registry_checksum_verified":ready and identity.get("sha256") is not None,
                "independent_checksum_verified":ready and bool(identity.get("provider_md5") or identity.get("sha256")),
                "knowledge":knowledge,"expires_in_seconds":ttl,"phone_relay_used":False}
        self._clear(keep=raw)
        self.selected={"id":ident,"asset":dict(body),"raw":raw,"grant_revision":grant_revision,
                       "expires":self.clock()+ttl,"width":w,"height":h,"kind":kind,"digest":digest,
                       "size":identity["size_bytes"],"mime":mime,"stream_leases":{}}
        self._arm_expiry(self.selected)
        return result

    def _authorized_selection(self,backend,token,ident):
        record=self.selected
        if record is None or record["id"]!=ident:
            raise HTTPException(404,"Selected original expired or was closed")
        if backend.authorize(token,record["asset"])!=record["grant_revision"]:
            self._clear();raise HTTPException(401,"Nexus grant changed")
        # Authorization may block. Do not deliver bytes or revive a stream
        # lease if the original expired while the check was in progress.
        if self.clock()>=record["expires"]:
            self._clear();raise HTTPException(404,"Selected original expired or was closed")
        return record

    def original(self,request):
        backend,token,revision=self._enter()
        try:
            record=self._authorized_selection(backend,token,request.inspection_id)
            if record["raw"] is None:
                raise HTTPException(413,"Original exceeds local inspection limits; only metadata is available")
            if isinstance(record["raw"],OriginalBuffer):
                raise HTTPException(413,"Staged original requires bounded verified range delivery")
            # Always deliver inert attachment bytes, never active HTML, SVG,
            # PDF or arbitrary provider MIME to the dashboard origin.
            return Response(record["raw"],media_type="application/octet-stream",
                headers={**NO_STORE,"Content-Disposition":"attachment",
                         "X-Nexus-Inspection":record["id"],"X-Nexus-SHA256":record["digest"],
                         "X-Nexus-Source-Revision":record["asset"]["revision"]})
        except Exception as error:
            if getattr(error,"status_code",getattr(error,"status",0)) in (401,403):self._clear()
            raise _error(error) from None
        finally:self.lock.release()

    def original_range(self,request):
        backend,token,revision=self._enter()
        try:
            record=self._authorized_selection(backend,token,request.inspection_id)
            raw=record["raw"]
            if not isinstance(raw,OriginalBuffer) or not raw.staged:
                raise HTTPException(422,"Selected original does not use staged range delivery")
            if request.offset+request.length>record["size"]:
                raise HTTPException(416,"Requested range exceeds original extent")
            try:data=raw.read(request.offset,request.length)
            except _StagedOriginalChanged:
                self._clear();raise
            if backend.authorize(token,record["asset"])!=revision or self.clock()>=record["expires"]:
                self._clear();raise HTTPException(401,"Staged original grant or lifetime changed")
            record["expires"]=self.clock()+STAGED_TTL
            self._arm_expiry(record)
            return Response(data,media_type="application/octet-stream",headers={**NO_STORE,
                "Content-Disposition":"attachment","X-Nexus-Inspection":record["id"],
                "X-Nexus-Source-Revision":record["asset"]["revision"],
                "X-Nexus-SHA256":record["digest"],"X-Nexus-Range-Offset":str(request.offset),
                "X-Nexus-Range-SHA256":hashlib.sha256(data).hexdigest()})
        except Exception as error:
            if getattr(error,"status_code",getattr(error,"status",0)) in (401,403):self._clear()
            raise _error(error) from None
        finally:self.lock.release()

    def admit_stream(self,request):
        backend,token,revision=self._enter()
        try:
            record=self._authorized_selection(backend,token,request.inspection_id)
            raw=record["raw"]
            if not isinstance(raw,OriginalBuffer) or not raw.staged:
                raise HTTPException(422,"Only a verified staged original can be streamed")
            if request.mode=="media" and (record["kind"] not in ("audio","video") or
                    record["mime"] not in (AUDIO_MIME if record["kind"]=="audio" else VIDEO_MIME)):
                raise HTTPException(415,"Original is not an allowed media type")
            ident=uuid.uuid4().hex;secret=secrets.token_urlsafe(32)
            # At most one current lease per operation. A new selection,
            # close, expired grant or owner credential change invalidates both.
            record["stream_leases"][request.mode]={"id":ident,"secret":stream_identity(secret),
                "owner":stream_identity(configured_token()),"mode":request.mode}
            record["expires"]=self.clock()+STAGED_TTL
            self._arm_expiry(record)
            return {"inspection_id":record["id"],"bytes":record["size"],"sha256":record["digest"],
                    "revision":record["asset"]["revision"],"mode":request.mode,"url":STREAM_PREFIX+ident},secret
        except Exception as error:
            if getattr(error,"status_code",getattr(error,"status",0)) in (401,403):self._clear()
            raise _error(error) from None
        finally:self.lock.release()

    def _stream_record(self,backend,token,revision,ident,secret):
        record=self.selected
        if record is None:raise HTTPException(404,"Original stream is no longer available")
        lease=next((v for v in record["stream_leases"].values() if v["id"]==ident),None)
        if (lease is None or not isinstance(secret,str) or len(secret)>128 or
                not hmac.compare_digest(lease["secret"],stream_identity(secret)) or
                not hmac.compare_digest(lease["owner"],stream_identity(configured_token()))):
            raise HTTPException(401,"Original stream requires its current private lease")
        try:
            permitted=backend.authorize(token,record["asset"])
        except Exception as error:
            if getattr(error,"status_code",getattr(error,"status",0)) in (401,403):self._clear()
            raise _error(error) from None
        if permitted!=revision or revision!=record["grant_revision"]:
            self._clear();raise HTTPException(401,"Nexus grant changed")
        if self.clock()>=record["expires"]:
            self._clear();raise HTTPException(404,"Original stream expired")
        return record,lease

    def stream_chunks(self,ident,secret,start,end,expected_id):
        offset=start
        while offset<=end:
            backend,token,revision=self._enter(wait=True)
            try:
                record,_=self._stream_record(backend,token,revision,ident,secret)
                if record["id"]!=expected_id:
                    raise HTTPException(409,"Original stream identity changed")
                extent=min(STREAM_BLOCK,end-offset+1)
                try:data=record["raw"].read(offset,extent)
                except _StagedOriginalChanged:
                    self._clear();raise
                # Recheck authorization after reading, before releasing bytes.
                self._stream_record(backend,token,revision,ident,secret)
                if record["expires"]-self.clock()<STAGED_TTL-10:
                    record["expires"]=self.clock()+STAGED_TTL
                    self._arm_expiry(record)
            finally:self.lock.release()
            if len(data)!=extent:raise IOError("Original stream returned an incomplete block")
            offset+=extent
            yield data

    def stream_response(self,ident,secret,range_header,if_range,head=False):
        backend,token,revision=self._enter(wait=True)
        try:
            record,lease=self._stream_record(backend,token,revision,ident,secret)
            size=record["size"];digest=record["digest"];original_id=record["id"]
            etag='"'+digest+'"'
            if if_range is not None and if_range!=etag:range_header=None
            start,end,status=stream_extent(range_header,size)
            headers={**NO_STORE,"Cross-Origin-Resource-Policy":"same-origin",
                "Accept-Ranges":"bytes","Content-Length":str(end-start+1),"ETag":etag,
                "X-Nexus-Inspection":original_id,"X-Nexus-SHA256":digest,
                "X-Nexus-Source-Revision":record["asset"]["revision"]}
            if status==206:headers["Content-Range"]=f"bytes {start}-{end}/{size}"
            media=lease["mode"]=="media"
            mime=record["mime"] if media else "application/octet-stream"
            if not media:
                name=record["asset"]["path"].rsplit("/",1)[-1][:180] or "original"
                headers["Content-Disposition"]="attachment; filename=original; filename*=UTF-8''"+quote(name,safe="")
                headers["Content-Security-Policy"]="default-src 'none'; sandbox"
            record["expires"]=self.clock()+STAGED_TTL;self._arm_expiry(record)
        finally:self.lock.release()
        if head:return Response(status_code=status,headers=headers,media_type=mime)
        return StreamingResponse(self.stream_chunks(ident,secret,start,end,original_id),
            status_code=status,headers=headers,media_type=mime)

    def pixels(self,request):
        from PIL import Image
        backend,token,grant_revision=self._enter()
        try:
            record=self._authorized_selection(backend,token,request.inspection_id)
            if record["kind"]!="raster":
                raise HTTPException(422,"Selected original does not have a supported raster pixel decoder")
            bounds=(request.left,request.top,request.width,request.height)
            if request.mode=="detail":
                if any(v is None for v in bounds) or request.width*request.height>MAX_DETAIL:
                    raise HTTPException(422,"Provide a native region of at most 1,048,576 pixels")
                if request.left+request.width>record["width"] or request.top+request.height>record["height"]:
                    raise HTTPException(422,"Native region lies outside original raster")
            elif any(v is not None for v in bounds):
                raise HTTPException(422,"Overview does not accept region bounds")
            if (request.frame+1)*record["width"]*record["height"]>MAX_FRAME_WORK:
                raise HTTPException(413,"Selected animation frame exceeds decoding budget")
            source=record["raw"].image_source() if isinstance(record["raw"],OriginalBuffer) else io.BytesIO(record["raw"])
            with source, Image.open(source) as image:
                try:image.seek(request.frame)
                except EOFError:raise HTTPException(422,"Requested original frame unavailable") from None
                if image.size!=(record["width"],record["height"]):
                    raise HTTPException(409,"Frame canvas differs from selected original")
                image.load()
                pixel_mode="RGBA" if "A" in image.getbands() or "transparency" in image.info else "RGB"
                if request.mode=="detail":
                    # Decode the source canvas, but convert only the admitted
                    # native crop. Do not retain a second full-frame RGBA
                    # allocation merely to deliver one small private region.
                    box=(request.left,request.top,request.left+request.width,request.top+request.height)
                    with image.crop(box) as selected:raster=selected.convert(pixel_mode)
                else:
                    raster=image.convert(pixel_mode)
                    raster.thumbnail((1200,1200),Image.Resampling.LANCZOS)
                with raster,io.BytesIO() as out:
                    raster.save(out,format="PNG",compress_level=3)
                    w,h=raster.size
                    png=out.getvalue()
            headers={**NO_STORE,"X-Nexus-Inspection":record["id"],"X-Nexus-Pixel-Mode":request.mode,
                "X-Nexus-Frame":str(request.frame),"X-Nexus-Pixel-Width":str(w),"X-Nexus-Pixel-Height":str(h),
                "X-Nexus-Source-Revision":record["asset"]["revision"],"X-Nexus-SHA256":record["digest"],
                "X-Nexus-Pixel-SHA256":hashlib.sha256(png).hexdigest(),
                "X-Nexus-Source-Width":str(record["width"]),"X-Nexus-Source-Height":str(record["height"])}
            if request.mode=="detail":
                headers.update({"X-Nexus-Pixel-Left":str(request.left),"X-Nexus-Pixel-Top":str(request.top)})
            if backend.authorize(token,record["asset"])!=grant_revision or self.clock()>=record["expires"]:
                self._clear();raise HTTPException(401,"Nexus grant or lifetime changed during rendering")
            return Response(png,media_type="image/png",headers=headers)
        except _StagedOriginalChanged:
            self._clear();raise
        except Exception as error:
            if getattr(error,"status_code",getattr(error,"status",0)) in (401,403):self._clear()
            raise _error(error) from None
        finally:self.lock.release()

    def close(self,ident):
        with self.lock:
            retained=self.selected or self.partial
            if retained is not None and retained["id"]==ident:self._clear()
            return {"closed":True}


inspector=Inspector()
router=APIRouter(prefix="/api/v1/nexus-inspection")


@router.post("/scopes",dependencies=[Depends(owner_only)])
def scopes():
    return JSONResponse(inspector.scopes(),headers=NO_STORE)


@router.post("/list",dependencies=[Depends(owner_only)])
def page(data:PageRequest):
    return JSONResponse(inspector.page(data),headers=NO_STORE)


@router.post("/open",dependencies=[Depends(owner_only)])
def open_asset(data:AssetRequest):
    return JSONResponse(inspector.open(data),headers=NO_STORE)


@router.post("/open-large",dependencies=[Depends(owner_only)])
def open_large_asset(data:AssetRequest):
    result=inspector.open(data,allow_large=True)
    return JSONResponse(result,status_code=202 if result.get("delivery_mode")=="acquiring" else 200,headers=NO_STORE)


@router.post("/original",dependencies=[Depends(owner_only)])
def original(data:CloseRequest):
    return inspector.original(data)


@router.post("/original-range",dependencies=[Depends(owner_only)])
def original_range(data:OriginalRangeRequest):
    return inspector.original_range(data)


@router.post("/pixels",dependencies=[Depends(owner_only)])
def pixels(data:PixelRequest):
    return inspector.pixels(data)


@router.post("/close",dependencies=[Depends(owner_only)])
def close(data:CloseRequest):
    return JSONResponse(inspector.close(data.inspection_id),headers=NO_STORE)


@router.post("/stream-open",dependencies=[Depends(owner_only)])
def stream_open(data:StreamRequest,request:Request):
    result,secret=inspector.admit_stream(data)
    response=JSONResponse(result,headers=NO_STORE)
    # The URL is not a bearer credential. Native media/download clients use
    # a path-bound, session-only, HttpOnly cookie on the same private origin.
    response.set_cookie(STREAM_COOKIE,secret,path=result["url"],httponly=True,
        secure=request.url.scheme=="https",samesite="strict")
    return response


@router.api_route("/stream/{ident}",methods=["GET","HEAD"])
def stream_original(ident:str,request:Request):
    private_transport(request)
    if not re.fullmatch(r"[a-f0-9]{32}",ident):
        raise HTTPException(404,"Invalid original stream identity")
    if request.headers.get("sec-fetch-site","same-origin") not in ("same-origin","none"):
        raise HTTPException(403,"Cross-origin original streaming is denied")
    origin=request.headers.get("origin")
    if origin and origin!=str(request.base_url).rstrip("/"):
        raise HTTPException(403,"Cross-origin original streaming is denied")
    return inspector.stream_response(ident,request.cookies.get(STREAM_COOKIE),
        request.headers.get("range"),request.headers.get("if-range"),request.method=="HEAD")
