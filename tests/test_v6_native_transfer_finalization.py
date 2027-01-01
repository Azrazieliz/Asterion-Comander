"""Large signed APK publication receipts must never be confused with bytes sent.

Pure, read-only protocol tests: no Android install, no transfer, no APK build.
"""
from __future__ import annotations

import threading
import unittest
from unittest.mock import patch
import httpx
from asterion_remote.native_transfer import finalize_verified_android_transfer


EXPECTED = "a" * 64
SIZE = 505_163_972
URI = "content://downloads/857"
LEGACY = {
    "ok": True,
    "sha256": EXPECTED,
    "size": SIZE,
    "name": "Asterion-Control-v0.9.38-release.apk",
    "location": "Downloads/Asterion Control/Asterion-Control-v0.9.38-release.apk",
    "uri": URI,
}


def response(body, code=200, uri="http://127.0.0.1:8765/"):
    return httpx.Response(
        code,
        json=body,
        request=httpx.Request("GET", uri),
    )


class FakeClient:
    def __init__(self, finish, states=()):
        self.finish = finish
        self.states = list(states)
        self.posts = 0
        self.gets = 0

    def post(self, uri, **kwargs):
        self.posts += 1
        if isinstance(self.finish, Exception):
            raise self.finish
        return response(self.finish, uri=uri)

    def get(self, uri, **kwargs):
        self.gets += 1
        if not self.states:
            raise AssertionError("Polling beyond simulated transfer receipts")
        status = self.states.pop(0)
        if isinstance(status, Exception):
            raise status
        return response(status, uri=uri)


class PublicationAcceptance(unittest.TestCase):
    def run_case(self, client, size=SIZE, digest=EXPECTED):
        phases = []
        with patch("asterion_remote.native_transfer.time.sleep", return_value=None):
            result = finalize_verified_android_transfer(
                client=client, base="http://127.0.0.1:8765", token="unit-test-only",
                transfer_id="stable-id-123",checksum=digest,size=size,
                publish_state=phases.append,cancel=threading.Event(),
                max_wait_seconds=20)
        return result,phases

    def test_legacy_completed_receipt_still_works(self):
        client=FakeClient(LEGACY)
        reply, phases=self.run_case(client)
        self.assertEqual(reply,LEGACY)
        self.assertEqual(client.posts,1)
        self.assertEqual(client.gets,0)
        self.assertFalse(phases)

    def test_new_android_returns_verifying_then_commits_once(self):
        client=FakeClient(
            {"phase":"verifying","id":"stable-id-123"},
            [
                {"phase":"verifying","sha256":EXPECTED,"size":SIZE},
                {"phase":"publishing","sha256":EXPECTED,"size":SIZE},
                {"phase":"completed","sha256":EXPECTED,"size":SIZE,
                 "result":LEGACY},
            ])
        reply,phases=self.run_case(client)
        self.assertEqual(reply["uri"],URI)
        self.assertEqual(phases,["verifying","publishing"])
        self.assertEqual(client.posts,1)
        self.assertEqual(client.gets,3)

    def test_lost_finish_ack_uses_read_only_probe(self):
        client=FakeClient(httpx.ReadTimeout("simulated lost finish reply"),[
            {"phase":"publishing","sha256":EXPECTED,"size":SIZE},
            {"phase":"completed","sha256":EXPECTED,"size":SIZE,
             "result":LEGACY},
        ])
        result,phases=self.run_case(client)
        self.assertTrue(result["ok"])
        self.assertEqual(phases,["outcome_unknown","publishing"])
        self.assertEqual(client.posts,1)

    def test_failed_android_publication_is_not_replayed(self):
        client=FakeClient({"phase":"verifying"},[
            {"phase":"failed","sha256":EXPECTED,"size":SIZE,
             "error_code":"downloads_commit_denied"},
        ])
        with patch("asterion_remote.native_transfer.time.sleep",return_value=None):
            with self.assertRaisesRegex(RuntimeError,"downloads_commit_denied"):
                self.run_case(client)
        self.assertEqual(client.posts,1)

    def test_abnormal_checksum_blocks_completion(self):
        client=FakeClient({**LEGACY,"sha256":"b"*64})
        with self.assertRaisesRegex(RuntimeError,"receipt_mismatch"):
            self.run_case(client)
        self.assertEqual(client.posts,1)

    def test_pre_release_readback_receipt_has_an_exact_boolean_contract(self):
        marked={**LEGACY,"verified_before_release":True}
        reply,_=self.run_case(FakeClient(marked))
        self.assertIs(reply["verified_before_release"],True)
        with self.assertRaisesRegex(RuntimeError,"pre_release_proof_receipt_invalid"):
            self.run_case(FakeClient({**LEGACY,"verified_before_release":"true"}))

    def test_mismatched_status_identity_refused(self):
        client=FakeClient({"phase":"verifying"},[
            {"phase":"completed","sha256":"b"*64,"size":SIZE,
             "result":LEGACY},
        ])
        with self.assertRaisesRegex(RuntimeError,"identity_changed"):
            self.run_case(client)
        self.assertEqual(client.posts,1)

    def test_invalid_media_store_uri_not_accepted(self):
        client=FakeClient({**LEGACY,"uri":"https://evil.example/file.apk"})
        with self.assertRaisesRegex(RuntimeError,"uri_not_verified"):
            self.run_case(client)

    def test_http_400_is_classified_without_sensitive_response(self):
        client=FakeClient({"error":"private error"},())
        # Wrap as a genuine HTTP 400 returned by the phone.
        client.finish={"error":"internal detail"}
        original=client.post
        def bad(uri,**kwargs):
            client.posts+=1
            return response({"error":"private"},400,uri)
        client.post=bad
        with self.assertRaisesRegex(RuntimeError,"android_finish_http_400"):
            self.run_case(client)
        self.assertEqual(client.posts,1)


if __name__=="__main__":
    unittest.main()


