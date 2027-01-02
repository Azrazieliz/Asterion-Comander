"""Actual paired task-ticket and fixed operation logic, with inert Windows hooks."""
import dataclasses
import unittest
from unittest.mock import patch

from fastapi import HTTPException
from pydantic import ValidationError

from asterion_remote import windows_desktop_windows as tasks, windows_reverse_rpc


class DesktopFixture(tasks.WindowsDesktop):
    def __init__(self):
        self.rows={i:tasks.Window(i,100+i,200+i,300+i,"Window","Actual task "+str(i),"app.exe",False)
                   for i in range(1,28)}
        self.fg=1
        self.effects=[]
        self.refuse=False
        self.close_applies=False

    def list(self):return tuple(self.rows.values()),self.fg
    def read(self,hwnd):return self.rows.get(hwnd)
    def foreground_is(self,row):return self.fg==row.hwnd and self.rows.get(row.hwnd)==row
    def closed(self,row):return row.hwnd not in self.rows
    def restore(self,hwnd,mode):
        assert mode==9
        self.effects.append(("restore",hwnd))
        self.rows[hwnd]=dataclasses.replace(self.rows[hwnd],minimized=False)
        return True
    def activate(self,hwnd):
        self.effects.append(("focus",hwnd))
        if not self.refuse:self.fg=hwnd
        return not self.refuse
    def post(self,hwnd,message,wp,lp):
        assert (message,wp,lp)==(0x0010,0,0)
        self.effects.append(("WM_CLOSE",hwnd))
        if self.close_applies:self.rows.pop(hwnd)
        return not self.refuse


class DesktopTasksTest(unittest.TestCase):
    def test_exact_paired_switch_and_normal_close(self):
        desk=DesktopFixture();bearer="Bearer "+"a"*48;phone={"token":"p"*48}
        with patch.object(tasks.phone_bridge,"load",lambda:dict(phone)),patch.object(tasks,"_pages",{}),patch.object(tasks,"_selections",{}),patch.object(tasks.time,"sleep",lambda delay:None):
            listing=tasks.observe(tasks.WindowPage(),bearer,engine=desk)
            assert len(listing["windows"])==24 and listing["next_after"]
            second=tasks.observe(tasks.WindowPage(after=listing["next_after"]),bearer,engine=desk)
            assert len(second["windows"])==3 and second["next_after"] is None
            first=listing["windows"][0];other=listing["windows"][1]
            assert first["foreground"] is True and "hwnd" not in other and "pid" not in other
            with self.assertRaises(HTTPException):tasks.observe(tasks.WindowPage(after=listing["next_after"]),"Bearer "+"b"*48,engine=desk)
            action=tasks.WindowAction(ticket=other["ticket"],action="focus")
            with self.assertRaises(HTTPException):tasks.action(action,"Bearer "+"b"*48,engine=desk)
            phone["token"]="q"*48
            with self.assertRaises(HTTPException):tasks.action(action,bearer,engine=desk)
            phone["token"]="p"*48
            assert desk.effects==[]
            receipt=tasks.action(action,bearer,engine=desk)
            assert receipt["submitted"] and receipt["effect_verified"] and desk.effects==[("focus",2)]
            with self.assertRaises(HTTPException):tasks.action(action,bearer,engine=desk)
            # Original label changed while the owner reviewed it: no effect.
            stale=listing["windows"][2];desk.rows[3]=dataclasses.replace(desk.rows[3],title="Another document")
            with self.assertRaises(HTTPException):tasks.action(tasks.WindowAction(ticket=stale["ticket"],action="request_close"),bearer,engine=desk)
            assert desk.effects==[("focus",2)]
            # A normal close can require an application-owned unsaved prompt.
            fresh=tasks.observe(tasks.WindowPage(),bearer,engine=desk)["windows"][2]
            receipt=tasks.action(tasks.WindowAction(ticket=fresh["ticket"],action="request_close"),bearer,engine=desk)
            assert receipt["submitted"] and not receipt["effect_verified"] and receipt["observation"]=="awaiting_application"
            assert 3 in desk.rows and desk.effects[-1]==("WM_CLOSE",3)
            desk.close_applies=True
            fresh=tasks.observe(tasks.WindowPage(),bearer,engine=desk)["windows"][2]
            receipt=tasks.action(tasks.WindowAction(ticket=fresh["ticket"],action="request_close"),bearer,engine=desk)
            assert receipt["submitted"] and receipt["effect_verified"] and 3 not in desk.rows
            # A fresh physical observation can show an already-focused window;
            # that is not represented as a new effect submission.
            current=tasks.observe(tasks.WindowPage(),bearer,engine=desk)["windows"][1]
            receipt=tasks.action(tasks.WindowAction(ticket=current["ticket"],action="focus"),bearer,engine=desk)
            assert not receipt["submitted"] and receipt["effect_verified"] and receipt["observation"]=="already_foreground"

    def test_exact_target_and_revocation_before_effect(self):
        desk=DesktopFixture();bearer="Bearer "+"a"*48;phone={"token":"p"*48}
        with patch.object(tasks.phone_bridge,"load",lambda:dict(phone)),patch.object(tasks,"_pages",{}),patch.object(tasks,"_selections",{}):
            observed=tasks.observe(tasks.WindowPage(),bearer,engine=desk)["windows"][1]
            def denied():raise HTTPException(401,"revoked")
            with self.assertRaises(HTTPException):
                tasks.action(tasks.WindowAction(ticket=observed["ticket"],action="request_close"),bearer,engine=desk,authority=denied)
            assert desk.effects==[]
            # PID/thread/creation collision test: same visible name and HWND,
            # different original process identity cannot inherit the ticket.
            observed=tasks.observe(tasks.WindowPage(),bearer,engine=desk)["windows"][1]
            desk.rows[2]=dataclasses.replace(desk.rows[2],started=999)
            with self.assertRaises(HTTPException):
                tasks.action(tasks.WindowAction(ticket=observed["ticket"],action="focus"),bearer,engine=desk)
            assert desk.effects==[]
            with self.assertRaises(ValidationError):tasks.WindowAction(ticket="a"*32,action="terminate")
            with self.assertRaises(ValidationError):tasks.WindowAction(ticket="a"*32,action="focus",pid=1)
            assert windows_reverse_rpc.allowed("POST","/api/v1/phone/windows-tasks/action")
            assert not windows_reverse_rpc.allowed("POST","/api/v1/phone/windows-tasks/terminate")


if __name__=="__main__":unittest.main()
