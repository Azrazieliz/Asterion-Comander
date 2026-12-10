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
