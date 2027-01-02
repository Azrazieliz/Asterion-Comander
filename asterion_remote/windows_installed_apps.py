"""Owner-reviewed launch of actual installed Windows application registrations.

Packaged applications use Windows ApplicationActivationManager with a registered
AppUserModelID. Eligible classic Start-menu shortcuts resolve to one exact local
executable with no arguments, held against replacement during direct launch.
The API never accepts a path, executable, package ID, URI or command from a
caller; only opaque paired transient review and single-use activation tickets.
"""
from __future__ import annotations

from contextlib import contextmanager, ExitStack
from dataclasses import dataclass
import ctypes
from ctypes import wintypes
import hashlib
import json
import ntpath
import os
from pathlib import Path
import re
import secrets
import stat
import subprocess
import threading
import time
import uuid

from fastapi import HTTPException
from pydantic import BaseModel, ConfigDict, Field

from . import windows_desktop_windows as desktop

PAGE=24
TTL=90.0
MAX_LEASES=64
_guard=threading.RLock()


class AppPage(BaseModel):
    model_config=ConfigDict(extra="forbid")
    after:str|None=Field(default=None,pattern=r"^[a-f0-9]{32}$")


class AppSelection(BaseModel):
    model_config=ConfigDict(extra="forbid")
    ticket:str=Field(pattern=r"^[a-f0-9]{32}$")


@dataclass(frozen=True)
class Entry:
    kind:str
    id:str
    label:str
    registration:str


@dataclass(frozen=True)
class Plan:
    entry:Entry
    target:str|None=None
    working_directory:str|None=None
    link_sha256:str|None=None
    executable_sha256:str|None=None
    working_directory_key:str|None=None


@dataclass(frozen=True)
class _Page:
    scope:str
    rows:tuple[Entry,...]
    offset:int
    issued:float
    packaged_available:bool
    classic_available:bool


@dataclass(frozen=True)
class _Ticket:
    scope:str
    value:Entry|Plan
    issued:float


_pages:dict[str,_Page]={}
_selections:dict[str,_Ticket]={}
_reviews:dict[str,_Ticket]={}


def _prune(now):
    for store in (_pages,_selections,_reviews):
        for key,row in list(store.items()):
            if now-row.issued>TTL:store.pop(key,None)


def _trim(store,maximum):
    while len(store)>=maximum:store.pop(min(store,key=lambda k:store[k].issued))


def _entry(raw):
    if (not isinstance(raw,dict) or set(raw)!={"kind","id","label","registration"} or
        raw["kind"] not in ("packaged","classic") or any(not isinstance(raw[x],str) or not raw[x].strip()
        or len(raw[x])>(1024 if x=="label" else 4096) or "\0" in raw[x] for x in ("id","label","registration"))):
        raise HTTPException(502,"Windows application registration invalid")
    return Entry(raw["kind"],raw["id"],raw["label"],raw["registration"])


def _unavailable(message="The exact installed Windows application registration is unavailable"):
    return HTTPException(409,message)


def _helper(request):
    if os.name!="nt":raise HTTPException(503,"Installed Windows applications require the interactive worker")
    try:
        system=Path(os.environ["SystemRoot"]).resolve(strict=True)
        executable=system/"System32/WindowsPowerShell/v1.0/powershell.exe"
        helper=Path(__file__).with_name("windows_installed_apps.ps1").resolve(strict=True)
        if not executable.is_file() or not helper.is_file():raise OSError()
        result=subprocess.run([str(executable),"-NoLogo","-NoProfile","-NonInteractive","-File",str(helper)],
            input=json.dumps(request,ensure_ascii=False,allow_nan=False).encode(),stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,timeout=8 if request.get("mode")=="inventory" else 5,creationflags=getattr(subprocess,"CREATE_NO_WINDOW",0),shell=False)
        if result.returncode or len(result.stdout)>4*1024*1024:raise OSError()
        return json.loads(result.stdout.decode("utf-8-sig"))
    except (OSError,ValueError,KeyError,UnicodeError,subprocess.TimeoutExpired) as exc:
        raise _unavailable() from exc


