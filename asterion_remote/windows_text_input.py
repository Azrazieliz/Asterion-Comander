"""Fast text insertion into an owner-authorized Windows desktop session.

Windows SendInput with KEYEVENTF_UNICODE sends the user's UTF-16 input directly
to the focused desktop application. No clipboard, global hotkeys, shell execution,
pasteboard overwrite, external service, or per-character PyAutoGUI delay.

The remote UI/API deliberately caps one request at 128 Ki characters. Larger
data should be handled as a transferred file, not millions of synthetic keys.
"""
from __future__ import annotations

import ctypes
import os
import time
from ctypes import wintypes

MAX_TEXT_CHARS = 131_072
MAX_BATCH_UNITS = 96
KEYEVENTF_UNICODE = 0x0004
KEYEVENTF_KEYUP = 0x0002
INPUT_KEYBOARD = 1

_ULONG_PTR = ctypes.c_ulonglong if ctypes.sizeof(ctypes.c_void_p) == 8 else ctypes.c_ulong


class _MOUSEINPUT(ctypes.Structure):
    _fields_ = [
        ("dx", wintypes.LONG),
        ("dy", wintypes.LONG),
        ("mouseData", wintypes.DWORD),
        ("dwFlags", wintypes.DWORD),
        ("time", wintypes.DWORD),
        ("dwExtraInfo", _ULONG_PTR),
    ]


class _KEYBDINPUT(ctypes.Structure):
    _fields_ = [
        ("wVk", wintypes.WORD),
        ("wScan", wintypes.WORD),
        ("dwFlags", wintypes.DWORD),
        ("time", wintypes.DWORD),
        ("dwExtraInfo", _ULONG_PTR),
    ]


class _HARDWAREINPUT(ctypes.Structure):
    _fields_ = [("uMsg", wintypes.DWORD), ("wParamL", wintypes.WORD),
                ("wParamH", wintypes.WORD)]


class _INPUTUNION(ctypes.Union):
    _fields_ = [("mi", _MOUSEINPUT), ("ki", _KEYBDINPUT),
                ("hi", _HARDWAREINPUT)]


class _INPUT(ctypes.Structure):
    _fields_ = [("type", wintypes.DWORD), ("u", _INPUTUNION)]


def _keyboard_event(unit: int, released: bool) -> _INPUT:
    event = _INPUT()
    event.type = INPUT_KEYBOARD
    event.u.ki = _KEYBDINPUT(
        0, unit, KEYEVENTF_UNICODE | (KEYEVENTF_KEYUP if released else 0),
        0, 0)
    return event


def _utf16_units(text: str) -> list[int]:
    raw = text.encode("utf-16-le", errors="strict")
    return [raw[n] | (raw[n+1] << 8) for n in range(0, len(raw), 2)]


class _GUITHREADINFO(ctypes.Structure):
    _fields_=[
        ("cbSize",wintypes.DWORD),("flags",wintypes.DWORD),
        ("hwndActive",wintypes.HWND),("hwndFocus",wintypes.HWND),
        ("hwndCapture",wintypes.HWND),("hwndMenuOwner",wintypes.HWND),
        ("hwndMoveSize",wintypes.HWND),("hwndCaret",wintypes.HWND),("rcCaret",wintypes.RECT),
    ]


def _focus_observer(user32):
    foreground=user32.GetForegroundWindow
    foreground.argtypes=[];foreground.restype=wintypes.HWND
    info=user32.GetGUIThreadInfo
    info.argtypes=[wintypes.DWORD,ctypes.POINTER(_GUITHREADINFO)];info.restype=wintypes.BOOL
    identity=user32.GetWindowThreadProcessId
    identity.argtypes=[wintypes.HWND,ctypes.POINTER(wintypes.DWORD)];identity.restype=wintypes.DWORD
    def observe():
        window=foreground()
        if not window:return None
        threadinfo=_GUITHREADINFO()
        threadinfo.cbSize=ctypes.sizeof(threadinfo)
        # 0 selects the foreground input queue, not the worker's own thread.
        if not info(0,ctypes.byref(threadinfo)) or not threadinfo.hwndFocus or threadinfo.hwndActive!=window:
            return None
        owner=wintypes.DWORD()
        thread=identity(threadinfo.hwndFocus,ctypes.byref(owner))
        if not thread or not owner.value or foreground()!=window:return None
        return window,threadinfo.hwndFocus,thread,owner.value
    return observe


def _send_units(units,send,observe_focus,*,pause=time.sleep):
    focus=observe_focus()
    if focus is None:raise RuntimeError("No verifiable Windows keyboard focus; nothing submitted")
    dispatched=0
    while dispatched<len(units):
        if observe_focus()!=focus:
            raise RuntimeError(f"Windows keyboard focus changed after {dispatched} UTF-16 code units; do not automatically replay")
        end=min(len(units),dispatched+MAX_BATCH_UNITS)
        if end<len(units) and 0xD800<=units[end-1]<=0xDBFF:
            end-=1  # Do not split one supplementary character across batches.
        batch=units[dispatched:end]
        events=(_INPUT*(2*len(batch)))()
        for index,unit in enumerate(batch):
            events[2*index]=_keyboard_event(unit,False)
            events[2*index+1]=_keyboard_event(unit,True)
        count=int(send(len(events),events,ctypes.sizeof(_INPUT)))
        if count!=len(events) or observe_focus()!=focus:
            raise RuntimeError(f"Windows keyboard injection outcome unknown after {dispatched} UTF-16 code units; do not automatically replay the text")
        dispatched=end
        if dispatched<len(units):pause(0.004)
    return dispatched


def insert_text(text: str) -> dict[str, int | bool]:
    """Insert requested text exactly once; throw on a partial/unverified SendInput.

    Recheck the same foreground window and focused child around each batch.
    OS submission and focus agreement do not prove the target document changed.
    """
    if not isinstance(text, str) or len(text) > MAX_TEXT_CHARS:
        raise ValueError("Remote text exceeds the 131072-character request limit")
    if not text:
        return {"submitted_utf16_units": 0, "requested_characters": 0,
                "target_state_verified": False}
    if os.name != "nt":
        raise RuntimeError("Native Unicode keyboard injection requires Windows")
    units = _utf16_units(text)
    user32 = ctypes.WinDLL("user32", use_last_error=True)
    send = user32.SendInput
    send.argtypes = [wintypes.UINT, ctypes.POINTER(_INPUT), ctypes.c_int]
    send.restype = wintypes.UINT
    dispatched=_send_units(units,send,_focus_observer(user32))
    return {"submitted_utf16_units":dispatched,"requested_characters":len(text),
            "focus_binding_preserved":True,"target_state_verified":False}
