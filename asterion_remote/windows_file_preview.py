"""Private, explicitly owner-selected Windows text preview.

No write, upload, download publication, clipboard, background crawler or
arbitrary root access. Each page reopens the exact local file and verifies
its recorded file/ancestor identities and revision before returning bytes.
"""
from __future__ import annotations

import codecs
from contextlib import contextmanager, ExitStack
import ctypes
from ctypes import wintypes
from dataclasses import dataclass
import hashlib
import hmac
from pathlib import Path
import re
import secrets
import threading
import time

from fastapi import HTTPException
from pydantic import BaseModel, ConfigDict, Field

from . import windows_file_move as files

PAGE_BYTES=24*1024
TTL=180.0
LIMIT=64
_lock=threading.RLock()


class PreviewRequest(BaseModel):
    model_config=ConfigDict(extra="forbid")
    source:str=Field(min_length=1,max_length=2048)
    scope_pin:str=Field(pattern=r"^[a-f0-9]{64}$")


class PageRequest(BaseModel):
    model_config=ConfigDict(extra="forbid")
    ticket:str=Field(pattern=r"^[a-f0-9]{32}$")
    cursor:str=Field(pattern=r"^[a-f0-9]{16}\.[a-f0-9]{64}$")
    scope_pin:str=Field(pattern=r"^[a-f0-9]{64}$")


@dataclass(frozen=True)
class Revision:
    selected:files.Snapshot
    ancestors:tuple[tuple[Path,tuple[int,bytes]],...]
    change_time:int

@dataclass
class Source:
    scope:str
    path:Path
    revision:Revision
    encoding:str
    bom:int
    secret:bytes
    issued:float


_sources:dict[str,Source]={}


def _unavailable(message="Original Windows text source changed; select it again"):
    return HTTPException(409,message)


def _prune(now):
    for ticket,source in list(_sources.items()):
        if now-source.issued>TTL:_sources.pop(ticket,None)


class _FILE_BASIC_INFO(ctypes.Structure):
    _fields_=[("created",ctypes.c_int64),("access",ctypes.c_int64),("write",ctypes.c_int64),
              ("changed",ctypes.c_int64),("attributes",wintypes.DWORD)]


def _change_time(kernel,handle):
    query=kernel.GetFileInformationByHandleEx
    query.argtypes=[wintypes.HANDLE,ctypes.c_int,ctypes.c_void_p,wintypes.DWORD];query.restype=wintypes.BOOL
    info=_FILE_BASIC_INFO()
    if not query(handle,0,ctypes.byref(info),ctypes.sizeof(info)) or not info.changed:
        raise _unavailable("Exact Windows file change revision unavailable")
    return info.changed


@contextmanager
def _opened(path,safe_path):
    kernel=files._win_kernel()
    if safe_path(str(path))!=path:raise _unavailable()
    with ExitStack() as stack:
        ancestors=[]
        for parent in reversed(path.parents):
            _,snapshot=stack.enter_context(files._held(kernel,parent,True))
            ancestors.append((parent,snapshot.identity))
        handle,snapshot=stack.enter_context(files._held(kernel,path,False,read_data=True))
        kind=kernel.GetFileType;kind.argtypes=[wintypes.HANDLE];kind.restype=wintypes.DWORD
        if kind(handle)!=1 or not 0<=snapshot.size<=(1<<53)-1:
            raise _unavailable("Only an exact regular local Windows file can be previewed")
        revision=Revision(snapshot,tuple(ancestors),_change_time(kernel,handle))
        def unchanged():
            return (safe_path(str(path))==path and files._snapshot(kernel,handle,False)==snapshot
                    and _change_time(kernel,handle)==revision.change_time)
        yield kernel,handle,revision,unchanged


def _read_at(kernel,handle,offset,count):
    if count==0:return b""
    seek=kernel.SetFilePointerEx
    seek.argtypes=[wintypes.HANDLE,ctypes.c_int64,ctypes.c_void_p,wintypes.DWORD];seek.restype=wintypes.BOOL
    read=kernel.ReadFile
    read.argtypes=[wintypes.HANDLE,ctypes.c_void_p,wintypes.DWORD,ctypes.POINTER(wintypes.DWORD),ctypes.c_void_p]
    read.restype=wintypes.BOOL
    if not 0<count<=PAGE_BYTES or not seek(handle,offset,None,0):raise _unavailable("Text page extent unavailable")
    buffer=ctypes.create_string_buffer(count);done=wintypes.DWORD()
    if not read(handle,buffer,count,ctypes.byref(done),None) or done.value!=count:
        raise _unavailable("Original text page could not be read exactly")
    return buffer.raw


def _encoding(prefix):
    if prefix.startswith((codecs.BOM_UTF32_LE,codecs.BOM_UTF32_BE)):
        raise HTTPException(422,"UTF-32 file preview is not supported; original file remains unchanged")
    if prefix.startswith(codecs.BOM_UTF8):return "utf-8",3
    if prefix.startswith(codecs.BOM_UTF16_LE):return "utf-16-le",2
    if prefix.startswith(codecs.BOM_UTF16_BE):return "utf-16-be",2
    return "utf-8",0


