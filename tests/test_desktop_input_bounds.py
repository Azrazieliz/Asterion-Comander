"""The actual desktop input entry point must not cross monitor bounds.
No physical pointer operations: native modules are replaced by test recorders.
"""
import sys
import types
import pytest
from fastapi import HTTPException
from asterion_remote.app import DesktopInput, desktop_input

@pytest.fixture
def devices(monkeypatch):
    calls=[]
    displays=[{"left":-100,"top":0,"width":200,"height":150},
              {"left":0,"top":0,"width":100,"height":100},
              {"left":-100,"top":50,"width":100,"height":100}]
    class Capture:
        monitors=displays
        def __enter__(self):return self
        def __exit__(self,*args):pass
    pg=types.SimpleNamespace(**{name:(lambda *args, n=name, **kw:calls.append((n,args,kw)))
        for name in ("click","doubleClick","moveTo","dragTo","mouseDown","mouseUp","scroll","press","hotkey")})
    pg.isValidKey=lambda name:name in {"ctrl","s","enter"}
    monkeypatch.setitem(sys.modules,"pyautogui",pg)
    monkeypatch.setitem(sys.modules,"mss",types.SimpleNamespace(mss=Capture))
    return calls

@pytest.mark.parametrize("data",[
    dict(action="click",monitor=1,x=100,y=0),
    dict(action="click",monitor=1,x=0,y=100),
    dict(action="click",monitor=1,x=-1,y=5),
    dict(action="drag",monitor=2,x=3,y=4,to_x=100,to_y=10),
    dict(action="drag",monitor=0,x=105,y=4,to_x=20,to_y=20),
    dict(action="click",monitor=0,x=20,y=20),
    dict(action="click",monitor=9,x=0,y=0),
])
def test_invalid_coordinate_never_dispatches(devices,data):
    with pytest.raises(HTTPException) as result:desktop_input(DesktopInput(**data))
    assert result.value.status_code==422
    assert not devices

def test_negative_absolute_monitor_offset_is_valid(devices):
    assert desktop_input(DesktopInput(action="click",monitor=2,x=99,y=0))["ok"]
    assert devices==[("click",(-1,50),{})]

def test_virtual_monitor_reaches_actual_display(devices):
    assert desktop_input(DesktopInput(action="click",monitor=0,x=0,y=50))["ok"]
    assert devices==[("click",(-100,50),{})]

def test_drag_endpoints_checked_before_first_action(devices):
    assert desktop_input(DesktopInput(action="drag",monitor=1,x=1,y=2,to_x=98,to_y=99))["ok"]
    assert [row[0] for row in devices]==["moveTo","dragTo"]


def test_windows_keys_reject_unknown_names_and_extra_press_keys(devices):
    for action,keys in (("press",["not_a_key"]),("press",["s","enter"]),
                        ("hotkey",["ctrl","CTRL"])):
        with pytest.raises(HTTPException) as err:desktop_input(DesktopInput(action=action,keys=keys))
        assert err.value.status_code==422
    assert devices==[]
    assert desktop_input(DesktopInput(action="hotkey",keys=["Ctrl","S"]))["ok"]
    assert devices==[("hotkey",("ctrl","s"),{})]


def test_busy_lane_never_orders_a_second_input_and_freshness_is_rechecked_inside_it(devices):
    from asterion_remote import app as desktop
    with desktop._DESKTOP_INPUT_LOCK:
        with pytest.raises(HTTPException) as err:desktop_input(DesktopInput(action="click",x=5,y=6))
        assert err.value.status_code==429
    enters=[]
    def video_preflight():
        enters.append(True)
        assert desktop._DESKTOP_INPUT_LOCK.locked()
        if len(enters)==2:raise HTTPException(409,"frame expired during monitor observation")
    with pytest.raises(HTTPException) as err:
        desktop._serialized_desktop_input(DesktopInput(action="click",x=5,y=6),video_preflight)
    assert err.value.status_code==409 and len(enters)==2
    assert devices==[] and not desktop._DESKTOP_INPUT_LOCK.locked()
