"""Frame-bound Windows pointer/chord sequences, with exact owned release.

Named keys use the Windows mapping already published by the installed
PyAutoGUI backend. Literal Unicode continues through the independent text
SendInput path. Each new effect checks the original stream authority and
balances only its own admitted button/key events after interruption.
"""
from __future__ import annotations

import ctypes
from ctypes import wintypes
import math
import os
import time

from .windows_text_input import _INPUT, _KEYBDINPUT, _MOUSEINPUT, INPUT_KEYBOARD, KEYEVENTF_KEYUP

INPUT_MOUSE=0
KEYEVENTF_EXTENDEDKEY=0x0001
MOUSEEVENTF_LEFTDOWN=0x0002
MOUSEEVENTF_LEFTUP=0x0004
MOUSEEVENTF_RIGHTDOWN=0x0008
MOUSEEVENTF_RIGHTUP=0x0010
MOUSEEVENTF_WHEEL=0x0800
_EXTENDED={0x21,0x22,0x23,0x24,0x25,0x26,0x27,0x28,0x2d,0x2e,0x2c,0x5b,0x5c,0x5d,0x6f,0x90,0xa3,0xa5}
_MOD_GROUPS={0x10:{0x10,0xa0,0xa1},0x11:{0x11,0xa2,0xa3},0x12:{0x12,0xa4,0xa5}}


class InputNotAdmitted(RuntimeError):
    """The native event did not reach the input queue."""


class InputState:
    """Actual Windows input queue admission and held-control observation."""
    def __init__(self, pg):
        if os.name!="nt":raise RuntimeError("Bound pointer/key input requires Windows")
        self.pg=pg
        # PyAutoGUI 0.9.54 validates names through its selected platform
        # mapping. Unlike its keyDown/keyUp, do not synthesize hidden
        # modifier releases: the explicit plan owns every injected control.
        self.mapping=pg.platformModule.keyboardMapping
        user32=ctypes.WinDLL("user32",use_last_error=True)
        self.async_state=user32.GetAsyncKeyState
        self.async_state.argtypes=[ctypes.c_int];self.async_state.restype=ctypes.c_short
        self.send=user32.SendInput
        self.send.argtypes=[wintypes.UINT,ctypes.POINTER(_INPUT),ctypes.c_int]
        self.send.restype=wintypes.UINT
        self.set_cursor=user32.SetCursorPos
        self.set_cursor.argtypes=[ctypes.c_int,ctypes.c_int];self.set_cursor.restype=wintypes.BOOL
        self.get_cursor=user32.GetCursorPos
        self.get_cursor.argtypes=[ctypes.POINTER(wintypes.POINT)];self.get_cursor.restype=wintypes.BOOL
        metrics=user32.GetSystemMetrics
        metrics.argtypes=[ctypes.c_int];metrics.restype=ctypes.c_int
        self.swapped=bool(metrics(23)) # preserve Windows logical primary/secondary button selection

    def _held(self,vk):return bool(self.async_state(vk)&0x8000)

    def plan_keys(self,keys):
        result=[]
        for key in keys:
            mapped=self.mapping.get(key)
            if not isinstance(mapped,int) or mapped<0:raise ValueError("Windows physical key mapping unavailable")
            mods,vk=divmod(mapped,0x100)
            if not vk or mods&~7:raise ValueError("Unsupported Windows keyboard layout mapping")
            for flag,modifier in ((4,0x12),(2,0x11),(1,0x10)):
                if mods&flag and not any(existing in _MOD_GROUPS[modifier] for existing in result):
                    result.append(modifier)
            if vk in result:raise ValueError("Repeated Windows physical key")
            result.append(vk)
        return result

    def key_held(self,vk):return self._held(vk)

    def foreign_modifier_held(self,owned):
        # A separately held owner Ctrl/Shift/Alt/Windows key would change
        # the requested chord even when its own target key is not held.
        for generic,group in _MOD_GROUPS.items():
            if not any(key in group for key in owned) and self._held(generic):return True
        return any(key not in owned and self._held(key) for key in (0x5b,0x5c))

    def _physical_button(self,button):
        return {"left":"right","right":"left"}[button] if self.swapped else button

    def button_held(self,button):return self._held({"left":0x01,"right":0x02}[self._physical_button(button)])

    def _new_effect(self):
        try:self.pg.failSafeCheck()
        except Exception as exc:raise InputNotAdmitted("Windows pointer failsafe prevented admission") from exc

    def _submit(self,event):
        events=(_INPUT*1)(event)
        count=int(self.send(1,events,ctypes.sizeof(_INPUT)))
        if count!=1:raise InputNotAdmitted("Windows did not admit the input event")

    def _key(self,vk,release):
        event=_INPUT();event.type=INPUT_KEYBOARD
        event.u.ki=_KEYBDINPUT(vk,0,(KEYEVENTF_EXTENDEDKEY if vk in _EXTENDED else 0)|(KEYEVENTF_KEYUP if release else 0),0,0)
        self._submit(event)

    def _button(self,button,release):
        flag={("left",False):MOUSEEVENTF_LEFTDOWN,("left",True):MOUSEEVENTF_LEFTUP,
              ("right",False):MOUSEEVENTF_RIGHTDOWN,("right",True):MOUSEEVENTF_RIGHTUP}[self._physical_button(button),release]
        event=_INPUT();event.type=INPUT_MOUSE;event.u.mi=_MOUSEINPUT(0,0,0,flag,0,0)
        self._submit(event)

    def _confirm_release(self,held):
        # A short read-only settling window, not a second release of a key
        # the physical owner might now be holding.
        until=time.monotonic()+.1
        while held() and time.monotonic()<until:time.sleep(.005)
        if held():raise RuntimeError("Windows owned input release not confirmed; inspect before retrying")

    def press_key(self,vk):
        self._new_effect();self._key(vk,False)

    def release_key(self,vk):
        # An authorized down owns precisely one balancing up; cleanup is
        # allowed after withdrawal, and does not perform other OS actions.
        self._key(vk,True);self._confirm_release(lambda:self.key_held(vk))

    def press_button(self,button):
        self._new_effect();self._button(button,False)

    def release_button(self,button):
        self._button(button,True);self._confirm_release(lambda:self.button_held(button))

    def position(self):
        from .windows_cursor_frame import sample
        observed=sample()
        if observed is None:raise RuntimeError("Actual visible Windows pointer unavailable")
        return observed[:2]

    def move(self,x,y):
        self._new_effect()
        if not self.set_cursor(x,y):raise InputNotAdmitted("Windows cursor move not admitted")
        point=wintypes.POINT()
        if not self.get_cursor(ctypes.byref(point)) or (point.x,point.y)!=(x,y):
            raise RuntimeError("Windows cursor destination not established; inspect before retrying")

    def scroll(self,amount):
        self._new_effect()
        event=_INPUT();event.type=INPUT_MOUSE;event.u.mi=_MOUSEINPUT(0,0,(amount*120)&0xffffffff,MOUSEEVENTF_WHEEL,0,0)
        self._submit(event)


