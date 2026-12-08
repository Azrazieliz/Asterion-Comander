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
import shutil
import sys
import threading
import tempfile
import time
import uuid
from pathlib import Path

from fastapi import APIRouter, Depends, Header, HTTPException, Request
from fastapi.responses import JSONResponse, Response
from pydantic import BaseModel, ConfigDict, Field, StrictInt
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


class OriginalBuffer:
    """One exact original prefix; large reads never aggregate in host RAM.

    The OS-owned temporary handle is deleted on close, including grant
    revocation, expired partials, failed checks and normal workspace exit.
    No reusable catalogue, path supplied by a client or persisted grant.
    """
    def __init__(self,staged):
        self.staged=staged
        self.file=tempfile.TemporaryFile(mode="w+b",prefix="asterion-nexus-") if staged else None
        self.memory=None if staged else bytearray()
        self.extent=0
        self.sha=hashlib.sha256();self.md5=hashlib.md5(usedforsecurity=False)

    def __len__(self):return self.extent

    def extend(self,data):
        if self.file is not None:
            self.file.seek(self.extent)
            if self.file.write(data)!=len(data):raise IOError("Original staging write incomplete")
        else:self.memory.extend(data)
        self.extent+=len(data)
        self.sha.update(data);self.md5.update(data)

    def read(self,offset,length):
        if offset<0 or length<0 or offset+length>self.extent:raise ValueError("Invalid retained original range")
        if self.file is None:return bytes(self.memory[offset:offset+length])
        self.file.seek(offset)
        data=self.file.read(length)
        if len(data)!=length:raise IOError("Retained original range incomplete")
        return data

    def digest_prefix(self,sha,md5):
        for offset in range(0,self.extent,ORIGINAL_RANGE):
            data=self.read(offset,min(ORIGINAL_RANGE,self.extent-offset))
            sha.update(data);md5.update(data)

    def image_source(self):
        if self.file is None:return io.BytesIO(self.memory)
        self.file.flush();self.file.seek(0)
        return self.file

    def close(self):
        if self.file is not None:self.file.close()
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

    def _enter(self):
        if not self.lock.acquire(blocking=False):
            raise HTTPException(429,"Nexus inspection busy; finish the current operation")
        try:
            if self.backend is None:self.backend=self.factory()
            token=self.backend.token()
            revision=self.backend.authorize(token)
            retained=self.selected or self.partial
            if retained is not None and (retained["expires"]<=self.clock() or
                retained["grant_revision"]!=revision):
                self._clear()
            return self.backend,token,revision
        except Exception as error:
            self._clear();self.lock.release()
            raise _error(error) from None

    def scopes(self):
        backend,token,revision=self._enter()
        try:
            result=backend.run(token,"/v1/scopes",{})
            roots=[{"account":row["account"],"path":row["path"],"permissions":row.get("permissions",[])}
                for row in result.get("roots",[]) if "read" in row.get("permissions",[])]
            return {"roots":roots,"knowledge_revision":result.get("knowledge_revision"),
                    "grant_expires_at":result.get("grant_expires_at"),"read_only":True}
        except Exception as error:raise _error(error) from None
        finally:self.lock.release()

    def page(self,request):
        backend,token,revision=self._enter()
        try:
            body=request.model_dump(exclude_none=True)
            body.update(media="all",mode="live")
            result=backend.run(token,"/v1/list",body)
            items=[]
            for row in result.get("items",[]):
                item={k:row.get(k) for k in ("account","asset_id","path","revision","size_bytes","mime","folder")}
                item["preview_kind"]="folder" if row.get("folder") else preview_kind(row.get("mime"),row.get("size_bytes"))
                items.append(item)
            return {"items":items,"next_cursor":result.get("next_cursor"),"state":result.get("state"),
                    "retry_after_seconds":result.get("retry_after_seconds"),"knowledge_revision":result.get("knowledge_revision")}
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
            identity=backend.identity(asset)
            if any(asset.get(k)!=v for k,v in body.items()):
                raise HTTPException(409,"Selected original identity or path changed")
            size=identity["size_bytes"]
            if type(size) is not int or size<0:
                raise HTTPException(502,"Original size is not a valid exact extent")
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
                if staged and self.clock()>=expires:
                    raise HTTPException(408,"Private staged acquisition idle deadline elapsed")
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
                    any(confirmed.get(k)!=asset.get(k) for k in ("account","asset_id","path","revision","size_bytes","provider_md5","sha256","mime"))):
                    raise HTTPException(502,"Original range identity or extent mismatch")
                if backend.authorize(token,asset)!=grant_revision or (staged and self.clock()>=expires):
                    raise HTTPException(401,"Nexus grant or acquisition lifetime changed during range retrieval")
                original.extend(data)
                if staged:
                    expires=self.clock()+STAGED_ACQUISITION_TTL
                    if len(original)<size and (len(original)-resumed>=STAGED_STEP_BYTES or
                                               self.clock()-step_started>=STAGED_STEP_SECONDS):
                        ident=self._retain_partial(body,identity,asset,original,grant_revision,expires,self.clock(),allow_large)
                        keep_partial=True
                        return {"inspection_id":ident,"asset_id":identity["asset_id"],"revision":identity["revision"],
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
                with Image.open(original.image_source()) as image:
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
        result={"inspection_id":ident,"asset_id":identity["asset_id"],"revision":identity["revision"],
                "bytes":identity["size_bytes"],"sha256":digest,"width":w,"height":h,"animated":animated,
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
                       "size":identity["size_bytes"]}
        self._arm_expiry(self.selected)
        return result

    def original(self,request):
        backend,token,revision=self._enter()
        try:
            record=self.selected
            if record is None or record["id"]!=request.inspection_id:
                raise HTTPException(404,"Selected original expired or was closed")
            if backend.authorize(token,record["asset"])!=record["grant_revision"]:
                self._clear();raise HTTPException(401,"Nexus grant changed")
            if record["raw"] is None:
                raise HTTPException(413,"Original exceeds local inspection limits; only metadata is available")
            if isinstance(record["raw"],OriginalBuffer):
                raise HTTPException(413,"Staged original requires bounded verified range delivery")
            # Always deliver inert attachment bytes, never active HTML, SVG,
            # PDF or arbitrary provider MIME to the dashboard origin.
            return Response(record["raw"],media_type="application/octet-stream",
                headers={**NO_STORE,"Content-Disposition":"attachment",
                         "X-Nexus-Inspection":record["id"],"X-Nexus-SHA256":record["digest"]})
        except Exception as error:
            if getattr(error,"status_code",getattr(error,"status",0)) in (401,403):self._clear()
            raise _error(error) from None
        finally:self.lock.release()

    def original_range(self,request):
        backend,token,revision=self._enter()
        try:
            record=self.selected
            if record is None or record["id"]!=request.inspection_id:
                raise HTTPException(404,"Selected original expired or was closed")
            if backend.authorize(token,record["asset"])!=record["grant_revision"]:
                self._clear();raise HTTPException(401,"Nexus grant changed")
            raw=record["raw"]
            if not isinstance(raw,OriginalBuffer) or not raw.staged:
                raise HTTPException(422,"Selected original does not use staged range delivery")
            if request.offset+request.length>record["size"]:
                raise HTTPException(416,"Requested range exceeds original extent")
            data=raw.read(request.offset,request.length)
            if backend.authorize(token,record["asset"])!=revision or self.clock()>=record["expires"]:
                self._clear();raise HTTPException(401,"Staged original grant or lifetime changed")
            record["expires"]=self.clock()+STAGED_TTL
            self._arm_expiry(record)
            return Response(data,media_type="application/octet-stream",headers={**NO_STORE,
                "Content-Disposition":"attachment","X-Nexus-Inspection":record["id"],
                "X-Nexus-SHA256":record["digest"],"X-Nexus-Range-Offset":str(request.offset),
                "X-Nexus-Range-SHA256":hashlib.sha256(data).hexdigest()})
        except Exception as error:
            if getattr(error,"status_code",getattr(error,"status",0)) in (401,403):self._clear()
            raise _error(error) from None
        finally:self.lock.release()

    def pixels(self,request):
        from PIL import Image
        backend,token,grant_revision=self._enter()
        try:
            record=self.selected
            if record is None or record["id"]!=request.inspection_id:
                raise HTTPException(404,"Selected original expired or was closed")
            if backend.authorize(token,record["asset"])!=record["grant_revision"]:
                self._clear();raise HTTPException(401,"Nexus grant changed")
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
            with Image.open(source) as image:
                try:image.seek(request.frame)
                except EOFError:raise HTTPException(422,"Requested original frame unavailable") from None
                if image.size!=(record["width"],record["height"]):
                    raise HTTPException(409,"Frame canvas differs from selected original")
                image.load()
                raster=image.convert("RGBA" if "A" in image.getbands() or "transparency" in image.info else "RGB")
                if request.mode=="detail":
                    raster=raster.crop((request.left,request.top,request.left+request.width,request.top+request.height))
                else:raster.thumbnail((1200,1200),Image.Resampling.LANCZOS)
                out=io.BytesIO();raster.save(out,format="PNG",compress_level=3)
                w,h=raster.size
            if backend.authorize(token,record["asset"])!=grant_revision:
                self._clear();raise HTTPException(401,"Nexus grant changed during rendering")
            return Response(out.getvalue(),media_type="image/png",headers={**NO_STORE,
                "X-Nexus-Inspection":record["id"],"X-Nexus-Pixel-Mode":request.mode,
                "X-Nexus-Frame":str(request.frame),"X-Nexus-Pixel-Width":str(w),"X-Nexus-Pixel-Height":str(h)})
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
router=APIRouter(prefix="/api/v1/nexus-inspection",dependencies=[Depends(owner_only)])


@router.post("/scopes")
def scopes():
    return JSONResponse(inspector.scopes(),headers=NO_STORE)


@router.post("/list")
def page(data:PageRequest):
    return JSONResponse(inspector.page(data),headers=NO_STORE)


@router.post("/open")
def open_asset(data:AssetRequest):
    return JSONResponse(inspector.open(data),headers=NO_STORE)


@router.post("/open-large")
def open_large_asset(data:AssetRequest):
    result=inspector.open(data,allow_large=True)
    return JSONResponse(result,status_code=202 if result.get("delivery_mode")=="acquiring" else 200,headers=NO_STORE)


@router.post("/original")
def original(data:CloseRequest):
    return inspector.original(data)


@router.post("/original-range")
def original_range(data:OriginalRangeRequest):
    return inspector.original_range(data)


@router.post("/pixels")
def pixels(data:PixelRequest):
    return inspector.pixels(data)


@router.post("/close")
def close(data:CloseRequest):
    return JSONResponse(inspector.close(data.inspection_id),headers=NO_STORE)