def _local_path(raw,directory=False):
    """No UNC, network drive, reparse path or arbitrary caller target."""
    if os.name!="nt":raise _unavailable()
    if not isinstance(raw,str) or not re.match(r"^[A-Za-z]:[\\/]",raw) or "\0" in raw:
        raise _unavailable("Nonlocal application target refused")
    p=Path(ntpath.normpath(raw))
    driver=ctypes.WinDLL("kernel32",use_last_error=True).GetDriveTypeW
    driver.argtypes=[wintypes.LPCWSTR];driver.restype=wintypes.UINT
    if driver(p.anchor)!=3:raise _unavailable("Application registration is not on a local fixed drive")
    for item in reversed((p,*p.parents)):
        info=item.lstat()
        if info.st_file_attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT:
            raise _unavailable("Application registration includes a reparse path")
    if directory and not p.is_dir() or not directory and not p.is_file():raise _unavailable()
    return p


@contextmanager
def _locked_read(raw):
    """Hold a regular local file against writes/deletion through launch."""
    import msvcrt
    p=_local_path(raw)
    kernel=ctypes.WinDLL("kernel32",use_last_error=True)
    open_file=kernel.CreateFileW
    open_file.argtypes=[wintypes.LPCWSTR,wintypes.DWORD,wintypes.DWORD,ctypes.c_void_p,wintypes.DWORD,wintypes.DWORD,wintypes.HANDLE]
    open_file.restype=wintypes.HANDLE
    close=kernel.CloseHandle;close.argtypes=[wintypes.HANDLE];close.restype=wintypes.BOOL
    handle=open_file(str(p),0x80000000,1,None,3,0x00200000|0x08000000,None) # GENERIC_READ, share READ only, OPEN_EXISTING, OPEN_REPARSE_POINT|SEQUENTIAL_SCAN
    if handle in (None,ctypes.c_void_p(-1).value):raise _unavailable("Exact executable or shortcut is busy")
    try:fd=msvcrt.open_osfhandle(handle,os.O_RDONLY|os.O_BINARY)
    except Exception:close(handle);raise
    with os.fdopen(fd,"rb") as stream:
        opened=os.fstat(stream.fileno());current=_local_path(raw).lstat()
        if not opened.st_ino or (opened.st_dev,opened.st_ino)!=(current.st_dev,current.st_ino):
            raise _unavailable("Application file identity changed on open")
        yield p,stream


class _FILE_INFORMATION(ctypes.Structure):
    _fields_=[("attributes",wintypes.DWORD),("created",wintypes.FILETIME),("access",wintypes.FILETIME),
              ("write",wintypes.FILETIME),("volume",wintypes.DWORD),("size_high",wintypes.DWORD),
              ("size_low",wintypes.DWORD),("links",wintypes.DWORD),("index_high",wintypes.DWORD),("index_low",wintypes.DWORD)]


@contextmanager
def _locked_directory(raw):
    path=_local_path(raw,directory=True)
    k=ctypes.WinDLL("kernel32",use_last_error=True)
    open_file=k.CreateFileW
    open_file.argtypes=[wintypes.LPCWSTR,wintypes.DWORD,wintypes.DWORD,ctypes.c_void_p,wintypes.DWORD,wintypes.DWORD,wintypes.HANDLE]
    open_file.restype=wintypes.HANDLE
    close=k.CloseHandle;close.argtypes=[wintypes.HANDLE];close.restype=wintypes.BOOL
    information=k.GetFileInformationByHandle
    information.argtypes=[wintypes.HANDLE,ctypes.POINTER(_FILE_INFORMATION)];information.restype=wintypes.BOOL
    handle=open_file(str(path),0x80,3,None,3,0x02000000|0x00200000,None) # READ_ATTRIBUTES, allow share read/write but not delete, BACKUP_SEMANTICS|OPEN_REPARSE_POINT
    if handle in (None,ctypes.c_void_p(-1).value):raise _unavailable("Original app working directory unavailable")
    try:
        info=_FILE_INFORMATION()
        if not information(handle,ctypes.byref(info)) or not info.attributes & stat.FILE_ATTRIBUTE_DIRECTORY or info.attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT:
            raise _unavailable("Original app working directory changed")
        index=(info.index_high<<32)|info.index_low
        if not index:raise _unavailable("Exact app working directory identity unavailable")
        yield path,f"{info.volume:08x}:{index:016x}"
    finally:close(handle)