class ChunkRecoveryAcceptance(unittest.TestCase):
    def send(self,handler):
        from asterion_remote.native_transfer import _send_verified_chunk
        with httpx.Client(transport=httpx.MockTransport(handler)) as client, \
             patch("asterion_remote.native_transfer.time.sleep",return_value=None):
            return _send_verified_chunk(client,"http://127.0.0.1:8765",{},
                "stable-id-123",EXPECTED,4,0,b"abcd",threading.Event())

    def test_lost_put_and_failed_status_never_replay_committed_bytes(self):
        calls=[]
        def handler(req):
            calls.append(req.method)
            if len(calls)<3:raise httpx.ReadTimeout("simulated loss")
            return httpx.Response(200,json={"id":"stable-id-123","received":4,
                "sha256":EXPECTED,"size":4,"phase":"receiving"})
        self.assertEqual(self.send(handler),4)
        self.assertEqual(calls,["PUT","GET","GET"])

    def test_retry_only_uncommitted_suffix(self):
        calls=[]
        def handler(req):
            calls.append((req.method,req.headers.get("X-Transfer-Offset"),req.content))
            if len(calls)==1:raise httpx.ReadTimeout("lost ACK")
            if req.method=="GET":return httpx.Response(200,json={"received":2,
                "sha256":EXPECTED,"size":4,"phase":"receiving"})
            return httpx.Response(200,json={"received":4})
        self.assertEqual(self.send(handler),4)
        self.assertEqual(calls[-1],("PUT","2",b"cd"))

    def test_status_unavailable_never_reissues_write(self):
        calls=[]
        def handler(req):
            calls.append(req.method)
            raise httpx.ReadTimeout("no response")
        with self.assertRaisesRegex(RuntimeError,"status unavailable"):
            self.send(handler)
        self.assertEqual(calls.count("PUT"),1)
        self.assertEqual(calls.count("GET"),6)

    def test_wrong_transfer_identity_never_reissues_write(self):
        calls=[]
        def handler(req):
            calls.append(req.method)
            if req.method=="PUT":raise httpx.ReadTimeout("lost ACK")
            return httpx.Response(200,json={"received":0,"sha256":"b"*64,"size":4})
        with self.assertRaisesRegex(RuntimeError,"identity changed"):
            self.send(handler)
        self.assertEqual(calls,["PUT","GET"])

    def test_explicitly_uncertain_receiver_checkpoint_never_repeats_or_accepts_chunk(self):
        for offset in (0,4):
            with self.subTest(offset=offset):
                calls=[]
                def handler(req):
                    calls.append(req.method)
                    if req.method=="PUT":raise httpx.ReadTimeout("lost ACK")
                    return httpx.Response(200,json={"id":"stable-id-123","received":offset,
                        "sha256":EXPECTED,"size":4,"phase":"outcome_unknown"})
                with self.assertRaisesRegex(RuntimeError,"outcome uncertain: Android checkpoint"):
                    self.send(handler)
                self.assertEqual(calls,["PUT","GET"])

    def test_acknowledgment_with_another_identity_is_not_terminal_evidence(self):
        calls=[]
        def handler(req):
            calls.append(req.method)
            if req.method=="PUT":
                return httpx.Response(200,json={"id":"different-receipt","received":4,"total":4})
            return httpx.Response(200,json={"id":"stable-id-123","received":4,
                "sha256":EXPECTED,"size":4,"phase":"receiving"})
        self.assertEqual(self.send(handler),4)
        self.assertEqual(calls,["PUT","GET"])


def test_uncertain_worker_releases_queue_slot(tmp_path,monkeypatch):
    from asterion_remote import native_transfer as t
    monkeypatch.setattr(t,"_jobs",{"job":{"state":"outcome_unknown"}})
    monkeypatch.setattr(t,"_cancels",{"job":threading.Event()})
    monkeypatch.setattr(t,"_active_sources",{"job":("file","name")})
    monkeypatch.setattr(t,"_copy",lambda *a:None)
    t._run_copy("job",tmp_path/"file","name",{},threading.Event())
    assert t.transfer_status("job")["state"]=="outcome_unknown"
    assert not t.transfer_status("job")["worker_active"]
    import pytest
    from fastapi import HTTPException
    with pytest.raises(HTTPException) as unavailable:
        t.cancel_transfer("job")
    assert unavailable.value.status_code==503
    assert "job" not in t._cancels


def test_transfer_falls_back_to_original_wss_on_read_only_probe():
    from asterion_remote.native_transfer import _TransferTransport
    import base64
    seen=[]
    def handler(req):
        if req.url.host=='192.168.8.8':
            seen.append(('LAN',req.method))
            raise httpx.ConnectError('LAN unavailable')
        body=__import__('json').loads(req.content)
        seen.append(('WSS',body['path']))
        if body['path']=='/transfer/chunk':
            assert base64.b64decode(body['payload']['data'])==b'abcd'
            assert body['payload']['offset']==0
            return httpx.Response(200,json={'kind':'json','value':{'received':4}})
        return httpx.Response(200,json={'kind':'json','value':{'ok':True}})
    with httpx.Client(transport=httpx.MockTransport(handler)) as client:
        route=_TransferTransport(client,'http://192.168.8.8:8973','token')
        route.get('http://192.168.8.8:8973/health').raise_for_status()
        assert route.route=='native-wss'
        reply=route.put('http://192.168.8.8:8973/transfer/chunk/valid-id-123',
                       content=b'abcd',headers={'X-Transfer-Offset':'0'})
        assert reply.json()['received']==4
    assert seen==[('LAN','GET'),('WSS','/health'),('WSS','/transfer/chunk')]


def test_transport_does_not_switch_after_ambiguous_write():
    from asterion_remote.native_transfer import _TransferTransport
    calls=[]
    def handler(req):
        calls.append((req.url.host,req.method))
        raise httpx.ReadTimeout('lost reply')
    with httpx.Client(transport=httpx.MockTransport(handler)) as client:
        route=_TransferTransport(client,'http://192.168.8.8:8973','token')
        import pytest
        with pytest.raises(httpx.ReadTimeout):
            route.post('http://192.168.8.8:8973/transfer/finish/valid-id-123',json={})
    assert calls==[('192.168.8.8','POST')]


def _assert_final_status_problem(route_name, response, error, *, unknown):
    """Only one in-memory status read for an already-verifying job."""
    import json
    import pytest
    from asterion_remote import native_transfer as t

    identity = "b" * 32
    base = "http://192.168.3.8:8973"
    calls = []

    def unavailable(request):
        calls.append(request.url.path)
        if route_name == "native-wss":
            body = json.loads(request.content)
            assert body["path"] == "/transfer/status" and body["payload"] == {"transfer_id": identity}
        return response

    with httpx.Client(transport=httpx.MockTransport(unavailable)) as http, patch.object(t.time, "sleep"):
        route = t._TransferTransport(http, base, "offline")
        route.route = route_name
        with pytest.raises(RuntimeError) as caught:
            t.finalize_verified_android_transfer(client=route, base=base, token="offline",
                transfer_id=identity, checksum=EXPECTED, size=SIZE, initial_phase="verifying",
                publish_state=lambda _: pytest.fail("No retry"), cancel=threading.Event())
        assert str(caught.value) == error
        assert isinstance(caught.value, t._AndroidReceiptUnverified) is unknown
        assert calls == ["/phone/rpc" if route_name == "native-wss" else "/transfer/status/" + identity]


def test_native_missing_status_after_finish_is_not_a_permission_or_publication_failure():
    missing = {"state": "phone_tool_error", "dispatched": True,
               "reason": "IllegalArgumentException: Unknown or expired transfer ID"}
    for route_name, detail, unknown in [
        ("native-wss", missing, True),
        ("native-wss", dict(missing, dispatched=False), False),
        ("native-wss", dict(missing, dispatched=1), False),
        ("native-wss", dict(missing, state="not_dispatched"), False),
        ("native-wss", dict(missing, reason="SecurityException: Remote tool denied"), False),
        ("native-wss", dict(missing, reason="Nested: " + missing["reason"]), False),
        ("private-wifi", missing, False),
    ]:
        _assert_final_status_problem(route_name, httpx.Response(424, json={"detail": detail}),
                                     "android_transfer_receipt_http_424", unknown=unknown)


def test_unreadable_final_status_is_unverified_on_both_routes():
    for route_name, prefix in [("private-wifi", b""), ("native-wss", b'{"kind":"json","value":')]:
        for partial in (b'{"phase":"comple', b'{"name":"\xc3'):
            _assert_final_status_problem(route_name, httpx.Response(200, content=prefix + partial),
                                         "android_transfer_status_invalid", unknown=True)


