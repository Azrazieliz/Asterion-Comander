"""Owner-reviewed rename/move of one exact regular Windows file.

The existing configured root authority remains authoritative. The review
identifies the actual file and directory handles; execution opens those same
identities against replacement and uses Windows FileRenameInfo with no replace.
No shell, copy/delete fallback, overwrite, cross-volume or recursive operation.
"""
from __future__ import annotations

from contextlib import contextmanager, ExitStack
from dataclasses import dataclass
import ctypes
import hmac
from ctypes import wintypes
import os
from pathlib import Path
import re
import secrets
import stat
import threading
import time

from fastapi import HTTPException
from pydantic import BaseModel, ConfigDict, Field

from . import windows_desktop_windows as desktop

TTL=120.0
LIMIT=64
_lock=threading.RLock()


class MoveReview(BaseModel):
    model_config=ConfigDict(extra="forbid")
    source:str=Field(min_length=1,max_length=2048)
    directory:str=Field(min_length=1,max_length=2048)
    name:str=Field(min_length=1,max_length=255)
    scope_pin:str=Field(pattern=r"^[a-f0-9]{64}$")


class MoveTicket(BaseModel):
    model_config=ConfigDict(extra="forbid")
    ticket:str=Field(pattern=r"^[a-f0-9]{32}$")
    scope_pin:str=Field(pattern=r"^[a-f0-9]{64}$")


@dataclass(frozen=True)
class Snapshot:
    identity:tuple[int,bytes]
    size:int
    written:int
    created:int


@dataclass(frozen=True)
class MovePlan:
    source:Path
    target:Path
    selected:Snapshot
    ancestors:tuple[tuple[Path,tuple[int,bytes]],...]


@dataclass
class Lease:
    scope:str
    plan:MovePlan
    issued:float
    result:dict|None=None


_leases:dict[str,Lease]={}


def _refused(message="Original Windows file or destination changed"):
    return HTTPException(409,message)


def valid_name(value):
    if (not isinstance(value,str) or not 1<=len(value)<=255 or value.endswith((".", " "))
        or any(ord(c)<32 or c in '\\/:*?"<>|' for c in value) or value in (".","..")):
        return False
    try:
        # Windows filenames have a UTF-16 component extent, not a byte or
        # ASCII spelling limit. Preserve valid Unicode exactly.
        if len(value.encode("utf-16-le"))>510:return False
    except UnicodeError:return False
    base=value.split(".",1)[0].rstrip(" ").upper()
    return not re.fullmatch(r"CON|PRN|AUX|NUL|CONIN\$|CONOUT\$|COM[1-9¹²³]|LPT[1-9¹²³]",base)


def _prune(now):
    for ticket,lease in list(_leases.items()):
        if now-lease.issued>TTL and (lease.result is None or lease.result["state"]!="dispatching"):_leases.pop(ticket,None)


def _canonical(data,safe_path,relative):
    if not valid_name(data.name):raise HTTPException(422,"Enter one valid Windows filename")
    try:
        if any("\0" in path for path in (data.source,data.directory)):raise ValueError()
        data.source.encode("utf-16-le");data.directory.encode("utf-16-le")
    except (ValueError,UnicodeError):raise HTTPException(422,"Invalid Windows selection")
    source=safe_path(data.source);parent=safe_path(data.directory)
    if relative(source)!=data.source or relative(parent)!=data.directory:
        raise _refused("Select the canonical Windows file and directory again")
    target=parent/data.name
    if safe_path(str(target))!=target or source==target:
        raise _refused("Choose a different unoccupied destination within the configured roots")
    return source,target


class _FILE_INFORMATION(ctypes.Structure):
    _fields_=[("attributes",wintypes.DWORD),("created",wintypes.FILETIME),("access",wintypes.FILETIME),
              ("write",wintypes.FILETIME),("volume",wintypes.DWORD),("size_high",wintypes.DWORD),
              ("size_low",wintypes.DWORD),("links",wintypes.DWORD),("index_high",wintypes.DWORD),("index_low",wintypes.DWORD)]


class _FILE_ID_INFO(ctypes.Structure):
    _fields_=[("volume",ctypes.c_uint64),("identifier",ctypes.c_ubyte*16)]


class _FILE_RENAME_INFO(ctypes.Structure):
    _fields_=[("Flags",wintypes.DWORD),("RootDirectory",wintypes.HANDLE),
              ("FileNameLength",wintypes.DWORD),("FileName",wintypes.WCHAR*1)]


def _win_kernel():
    if os.name!="nt":raise HTTPException(503,"Handle-bound Windows file move unavailable")
    return ctypes.WinDLL("kernel32",use_last_error=True)


