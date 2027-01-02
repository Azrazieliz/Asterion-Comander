"""Write-only owner-reviewed clipboard protocol, actual staging + inert OS."""
import base64
import hashlib
import json
from pathlib import Path
import struct
import shutil
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from fastapi import FastAPI,HTTPException
from fastapi.testclient import TestClient
from asterion_remote import live_stream,windows_clipboard_write as clipboard,windows_text_input
from asterion_remote.desktop_text_stream import DesktopTextUpload

FOCUS=(1,2,3,4)
KEY="w"*48
PHONE={"token":"p"*48,"base_url":"http://192.168.3.8:8973"}
BINDING={"index":1,"left":0,"top":0,"width":32,"height":24}
ROOT=Path(__file__).resolve().parents[1]
JAVA=ROOT/"android/app/src/main/java/com/asterion/control/WindowsRemoteActivity.java"

class InertWrite:
    def __init__(self,*,before_replace=None,busy=False):
        self.events=[];self.data=None;self.before_replace=before_replace;self.busy=busy
    def stage(self,source,size,check):
        self.events.append("stage");check()
        self.data=source.read()
        if len(self.data)!=size:raise AssertionError("different inert allocation extent")
    def open(self):
        self.events.append("open")
        if self.busy:raise RuntimeError("busy")
    def replace(self):
        self.events.append("replace")
        if self.before_replace:self.before_replace()
    def close(self):self.events.append("close")


