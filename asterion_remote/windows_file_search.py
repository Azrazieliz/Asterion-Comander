"""Renewable, owner-selected native Windows filename search.

Read only the directory entries of one canonical authorized root. The
depth-first cursor advances in bounded foreground requests; no background
traversal, content inspection, junctions or symlinks. Lost page replies may
read their same cached result, never silently skip the next slice.
"""
from __future__ import annotations

from contextlib import contextmanager, ExitStack
from dataclasses import dataclass, field
import json
import os
from pathlib import Path
import secrets
import stat
import threading
import time

from fastapi import HTTPException
from pydantic import BaseModel, ConfigDict, Field

from . import windows_file_move as files

PAGE=24
PAGE_BYTES=96*1024
SLICE_ENTRIES=2048
SLICE_SECONDS=0.65
TTL=180.0
LIMIT=24
_lock=threading.RLock()


class SearchRequest(BaseModel):
    model_config=ConfigDict(extra="forbid")
    directory:str=Field(min_length=1,max_length=2048)
    query:str=Field(min_length=1,max_length=120)
    scope_pin:str=Field(pattern=r"^[a-f0-9]{64}$")


class SearchPage(BaseModel):
    model_config=ConfigDict(extra="forbid")
    ticket:str=Field(pattern=r"^[a-f0-9]{32}$")
    after:int=Field(ge=0,le=(1<<53)-1,strict=True)
    scope_pin:str=Field(pattern=r"^[a-f0-9]{64}$")


class SearchClose(BaseModel):
    model_config=ConfigDict(extra="forbid")
    ticket:str=Field(pattern=r"^[a-f0-9]{32}$")
    scope_pin:str=Field(pattern=r"^[a-f0-9]{64}$")


class RootChanged(Exception):pass


def _unavailable(message="Original Windows filename search unavailable"):
    return HTTPException(409,message)


def _regular(info,directory):
    return not (stat.S_ISLNK(info.st_mode) or
        getattr(info,"st_file_attributes",0)&getattr(stat,"FILE_ATTRIBUTE_REPARSE_POINT",0x400)) and (
        stat.S_ISDIR(info.st_mode) if directory else stat.S_ISREG(info.st_mode))


def _identity(info):
    if not info.st_ino:raise _unavailable("Stable directory identity unavailable")
    return (info.st_dev,info.st_ino,info.st_ctime_ns,info.st_mtime_ns)


@dataclass
class Frame:
    path:Path
    expected:tuple[int,int,int,int]
    iterator:object=None

    def close(self):
        if self.iterator is not None:
            try:self.iterator.close()
            finally:self.iterator=None


@dataclass
class Search:
    scope:str
    root:Path
    root_key:tuple[int,bytes]
    query:str
    frames:list[Frame]
    issued:float
    scanned:int=0
    excluded:int=0
    unavailable:int=0
    matched:int=0
    sequence:int=-1
    state:str="scanning"
    pending:dict|None=None
    last:dict|None=None
    lock:object=field(default_factory=threading.RLock)

    def close(self):
        for frame in reversed(self.frames):
            try:frame.close()
            except OSError:pass
        self.frames.clear();self.pending=None


_searches:dict[str,Search]={}


@contextmanager
def _held_directory(path,root,safe_path,root_key=None):
    if root_key is not None:
        try:
            if safe_path(str(root))!=root:raise RootChanged()
        except (OSError,ValueError,HTTPException):raise RootChanged() from None
    if not path.is_relative_to(root) or safe_path(str(path))!=path:raise _unavailable()
    kernel=files._win_kernel()
    with ExitStack() as stack:
        actual_root=None
        for ancestor in reversed((path,*path.parents)):
            try:_,snapshot=stack.enter_context(files._held(kernel,ancestor,True))
            except (OSError,ValueError,HTTPException):
                if ancestor==root and root_key is not None:raise RootChanged() from None
                raise
            if ancestor==root:actual_root=snapshot.identity
        if actual_root is None or root_key is not None and actual_root!=root_key:raise RootChanged()
        if safe_path(str(path))!=path:raise _unavailable()
        info=path.lstat()
        if not _regular(info,True):raise _unavailable()
        yield actual_root,_identity(info)


def _expire(ticket,search):
    # Resource cleanup only. No directory is searched on a timer.
    if not search.lock.acquire(blocking=False):
        _schedule_expiry(ticket,search,1.0);return
    try:
        if _searches.get(ticket) is not search:return
        remaining=TTL-(time.monotonic()-search.issued)
        if remaining>0:_schedule_expiry(ticket,search,remaining);return
        with _lock:
            if _searches.get(ticket) is search:_searches.pop(ticket,None)
        search.close()
    finally:search.lock.release()


def _schedule_expiry(ticket,search,delay=TTL):
    timer=threading.Timer(delay,_expire,args=(ticket,search))
    timer.daemon=True;timer.start()


def _match_row(path,info,relative):
    value=relative(path)
    if not isinstance(value,str) or not 1<=len(value)<=2048 or not 0<=info.st_size<=(1<<53)-1:return None
    try:value.encode("utf-8");path.name.encode("utf-8")
    except UnicodeError:return None
    return {"path":value,"name":path.name,"size":info.st_size}