def _time(value):return (value.dwHighDateTime<<32)|value.dwLowDateTime


def _path_key(value):return os.path.normcase(os.path.normpath(str(value)))


def _final_path(kernel,handle):
    call=kernel.GetFinalPathNameByHandleW
    call.argtypes=[wintypes.HANDLE,wintypes.LPWSTR,wintypes.DWORD,wintypes.DWORD];call.restype=wintypes.DWORD
    buffer=ctypes.create_unicode_buffer(32768)
    count=call(handle,buffer,len(buffer),0)
    if not 0<count<len(buffer):raise _refused("Exact opened Windows path unavailable")
    result=buffer.value
    if not result.startswith("\\\\?\\") or result.startswith("\\\\?\\UNC\\"):
        raise _refused("Only exact local Windows paths are supported")
    return Path(result[4:])


def _snapshot(kernel,handle,directory):
    query=kernel.GetFileInformationByHandle
    query.argtypes=[wintypes.HANDLE,ctypes.POINTER(_FILE_INFORMATION)];query.restype=wintypes.BOOL
    identity=kernel.GetFileInformationByHandleEx
    identity.argtypes=[wintypes.HANDLE,ctypes.c_int,ctypes.c_void_p,wintypes.DWORD];identity.restype=wintypes.BOOL
    info=_FILE_INFORMATION();ident=_FILE_ID_INFO()
    if not query(handle,ctypes.byref(info)) or not identity(handle,18,ctypes.byref(ident),ctypes.sizeof(ident)):
        raise _refused("Stable Windows file identity unavailable")
    if (bool(info.attributes&stat.FILE_ATTRIBUTE_DIRECTORY)!=directory or
        info.attributes&stat.FILE_ATTRIBUTE_REPARSE_POINT or not any(ident.identifier)):
        raise _refused("Original regular file or directory cannot be established")
    return Snapshot((ident.volume,bytes(ident.identifier)),(info.size_high<<32)|info.size_low,
                    _time(info.write),_time(info.created))


@contextmanager
def _held(kernel,path,directory,rename=False,read_data=False):
    # Reject remote shares, substituted special paths and reparse components.
    drive=kernel.GetDriveTypeW;drive.argtypes=[wintypes.LPCWSTR];drive.restype=wintypes.UINT
    if not path.is_absolute() or drive(path.anchor)!=3:
        raise _refused("Only an existing fixed local Windows drive is supported")
    open_file=kernel.CreateFileW
    open_file.argtypes=[wintypes.LPCWSTR,wintypes.DWORD,wintypes.DWORD,ctypes.c_void_p,wintypes.DWORD,wintypes.DWORD,wintypes.HANDLE]
    open_file.restype=wintypes.HANDLE
    close=kernel.CloseHandle;close.argtypes=[wintypes.HANDLE];close.restype=wintypes.BOOL
    access=(0x80000000 if read_data else 0x80)|(0x10000 if rename else 0) # READ or READ_ATTRIBUTES; optionally DELETE for reviewed move
    # Hold directories against rename/deletion and selected file against writes
    # or other rename/deletion. No OS privilege or sharing bypass is attempted.
    share=3 if directory else 1
    flags=0x00200000|(0x02000000 if directory else 0) # OPEN_REPARSE_POINT, BACKUP_SEMANTICS for directory
    handle=open_file(str(path),access,share,None,3,flags,None)
    if handle in (None,ctypes.c_void_p(-1).value):raise _refused("Original Windows file or directory is busy or unavailable")
    try:
        snap=_snapshot(kernel,handle,directory)
        if _path_key(_final_path(kernel,handle))!=_path_key(path):
            raise _refused("Opened Windows path differs from the reviewed selection")
        yield handle,snap
    finally:close(handle)


@contextmanager
def _held_plan(source,target,rename=False):
    kernel=_win_kernel()
    # Protect every ancestor so the exact reviewed destination is not redirected
    # by a concurrent ancestor rename between observation and the OS operation.
    parents=sorted(set(source.parents)|set(target.parents),key=lambda p:(len(p.parts),_path_key(p)))
    with ExitStack() as stack:
        ancestors=[]
        for path in parents:
            handle,snapshot=stack.enter_context(_held(kernel,path,True))
            ancestors.append((path,snapshot.identity))
        file,snapshot=stack.enter_context(_held(kernel,source,False,rename))
        if snapshot.identity[0]!=dict(ancestors)[target.parent][0]:
            raise _refused("Cross-volume moves are not supported; use an explicit transfer instead")
        try:target.lstat()
        except FileNotFoundError:pass
        except OSError:raise _refused("Cannot establish that the exact destination is unoccupied")
        else:raise _refused("Destination already exists; nothing is overwritten")
        yield kernel,file,MovePlan(source,target,snapshot,tuple(ancestors))