def test_resumed_completed_transfer_reads_receipt_without_finish_replay():
    client=FakeClient(AssertionError('Must not finish again'),[
        {'phase':'completed','sha256':EXPECTED,'size':SIZE,'result':LEGACY}])
    with patch('asterion_remote.native_transfer.time.sleep',return_value=None):
        reply=finalize_verified_android_transfer(client=client,base='http://127.0.0.1:8765',
            token='redacted',transfer_id='valid-id-123',checksum=EXPECTED,size=SIZE,
            publish_state=lambda phase:None,cancel=threading.Event(),initial_phase='completed')
    assert reply==LEGACY and client.posts==0 and client.gets==1


def test_interrupted_android_publication_is_not_replayed():
    import pytest
    client=FakeClient(AssertionError("Must not reinsert or finish"))
    with pytest.raises(RuntimeError,match="publication_outcome_unknown"):
        finalize_verified_android_transfer(client=client,base="http://127.0.0.1:8765",
            token="redacted",transfer_id="valid-id-123",checksum=EXPECTED,size=SIZE,
            publish_state=lambda phase:None,cancel=threading.Event(),initial_phase="outcome_unknown")
    assert client.posts==client.gets==0


def test_recovery_poll_stops_on_durable_unknown_publication():
    import pytest
    client=FakeClient({"phase":"verifying"},[{"phase":"outcome_unknown","size":SIZE,"sha256":EXPECTED}])
    with patch("asterion_remote.native_transfer.time.sleep",return_value=None):
        with pytest.raises(RuntimeError,match="publication_outcome_unknown"):
            finalize_verified_android_transfer(client=client,base="http://127.0.0.1:8765",
                token="redacted",transfer_id="valid-id-123",checksum=EXPECTED,size=SIZE,
                publish_state=lambda phase:None,cancel=threading.Event())
    assert client.posts==1 and client.gets==1

def test_worker_restart_retains_receipt_without_replay(tmp_path,monkeypatch):
    from asterion_remote import native_transfer as t, session_journal as j
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path))
    monkeypatch.setattr(t,"_jobs",{})
    monkeypatch.setattr(t,"_cancels",{})
    monkeypatch.setattr(t,"phone_pairing",lambda:None)
    ident="a"*32
    j.save_transfer_receipt({"id":ident,"state":"transferring","size":4,
        "bytes_sent":2,"android_name":"test.txt","pc_name":"test.txt",
        "sha256":EXPECTED,"phone_transfer_id":"phone-identifier","source_path":"private",
        "token":"private","error":None})
    monkeypatch.setattr(j,"_EPOCH","new-worker")
    result=t.transfer_status(ident)
    assert result["state"]=="outcome_unknown"
    assert result["bytes_sent"]==2
    assert result["worker_active"] is False
    assert "token" not in result and "source_path" not in result
    assert t.cancel_transfer(ident)=={"ok":True,"state":"outcome_unknown","stop_requested":True}
    assert j.get_transfer_receipt(ident)["stop_requested"] is True
    assert j.get_transfer_receipt(ident)["bytes_sent"]==2

def test_restarted_transfer_can_read_verified_android_completion(tmp_path,monkeypatch):
    from asterion_remote import native_transfer as t, session_journal as j
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path))
    monkeypatch.setattr(t,"_jobs",{})
    monkeypatch.setattr(t,"_cancels",{})
    monkeypatch.setattr(t,"phone_pairing",lambda:{"base_url":"http://127.0.0.1:8973","token":"test"})
    ident="b"*32
    j.save_transfer_receipt({"id":ident,"state":"verifying","size":SIZE,
        "bytes_sent":SIZE,"android_name":LEGACY["name"],"sha256":EXPECTED,
        "phone_transfer_id":"phone-identifier","error":None,
        "pairing_key":t._pairing_key(t.phone_pairing())})
    calls=[]
    def handler(req):
        calls.append(req.method)
        return httpx.Response(200,json={"id":"phone-identifier","sha256":EXPECTED,
            "size":SIZE,"name":LEGACY["name"],"received":SIZE,"phase":"completed","result":LEGACY})
    factory=httpx.Client
    monkeypatch.setattr(t.httpx,"Client",lambda **kw:factory(transport=httpx.MockTransport(handler),**kw))
    assert t.transfer_status(ident)["result"]["verified"] is True
    assert t.transfer_status(ident)["state"]=="completed"
    assert calls==["GET"]

def test_receipt_failure_refuses_submission(tmp_path,monkeypatch):
    from asterion_remote import native_transfer as t, session_journal as j
    from fastapi import HTTPException
    import pytest
    src=tmp_path/"test.txt";src.write_text("test")
    monkeypatch.setattr(t,"_jobs",{})
    monkeypatch.setattr(t,"_cancels",{})
    monkeypatch.setattr(t,"_active_sources",{})
    monkeypatch.setattr(t,"phone_pairing",lambda:{"base_url":"http://127.0.0.1:8973","token":"test"})
    def fail(_):raise OSError("disk full")
    monkeypatch.setattr(j,"save_transfer_receipt",fail)
    with pytest.raises(HTTPException) as e:
        t.start_transfer(t.TransferRequest(pc_path=str(src)),lambda _:src)
    assert e.value.status_code==503 and not t._jobs and not t._cancels

def test_stale_reconciliation_cannot_replace_verified_receipt(tmp_path,monkeypatch):
    from asterion_remote import session_journal as j
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path))
    row={"id":"c"*32,"state":"outcome_unknown","size":SIZE,"bytes_sent":SIZE}
    j.save_transfer_receipt(row)
    j.save_transfer_receipt(dict(row,state="completed",result={"verified":True}))
    result=j.save_transfer_receipt(row)
    assert result["state"]=="completed"
    assert j.get_transfer_receipt(row["id"])["result"]["verified"] is True

def test_stale_offset_cannot_regress_receipt(tmp_path,monkeypatch):
    from asterion_remote import session_journal as j
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path))
    row={"id":"d"*32,"state":"outcome_unknown","size":4,"bytes_sent":4}
    j.save_transfer_receipt(row)
    assert j.save_transfer_receipt(dict(row,bytes_sent=2))["bytes_sent"]==4


def test_denied_source_read_refuses_job_before_pairing(tmp_path,monkeypatch):
    from pathlib import Path
    from asterion_remote import native_transfer as t
    from fastapi import HTTPException
    import pytest
    src=tmp_path/"private.txt";src.write_text("test")
    original=Path.open
    def denied(path,*args,**kwargs):
        if path==src:raise PermissionError("private full path")
        return original(path,*args,**kwargs)
    monkeypatch.setattr(Path,"open",denied)
    monkeypatch.setattr(t,"phone_pairing",lambda:pytest.fail("must not dispatch"))
    with pytest.raises(HTTPException) as e:
        t.start_transfer(t.TransferRequest(pc_path=str(src)),lambda _:src)
    assert e.value.status_code==403
    assert e.value.detail=="Source read access denied"

def test_source_changed_after_admission_never_starts_remote_transfer(tmp_path,monkeypatch):
    from asterion_remote import native_transfer as t
    import pytest
    src=tmp_path/"source.txt";src.write_bytes(b"old")
    signature=t._admit_source(src)
    src.write_bytes(b"modified")
    observations=[]
    monkeypatch.setattr(t,"_update",lambda key,**values:observations.append(values))
    monkeypatch.setattr(t.httpx,"Client",lambda **kw:pytest.fail("must not connect"))
    t._copy("key",src,"source.txt",{"base_url":"http://127.0.0.1:8973","token":"test"},
            threading.Event(),signature)
    assert observations[-1]["state"]=="failed"
    assert "Source changed" in observations[-1]["error"]
    assert str(src) not in observations[-1]["error"]