def _file_sha(stream,deadline):
    digest=hashlib.sha256()
    for block in iter(lambda:stream.read(1024*1024),b""):
        if time.monotonic()>deadline:raise _unavailable("Exact executable verification needs a fresh review")
        digest.update(block)
    return digest.hexdigest()


class _GUID(ctypes.Structure):
    _fields_=[("data",ctypes.c_ubyte*16)]


def _guid(text):return _GUID.from_buffer_copy(uuid.UUID(text).bytes_le)


def _activate_packaged(aumid,authorize):
    """Fixed OS activation API, no command interpreter/custom arguments."""
    ole=ctypes.WinDLL("ole32",use_last_error=True)
    initialize=ole.CoInitializeEx;initialize.argtypes=[ctypes.c_void_p,wintypes.DWORD];initialize.restype=ctypes.c_long
    uninitialize=ole.CoUninitialize;uninitialize.argtypes=[];uninitialize.restype=None
    create=ole.CoCreateInstance;create.argtypes=[ctypes.POINTER(_GUID),ctypes.c_void_p,wintypes.DWORD,ctypes.POINTER(_GUID),ctypes.POINTER(ctypes.c_void_p)];create.restype=ctypes.c_long
    hr=initialize(None,2) # COINIT_APARTMENTTHREADED
    initialized=hr in (0,1)
    if not initialized and hr&0xffffffff!=0x80010106:raise _unavailable("Windows activation apartment unavailable")
    instance=ctypes.c_void_p()
    try:
        cls=_guid("45BA127D-10A8-46EA-8AB7-56EA9078943C")
        iid=_guid("2E941141-7F97-4756-BA1D-9DECDE894A3D")
        if create(ctypes.byref(cls),None,4,ctypes.byref(iid),ctypes.byref(instance))<0 or not instance.value:
            raise _unavailable("Windows application activation manager unavailable")
        vtable=ctypes.cast(instance,ctypes.POINTER(ctypes.POINTER(ctypes.c_void_p))).contents
        release=ctypes.WINFUNCTYPE(wintypes.ULONG,ctypes.c_void_p)(vtable[2])
        activate=ctypes.WINFUNCTYPE(ctypes.c_long,ctypes.c_void_p,wintypes.LPCWSTR,wintypes.LPCWSTR,wintypes.DWORD,ctypes.POINTER(wintypes.DWORD))(vtable[3])
        try:
            authorize();pid=wintypes.DWORD()
            result=activate(instance,aumid,None,0,ctypes.byref(pid))
            return result>=0,int(pid.value) if result>=0 else None
        finally:release(instance)
    finally:
        if initialized:uninitialize()