def _decode_page(raw,encoding,offset,total):
    if not 0<=offset<=total or len(raw)>PAGE_BYTES or offset+len(raw)>total:
        raise _unavailable("Invalid text page extent")
    decoder=codecs.getincrementaldecoder(encoding)(errors="strict")
    try:
        text=decoder.decode(raw,final=offset+len(raw)==total)
        tail=decoder.getstate()[0]
        used=len(raw)-len(tail)
        # Preserve every byte. A code point split at a page boundary stays for
        # the next cursor rather than being replaced or silently dropped.
        if (used==0 and offset<total) or text.encode(encoding)!=raw[:used]:
            raise UnicodeError("Text page is not exact")
    except UnicodeError:
        raise HTTPException(422,"Selected bytes are not valid "+encoding+" text; no replacement characters were inserted") from None
    return text,used,hashlib.sha256(raw[:used]).hexdigest()


def _version(revision):
    # Source identity and metadata, not claims about unobserved content.
    h=hashlib.sha256()
    for path,identity in revision.ancestors:
        name=str(path).encode("utf-8")
        h.update(len(name).to_bytes(4,"big"));h.update(name)
        h.update(identity[0].to_bytes(8,"big"));h.update(identity[1])
    selected=revision.selected
    h.update(selected.identity[0].to_bytes(8,"big"));h.update(selected.identity[1])
    for number in (selected.size,selected.created,selected.written,revision.change_time):
        h.update(number.to_bytes(8,"big",signed=False))
    return h.hexdigest()


def _cursor(source,ticket,offset):
    position=f"{offset:016x}"
    proof=hmac.digest(source.secret,(ticket+"\0"+position).encode("ascii"),"sha256").hex()
    return position+"."+proof


def _offset(source,ticket,cursor):
    position,_,_=cursor.partition(".")
    offset=int(position,16)
    if not source.bom<=offset<=source.revision.selected.size or not hmac.compare_digest(cursor,_cursor(source,ticket,offset)):
        raise _unavailable("Original text page cursor unavailable")
    return offset


def _page(source,ticket,offset,kernel,handle,unchanged,relative):
    total=source.revision.selected.size
    raw=_read_at(kernel,handle,offset,min(PAGE_BYTES,total-offset))
    text,used,sha=_decode_page(raw,source.encoding,offset,total)
    if not unchanged():raise _unavailable()
    end=offset+used
    return {"ticket":ticket,"source":relative(source.path),"source_revision":_version(source.revision),
            "encoding":source.encoding,"bom_bytes":source.bom,"start":offset,"end":end,"total":total,
            "text":text,"page_sha256":sha,"cursor":_cursor(source,ticket,offset),
            "next_cursor":_cursor(source,ticket,end) if end<total else None,"read_only":True}


def start(data,authorization,safe_path,relative,authority):
    scope=files._scope(data,authorization,authority)
    try:
        if "\0" in data.source:raise ValueError()
        data.source.encode("utf-16-le")
    except (UnicodeError,ValueError):raise HTTPException(422,"Invalid Windows selection") from None
    path=safe_path(data.source)
    if relative(path)!=data.source:raise _unavailable("Select the canonical Windows file again")
    ticket=secrets.token_hex(16)
    with _opened(path,safe_path) as (kernel,handle,revision,unchanged):
        if files._scope(data,authorization,authority)!=scope:raise _unavailable("Original phone pairing changed")
        prefix=_read_at(kernel,handle,0,min(4,revision.selected.size))
        encoding,bom=_encoding(prefix)
        source=Source(scope,path,revision,encoding,bom,secrets.token_bytes(32),time.monotonic())
        row=_page(source,ticket,bom,kernel,handle,unchanged,relative)
    if files._scope(data,authorization,authority)!=scope:raise _unavailable("Original phone pairing changed")
    with _lock:
        now=time.monotonic();_prune(now)
        if len(_sources)>=LIMIT:raise HTTPException(429,"Too many retained Windows text selections")
        source.issued=now;_sources[ticket]=source
    return row


def page(data,authorization,safe_path,relative,authority):
    scope=files._scope(data,authorization,authority)
    with _lock:
        _prune(time.monotonic());source=_sources.get(data.ticket)
        if source is None or source.scope!=scope:raise _unavailable("Original Windows text selection unavailable")
        offset=_offset(source,data.ticket,data.cursor)
    with _opened(source.path,safe_path) as (kernel,handle,revision,unchanged):
        if revision!=source.revision:raise _unavailable()
        if files._scope(data,authorization,authority)!=scope:raise _unavailable("Original phone pairing changed")
        row=_page(source,data.ticket,offset,kernel,handle,unchanged,relative)
    if files._scope(data,authorization,authority)!=scope:raise _unavailable("Original phone pairing changed")
    with _lock:
        if _sources.get(data.ticket) is not source:raise _unavailable()
        source.issued=time.monotonic()
    return row