def test_admission_rejects_directory_and_oversized_source(tmp_path,monkeypatch):
    from asterion_remote import native_transfer as t
    from fastapi import HTTPException
    import pytest
    with pytest.raises(HTTPException) as e:
        t._admit_source(tmp_path)
    assert e.value.status_code==404
    src=tmp_path/"large.txt";src.write_bytes(b"1234")
    monkeypatch.setattr(t,"TRANSFER_LIMIT",3)
    with pytest.raises(HTTPException) as e:
        t._admit_source(src)
    assert e.value.status_code==422


def _resume_fixture(tmp_path,monkeypatch,source_bytes=b"abcd"):
    import hashlib
    from asterion_remote import native_transfer as t, session_journal as j
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path/"journal"))
    for name in ("_jobs","_cancels","_active_sources"):
        monkeypatch.setattr(t,name,{})
    monkeypatch.setattr(t,"phone_pairing",lambda:{"base_url":"http://127.0.0.1:8973","token":"test"})
    class InlineWorker:
        def submit(self,fn,*args):fn(*args)
    monkeypatch.setattr(t,"_workers",InlineWorker())
    src=tmp_path/"reselected.txt";src.write_bytes(source_bytes)
    ident="e"*32
    digest=hashlib.sha256(b"abcd").hexdigest()
    j.save_transfer_receipt({"id":ident,"state":"transferring","size":4,
        "bytes_sent":2,"android_name":"test.txt","pc_name":"old.txt",
        "sha256":digest,"phone_transfer_id":"phone-identifier","error":None,
        "pairing_key":t._pairing_key(t.phone_pairing())})
    return t,j,src,ident,digest

def test_explicit_resume_continues_existing_remote_identity(tmp_path,monkeypatch):
    t,j,src,ident,digest=_resume_fixture(tmp_path,monkeypatch)
    calls=[]
    def handler(req):
        calls.append((req.method,req.url.path))
        if req.url.path=="/health":return httpx.Response(200,json={"ok":True})
        if req.url.path=="/transfer/status/phone-identifier":
            return httpx.Response(200,json={"id":"phone-identifier","name":"test.txt",
                "sha256":digest,"size":4,"received":2,"phase":"receiving","chunk_max":4096})
        if req.url.path=="/transfer/chunk/phone-identifier":
            assert req.headers["X-Transfer-Offset"]=="2" and req.content==b"cd"
            return httpx.Response(200,json={"received":4})
        if req.url.path=="/transfer/finish/phone-identifier":
            return httpx.Response(200,json={"ok":True,"sha256":digest,"size":4,
                "name":"test.txt","location":"Downloads/Asterion Control/test.txt",
                "uri":"content://downloads/1"})
        raise AssertionError("Unexpected route "+req.url.path)
    factory=httpx.Client
    monkeypatch.setattr(t.httpx,"Client",lambda **kw:factory(transport=httpx.MockTransport(handler),**kw))
    reply=t.resume_transfer(ident,t.ResumeTransferRequest(pc_path=str(src)),lambda _:src)
    assert reply["id"]==ident and reply["resuming"] is True
    result=t.transfer_status(ident)
    assert result["state"]=="completed" and result["result"]["verified"] is True
    assert result["recovered_bytes"]==2 and result["bytes_sent"]==4
    assert calls==[("GET","/health"),("GET","/transfer/status/phone-identifier"),
                   ("PUT","/transfer/chunk/phone-identifier"),("POST","/transfer/finish/phone-identifier")]
    assert j.get_transfer_receipt(ident)["state"]=="completed"

def test_resume_same_size_wrong_digest_never_contacts_phone(tmp_path,monkeypatch):
    import pytest
    t,j,src,ident,digest=_resume_fixture(tmp_path,monkeypatch,b"wxyz")
    monkeypatch.setattr(t.httpx,"Client",lambda **kw:pytest.fail("wrong source must not contact phone"))
    t.resume_transfer(ident,t.ResumeTransferRequest(pc_path=str(src)),lambda _:src)
    saved=j.get_transfer_receipt(ident)
    assert saved["state"]=="outcome_unknown" and saved["bytes_sent"]==2
    assert saved["sha256"]==digest and saved["phone_transfer_id"]=="phone-identifier"

def test_resume_without_retained_remote_id_refuses_new_start(tmp_path,monkeypatch):
    import pytest
    from fastapi import HTTPException
    t,j,src,ident,digest=_resume_fixture(tmp_path,monkeypatch)
    ident="f"*32
    j.save_transfer_receipt({"id":ident,"state":"outcome_unknown","size":4,
        "bytes_sent":2,"android_name":"test.txt","sha256":digest,
        "pairing_key":t._pairing_key(t.phone_pairing())})
    monkeypatch.setattr(t.httpx,"Client",lambda **kw:pytest.fail("must not connect"))
    with pytest.raises(HTTPException) as exc:
        t.resume_transfer(ident,t.ResumeTransferRequest(pc_path=str(src)),lambda _:src)
    assert exc.value.status_code==409

def test_resume_rejects_rewound_android_offset(tmp_path,monkeypatch):
    t,j,src,ident,digest=_resume_fixture(tmp_path,monkeypatch)
    calls=[]
    def handler(req):
        calls.append(req.method)
        if req.url.path=="/health":return httpx.Response(200,json={"ok":True})
        return httpx.Response(200,json={"id":"phone-identifier","name":"test.txt",
            "sha256":digest,"size":4,"received":1,"phase":"receiving"})
    factory=httpx.Client
    monkeypatch.setattr(t.httpx,"Client",lambda **kw:factory(transport=httpx.MockTransport(handler),**kw))
    t.resume_transfer(ident,t.ResumeTransferRequest(pc_path=str(src)),lambda _:src)
    assert calls==["GET","GET"]
    assert j.get_transfer_receipt(ident)["state"]=="outcome_unknown"

def _resume_with_expiring_publication(tmp_path, monkeypatch, *, envelope=None, result=None):
    import pytest
    t, j, src, ident, digest = _resume_fixture(tmp_path, monkeypatch)
    calls = []
    # TransferStore.status can still return a verified final receipt for a
    # legacy phone ID immediately before the 24-hour cleanup removes it.
    name = "test (1).txt"  # MediaStore chose a collision suffix.
    publication = {"ok": True, "name": name, "location": "Downloads/Asterion Control/" + name,
                   "uri": "content://media/external/downloads/93", "sha256": digest, "size": 4,
                   "verified_before_release": True}
    publication.update(result or {})
    final = {"id": "phone-identifier", "name": "test.txt", "phase": "completed", "verified": True,
             "sha256": digest, "size": 4, "received": 4, "chunk_max": t.CHUNK, "result": publication}
    final.update(envelope or {})

    def handler(req):
        calls.append((req.method, req.url.path))
        if req.method != "GET":
            pytest.fail("A completed resume cannot start, write, or finish again")
        if req.url.path == "/health":
            return httpx.Response(200, json={"ok": True})
        if req.url.path != "/transfer/status/phone-identifier":
            pytest.fail("Unexpected receipt lookup")
        if len(calls) == 2:
            return httpx.Response(200, json=final)
        return httpx.Response(404, json={"error": "Unknown or expired transfer ID"})

    factory = httpx.Client
    monkeypatch.setattr(t.httpx, "Client", lambda **kw: factory(transport=httpx.MockTransport(handler), **kw))
    monkeypatch.setattr(t.time, "sleep", lambda _: None)
    t.resume_transfer(ident, t.ResumeTransferRequest(pc_path=str(src)), lambda _: src)
    t._jobs.clear()
    saved = j.get_transfer_receipt(ident)
    assert saved["id"] == ident and saved["phone_transfer_id"] == final["id"]
    assert saved["bytes_sent"] == saved["size"] == 4 and saved["sha256"] == digest
    return t, saved, calls, publication


