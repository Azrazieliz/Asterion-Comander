"""One owner-reviewed write to Windows CF_UNICODETEXT. Never read or sync
clipboard contents, paste, inspect another app, execute code, or retain text.
The receipt establishes exact locally staged bytes and successful Win32
admission, not later clipboard contents or a target application's response.
"""
from __future__ import annotations

import ctypes
import hashlib
from ctypes import wintypes
import os
import sys
import tempfile

CF_UNICODETEXT=13
GMEM_MOVEABLE=0x0002


def scope_pin(request_id,phone_token,worker_token):
    def sha(value):return hashlib.sha256(value.encode("utf-8")).hexdigest()
    return sha("desktop-clipboard-write/1\0"+request_id+"\0"+sha(phone_token)+"\0"+sha(worker_token))


class _WindowsWrite:
    def __init__(self):
        if os.name!="nt":raise RuntimeError("Windows clipboard write requires Windows")
        self.user=ctypes.WinDLL("user32",use_last_error=True)
        self.kernel=ctypes.WinDLL("kernel32",use_last_error=True)
        self.handle=None;self.window=None;self.opened=False;self.transferred=False
        for library,name,args,ret in (
            (self.kernel,"GlobalAlloc",[wintypes.UINT,ctypes.c_size_t],wintypes.HANDLE),
            (self.kernel,"GlobalLock",[wintypes.HANDLE],ctypes.c_void_p),
            (self.kernel,"GlobalUnlock",[wintypes.HANDLE],wintypes.BOOL),
            (self.kernel,"GlobalFree",[wintypes.HANDLE],wintypes.HANDLE),
            (self.user,"CreateWindowExW",[wintypes.DWORD,wintypes.LPCWSTR,wintypes.LPCWSTR,wintypes.DWORD,
                ctypes.c_int,ctypes.c_int,ctypes.c_int,ctypes.c_int,wintypes.HWND,wintypes.HMENU,wintypes.HINSTANCE,ctypes.c_void_p],wintypes.HWND),
            (self.user,"DestroyWindow",[wintypes.HWND],wintypes.BOOL),
            (self.user,"OpenClipboard",[wintypes.HWND],wintypes.BOOL),
            (self.user,"EmptyClipboard",[],wintypes.BOOL),
            (self.user,"SetClipboardData",[wintypes.UINT,wintypes.HANDLE],wintypes.HANDLE),
            (self.user,"CloseClipboard",[],wintypes.BOOL),
        ):
            function=getattr(library,name);function.argtypes=args;function.restype=ret

    def stage(self,source,size,check):
        if not 2<=size<=sys.maxsize:raise ValueError("Clipboard extent unavailable")
        self.handle=self.kernel.GlobalAlloc(GMEM_MOVEABLE,size)
        if not self.handle:raise MemoryError("Windows clipboard memory unavailable")
        pointer=self.kernel.GlobalLock(self.handle)
        if not pointer:raise MemoryError("Windows clipboard memory unavailable")
        try:
            offset=0
            while offset<size:
                check();chunk=source.read(min(65536,size-offset))
                if not chunk:raise RuntimeError("Exact clipboard bytes unavailable")
                ctypes.memmove(pointer+offset,chunk,len(chunk))
                # Verify our own newly allocated local buffer, not the
                # Windows clipboard or any pre-existing contents.
                if ctypes.string_at(pointer+offset,len(chunk))!=chunk:
                    raise RuntimeError("Exact clipboard staging mismatch")
                offset+=len(chunk)
            if source.read(1):raise RuntimeError("Exact clipboard extent mismatch")
        finally:
            ctypes.set_last_error(0)
            if not self.kernel.GlobalUnlock(self.handle) and ctypes.get_last_error():
                raise RuntimeError("Windows clipboard staging could not be unlocked")

    def open(self):
        # A message-only window provides a real clipboard owner without
        # opening a terminal, stealing focus or showing another interface.
        self.window=self.user.CreateWindowExW(0,"STATIC","",0,0,0,0,0,wintypes.HWND(-3),None,None,None)
        if not self.window:raise RuntimeError("Windows clipboard owner unavailable")
        if not self.user.OpenClipboard(self.window):raise RuntimeError("Windows clipboard is busy; no write was admitted")
        self.opened=True

    def replace(self):
        # Owner reviewed this replacement. Empty+set is one admitted
        # transaction under the clipboard lock; no additional OS action.
        if not self.user.EmptyClipboard():raise RuntimeError("Windows clipboard replacement not confirmed; inspect before retrying")
        accepted=self.user.SetClipboardData(CF_UNICODETEXT,self.handle)
        if not accepted:raise RuntimeError("Windows clipboard write outcome unknown; inspect before retrying")
        self.transferred=True
        if accepted!=self.handle:raise RuntimeError("Windows clipboard admission handle unconfirmed; inspect before retrying")

    def close(self):
        failure=None
        if self.opened:
            if not self.user.CloseClipboard():failure=RuntimeError("Windows clipboard close unconfirmed; inspect before retrying")
            self.opened=False
        if self.handle and not self.transferred:self.kernel.GlobalFree(self.handle)
        if self.window:self.user.DestroyWindow(self.window)
        self.handle=None;self.window=None
        if failure is not None:raise failure


def copy_text_chunks(chunks,*,expected_focus,observe_focus,continue_authorized=None,before_effect=None,backend=None):
    """Staged UTF-8 already passed its exact transport digest. Convert losslessly
    to CF_UNICODETEXT (UTF-16LE + terminator), rejecting unrepresentable embedded
    NUL before any clipboard mutation. Allocate by actual extent, not a
    fixed text-length limit. Read no clipboard data, even for verification."""
    def check():
        if continue_authorized is not None:continue_authorized()
    def exact_focus():
        check()
        if expected_focus is None or observe_focus()!=expected_focus:
            raise RuntimeError("Original Windows keyboard focus changed; nothing submitted")
    exact_focus()
    with tempfile.SpooledTemporaryFile(max_size=1<<20,mode="w+b") as spool:
        characters=0;size=0
        for part in chunks:
            check()
            if not isinstance(part,str) or "\0" in part:raise ValueError("Windows clipboard text cannot contain embedded NUL")
            raw=part.encode("utf-16-le","strict")
            spool.write(raw);size+=len(raw);characters+=len(part)
        if not characters:raise ValueError("No clipboard text selected")
        spool.write(b"\0\0");spool.seek(0)
        writer=_WindowsWrite() if backend is None else backend
        try:
            writer.stage(spool,size+2,check)
            exact_focus()
            writer.open()
            exact_focus()
            if before_effect is not None:before_effect()
            # Last exact authority/focus check before the already reviewed
            # one clipboard replacement. No subsequent clipboard read.
            exact_focus()
            writer.replace()
            check()
        finally:writer.close()
        check()
        return {"requested_characters":characters,"clipboard_utf16_units":size//2,
                "clipboard_write_admitted":True,"clipboard_readback_verified":False,
                "target_state_verified":False}
