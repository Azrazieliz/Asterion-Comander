"""Owner-reviewed top-level Windows task selection, not process termination.

Only live windows on the worker's interactive desktop are observed. Opaque,
paired, single-use action tickets bind the exact window identity and title.
A close request is WM_CLOSE; unsaved-work handling stays with the application.
"""
from __future__ import annotations

import ctypes
from ctypes import wintypes
from dataclasses import dataclass, replace
import hashlib
import os
import secrets
import threading
import time
from typing import Literal

from fastapi import HTTPException
from pydantic import BaseModel, ConfigDict, Field

from . import phone_bridge, windows_semantic_ui

PAGE=24
TTL=45.0
MAX_LEASES=64
MAX_WINDOWS=4096
_guard=threading.RLock()


class WindowPage(BaseModel):
    model_config=ConfigDict(extra="forbid")
    after:str|None=Field(default=None,pattern=r"^[a-f0-9]{32}$")


class WindowAction(BaseModel):
    model_config=ConfigDict(extra="forbid")
    ticket:str=Field(pattern=r"^[a-f0-9]{32}$")
    action:Literal["focus","request_close"]


@dataclass(frozen=True)
class Window:
    hwnd:int
    pid:int
    thread:int
    started:int
    cls:str
    title:str
    program:str
    minimized:bool


@dataclass(frozen=True)
class _Page:
    scope:str
    rows:tuple[Window,...]
    offset:int
    issued:float
    foreground:int


@dataclass(frozen=True)
class _Selection:
    scope:str
    window:Window
    issued:float


_pages:dict[str,_Page]={}
_selections:dict[str,_Selection]={}


def _scope(authorization):
    paired=phone_bridge.load()
    token=paired.get("token") if isinstance(paired,dict) else None
    if not isinstance(token,str) or len(token)<32:
        raise HTTPException(503,"Original registered phone required")
    return hashlib.sha256((windows_semantic_ui._scope(authorization)+"\0"+token).encode()).hexdigest()


def _prune(now):
    for store in (_pages,_selections):
        for key,row in list(store.items()):
            if now-row.issued>TTL:store.pop(key,None)


def _trim(store,maximum):
    while len(store)>=maximum:
        store.pop(min(store,key=lambda k:store[k].issued))