def test_resume_preserves_expiring_verified_publication_without_a_second_probe(tmp_path, monkeypatch):
    t, saved, calls, publication = _resume_with_expiring_publication(tmp_path, monkeypatch)
    assert saved["state"] == "completed", (saved["state"], calls)
    result = saved["result"]
    assert result["verified"] is True and result["verified_before_release"] is True
    assert result["name"] == publication["name"] and result["android_uri"] == publication["uri"]
    assert t.transfer_status(saved["id"]) == saved
    assert calls == [("GET", "/health"), ("GET", "/transfer/status/phone-identifier")]


def test_resume_cannot_upgrade_a_conflicting_final_publication(tmp_path, monkeypatch):
    for label, envelope, result in (
        ("different-id", {}, {"id": "different-phone-id"}),
        ("wrong-size", {}, {"size": 4.0}),
        ("other-row", {}, {"location": "Downloads/Asterion Control/another.txt"}),
        ("not-verified", {"verified": 1}, {}),
        ("still-pending", {"cancellation_requested": True}, {}),
        ("conflicting-code", {"error_code": "outcome_unknown"}, {}),
        ("not-ok", {"ok": False}, {}),
        ("missing-result", {"result": None}, {}),
    ):
        case = tmp_path / label
        case.mkdir()
        with monkeypatch.context() as isolated:
            _, saved, _, _ = _resume_with_expiring_publication(case, isolated, envelope=envelope, result=result)
        assert saved["state"] == "outcome_unknown" and not saved.get("result"), label


def test_resume_completed_remote_never_writes(tmp_path,monkeypatch):
    # A legacy envelope omitting the verified marker still needs its status probe.
    t,j,src,ident,digest=_resume_fixture(tmp_path,monkeypatch)
    calls=[]
    def handler(req):
        calls.append(req.method)
        if req.url.path=="/health":return httpx.Response(200,json={"ok":True})
        done={"ok":True,"sha256":digest,"size":4,"name":"test.txt",
              "location":"Downloads/Asterion Control/test.txt","uri":"content://downloads/1"}
        return httpx.Response(200,json={"id":"phone-identifier","name":"test.txt",
            "sha256":digest,"size":4,"received":4,"phase":"completed","result":done})
    factory=httpx.Client
    monkeypatch.setattr(t.httpx,"Client",lambda **kw:factory(transport=httpx.MockTransport(handler),**kw))
    monkeypatch.setattr(t.time,"sleep",lambda _:None)
    t.resume_transfer(ident,t.ResumeTransferRequest(pc_path=str(src)),lambda _:src)
    assert calls==["GET","GET","GET"]
    assert j.get_transfer_receipt(ident)["state"]=="completed"


def _forward_fixture(tmp_path,monkeypatch,handler):
    import hashlib
    from asterion_remote import native_transfer as t, session_journal as j
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path/"journal"))
    for name in ("_jobs","_cancels","_active_sources"):
        monkeypatch.setattr(t,name,{})
    pair={"base_url":"http://192.168.3.8:8973","token":"a"*64}
    monkeypatch.setattr(t,"phone_pairing",lambda:dict(pair))
    class InlineWorker:
        def submit(self,fn,*args):fn(*args)
    monkeypatch.setattr(t,"_workers",InlineWorker())
    src=tmp_path/"file.bin";src.write_bytes(b"abcd")
    factory=httpx.Client
    monkeypatch.setattr(t.httpx,"Client",lambda **kw:factory(transport=httpx.MockTransport(handler),**kw))
    return t,j,src,pair,hashlib.sha256(b"abcd").hexdigest()


def test_lost_start_ack_recovers_exact_precommitted_id_after_restart(tmp_path,monkeypatch):
    import json,hashlib
    calls=[]
    ident="7"*32
    digest=hashlib.sha256(b"abcd").hexdigest()
    def handler(req):
        calls.append((req.method,req.url.path))
        if req.url.path=="/health":
            return httpx.Response(200,json={"ok":True,"transfer_client_identity_v2":True})
        if req.url.path=="/transfer/start":
            assert json.loads(req.content)=={"name":"file.bin","size":4,"sha256":digest,"request_id":ident}
            # Check actual durable intent before remote dispatch.
            assert j.get_transfer_receipt(ident)["phone_transfer_id"]==ident
            raise httpx.ReadTimeout("Lost start acknowledgement",request=req)
        if req.url.path=="/transfer/status/"+ident:
            return httpx.Response(200,json={"id":ident,"name":"file.bin","sha256":digest,
                "received":0,"size":4,"phase":"receiving","chunk_max":4096})
        if req.url.path=="/transfer/chunk/"+ident:
            assert req.content==b"abcd"
            return httpx.Response(200,json={"id":ident,"received":4})
        if req.url.path=="/transfer/finish/"+ident:
            return httpx.Response(200,json={"ok":True,"sha256":digest,"size":4,
                "name":"file.bin","location":"Downloads/Asterion Control/file.bin","uri":"content://media/1"})
        raise AssertionError(req.url.path)
    t,j,src,pair,_=_forward_fixture(tmp_path,monkeypatch,handler)
    data=t.TransferRequest(pc_path=str(src),request_id=ident)
    assert t.start_transfer(data,lambda _:src)["id"]==ident
    saved=j.get_transfer_receipt(ident)
    assert saved["state"]=="outcome_unknown" and saved["transfer_protocol"]==2
    assert saved["pairing_key"]==t._pairing_key(pair)
    # Restart drops only RAM; repeated start is status-only, not a second POST.
    t._jobs.clear()
    before=list(calls)
    assert t.start_transfer(data,lambda _:src)["status"]=="outcome_unknown"
    assert calls==before
    assert t.transfer_status(ident)["state"]=="outcome_unknown"
    t.resume_transfer(ident,t.ResumeTransferRequest(pc_path=str(src)),lambda _:src)
    assert t.transfer_status(ident)["result"]["verified"] is True
    assert calls.count(("POST","/transfer/start"))==1
    assert calls.count(("POST","/transfer/finish/"+ident))==1


def test_replaced_pairing_or_unbound_legacy_never_probes_forward_receipt(tmp_path,monkeypatch):
    import pytest
    from fastapi import HTTPException
    def forbidden(req):pytest.fail("Old phone identity must not be sent")
    t,j,src,pair,digest=_forward_fixture(tmp_path,monkeypatch,forbidden)
    ident="8"*32
    for identity,binding in ((ident,{"pairing_key":t._pairing_key(pair)}),("9"*32,{})):
        j.save_transfer_receipt({"id":identity,"state":"outcome_unknown","size":4,
            "bytes_sent":2,"android_name":"file.bin","sha256":digest,"phone_transfer_id":identity,**binding})
    pair["token"]="b"*64
    for identity in (ident,"9"*32):
        assert t.transfer_status(identity)["state"]=="outcome_unknown"
        assert "pairing cannot be verified" in t.transfer_status(identity)["error"]
        with pytest.raises(HTTPException) as exc:
            t.resume_transfer(identity,t.ResumeTransferRequest(pc_path=str(src)),lambda _:src)
        assert exc.value.status_code==409