def _process_stamp(pid,plan):
    """Only prove a visible window for an exact matching returned process."""
    if not pid:return None
    k=ctypes.WinDLL("kernel32",use_last_error=True)
    open_process=k.OpenProcess;open_process.argtypes=[wintypes.DWORD,wintypes.BOOL,wintypes.DWORD];open_process.restype=wintypes.HANDLE
    close=k.CloseHandle;close.argtypes=[wintypes.HANDLE];close.restype=wintypes.BOOL
    F=ctypes.POINTER(wintypes.FILETIME)
    times=k.GetProcessTimes;times.argtypes=[wintypes.HANDLE,F,F,F,F];times.restype=wintypes.BOOL
    handle=open_process(0x1000,False,pid)
    if not handle:return None
    try:
        if plan.entry.kind=="packaged":
            pkg=k.GetPackageFullName;pkg.argtypes=[wintypes.HANDLE,ctypes.POINTER(wintypes.UINT),wintypes.LPWSTR];pkg.restype=ctypes.c_long
            length=wintypes.UINT()
            if pkg(handle,ctypes.byref(length),None)!=122 or not 1<=length.value<=4096:return None
            name=ctypes.create_unicode_buffer(length.value)
            if pkg(handle,ctypes.byref(length),name)!=0 or name.value!=plan.entry.registration:return None
        else:
            image=k.QueryFullProcessImageNameW;image.argtypes=[wintypes.HANDLE,wintypes.DWORD,wintypes.LPWSTR,ctypes.POINTER(wintypes.DWORD)];image.restype=wintypes.BOOL
            length=wintypes.DWORD(32768);name=ctypes.create_unicode_buffer(length.value)
            if not image(handle,0,name,ctypes.byref(length)) or ntpath.normcase(name.value)!=ntpath.normcase(plan.target):return None
        created,exited,kernel,user=(wintypes.FILETIME() for _ in range(4))
        if not times(handle,ctypes.byref(created),ctypes.byref(exited),ctypes.byref(kernel),ctypes.byref(user)):return None
        return (created.dwHighDateTime<<32)|created.dwLowDateTime
    finally:close(handle)


class WindowsInstalledApps:
    def inventory(self):
        raw=_helper({"mode":"inventory"})
        if not isinstance(raw,dict) or raw.get("kind")!="inventory" or not isinstance(raw.get("entries"),list) or len(raw["entries"])>4096:
            raise _unavailable()
        if any(type(raw.get(k)) is not bool for k in ("packaged_available","classic_available")):raise _unavailable()
        rows=[_entry(row) for row in raw["entries"]]
        counts={}
        for entry in rows:
            key=(entry.kind,entry.id.casefold());counts[key]=counts.get(key,0)+1
        # A duplicated registration is not a uniquely reviewable application.
        rows=tuple(sorted((r for r in rows if counts[(r.kind,r.id.casefold())]==1),key=lambda r:(r.label.casefold(),r.kind,r.id)))
        return rows,raw["packaged_available"],raw["classic_available"]

    def _resolve(self,entry):
        raw=_helper({"mode":"resolve","entry":entry.__dict__})
        if not isinstance(raw,dict) or _entry({k:raw.get(k) for k in ("kind","id","label","registration")})!=entry:
            raise _unavailable("Original application registration changed")
        if entry.kind=="packaged":
            if set(raw)!={"kind","id","label","registration"} or not re.fullmatch(r"[A-Za-z0-9._-]+![A-Za-z0-9._-]+",entry.id):
                raise _unavailable("Original packaged application identity unavailable")
        elif set(raw)!={"kind","id","label","registration","target","working_directory"}:
            raise _unavailable()
        return raw

    @contextmanager
    def _classic_plan(self,entry):
        # The link is held while its actual target is resolved. No user
        # supplied executable/path/args participate in this process.
        with ExitStack() as stack:
            link,link_bytes=stack.enter_context(_locked_read(entry.id))
            raw=self._resolve(entry)
            target,target_bytes=stack.enter_context(_locked_read(raw["target"]))
            work,work_key=stack.enter_context(_locked_directory(raw["working_directory"]))
            if link.suffix.casefold()!=".lnk" or target.suffix.casefold()!=".exe":raise _unavailable()
            deadline=time.monotonic()+3.0
            plan=Plan(entry,str(target),str(work),_file_sha(link_bytes,deadline),_file_sha(target_bytes,deadline),work_key)
            yield plan

    def review(self,entry):
        if entry.kind=="packaged":
            self._resolve(entry);return Plan(entry)
        with self._classic_plan(entry) as plan:return plan

    def launch(self,plan,authorize):
        # The expensive read-only proof is completed before requesting a new
        # effect. Any changed registration or executable ends the review.
        if plan.entry.kind=="packaged":
            if self.review(plan.entry)!=plan:raise _unavailable()
            submitted,pid=_activate_packaged(plan.entry.id,authorize)
        else:
            with self._classic_plan(plan.entry) as current:
                if current!=plan:raise _unavailable("Original Start-menu target changed")
                authorize()
                try:
                    process=subprocess.Popen([plan.target],executable=plan.target,cwd=plan.working_directory,
                                             shell=False,close_fds=True)
                    submitted,pid=True,process.pid
                except OSError:
                    return False,False,"activation_refused"
        if not submitted:return False,False,"activation_refused"
        # Successful activation is not a running-window or application
        # behavior verdict. Only one exact returned process can be observed.
        try:
            started=_process_stamp(pid,plan)
            if started:
                observed=desktop.WindowsDesktop()
                for _ in range(6):
                    rows,_=observed.list()
                    if any(row.pid==pid and row.started==started for row in rows):
                        return True,True,"matching_window_observed"
                    time.sleep(.05)
        except Exception:pass
        return True,False,"activation_accepted_window_unverified"