def _observe(source,target):
    with _held_plan(source,target) as (_,__,plan):return plan


def _dispatch(kernel,handle,target):
    # FILE_RENAME_INFO.FileNameLength is bytes excluding the trailing NUL.
    # Absolute destination is already canonical, same-volume and protected by
    # the held directory handles. Flags=0 means no replacement.
    name=str(target).encode("utf-16-le")
    offset=_FILE_RENAME_INFO.FileName.offset
    buffer=ctypes.create_string_buffer(ctypes.sizeof(_FILE_RENAME_INFO)+len(name)+2)
    header=_FILE_RENAME_INFO.from_buffer(buffer)
    header.Flags=0;header.RootDirectory=None;header.FileNameLength=len(name)
    ctypes.memmove(ctypes.addressof(buffer)+offset,name,len(name))
    rename=kernel.SetFileInformationByHandle
    rename.argtypes=[wintypes.HANDLE,ctypes.c_int,ctypes.c_void_p,wintypes.DWORD];rename.restype=wintypes.BOOL
    return bool(rename(handle,3,buffer,len(buffer))) # FileRenameInfo


def _move(plan,authorize,safe_path):
    with _held_plan(plan.source,plan.target,True) as (kernel,handle,current):
        if current!=plan or safe_path(str(plan.source))!=plan.source or safe_path(str(plan.target))!=plan.target:
            raise _refused()
        authorize()
        # The operation itself is exactly one handle-bound no-replacement call,
        # not a copy/delete transaction. Never automatically retry it.
        if not _dispatch(kernel,handle,plan.target):return "outcome_unknown"
        try:
            after=_snapshot(kernel,handle,False)
            relocated=_path_key(_final_path(kernel,handle))==_path_key(plan.target)
            if relocated and after==plan.selected:return "verified_moved"
        except Exception:pass
        return "outcome_unknown"


def _receipt(ticket,lease,state,relative):
    plan=lease.plan
    return {"ticket":ticket,"state":state,"source":relative(plan.source),"destination":relative(plan.target),
            "size":plan.selected.size,"overwrite":False,"automatic_replay":False}


def _scope(data,authorization,authority):
    authority();scope=desktop._scope(authorization)
    if not hmac.compare_digest(data.scope_pin,scope):raise _refused("Original phone and Windows pairing required")
    return scope


def review(data,authorization,safe_path,relative,authority):
    scope=_scope(data,authorization,authority)
    source,target=_canonical(data,safe_path,relative)
    plan=_observe(source,target)
    if not 0<=plan.selected.size<=(1<<53)-1:raise _refused("File size exceeds the exact receipt extent")
    authority()
    if desktop._scope(authorization)!=scope:raise _refused("Original phone pairing changed")
    with _lock:
        now=time.monotonic();_prune(now)
        if len(_leases)>=LIMIT:raise HTTPException(429,"Too many retained Windows move reviews")
        ticket=secrets.token_hex(16);lease=Lease(scope,plan,now)
        _leases[ticket]=lease
        return _receipt(ticket,lease,"reviewed",relative)


def execute(data,authorization,safe_path,relative,authority):
    scope=_scope(data,authorization,authority)
    with _lock:
        now=time.monotonic();_prune(now)
        lease=_leases.get(data.ticket)
        if lease is None or lease.scope!=scope or lease.result is not None:
            raise _refused("Original one-use Windows move review unavailable")
        # Consume BEFORE any file effect. A repeated request, including after
        # loss of the reply, cannot dispatch this action twice.
        lease.result=_receipt(data.ticket,lease,"dispatching",relative)
        lease.issued=now
    def authorize():
        authority()
        if desktop._scope(authorization)!=scope:raise _refused("Original phone pairing changed")
    state="outcome_unknown"
    try:state=_move(lease.plan,authorize,safe_path)
    except HTTPException:state="not_applied" # all typed refusal paths precede the native rename call
    except Exception:pass
    with _lock:
        lease.result=_receipt(data.ticket,lease,state,relative)
        lease.issued=time.monotonic()
    authorize()
    return dict(lease.result)


def status(data,authorization,relative,authority):
    scope=_scope(data,authorization,authority)
    with _lock:
        _prune(time.monotonic());lease=_leases.get(data.ticket)
        if lease is None or lease.scope!=scope:raise _refused("Original move receipt unavailable")
        result=dict(lease.result) if lease.result is not None else _receipt(data.ticket,lease,"reviewed",relative)
    authority()
    if desktop._scope(authorization)!=scope:raise _refused("Original phone pairing changed")
    return result