def test_queued_cancel_never_contacts_phone_even_for_empty_file(tmp_path,monkeypatch):
    import pytest
    def forbidden(req):pytest.fail("Cancelled queued job dispatched")
    t,j,src,pair,digest=_forward_fixture(tmp_path,monkeypatch,forbidden)
    src.write_bytes(b"")
    pending=[]
    class Deferred:
        def submit(self,fn,*args):pending.append((fn,args))
    monkeypatch.setattr(t,"_workers",Deferred())
    ident="6"*32
    t.start_transfer(t.TransferRequest(pc_path=str(src),request_id=ident),lambda _:src)
    assert t.cancel_transfer(ident)["ok"] is True
    fn,args=pending.pop();fn(*args)
    assert t.transfer_status(ident)["state"]=="cancelled"
    assert j.get_transfer_receipt(ident)["state"]=="cancelled"


def test_cancel_during_publication_requests_exact_abort_once_then_reconciles_cleanup(tmp_path,monkeypatch):
    import hashlib
    ident="4"*32
    digest=hashlib.sha256(b"abcd").hexdigest()
    calls=[];state={"phase":"verifying"}
    def handler(req):
        path=req.url.path
        calls.append((req.method,path))
        if path=="/health":
            return httpx.Response(200,json={"ok":True,"transfer_client_identity_v2":True})
        if path=="/transfer/start":
            return httpx.Response(200,json={"id":ident,"name":"file.bin","size":4,
                "sha256":digest,"phase":"receiving","chunk_max":4096,"received":0})
        if path=="/transfer/chunk/"+ident:
            return httpx.Response(200,json={"id":ident,"received":4,"total":4})
        if path=="/transfer/finish/"+ident:
            assert t.cancel_transfer(ident)["ok"]
            return httpx.Response(200,json={"id":ident,"phase":"verifying","received":4})
        if path=="/transfer/cancel/"+ident:
            return httpx.Response(200,json={"id":ident,"cancelled":False,"cancellation_requested":True})
        if path=="/transfer/status/"+ident:
            return httpx.Response(200,json={"id":ident,"name":"file.bin","size":4,
                "sha256":digest,"received":4,"cancellation_requested":state["phase"]!="cancelled",**state})
        raise AssertionError(path)
    t,j,src,_,_=_forward_fixture(tmp_path,monkeypatch,handler)
    data=t.TransferRequest(pc_path=str(src),request_id=ident)
    assert t.start_transfer(data,lambda _:src)["id"]==ident
    saved=j.get_transfer_receipt(ident)
    assert saved["state"]=="outcome_unknown" and saved["cancellation_requested"] is True
    assert t.transfer_status(ident)["state"]=="outcome_unknown"
    state["phase"]="cancelled"
    assert t.transfer_status(ident)["state"]=="cancelled"
    assert j.get_transfer_receipt(ident)["cancellation_requested"] is False
    assert calls.count(("POST","/transfer/finish/"+ident))==1
    assert calls.count(("POST","/transfer/cancel/"+ident))==1


def test_repeated_forward_request_is_not_replayed_or_rebound(tmp_path,monkeypatch):
    import pytest
    from fastapi import HTTPException
    def forbidden(req):pytest.fail("No network dispatch")
    t,j,src,pair,digest=_forward_fixture(tmp_path,monkeypatch,forbidden)
    pending=[]
    class Deferred:
        def submit(self,fn,*args):pending.append((fn,args))
    monkeypatch.setattr(t,"_workers",Deferred())
    ident="5"*32
    data=t.TransferRequest(pc_path=str(src),request_id=ident)
    assert t.start_transfer(data,lambda _:src)["id"]==ident
    assert t.start_transfer(data,lambda _:src)["id"]==ident
    assert len(pending)==1
    with pytest.raises(HTTPException) as exc:
        t.start_transfer(t.TransferRequest(pc_path=str(src),name="other.bin",request_id=ident),lambda _:src)
    assert exc.value.status_code==409
    pair["token"]="b"*64
    with pytest.raises(HTTPException) as exc:
        t.start_transfer(data,lambda _:src)
    assert exc.value.status_code==409
    assert len(pending)==1


def test_transfer_rpc_refuses_response_after_pairing_changes():
    import pytest
    from asterion_remote.native_transfer import _TransferTransport
    pair={"token":"old","base_url":"http://192.168.1.3:8973"}
    def handler(req):
        pair["token"]="replacement"
        return httpx.Response(200,json={"received":4})
    with httpx.Client(transport=httpx.MockTransport(handler)) as client:
        route=_TransferTransport(client,pair["base_url"],"old",lambda:dict(pair))
        with pytest.raises(RuntimeError,match="authorization changed during request"):
            route.put(pair["base_url"]+"/transfer/chunk/valid-id-123",content=b"abcd")


# Publication remains unverified until the same exact Android Downloads row
# and integer extent are proved. The peer here is always an offline fixture.
def test_direct_finish_binds_exact_media_destination_without_rejecting_real_renames():
    import pytest
    runner = PublicationAcceptance()
    renamed = "asset (1).bin"
    publication = {**LEGACY, "name": renamed, "location": "Downloads/Asterion Control/" + renamed}
    for uri in ("content://downloads/857", "content://media/1", "content://media/external/downloads/42",
                "content://media/external_primary/downloads/42"):
        receipt = dict(publication, uri=uri)
        assert runner.run_case(FakeClient(receipt))[0] == receipt
    for changes in ({"size": SIZE + 0.9}, {"size": str(SIZE)}, {"id": "another-transfer"},
                    {"received": SIZE - 1}, {"phase": "publishing"},
                    {"location": LEGACY["location"]}, {"name": "../x", "location": "Downloads/Asterion Control/../x"},
                    {"uri": "content://"}, {"uri": "content://unrelated/42"},
                    {"uri": "content://media/external/images/42"}, {"uri": "content://media/external/downloads/42?pending=1"},
                    {"uri": "content://media/external/downloads/0"}, {"uri": "content://media/external/downloads/42/extra"}):
        client = FakeClient({**publication, **changes})
        with pytest.raises(RuntimeError):
            runner.run_case(client)
        assert (client.posts, client.gets) == (1, 0)
    # Zero bytes are legitimate. False == 0 is not a byte count.
    empty = dict(publication, size=0)
    assert runner.run_case(FakeClient(empty), size=0)[0] == empty
    with pytest.raises(RuntimeError):
        runner.run_case(FakeClient(dict(empty, size=False)), size=0)


def test_lost_finish_needs_exact_counter_evidence_and_never_resubmits():
    import pytest
    runner = PublicationAcceptance()
    status = {"id": "stable-id-123", "size": SIZE, "received": SIZE,
              "phase": "completed", "sha256": EXPECTED, "result": LEGACY}
    for changes in ({"size": float(SIZE)}, {"received": SIZE - 1}, {"received": SIZE + 0.5},
                    {"received": str(SIZE)}, {"verified": False}, {"result": dict(LEGACY, uri="content://")}):
        client = FakeClient(httpx.ReadTimeout("lost finish"), [{**status, **changes}])
        with pytest.raises(RuntimeError):
            runner.run_case(client)
        assert (client.posts, client.gets) == (1, 1)