class WindowsDesktop:
    """Actual user32/kernel32 observation and fixed one-window operations."""
    def __init__(self):
        if os.name!="nt":raise HTTPException(503,"Interactive Windows desktop unavailable")
        u=ctypes.WinDLL("user32",use_last_error=True)
        k=ctypes.WinDLL("kernel32",use_last_error=True)
        d=ctypes.WinDLL("dwmapi",use_last_error=True)
        def bind(library,name,args,result):
            fn=getattr(library,name);fn.argtypes=args;fn.restype=result;return fn
        H=wintypes.HWND;B=wintypes.BOOL;D=wintypes.DWORD
        self.callback=ctypes.WINFUNCTYPE(B,H,wintypes.LPARAM)
        self.enum=bind(u,"EnumWindows",[self.callback,wintypes.LPARAM],B)
        self.is_window=bind(u,"IsWindow",[H],B)
        self.visible=bind(u,"IsWindowVisible",[H],B)
        self.iconic=bind(u,"IsIconic",[H],B)
        self.owner=bind(u,"GetWindow",[H,wintypes.UINT],H)
        self.foreground=bind(u,"GetForegroundWindow",[],H)
        self.shell=bind(u,"GetShellWindow",[],H)
        self.desktop=bind(u,"GetDesktopWindow",[],H)
        self.thread_pid=bind(u,"GetWindowThreadProcessId",[H,ctypes.POINTER(D)],D)
        self.title_length=bind(u,"GetWindowTextLengthW",[H],ctypes.c_int)
        self.title=bind(u,"GetWindowTextW",[H,wintypes.LPWSTR,ctypes.c_int],ctypes.c_int)
        self.classname=bind(u,"GetClassNameW",[H,wintypes.LPWSTR,ctypes.c_int],ctypes.c_int)
        self.restore=bind(u,"ShowWindowAsync",[H,ctypes.c_int],B)
        self.activate=bind(u,"SetForegroundWindow",[H],B)
        self.post=bind(u,"PostMessageW",[H,wintypes.UINT,wintypes.WPARAM,wintypes.LPARAM],B)
        self.open_process=bind(k,"OpenProcess",[D,B,D],wintypes.HANDLE)
        self.close_handle=bind(k,"CloseHandle",[wintypes.HANDLE],B)
        F=ctypes.POINTER(wintypes.FILETIME)
        self.times=bind(k,"GetProcessTimes",[wintypes.HANDLE,F,F,F,F],B)
        self.image=bind(k,"QueryFullProcessImageNameW",[wintypes.HANDLE,D,wintypes.LPWSTR,ctypes.POINTER(D)],B)
        self.cloaked=bind(d,"DwmGetWindowAttribute",[H,D,ctypes.c_void_p,D],ctypes.c_long)

    def _identity(self,hwnd):
        ident=wintypes.DWORD()
        thread=self.thread_pid(hwnd,ctypes.byref(ident))
        if not thread or not ident.value:return None
        handle=self.open_process(0x1000,False,ident.value) # PROCESS_QUERY_LIMITED_INFORMATION
        if not handle:return None
        try:
            stamp,exit_time,kernel,user=(wintypes.FILETIME() for _ in range(4))
            if not self.times(handle,ctypes.byref(stamp),ctypes.byref(exit_time),ctypes.byref(kernel),ctypes.byref(user)):
                return None
            started=(stamp.dwHighDateTime<<32)|stamp.dwLowDateTime
            if started<=0:return None
            extent=wintypes.DWORD(32768);image=ctypes.create_unicode_buffer(extent.value)
            if not self.image(handle,0,image,ctypes.byref(extent)):return None
            cls=ctypes.create_unicode_buffer(256)
            length=self.classname(hwnd,cls,len(cls))
            if not 0<length<len(cls)-1:return None
            return ident.value,thread,started,cls.value,os.path.basename(image.value)
        finally:self.close_handle(handle)

    def read(self,hwnd):
        if not (hwnd and self.is_window(hwnd) and self.visible(hwnd)) or self.owner(hwnd,4):
            return None # GW_OWNER: owned popups remain managed by their app
        if hwnd in (self.shell(),self.desktop()):return None
        cloaked=wintypes.DWORD()
        if self.cloaked(hwnd,14,ctypes.byref(cloaked),ctypes.sizeof(cloaked))!=0 or cloaked.value:return None
        before=self._identity(hwnd)
        if before is None or before[3] in ("Shell_TrayWnd","Shell_SecondaryTrayWnd","Progman","WorkerW"):return None
        extent=self.title_length(hwnd)
        if not 0<extent<=32767:return None
        title=ctypes.create_unicode_buffer(extent+1)
        if self.title(hwnd,title,len(title))!=extent or self.title_length(hwnd)!=extent:
            return None
        # Reject malformed UTF-16 rather than silently making a different
        # owner-visible title. No path, window handle or pid is published.
        try:title.value.encode("utf-8",errors="strict")
        except UnicodeError:return None
        if not title.value.strip() or self._identity(hwnd)!=before:return None
        return Window(int(hwnd),*before[:4],title.value,before[4],bool(self.iconic(hwnd)))

    def list(self):
        rows=[];uncertain=False
        @self.callback
        def visit(hwnd,_):
            nonlocal uncertain
            if len(rows)>=MAX_WINDOWS:
                uncertain=True;return False
            try:
                row=self.read(hwnd)
                if row is not None:rows.append(row)
            except Exception:
                uncertain=True;return False
            return True
        if not self.enum(visit,0) or uncertain:
            raise HTTPException(503,"Complete Windows task observation unavailable")
        foreground=int(self.foreground() or 0)
        if not rows and not foreground:raise HTTPException(503,"Interactive Windows desktop unavailable")
        return tuple(rows),foreground

    def same(self,row):
        return self.read(row.hwnd)==row

    def closed(self,row):
        # Title change / hidden / minimized / access failure does NOT prove
        # the selected window disappeared. Only invalid HWND or a different
        # process/thread/creation identity establishes the original is gone.
        if not self.is_window(row.hwnd):return True
        observed=self._identity(row.hwnd)
        return observed is not None and observed[:3]!=(row.pid,row.thread,row.started)

    def foreground_is(self,row):
        observed=self._identity(row.hwnd)
        return self.foreground()==row.hwnd and observed is not None and observed[:3]==(row.pid,row.thread,row.started) and not self.iconic(row.hwnd)

    def execute(self,row,action,authorize):
        if not self.same(row):raise HTTPException(409,"Selected Windows task changed; refresh")
        authorize()
        if action=="request_close":
            if not self.same(row):raise HTTPException(409,"Selected Windows task changed; refresh")
            submitted=bool(self.post(row.hwnd,0x0010,0,0)) # WM_CLOSE, never TerminateProcess
            observed=lambda:self.closed(row)
            event="window_disappeared" if submitted else "request_refused"
        else:
            if self.foreground_is(row):return False,True,"already_foreground"
            submitted=False
            if row.minimized:
                if not self.same(row):raise HTTPException(409,"Selected Windows task changed; refresh")
                authorize();submitted=bool(self.restore(row.hwnd,9)) # SW_RESTORE
            # Restoration changes only the minimized state. Recheck all
            # identity/title information before a distinct activation call.
            fresh=self.read(row.hwnd)
            if fresh is None or replace(fresh,minimized=row.minimized)!=row:
                return submitted,False,"selection_changed_after_restore" if submitted else "request_refused"
            try:authorize()
            except HTTPException:
                return submitted,False,"authorization_withdrawn" if submitted else "request_refused"
            submitted=bool(self.activate(row.hwnd)) or submitted
            observed=lambda:self.foreground_is(row)
            event="foreground_observed" if submitted else "request_refused"
        if not submitted:return False,False,event
        for _ in range(10):
            if observed():return True,True,event
            time.sleep(.04)
        return True,False,"awaiting_application" if action=="request_close" else "foreground_not_observed"