def _slice(search,ticket,safe_path,relative,authorize):
    rows=[];used=0;started=time.monotonic();examined=0
    if search.pending is not None:
        rows.append(search.pending);used=len(json.dumps(search.pending,ensure_ascii=False).encode("utf-8"));search.pending=None
    while (search.frames and len(rows)<PAGE and examined<SLICE_ENTRIES and time.monotonic()-started<SLICE_SECONDS):
        authorize()
        frame=search.frames[-1]
        try:
            with _held_directory(frame.path,search.root,safe_path,search.root_key) as (_,identity):
                if identity!=frame.expected:raise _unavailable("Observed directory changed")
                if frame.iterator is None:frame.iterator=os.scandir(frame.path)
                while len(rows)<PAGE and examined<SLICE_ENTRIES and time.monotonic()-started<SLICE_SECONDS:
                    try:entry=next(frame.iterator)
                    except StopIteration:
                        frame.close();search.frames.pop();break
                    examined+=1;search.scanned+=1
                    try:
                        info=entry.stat(follow_symlinks=False);candidate=frame.path/entry.name
                        directory=_regular(info,True);regular=_regular(info,False)
                        if not (directory or regular):search.excluded+=1;continue
                        if safe_path(entry.path)!=candidate or not candidate.is_relative_to(search.root):
                            search.excluded+=1;continue
                        if directory:
                            search.frames.append(Frame(candidate,_identity(info)));break
                        if search.query.casefold() not in entry.name.casefold():continue
                        row=_match_row(candidate,info,relative)
                        if row is None:search.unavailable+=1;continue
                        search.matched+=1
                        extent=len(json.dumps(row,ensure_ascii=False).encode("utf-8"))
                        if rows and used+extent>PAGE_BYTES:
                            search.pending=row;break
                        rows.append(row);used+=extent
                    except (OSError,ValueError,HTTPException):search.unavailable+=1
            if search.pending is not None:break
        except RootChanged:
            search.state="root_changed";search.close();break
        except (OSError,ValueError,HTTPException):
            frame.close()
            if frame.path==search.root:search.state="root_changed";search.close();break
            if search.frames and search.frames[-1] is frame:search.frames.pop()
            search.unavailable+=1
    if search.state=="scanning" and not search.frames and search.pending is None:search.state="complete"
    authorize()
    search.sequence+=1
    row={"ticket":ticket,"directory":relative(search.root),"query":search.query,"sequence":search.sequence,
         "state":search.state,"scanned":search.scanned,"matched":search.matched,"excluded":search.excluded,
         "unavailable":search.unavailable,"items":rows,"read_only":True}
    search.last=row;search.issued=time.monotonic()
    return row


def start(data,authorization,safe_path,relative,authority):
    scope=files._scope(data,authorization,authority)
    try:
        if not data.query.strip() or "\0" in data.directory+data.query:raise ValueError()
        data.directory.encode("utf-16-le");data.query.encode("utf-16-le")
    except (UnicodeError,ValueError):raise HTTPException(422,"Enter a literal filename search within the selected directory") from None
    root=safe_path(data.directory)
    if relative(root)!=data.directory:raise _unavailable("Select the canonical Windows folder again")
    with _held_directory(root,root,safe_path) as (root_key,identity):pass
    ticket=secrets.token_hex(16);search=Search(scope,root,root_key,data.query,[Frame(root,identity)],time.monotonic())
    def authorize():
        if files._scope(data,authorization,authority)!=scope:raise _unavailable()
    with _lock:
        if len(_searches)>=LIMIT:raise HTTPException(429,"Too many retained Windows directory searches")
        _searches[ticket]=search
    try:
        with search.lock:row=_slice(search,ticket,safe_path,relative,authorize)
    except Exception:
        with _lock:_searches.pop(ticket,None)
        search.close();raise
    _schedule_expiry(ticket,search)
    return row


def page(data,authorization,safe_path,relative,authority):
    scope=files._scope(data,authorization,authority)
    with _lock:search=_searches.get(data.ticket)
    if search is None or search.scope!=scope:raise _unavailable()
    with search.lock:
        if _searches.get(data.ticket) is not search or time.monotonic()-search.issued>TTL:raise _unavailable()
        def authorize():
            if files._scope(data,authorization,authority)!=scope:raise _unavailable()
        authorize()
        if search.last is not None and (data.after==search.sequence-1 or
                data.after==search.sequence and search.state!="scanning"):
            search.issued=time.monotonic();return dict(search.last)
        if data.after!=search.sequence:raise _unavailable("Original search continuation changed")
        try:return _slice(search,data.ticket,safe_path,relative,authorize)
        except Exception:
            # The traversal may already have advanced without a deliverable
            # page. Retire rather than silently skip entries on a retry.
            search.state="interrupted";search.close()
            with _lock:_searches.pop(data.ticket,None)
            raise


def close(data,authorization,authority):
    scope=files._scope(data,authorization,authority)
    with _lock:search=_searches.get(data.ticket)
    if search is None or search.scope!=scope:raise _unavailable()
    with search.lock:
        if files._scope(data,authorization,authority)!=scope:raise _unavailable()
        with _lock:
            if _searches.get(data.ticket) is not search:raise _unavailable()
            _searches.pop(data.ticket,None)
        search.close()
    return {"ticket":data.ticket,"state":"closed","read_only":True}