def test_restart_rejects_malformed_completion_then_recovers_from_exact_row(tmp_path, monkeypatch):
    t, j, _, ident, digest = _resume_fixture(tmp_path, monkeypatch)
    calls = []
    done = {"ok": True, "size": 4, "sha256": digest, "name": "test (1).txt",
            "location": "Downloads/Asterion Control/test (1).txt",
            "uri": "content://media/external/downloads/42", "verified_before_release": True}
    status = {"id": "phone-identifier", "name": "test.txt", "size": 4, "received": 4,
              "sha256": digest, "phase": "completed", "verified": True, "result": done}

    def handler(req):
        calls.append((req.method, req.url.path))
        return httpx.Response(200, json=observed)

    factory = httpx.Client
    monkeypatch.setattr(t.httpx, "Client", lambda **kw: factory(transport=httpx.MockTransport(handler), **kw))
    invalid = ({"size": 4.7}, {"received": 4.9}, {"received": "4"}, {"verified": False},
               {"result": dict(done, size="4")}, {"result": dict(done, uri="content://")},
               {"result": dict(done, location="Downloads/Asterion Control/test.txt")})
    for changes in invalid:
        observed = {**status, **changes}
        assert t.transfer_status(ident)["state"] == "outcome_unknown"
        saved = j.get_transfer_receipt(ident)
        assert saved["bytes_sent"] == 2 and not saved.get("result")
    observed = status
    actual = t.transfer_status(ident)
    assert actual["state"] == "completed" and actual["bytes_sent"] == 4
    assert actual["result"]["android_uri"] == done["uri"] and actual["result"]["name"] == done["name"]
    assert j.get_transfer_receipt(ident)["result"]["verified_before_release"] is True
    assert calls == [("GET", "/transfer/status/phone-identifier")] * (len(invalid) + 1)


def test_resume_never_rounds_a_remote_checkpoint_before_writing(tmp_path, monkeypatch):
    t, j, src, ident, digest = _resume_fixture(tmp_path, monkeypatch)
    calls = []

    def handler(req):
        calls.append((req.method, req.url.path))
        if req.url.path == "/health":
            return httpx.Response(200, json={"ok": True})
        if req.method != "GET":
            raise AssertionError("Unexpected write after unverified checkpoint")
        return httpx.Response(200, json={"id": "phone-identifier", "name": "test.txt", "size": 4,
                                         "sha256": digest, "received": 2.8, "phase": "receiving"})

    factory = httpx.Client
    monkeypatch.setattr(t.httpx, "Client", lambda **kw: factory(transport=httpx.MockTransport(handler), **kw))
    monkeypatch.setattr(t.time, "sleep", lambda _: None)
    t.resume_transfer(ident, t.ResumeTransferRequest(pc_path=str(src)), lambda _: src)
    assert calls == [("GET", "/health"), ("GET", "/transfer/status/phone-identifier")]
    saved = j.get_transfer_receipt(ident)
    assert saved["state"] == "outcome_unknown" and saved["bytes_sent"] == 2


def test_bad_publication_ack_remains_recoverable_without_second_finish(tmp_path, monkeypatch):
    _assert_publication_readback(tmp_path, monkeypatch, missing_status=False)


def test_missing_status_after_accepted_finish_does_not_seal_a_failure(tmp_path, monkeypatch):
    _assert_publication_readback(tmp_path, monkeypatch, missing_status=True)


def _assert_publication_readback(tmp_path, monkeypatch, *, missing_status):
    import hashlib
    visible = not missing_status
    calls = []
    ident = "7" * 32
    digest = hashlib.sha256(b"abcd").hexdigest()
    publication = {"ok": True, "name": "file.bin", "location": "Downloads/Asterion Control/file.bin",
                   "size": 4, "sha256": digest, "uri": "content://media/external/downloads/93"}
    status = {"id": ident, "name": "file.bin", "size": 4, "sha256": digest}

    def handler(req):
        path = req.url.path
        calls.append((req.method, path))
        if path == "/health":
            return httpx.Response(200, json={"ok": True, "transfer_client_identity_v2": True})
        if path == "/transfer/start":
            return httpx.Response(200, json=dict(status, received=0, phase="receiving"))
        if path == "/transfer/chunk/" + ident:
            return httpx.Response(200, json={"id": ident, "received": 4, "total": 4})
        if path == "/transfer/finish/" + ident:
            if missing_status:
                return httpx.Response(200, json=dict(status, received=4, phase="verifying"))
            return httpx.Response(200, json=dict(publication, location="Downloads/Asterion Control/another.bin"))
        if path == "/transfer/status/" + ident:
            if not visible:
                assert calls.count(("GET", path)) <= 2  # Bound the fixture even with the clock delay removed.
                return httpx.Response(404, json={"error": "Transfer not found or expired"})
            return httpx.Response(200, json=dict(status, received=4, phase="completed", result=publication))
        raise AssertionError(path)

    t, j, src, _, _ = _forward_fixture(tmp_path, monkeypatch, handler)
    monkeypatch.setattr(t.time, "sleep", lambda _: None)
    t.start_transfer(t.TransferRequest(pc_path=str(src), request_id=ident), lambda _: src)
    saved = j.get_transfer_receipt(ident)
    assert saved["state"] == "outcome_unknown" and not saved.get("result")
    assert saved["bytes_sent"] == saved["size"] == 4 and saved["phone_transfer_id"] == ident
    initial = [("GET", "/health"), ("POST", "/transfer/start"), ("PUT", "/transfer/chunk/" + ident),
              ("POST", "/transfer/finish/" + ident)]
    read = ("GET", "/transfer/status/" + ident)
    if missing_status:
        assert calls == [*initial, read]
        # The worker has stopped. A later exact read, even after losing its
        # memory cache, must still be able to confirm the published item.
        t._jobs.clear()
        assert t.transfer_status(ident)["state"] == "outcome_unknown"
        assert j.get_transfer_receipt(ident) == saved
        visible = True
    assert t.transfer_status(ident)["state"] == "completed"
    assert j.get_transfer_receipt(ident)["result"]["android_uri"] == publication["uri"]
    assert calls == initial + [read] * (3 if missing_status else 1)


def test_invalid_start_counters_never_select_a_chunk_or_erase_the_retained_id(tmp_path, monkeypatch):
    import hashlib
    calls = []
    digest = hashlib.sha256(b"abcd").hexdigest()

    def handler(req):
        calls.append((req.method, req.url.path))
        if req.url.path == "/health":
            return httpx.Response(200, json={"ok": True, "transfer_client_identity_v2": True})
        if req.url.path != "/transfer/start":
            raise AssertionError("No guessed byte range or publication")
        return httpx.Response(200, json={"id": ident, "name": "file.bin", "sha256": digest,
                                         "size": 4, "received": 0, "chunk_max": 4096, **changes})

    t, j, src, _, _ = _forward_fixture(tmp_path, monkeypatch, handler)
    cases = ({"size": 4.1}, {"received": False}, {"received": 0.1}, {"chunk_max": "4096"})
    for index, changes in enumerate(cases, 1):
        ident = str(index) * 32
        t.start_transfer(t.TransferRequest(pc_path=str(src), request_id=ident), lambda _: src)
        saved = j.get_transfer_receipt(ident)
        assert saved["state"] == "outcome_unknown" and saved["bytes_sent"] == 0
        assert saved["phone_transfer_id"] == ident
    assert calls == [("GET", "/health"), ("POST", "/transfer/start")] * len(cases)