class ExactClipboardTests(unittest.TestCase):
    def test_exact_unicode_large_text_without_read_or_auto_paste(self):
        original="! § é 日本語 😀\r\nline\n"*13000
        chunks=(original[i:i+127] for i in range(0,len(original),127))
        backend=InertWrite()
        proof=clipboard.copy_text_chunks(chunks,expected_focus=FOCUS,observe_focus=lambda:FOCUS,backend=backend)
        self.assertEqual(backend.data,original.encode("utf-16-le")+b"\0\0")
        self.assertEqual(backend.events,["stage","open","replace","close"])
        self.assertEqual(proof["requested_characters"],len(original))
        self.assertGreater(len(original),131072)
        self.assertEqual(proof["clipboard_utf16_units"],len(original.encode("utf-16-le"))//2)
        self.assertTrue(proof["clipboard_write_admitted"])
        self.assertFalse(proof["clipboard_readback_verified"])
        self.assertFalse(proof["target_state_verified"])

    def test_invalid_nul_focus_busy_and_withdrawal_never_mutate(self):
        for text in ("abc\0rest","\ud800"):
            backend=InertWrite()
            with self.assertRaises((ValueError,UnicodeError)):
                clipboard.copy_text_chunks([text],expected_focus=FOCUS,observe_focus=lambda:FOCUS,backend=backend)
            self.assertEqual(backend.events,[])
        backend=InertWrite()
        with self.assertRaises(RuntimeError):
            clipboard.copy_text_chunks(["literal"],expected_focus=FOCUS,observe_focus=lambda:None,backend=backend)
        self.assertEqual(backend.events,[])
        backend=InertWrite(busy=True)
        with self.assertRaises(RuntimeError):
            clipboard.copy_text_chunks(["literal"],expected_focus=FOCUS,observe_focus=lambda:FOCUS,backend=backend)
        self.assertEqual(backend.events,["stage","open","close"])
        backend=InertWrite()
        def withdrawn():raise HTTPException(409,"withdrawn before effect")
        with self.assertRaises(HTTPException):
            clipboard.copy_text_chunks(["literal"],expected_focus=FOCUS,observe_focus=lambda:FOCUS,
                                       before_effect=withdrawn,backend=backend)
        self.assertEqual(backend.events,["stage","open","close"])

    def test_after_admission_revocation_returns_no_success_and_never_repeats(self):
        authorized=True
        def withdraw():
            nonlocal authorized
            authorized=False
        def check():
            if not authorized:raise HTTPException(409,"withdrawn")
        backend=InertWrite(before_replace=withdraw)
        with self.assertRaises(HTTPException):
            clipboard.copy_text_chunks(["literal"],expected_focus=FOCUS,observe_focus=lambda:FOCUS,
                                       continue_authorized=check,backend=backend)
        self.assertEqual(backend.events,["stage","open","replace","close"])


class BoundClipboardStreamTests(unittest.TestCase):
    def setUp(self):
        self.phone=dict(PHONE);self.clipboard=[];self.typed=[]
        def pairing():return dict(self.phone)
        def same(expected):
            if self.phone!=expected:raise HTTPException(409,"Original phone pairing changed")
            return dict(self.phone)
        for patcher in (patch.object(live_stream,"configured_token",return_value=KEY),
                        patch.object(live_stream,"is_authorized",return_value=False),
                        patch.object(live_stream,"load_phone_pairing",side_effect=pairing),
                        patch.object(live_stream,"require_current_pairing",side_effect=same),
                        patch.object(windows_text_input,"capture_focus",return_value=FOCUS)):
            patcher.start();self.addCleanup(patcher.stop)
        self.app=FastAPI()
        def write(upload,preflight,continuation):
            backend=InertWrite()
            self.clipboard.append(backend)
            result=clipboard.copy_text_chunks(upload.chunks(),expected_focus=upload.focus,observe_focus=lambda:FOCUS,
                continue_authorized=continuation,before_effect=preflight,backend=backend)
            return {"ok":True,**result,**upload.receipt()}
        def typed(upload,preflight,continuation):
            preflight();continuation()
            self.typed.append("".join(upload.chunks()))
            return {"ok":True,**upload.receipt()}
        live_stream.install_stream(self.app,lambda _ : b"\xff\xd8mock\xff\xd9",lambda _ : self.fail("unexpected ordinary input"),
            lambda:{"items":[BINDING]},desktop_text_upload=typed,desktop_clipboard_upload=write)

    def start(self,ws):
        ws.send_json({"token":KEY,"monitor":1,"fps":5,"monitor_binding":BINDING})
        ready=ws.receive_json()
        self.assertTrue(ready["clipboard_write_v1"])
        return struct.unpack(">Q",ws.receive_bytes()[:8])[0]

    def packet(self,ws,ident,frame,action,**fields):
        ws.send_json({"type":"input","id":ident,"frame_id":frame,"payload":{"action":action,"monitor":1,**fields}})

    def ack(self,ws):
        for _ in range(25):
            event=ws.receive()
            if "text" in event:
                value=json.loads(event["text"])
                if value.get("type")=="input_ack":return value
        self.fail("No actual paired stream receipt")

    def stage(self,ws,ident,seq,raw,scope=None):
        metadata={} if scope is None else {"purpose":"clipboard","scope_pin":scope}
        self.packet(ws,ident,seq,"text_stage",bytes=len(raw),sha256=hashlib.sha256(raw).hexdigest(),**metadata)
        self.packet(ws,ident,seq,"text_part",sequence=0,data=base64.b64encode(raw).decode(),**metadata)

    def test_exact_bound_scope_clipboard_and_normal_typing_remain_separate(self):
        value="! § é 😀\n";raw=value.encode()
        with TestClient(self.app) as client:
            with client.websocket_connect("/api/v1/stream/desktop") as ws:
                seq=self.start(ws);ident="a"*32;scope=clipboard.scope_pin(ident,PHONE["token"],KEY)
                self.stage(ws,ident,seq,raw,scope)
                self.packet(ws,ident,seq,"text_apply",purpose="clipboard",scope_pin=scope)
                ack=self.ack(ws)
                self.assertTrue(ack["ok"] and ack["clipboard_write_admitted"])
                self.assertFalse(ack["clipboard_readback_verified"])
                self.assertEqual(ack["text_sha256"],hashlib.sha256(raw).hexdigest())
                self.assertEqual(ack["clipboard_utf16_units"],len(value.encode("utf-16-le"))//2)
                self.assertEqual(self.clipboard[0].data,value.encode("utf-16-le")+b"\0\0")
                self.assertEqual(self.typed,[])
                # A new frame after the exact admission, not replay of the
                # same staged operation, can authorize ordinary typing.
                seq=struct.unpack(">Q",ws.receive_bytes()[:8])[0]
                self.stage(ws,"b"*32,seq,raw)
                self.packet(ws,"b"*32,seq,"text_apply")
                typed=self.ack(ws)
                self.assertTrue(typed["ok"])
                self.assertNotIn("clipboard_write_admitted",typed)
                self.assertEqual(self.typed,[value])
                self.assertEqual(len(self.clipboard),1)

    def test_wrong_scope_and_cross_purpose_are_rejected_before_window_effect(self):
        raw=b"fixture";ident="c"*32;scope=clipboard.scope_pin(ident,PHONE["token"],KEY)
        with TestClient(self.app) as client:
            with client.websocket_connect("/api/v1/stream/desktop") as ws:
                seq=self.start(ws)
                self.packet(ws,ident,seq,"text_stage",purpose="clipboard",scope_pin="0"*64,
                            bytes=len(raw),sha256=hashlib.sha256(raw).hexdigest())
                self.assertFalse(self.ack(ws)["ok"])
            with client.websocket_connect("/api/v1/stream/desktop") as ws:
                seq=self.start(ws);self.stage(ws,ident,seq,raw,scope)
                self.packet(ws,ident,seq,"text_apply") # typing cannot consume clipboard stage
                self.assertFalse(self.ack(ws)["ok"])
        self.assertEqual(self.clipboard,[])
        self.assertEqual(self.typed,[])

    def test_pairing_replacement_after_stage_never_reaches_clipboard_replace(self):
        raw=b"fixture";ident="d"*32;scope=clipboard.scope_pin(ident,PHONE["token"],KEY)
        with TestClient(self.app) as client:
            with client.websocket_connect("/api/v1/stream/desktop") as ws:
                seq=self.start(ws);self.stage(ws,ident,seq,raw,scope)
                # Wait until a subsequent frame, allowing the staged parts
                # to be consumed; then withdraw the actual original pairing.
                import time
                time.sleep(.1)
                self.phone={**PHONE,"token":"q"*48}
                self.packet(ws,ident,seq,"text_apply",purpose="clipboard",scope_pin=scope)
                self.assertFalse(self.ack(ws)["ok"])
        self.assertTrue(all("replace" not in backend.events for backend in self.clipboard))

    def test_actual_phone_worker_scope_hash_agree(self):
        if not shutil.which("javac") or not shutil.which("java"):self.skipTest("JVM toolchain unavailable")
        source=JAVA.read_text()
        scope=source[source.index("    private String clipboardScope("):source.index("    void dispatchTextStream(DesktopTextDraft draft,long frame,long received,boolean clipboard)")]
        protocol=(JAVA.parent/"NexusLibraryProtocol.java").read_text()
        hashing=protocol[protocol.index("    static String hash(byte[]"):protocol.index("    static final class Grant")]
        ident="a"*32;expected=clipboard.scope_pin(ident,PHONE["token"],KEY)
        with tempfile.TemporaryDirectory() as temp:
            path=Path(temp)/"ScopeCheck.java"
            path.write_text('import java.nio.charset.StandardCharsets;import java.security.MessageDigest; class NexusLibraryProtocol{'+hashing+'}\nclass ScopeCheck{String phone="p".repeat(48),windows="w".repeat(48);'+scope+'public static void main(String[] args)throws Exception{if(!new ScopeCheck().clipboardScope("'+ident+'").equals("'+expected+'"))throw new AssertionError();}}')
            subprocess.run(["javac","-d",temp,str(path)],check=True,timeout=30)
            subprocess.run(["java","-cp",temp,"ScopeCheck"],check=True,timeout=20)

    def test_production_no_clipboard_read_and_owner_confirmation(self):
        source=JAVA.read_text()
        review=source[source.index("private void reviewClipboardWrite()"):source.index("private void sendQuickText()")]
        self.assertIn("setPositiveButton(\"Copy on PC\"",review)
        self.assertIn("current!=original",review)
        self.assertIn("draftRevision!=revision",review)
        self.assertIn("original.dispatchTextStream(draft,displayed.id,displayed.received,true)",review)
        self.assertIn("!clipboard&&submitted!=null&&submitted.consume",source)
        self.assertIn("clipboard_readback_verified",source)
        worker=(ROOT/"asterion_remote/windows_clipboard_write.py").read_text()
        self.assertNotIn("GetClipboardData",worker)
        self.assertNotIn("GetClipboardSequenceNumber",worker)
        self.assertNotIn("SendInput",worker)


if __name__=="__main__":unittest.main()