def dispatch_bound(pg, action, *, x=0,y=0,to_x=0,to_y=0,seconds=.4,amount=0,
                   positioned_scroll=False,keys=(),authorized,state=None,pause=time.sleep,clock=time.monotonic,expected_position=None):
    """Use the admitted exact display/owner lane. Caller validates geometry.

    The state adapter is injected only in inert host fixtures. No input event
    is retried and no target completion is claimed from a dispatch receipt.
    """
    state=InputState(pg) if state is None else state

    def check():authorized()

    def require_position(position):
        if position is not None and state.position()!=position:
            raise RuntimeError("Original Windows pointer moved before dispatch")

    def move(px,py,origin=None):
        check();require_position(origin);state.move(px,py)

    def drag_path():
        if seconds<=0:move(to_x,to_y);return
        steps=max(1,math.ceil(seconds/.025));started=clock()
        for i in range(1,steps+1):
            pause(max(0.0,started+seconds*i/steps-clock()))
            move(round(x+(to_x-x)*i/steps),round(y+(to_y-y)*i/steps))

    def with_button(button,body,position=None):
        if state.button_held(button):raise RuntimeError("Windows mouse button already held by owner")
        check();require_position(position);owned=True
        try:
            try:state.press_button(button)
            except InputNotAdmitted:owned=False;raise
            check();body()
        finally:
            if owned:state.release_button(button)

    if expected_position is not None and action not in ("move","click"):
        raise ValueError("Precision pointer action unavailable")
    if action in ("press","hotkey"):
        plan=state.plan_keys(keys)
        if state.foreign_modifier_held(()) or any(state.key_held(key) for key in plan):
            raise RuntimeError("Windows keyboard control already held by owner")
        owned=[];failure=None
        try:
            for key in plan:
                if state.foreign_modifier_held(owned) or state.key_held(key):
                    raise RuntimeError("Windows owner started holding a key")
                check();owned.append(key)
                try:state.press_key(key)
                except InputNotAdmitted:owned.pop();raise
                pause(.008)
            check()
        finally:
            for key in reversed(owned):
                try:state.release_key(key)
                except Exception as exc:
                    # Balance every remaining owned key even if one release
                    # failed. Never call down again.
                    if failure is None:failure=exc
            if failure is not None:raise failure
    elif action=="move":move(x,y,expected_position)
    elif action=="scroll":
        if positioned_scroll:move(x,y)
        check();state.scroll(amount)
    elif action in ("click","right_click","double_click","drag"):
        button="right" if action=="right_click" else "left"
        if state.button_held(button):raise RuntimeError("Windows mouse button already held by owner")
        if expected_position is None:move(x,y)
        elif (x,y)!=expected_position:raise ValueError("Precision click cannot reposition the observed cursor")
        if action=="drag":with_button(button,drag_path)
        else:
            # The owner tapped the already observed pointer; never move it
            # back to an old coordinate immediately before pressing.
            with_button(button,lambda:pause(.01),expected_position)
            if action=="double_click":
                pause(.055);with_button(button,lambda:pause(.01))
    else:raise ValueError("Unsupported frame-bound physical sequence")
    check()
    return {"ok":True,"target_state_verified":False}