def test_truncated_finish_ack_only_reads_the_original_status():
    import json
    client = FakeClient(json.JSONDecodeError("truncated", "", 0),
                        [{"id": "stable-id-123", "size": SIZE, "received": SIZE,
                          "phase": "completed", "sha256": EXPECTED, "result": LEGACY}])
    reply, phases = PublicationAcceptance().run_case(client)
    assert reply == LEGACY and phases == ["outcome_unknown"]
    assert client.posts == client.gets == 1


def test_legacy_fresh_start_can_omit_its_initial_zero(tmp_path, monkeypatch):
    import hashlib
    digest = hashlib.sha256(b"abcd").hexdigest()
    calls = []

    def handler(req):
        calls.append((req.method, req.url.path))
        if req.url.path == "/health":
            return httpx.Response(200, json={"ok": True})
        if req.url.path == "/transfer/start":
            return httpx.Response(200, json={"id": "legacy-key", "size": 4, "sha256": digest})
        if req.url.path == "/transfer/chunk/legacy-key":
            assert req.headers["x-transfer-offset"] == "0" and req.content == b"abcd"
            return httpx.Response(200, json={"received": 4})
        if req.url.path == "/transfer/finish/legacy-key":
            return httpx.Response(200, json={"ok": True, "size": 4, "sha256": digest,
                "name": "file.bin", "location": "Downloads/Asterion Control/file.bin", "uri": "content://downloads/1"})
        raise AssertionError(req.url.path)

    t, j, src, _, _ = _forward_fixture(tmp_path, monkeypatch, handler)
    ident = t.start_transfer(t.TransferRequest(pc_path=str(src)), lambda _: src)["id"]
    saved = j.get_transfer_receipt(ident)
    assert saved["state"] == "completed" and saved["phone_transfer_id"] == "legacy-key"
    assert calls == [("GET", "/health"), ("POST", "/transfer/start"), ("PUT", "/transfer/chunk/legacy-key"),
                     ("POST", "/transfer/finish/legacy-key")]


def test_durable_stop_survives_stale_progress_and_remote_claim(tmp_path,monkeypatch):
    from asterion_remote import session_journal as j
    monkeypatch.setenv("ASTERION_DIAGNOSTIC_ROOT",str(tmp_path))
    row={"id":"b"*32,"direction":"pc_to_phone","state":"transferring",
         "size":8,"bytes_sent":4,"updated_at":1}
    j.save_transfer_receipt(row)
    stopped=j.request_transfer_stop(row["id"])
    assert stopped["stop_requested"] is True
    late=j.save_transfer_receipt(dict(row,bytes_sent=6,updated_at=2))
    assert late["stop_requested"] is True
    assert late["stop_requested_at"]==stopped["stop_requested_at"]
    claimed=j.request_transfer_stop(row["id"],claim_remote_cancel=True)
    assert claimed["remote_cancel_dispatched"] is True
    assert j.request_transfer_stop(row["id"],claim_remote_cancel=True) is None
    monkeypatch.setattr(j,"_EPOCH","new-worker")
    assert j.get_transfer_receipt(row["id"])["remote_cancel_dispatched"] is True
    queued=j.save_transfer_receipt(dict(late,state="queued",remote_cancel_dispatched=False))
    assert queued["state"]!="queued"
    assert queued["remote_cancel_dispatched"] is True


def test_stopped_forward_transfer_cannot_resume_after_restart(tmp_path,monkeypatch):
    import pytest
    from fastapi import HTTPException
    t,j,src,ident,_=_resume_fixture(tmp_path,monkeypatch)
    real=httpx.Client
    def offline(req):raise httpx.ConnectError("Offline",request=req)
    monkeypatch.setattr(t.httpx,"Client",lambda **kw:real(transport=httpx.MockTransport(offline)))
    assert t.cancel_transfer(ident)["stop_requested"] is True
    monkeypatch.setattr(j,"_EPOCH","new-worker")
    monkeypatch.setattr(t.httpx,"Client",lambda **kw:pytest.fail("Stopped transfer must not contact phone"))
    with pytest.raises(HTTPException) as stopped:
        t.resume_transfer(ident,t.ResumeTransferRequest(pc_path=str(src)),lambda _:src)
    assert stopped.value.status_code==409
    assert j.get_transfer_receipt(ident)["bytes_sent"]==2


def test_explicit_stop_after_worker_restart_cancels_exact_retained_phone_transfer(tmp_path,monkeypatch):
    t,j,_,ident,digest=_resume_fixture(tmp_path,monkeypatch)
    calls=[]
    def handler(req):
        calls.append((req.method,req.url.path))
        if req.url.path=="/transfer/status/phone-identifier":
            return httpx.Response(200,json={"id":"phone-identifier","name":"test.txt",
                "sha256":digest,"size":4,"received":3,"phase":"receiving"})
        if req.url.path=="/transfer/cancel/phone-identifier":
            # Never dispatch before both durable Stop and the one-shot claim.
            row=j.get_transfer_receipt(ident)
            assert row["stop_requested"] and row["remote_cancel_dispatched"]
            return httpx.Response(200,json={"id":"phone-identifier","cancelled":True,"staging_removed":True})
        raise AssertionError(req.url.path)
    real=httpx.Client
    monkeypatch.setattr(t.httpx,"Client",lambda **kw:real(transport=httpx.MockTransport(handler)))
    stopped=t.cancel_transfer(ident)
    assert stopped=={"ok":True,"state":"cancelled","stop_requested":True}
    assert j.get_transfer_receipt(ident)["bytes_sent"]==3
    assert t.cancel_transfer(ident)=={"ok":False,"state":"cancelled"}
    assert calls==[("GET","/transfer/status/phone-identifier"),("POST","/transfer/cancel/phone-identifier")]


def test_detached_stop_does_not_repeat_uncertain_cancel_or_stop_other_transfer(tmp_path,monkeypatch):
    t,j,_,ident,digest=_resume_fixture(tmp_path,monkeypatch)
    calls=[]
    mismatch=True
    def handler(req):
        calls.append((req.method,req.url.path))
        if req.url.path=="/transfer/status/phone-identifier":
            return httpx.Response(200,json={"id":"phone-identifier","name":"other.txt" if mismatch else "test.txt",
                "sha256":digest,"size":4,"received":2,"phase":"receiving"})
        if req.url.path=="/transfer/cancel/phone-identifier":
            raise httpx.ReadTimeout("Lost cancel acknowledgement",request=req)
        raise AssertionError(req.url.path)
    real=httpx.Client
    monkeypatch.setattr(t.httpx,"Client",lambda **kw:real(transport=httpx.MockTransport(handler)))
    assert t.cancel_transfer(ident)["state"]=="outcome_unknown"
    assert j.get_transfer_receipt(ident).get("remote_cancel_dispatched") is not True
    assert calls==[("GET","/transfer/status/phone-identifier")]
    mismatch=False
    assert t.cancel_transfer(ident)["state"]=="outcome_unknown"
    assert j.get_transfer_receipt(ident)["remote_cancel_dispatched"] is True
    assert t.cancel_transfer(ident)["state"]=="outcome_unknown"
    assert calls==[("GET","/transfer/status/phone-identifier"),("GET","/transfer/status/phone-identifier"),
                   ("POST","/transfer/cancel/phone-identifier")]
