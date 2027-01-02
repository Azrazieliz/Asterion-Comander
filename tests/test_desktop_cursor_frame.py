"""Actual cursor marker, bound stream and input admission with inert fakes."""
import io
import json
import struct
import unittest
import pathlib
import shutil
import subprocess
import tempfile
from unittest.mock import patch
from PIL import Image
from fastapi import FastAPI
from fastapi.testclient import TestClient

from asterion_remote import windows_cursor_frame as cursor,live_stream,windows_pointer_keys as keys

KEY="synthetic-windows-bearer-"+"x"*40
BINDING={"index":1,"left":-120,"top":0,"width":32,"height":24}

def jpeg():
    image=io.BytesIO()
    Image.new("RGB",(32,24),(12,34,56)).save(image,format="JPEG")
    return image.getvalue()

def receipt(ws):
    while True:
        event=ws.receive()
        if "text" in event:
            row=json.loads(event["text"])
            if row.get("type")=="input_ack":return row

class FakeInput:
    def __init__(self,pos):self.pos=pos;self.effects=[]
    def position(self):return self.pos
    def move(self,x,y):self.effects.append(("move",x,y));self.pos=(x,y)
    def button_held(self,button):return False
    def press_button(self,button):self.effects.append(("down",button))
    def release_button(self,button):self.effects.append(("up",button))

