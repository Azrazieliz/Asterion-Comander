"""Existing grants, network changes, and uncertain repair submissions."""
import hashlib
import hmac
import json
import os
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

from fastapi import FastAPI, Request
from fastapi.testclient import TestClient
from asterion_remote import lan_renewal, pairing, phone_bridge, recovery


class PairedRecovery(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        self.windows = 'paired-Windows-test-fixture-' * 2
        self.phone = 'paired-phone-test-fixture-' * 2
        self.master = 'worker-test-fixture-' * 3
        self.patch(patch.dict(os.environ, ASTERION_API_TOKEN=self.master))
        self.patch(patch.object(pairing, 'PAIRED', root / 'authorized-devices.json'))
        self.patch(patch.object(phone_bridge, 'STATE', root / 'phone-pairing.json'))
        self.patch(patch.object(recovery, 'ROOT', root))
        self.patch(patch.object(recovery, 'STATE', root))
        self.patch(patch.object(recovery, 'REPORT', root / 'full-repair.json'))
        self.patch(patch.dict(lan_renewal._pending, clear=True))
        (root / 'scripts').mkdir()
        (root / 'scripts' / 'control_full_repair.ps1').touch()
        self.verifier = hashlib.sha256(self.windows.encode()).hexdigest()
        pairing.PAIRED.write_text(json.dumps([{'hash': self.verifier}]))
        self.grant = hashlib.sha256(self.verifier.encode()).hexdigest()
        self.key = hmac.digest(bytes.fromhex(self.verifier), self.phone.encode(), 'sha256')
        self.original = {'base_url':'http://192.168.3.8:8973','token':self.phone,
                         'device':'Samsung','preserved_metadata':'existing'}
        phone_bridge.save_pairing(self.original)
        self.app = FastAPI()
        self.app.include_router(recovery.router)
        self.app.post('/api/v1/pair/renew-address')(lan_renewal.renew)

    def patch(self, patcher):
        value = patcher.start()
        self.addCleanup(patcher.stop)
        return value

    def sign(self, role, nonce, challenge='', host='c0a80309'):
        wire = '\n'.join(['Asterion Control LAN v1', role, host, nonce, challenge])
        return hmac.digest(self.key, wire.encode(), 'sha256').hex()

    def post(self, payload, address='192.168.3.9'):
        with TestClient(self.app, client=(address, 33123)) as client:
            return client.post('/api/v1/pair/renew-address', json=payload)

    def hello(self):
        nonce = 'b' * 32
        payload = {'grant': self.grant, 'nonce': nonce, 'proof': self.sign('hello', nonce)}
        offer = self.post(payload)
        self.assertEqual(offer.status_code, 200, offer.text)
        challenge = offer.json()['challenge']
        self.assertEqual(offer.json()['proof'], self.sign('challenge', nonce, challenge))
        return {**payload, 'challenge':challenge, 'proof':self.sign('confirm', nonce, challenge)}

    def test_move_address_preserves_every_other_field_and_rejects_replay(self):
        payload = self.hello()
        self.assertEqual(phone_bridge.load(), self.original)
        self.assertEqual(self.post(payload, '192.168.3.10').status_code, 403)
        ack = self.post(payload)
        self.assertEqual(ack.status_code, 200)
        self.assertEqual(ack.json()['proof'], self.sign('accepted', payload['nonce'], payload['challenge']))
        self.assertEqual(phone_bridge.load(), {**self.original,'base_url':'http://192.168.3.9:8973'})
        self.assertEqual(self.post(payload).status_code, 409)

    def test_mapped_ipv4_listener_preserves_the_same_signed_lan_identity(self):
        nonce = "e" * 32
        payload = {"grant": self.grant, "nonce": nonce, "proof": self.sign("hello", nonce)}
        self.assertEqual(self.post(payload, "::ffff:8.8.8.8").status_code, 403)
        self.assertEqual(self.post(payload, "::ffff:192.168.3.10").status_code, 403)
        offer = self.post(payload, "::ffff:192.168.3.9")
        self.assertEqual(offer.status_code, 200, offer.text)
        challenge = offer.json()["challenge"]
        self.assertEqual(offer.json()["proof"], self.sign("challenge", nonce, challenge))
        confirm = {**payload, "challenge": challenge, "proof": self.sign("confirm", nonce, challenge)}
        ack = self.post(confirm, "::ffff:192.168.3.9")
        self.assertEqual(ack.status_code, 200, ack.text)
        self.assertEqual(phone_bridge.load(), {**self.original, "base_url": "http://192.168.3.9:8973"})
        self.assertEqual(self.post(confirm, "192.168.3.9").status_code, 409)

    def test_revocation_expiry_and_public_network_leave_pairing_untouched(self):
        payload = self.hello()
        self.assertEqual(self.post(payload, '8.8.8.8').status_code, 403)
        with patch.object(lan_renewal.time, 'monotonic', return_value=10**14):
            self.assertEqual(self.post(payload).status_code, 409)
        payload = self.hello()
        pairing.PAIRED.write_text('[]')
        self.assertEqual(self.post(payload).status_code, 403)
        self.assertEqual(phone_bridge.load(), self.original)

    def test_repair_id_survives_lost_reply_and_newer_repair(self):
        ticket = 'a' * 32
        first = {'mode':'auto','request_id':ticket}
        headers = {'Authorization':'Bearer '+self.windows}
        with patch.object(recovery.subprocess, 'Popen') as launch, TestClient(self.app) as client:
            def submit(data):
                return client.post('/api/v1/recovery/start', json=data, headers=headers)
            self.assertEqual(submit(first).json()['id'], ticket)
            self.assertEqual(submit(first).json()['id'], ticket)
            self.assertEqual(submit({**first,'mode':'force'}).status_code, 409)
            recovery._write({**recovery._read(), 'phase':'verified', 'ok':True})
            self.assertEqual(submit({'mode':'auto'}).status_code, 202)
            self.assertEqual(submit(first).json()['phase'], 'verified')
            self.assertEqual(launch.call_count, 2)

    def test_corrupt_current_receipt_does_not_authorize_another_repair(self):
        headers = {'Authorization': 'Bearer '+self.windows}
        recovery.REPORT.write_text('{broken', encoding='utf-8')
        with patch.object(recovery.subprocess, 'Popen') as launch, TestClient(self.app) as client:
            response = client.post('/api/v1/recovery/start', json={'mode':'auto'}, headers=headers)
            self.assertEqual(response.status_code, 503)
            self.assertEqual(client.get('/api/v1/recovery/status', headers=headers).status_code, 503)
            launch.assert_not_called()

    def test_failed_launch_is_durable_and_not_replayed(self):
        ticket = 'c' * 32
        headers = {'Authorization':'Bearer '+self.windows}
        with patch.object(recovery.subprocess, 'Popen', side_effect=OSError('fixture')) as launch, TestClient(self.app) as client:
            data = {'mode':'auto','request_id':ticket}
            self.assertEqual(client.post('/api/v1/recovery/start', json=data, headers=headers).status_code, 503)
            result = client.get('/api/v1/recovery/status', params={'request_id':ticket}, headers=headers)
            self.assertEqual(result.json()['phase'], 'failed')
            self.assertEqual(recovery._saved(ticket)['phase'], 'failed')
            self.assertEqual(client.post('/api/v1/recovery/start', json=data, headers=headers).json()['phase'], 'failed')
            self.assertEqual(launch.call_count, 1)

    def test_damaged_historical_ticket_blocks_replay(self):
        ticket = 'd' * 32
        headers = {'Authorization':'Bearer '+self.windows}
        history = recovery.STATE / 'repair-receipts'
        history.mkdir()
        (history / (ticket+'.json')).write_text('[]', encoding='utf-8')
        with patch.object(recovery.subprocess, 'Popen') as launch, TestClient(self.app) as client:
            response = client.post('/api/v1/recovery/start', json={'mode':'auto','request_id':ticket}, headers=headers)
            self.assertEqual(response.status_code, 503)
            launch.assert_not_called()

    def test_scoped_recovery_over_reverse_wss_and_exact_original_receipt(self):
        import asyncio
        import httpx
        from asterion_remote import windows_reverse_rpc
        ticket="e"*32
        phone_key=hashlib.sha256(self.phone.encode()).hexdigest()
        pin=recovery._scope_pin(ticket,"auto",phone_key,self.verifier)
        data={"mode":"auto","request_id":ticket,"scope_pin":pin}
        real=httpx.AsyncClient
        def factory(**kwargs):return real(transport=httpx.ASGITransport(app=self.app),**kwargs)
        def request(method,path,body=None,bearer=self.windows):
            return asyncio.run(windows_reverse_rpc.dispatch({"method":method,"path":path,"bearer":bearer,"body":body},authorized=lambda:True))
        with patch.object(recovery.subprocess,"Popen") as launch,patch.object(windows_reverse_rpc.httpx,"AsyncClient",factory):
            self.assertEqual(request("GET","/api/v1/recovery/status")["body"]["scope_protocol"],"control-full-repair-scope/1")
            self.assertEqual(request("POST","/api/v1/recovery/start",{**data,"mode":"force"})["status"],403)
            self.assertEqual(request("POST","/api/v1/recovery/start",{"mode":"auto","request_id":ticket})["status"],403)
            phone_bridge.save_pairing({**self.original,"token":"replacement-phone-"*4})
            self.assertEqual(request("POST","/api/v1/recovery/start",data)["status"],409)
            launch.assert_not_called();self.assertIsNone(recovery._authority(ticket));self.assertFalse(recovery.REPORT.exists())
            phone_bridge.save_pairing(self.original)
            accepted=request("POST","/api/v1/recovery/start",data)
            self.assertEqual(accepted["status"],202);self.assertEqual(accepted["body"]["id"],ticket);self.assertTrue(accepted["body"]["scope_bound"])
            launch.assert_called_once()
            self.assertEqual(launch.call_args.args[0][-2:],["-ExpectedScope",pin])
            self.assertNotIn(self.phone,recovery._authority_path(ticket).read_text())
            self.assertNotIn(self.windows,recovery._authority_path(ticket).read_text())
            self.assertEqual(request("GET","/api/v1/recovery/status?request_id="+ticket,bearer=self.master)["status"],404)
            self.assertEqual(request("POST","/api/v1/recovery/start",data)["body"]["id"],ticket);launch.assert_called_once()
            # Detached script replaces the status, not immutable authority.
            recovery._write({"id":ticket,"mode":"auto","phase":"verified","ok":True,"steps":{},"updated":42.0})
            self.assertEqual(request("GET","/api/v1/recovery/status?request_id="+ticket)["body"]["phase"],"verified")
            phone_bridge.save_pairing({**self.original,"token":"replacement-phone-"*4})
            hidden=request("GET","/api/v1/recovery/status")["body"]
            self.assertNotIn("id",hidden);self.assertFalse(hidden["admission_blocked"])
            self.assertEqual(request("GET","/api/v1/recovery/status?request_id="+ticket)["status"],404)
            phone_bridge.save_pairing(self.original)
            self.assertEqual(request("GET","/api/v1/recovery/status?request_id="+ticket)["body"]["phase"],"verified")

    def test_scoped_orphan_and_stale_repair_do_not_admit_a_replay(self):
        import time
        headers={"Authorization":"Bearer "+self.windows};ticket="f"*32
        phone_key=hashlib.sha256(self.phone.encode()).hexdigest()
        pin=recovery._scope_pin(ticket,"auto",phone_key,self.verifier)
        data={"mode":"auto","request_id":ticket,"scope_pin":pin}
        recovery._retain_authority({"id":ticket,"mode":"auto","phone_key":phone_key,"worker_key":self.verifier,"scope_pin":pin})
        with patch.object(recovery.subprocess,"Popen") as launch,TestClient(self.app) as client:
            unknown=client.get("/api/v1/recovery/status",params={"request_id":ticket},headers=headers)
            self.assertEqual(unknown.json()["phase"],"outcome_unknown")
            self.assertEqual(client.post("/api/v1/recovery/start",json=data,headers=headers).json()["phase"],"outcome_unknown")
            recovery._write({"id":ticket,"mode":"auto","phase":"running","ok":False,"steps":{},"updated":time.time()-300})
            self.assertEqual(client.get("/api/v1/recovery/status",params={"request_id":ticket},headers=headers).json()["phase"],"stale")
            next_id="1"*32
            next_pin=recovery._scope_pin(next_id,"auto",phone_key,self.verifier)
            self.assertEqual(client.post("/api/v1/recovery/start",headers=headers,json={"mode":"auto","request_id":next_id,"scope_pin":next_pin}).status_code,409)
            launch.assert_not_called()

    def test_original_force_only_fixed_local_finalizer_can_hold_and_commit_fence(self):
        from asterion_remote import worker_restart_admission as gate_module
        ticket="2"*32;phone_key=hashlib.sha256(self.phone.encode()).hexdigest()
        pin=recovery._scope_pin(ticket,"force",phone_key,self.verifier)
        data={"mode":"force","request_id":ticket,"scope_pin":pin}
        owner=gate_module.ProcessIdentity(333,"444")
        gate=gate_module.RestartAdmission(liveness=lambda identity:True,worker_identity=lambda:gate_module.ProcessIdentity(101,"555"))
        headers={"Authorization":"Bearer "+self.windows};master={"Authorization":"Bearer "+self.master}
        body={"request_id":ticket,"scope_pin":pin,"supervisor_pid":333}
        self.app.add_middleware(gate_module.WorkerAdmissionMiddleware,gate=gate)
        with patch.object(recovery.subprocess,"Popen") as launch,patch.object(gate_module,"admission",gate),            patch.object(gate_module,"supervisor_identity",return_value=owner),patch.object(gate_module,"activity_probe",return_value=[]),TestClient(self.app) as client:
            # Unbound legacy force cannot bypass the actual idle fence.
            self.assertEqual(client.post("/api/v1/recovery/start",json={"mode":"force"},headers=headers).status_code,409)
            self.assertEqual(client.post("/api/v1/recovery/start",json=data,headers=headers).status_code,202)
            launch.assert_called_once()
            self.assertEqual(client.post("/api/v1/recovery/restart-fence/acquire",json=body,headers=master).status_code,403)
            recovery._write({**recovery._read(),"phase":"restarting"})
            self.assertEqual(client.post("/api/v1/recovery/restart-fence/acquire",json=body,headers=headers).status_code,403)
            self.assertEqual(client.post("/api/v1/recovery/restart-fence/acquire",json={**body,"scope_pin":"e"*64},headers=master).status_code,403)
            held=client.post("/api/v1/recovery/restart-fence/acquire",json=body,headers=master).json()
            self.assertEqual(held["state"],"held")
            exact={**body,"lease":held["lease"]}
            self.assertEqual(client.get("/api/v1/recovery/status",headers=headers).json()["restart_fence"]["state"],"held")
            self.assertFalse(client.post("/api/v1/recovery/restart-fence/commit",json={**exact,"lease":"e"*32},headers=master).json()["ok"])
            self.assertEqual(client.post("/api/v1/recovery/restart-fence/commit",json=exact,headers=master).json()["state"],"committed")
            self.assertFalse(client.post("/api/v1/recovery/restart-fence/release",json=exact,headers=master).json()["ok"])
            self.assertEqual(client.post("/api/v1/recovery/start",json=data,headers=headers).status_code,503)
            launch.assert_called_once()