def _take(store,key,scope):
    with _guard:
        _prune(time.monotonic());row=store.get(key)
        if row is None or row.scope!=scope:raise _unavailable("Original application review expired")
        store.pop(key,None)
        return row.value


def observe(data:AppPage,authorization,*,engine=None):
    engine=engine or WindowsInstalledApps();scope=desktop._scope(authorization);now=time.monotonic()
    if data.after is None:
        rows,packaged,classic=engine.inventory()
        page=_Page(scope,tuple(rows),0,now,packaged,classic)
    else:
        with _guard:
            _prune(now);page=_pages.get(data.after)
            if page is None or page.scope!=scope:raise _unavailable("Original application page expired")
    if desktop._scope(authorization)!=scope:raise _unavailable("Original application pairing changed")
    with _guard:
        _prune(now);public=[]
        for entry in page.rows[page.offset:page.offset+PAGE]:
            _trim(_selections,MAX_LEASES*PAGE);key=secrets.token_hex(16);_selections[key]=_Ticket(scope,entry,page.issued)
            public.append({"ticket":key,"name":entry.label,"kind":entry.kind,
                           "registration":entry.registration if entry.kind=="packaged" else ntpath.basename(entry.registration)})
        end=page.offset+len(public);after=None
        if end<len(page.rows):
            _trim(_pages,MAX_LEASES);after=secrets.token_hex(16)
            _pages[after]=_Page(scope,page.rows,end,page.issued,page.packaged_available,page.classic_available)
    return {"ok":True,"source":"windows_installed_app_registrations","apps":public,"next_after":after,
            "packaged_available":page.packaged_available,"classic_available":page.classic_available}


def review(data:AppSelection,authorization,*,engine=None):
    scope=desktop._scope(authorization);entry=_take(_selections,data.ticket,scope)
    plan=(engine or WindowsInstalledApps()).review(entry)
    if plan.entry!=entry or desktop._scope(authorization)!=scope:raise _unavailable()
    with _guard:
        _prune(time.monotonic());_trim(_reviews,MAX_LEASES)
        key=secrets.token_hex(16);_reviews[key]=_Ticket(scope,plan,time.monotonic())
    return {"ok":True,"source":"windows_installed_app_registrations","ticket":key,"name":entry.label,
            "kind":entry.kind,"registration":entry.registration,"target":plan.target,
            "working_directory":plan.working_directory,"executable_sha256":plan.executable_sha256,
            "arguments":False,"activation_authorized":False}


def activate(data:AppSelection,authorization,*,engine=None,authority=None):
    scope=desktop._scope(authorization);plan=_take(_reviews,data.ticket,scope)
    def authorize():
        if authority is not None:authority()
        if desktop._scope(authorization)!=scope:raise _unavailable("Original application pairing changed")
    submitted,verified,observation=(engine or WindowsInstalledApps()).launch(plan,authorize)
    authorize()
    return {"ok":True,"source":"windows_installed_app_registrations","submitted":submitted,
            "matching_window_observed":verified,"observation":observation,"replay_allowed":False}