class CursorProtocol(unittest.TestCase):
    def test_actual_jpeg_marker_preserves_pixels_and_old_envelope(self):
        image=jpeg()
        marked=cursor.attach(image,(7,19))
        self.assertEqual(len(marked)-len(image),cursor.MARKER_BYTES)
        self.assertEqual(marked[:4],image[:4]) # original JFIF marker remains first
        self.assertEqual(marked[-2:],b"\xff\xd9")
        self.assertEqual(Image.open(io.BytesIO(image)).tobytes(),Image.open(io.BytesIO(marked)).tobytes())
        self.assertEqual(cursor.position(marked,32,24),(7,19))
        self.assertIsNone(cursor.position(cursor.attach(image,None),32,24))
        self.assertEqual(cursor.position(cursor.attach(image,(0,0)),32,24),(0,0))
        with self.assertRaises(ValueError):cursor.position(image,32,24)
        with self.assertRaises(ValueError):cursor.position(cursor.attach(image,(32,24)),32,24)
        self.assertEqual(cursor.stable((1,2,47),(1,2,47)),(1,2))
        self.assertIsNone(cursor.stable((1,2,47),(2,2,47)))
        self.assertIsNone(cursor.stable((1,2,47),(1,2,48)))
        with patch.object(cursor,"sample",return_value=(-113,19,47)):
            self.assertEqual(cursor.observe(BINDING),(7,19,47))
            self.assertIsNone(cursor.observe(BINDING,[{"left":0,"top":0,"width":32,"height":24}]))
        with patch.object(cursor,"sample",return_value=None):self.assertIsNone(cursor.observe(BINDING))

    def test_bound_stream_exact_observed_cursor_only(self):
        raw=cursor.attach(jpeg(),(7,19));sent=[]
        def execute(payload,preflight,continuation):
            preflight();continuation();sent.append(payload);return {"ok":True}
        app=FastAPI()
        live_stream.install_stream(app,lambda _:raw,lambda _:{"ok":False},lambda:{"items":[BINDING]},
          desktop_capture_bound=lambda _,binding:raw,desktop_input_bound=execute,desktop_cursor_frame=True)
        with patch.object(live_stream,"configured_token",return_value=KEY),patch.object(live_stream,"is_authorized",return_value=False):
            with TestClient(app) as client:
                for payload,accepted in [
                    ({"action":"move","monitor":1,"x":10,"y":12,"expected_cursor":{"x":7,"y":19}},True),
                    ({"action":"click","monitor":1,"x":7,"y":19,"expected_cursor":{"x":7,"y":19}},True),
                    ({"action":"move","monitor":1,"x":10,"y":12,"expected_cursor":{"x":7,"y":18}},False),
                    ({"action":"click","monitor":1,"x":10,"y":12,"expected_cursor":{"x":7,"y":19}},False),
                ]:
                    with client.websocket_connect("/api/v1/stream/desktop") as ws:
                        ws.send_json({"token":KEY,"monitor":1,"fps":5,"monitor_binding":BINDING})
                        self.assertTrue(ws.receive_json()["cursor_frame_v1"])
                        frame=ws.receive_bytes();seq=struct.unpack(">Q",frame[:8])[0]
                        self.assertEqual(cursor.position(frame[8:],32,24),(7,19))
                        old=len(sent)
                        ws.send_json({"type":"input","id":"one","frame_id":seq,"payload":payload})
                        self.assertEqual(receipt(ws)["ok"],accepted)
                        self.assertEqual(len(sent),old+int(accepted))
                        if accepted:self.assertEqual(sent[-1],dict(payload,expected_monitor=BINDING))

    @unittest.skipUnless(shutil.which("javac") and shutil.which("java"),"JVM required")
    def test_actual_phone_cursor_parser_and_precision_mapping(self):
        src=pathlib.Path(__file__).resolve().parents[1]/"android/app/src/main/java/com/asterion/control"
        with tempfile.TemporaryDirectory() as d:
            root=pathlib.Path(d)
            for name,position in (("visible",(7,19)),("unknown",None)):
                (root/(name+".bin")).write_bytes(struct.pack(">Q",42)+cursor.attach(jpeg(),position))
            (root/"CursorCheck.java").write_text("""
package com.asterion.control;
import java.nio.file.*;
public class CursorCheck {
  static void check(boolean yes){if(!yes)throw new AssertionError();}
  public static void main(String[] args)throws Exception{
    byte[] visible=Files.readAllBytes(Path.of(args[0])),unknown=Files.readAllBytes(Path.of(args[1]));
    DesktopCursorFrame.Position pos=DesktopCursorFrame.parse(visible,8,32,24);
    check(pos.x()==7&&pos.y()==19);
    check(DesktopCursorFrame.parse(unknown,8,32,24)==null);
    check(DesktopCursorFrame.target(pos,4,-3,.5,32,24).equals(new DesktopCursorFrame.Position(15,13)));
    check(DesktopCursorFrame.target(pos,999,-999,1,32,24).equals(new DesktopCursorFrame.Position(31,0)));
    check(DesktopCursorFrame.target(pos,Double.NaN,1,1,32,24)==null);
    check(DesktopPointerGesture.mode(DesktopPointerGesture.PRECISION)==DesktopPointerGesture.PRECISION);
    check(DesktopPointerGesture.finish(DesktopPointerGesture.PRECISION,new int[]{7,19},new int[]{7,19},0,0,1)==null);
    byte[] bad=visible.clone();int app0=((bad[12]&255)<<8)|(bad[13]&255);int marker=12+app0;
    bad[marker+4+7]=2;boolean rejected=false;
    try{DesktopCursorFrame.parse(bad,8,32,24);}catch(IllegalArgumentException expected){rejected=true;}
    check(rejected);
  }
}
""")
            subprocess.run(["javac","-d",d,str(src/"DesktopCursorFrame.java"),str(src/"DesktopPointerGesture.java"),str(root/"CursorCheck.java")],check=True)
            subprocess.run(["java","-cp",d,"com.asterion.control.CursorCheck",str(root/"visible.bin"),str(root/"unknown.bin")],check=True)

    def test_pointer_moved_before_native_dispatch_never_performs_effect(self):
        moved=FakeInput((3,4))
        with self.assertRaises(RuntimeError):keys.dispatch_bound(None,"move",x=5,y=6,expected_position=(1,2),
            authorized=lambda:None,state=moved,pause=lambda _:None)
        self.assertEqual(moved.effects,[])
        actual=FakeInput((1,2))
        self.assertTrue(keys.dispatch_bound(None,"move",x=5,y=6,expected_position=(1,2),authorized=lambda:None,
            state=actual,pause=lambda _:None)["ok"])
        self.assertEqual(actual.effects,[("move",5,6)])
        actual=FakeInput((1,2))
        keys.dispatch_bound(None,"click",x=1,y=2,expected_position=(1,2),authorized=lambda:None,state=actual,pause=lambda _:None)
        self.assertEqual(actual.effects,[("down","left"),("up","left")])
        actual=FakeInput((1,2))
        with self.assertRaises(ValueError):keys.dispatch_bound(None,"click",x=5,y=6,expected_position=(1,2),authorized=lambda:None,state=actual,pause=lambda _:None)
        self.assertEqual(actual.effects,[])