def observe(data:WindowPage,authorization,*,engine=None):
    scope=_scope(authorization);now=time.monotonic();engine=engine or WindowsDesktop()
    if data.after is None:
        rows,foreground=engine.list()
        if len(rows)>MAX_WINDOWS or len({r.hwnd for r in rows})!=len(rows):
            raise HTTPException(502,"Windows task identities conflict")
        page=_Page(scope,tuple(rows),0,now,foreground)
    else:
        with _guard:
            _prune(now);page=_pages.get(data.after)
            if page is None or page.scope!=scope:raise HTTPException(409,"Windows task page expired; refresh")
    if _scope(authorization)!=scope:raise HTTPException(409,"Original Windows task pairing changed")
    with _guard:
        _prune(now);public=[]
        for row in page.rows[page.offset:page.offset+PAGE]:
            # Full title is used for action binding; do not make a truncated
            # label actionable. Exceptionally long labels remain read-only.
            selectable=len(row.title)<=2048
            token=None
            if selectable:
                _trim(_selections,MAX_LEASES*PAGE)
                token=secrets.token_hex(16);_selections[token]=_Selection(scope,row,page.issued)
            public.append({"ticket":token,"title":row.title[:2048],"program":row.program,
                           "minimized":row.minimized,"foreground":page.foreground==row.hwnd,
                           "actions":["focus","request_close"] if selectable else []})
        end=page.offset+len(public);after=None
        if end<len(page.rows):
            _trim(_pages,MAX_LEASES);after=secrets.token_hex(16)
            _pages[after]=_Page(scope,page.rows,end,page.issued,page.foreground)
    return {"ok":True,"source":"windows_top_level_windows","windows":public,"next_after":after}


def action(data:WindowAction,authorization,*,engine=None,authority=None):
    scope=_scope(authorization);now=time.monotonic()
    with _guard:
        _prune(now);selected=_selections.get(data.ticket)
        if selected is None or selected.scope!=scope:
            raise HTTPException(409,"Windows task selection expired; refresh")
        # No ticket reuse even if the worker dies or a reply is lost. No
        # automatic retry, foreground fallback, keyboard, or process kill.
        _selections.pop(data.ticket,None)
    def authorize():
        if authority is not None:authority()
        if _scope(authorization)!=scope:
            raise HTTPException(409,"Original Windows task pairing changed")
    submitted,verified,observation=(engine or WindowsDesktop()).execute(selected.window,data.action,authorize)
    authorize()
    return {"ok":True,"submitted":submitted,"effect_verified":verified,"observation":observation,
            "source":"windows_top_level_windows","replay_allowed":False}
