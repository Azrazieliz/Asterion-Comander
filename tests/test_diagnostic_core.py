"""Durable diagnostic journal validation without a live phone."""
import os
import tempfile
import threading
import unittest
from pathlib import Path
from unittest.mock import patch

from asterion_remote import diagnostic_core as diag


class DiagnosticJournalTests(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.env = patch.dict(os.environ, {"ASTERION_DIAGNOSTIC_ROOT": self.tmp.name})
        self.env.start()

    def tearDown(self):
        self.env.stop()
        self.tmp.cleanup()

    def test_event_is_persisted_with_structured_identifier(self):
        x = diag.record("job_started", app="asterion.downloader", trace_id="trace1",
                        operation_id="job1", state="running",
                        attributes={"worker_id":"worker-1","bytes_received":1024})
        self.assertTrue(x["ok"])
        self.assertFalse(x["incident"])
        data = diag.events(trace_id="trace1")
        self.assertEqual(len(data["events"]), 1)
        self.assertEqual(data["events"][0]["attributes"]["bytes_received"],1024)
        self.assertEqual(data["next_sequence"],x["sequence"])
        self.assertEqual(diag.health()["event_count"],1)
        self.assertTrue(Path(self.tmp.name,"events.sqlite3").exists())

    def test_secrets_are_not_recorded(self):
        diag.record("http_failure", severity="error", state="failed",
                    attributes={"token":"really-secret","cookie":"session-data",
                                "headers":{"Authorization":"secret"},
                                "url":"https://example.org/video?auth=abc",
                                "status_code":403,"reason":"authorization: supersecret"})
        entries = diag.events()["events"]
        self.assertEqual(len(entries),1)
        attrs = entries[0]["attributes"]
        self.assertNotIn("token",attrs)
        self.assertNotIn("cookie",attrs)
        self.assertNotIn("url",attrs)
        self.assertNotIn("headers",attrs)
        self.assertEqual(attrs["status_code"],403)
        self.assertNotIn("supersecret",str(attrs))
        self.assertEqual(len(diag.incidents()["incidents"]),1)

    def test_same_failure_is_grouped_into_one_incident(self):
        for i in range(5):
            diag.record("transport_error", app="asterion.control",component="phone_link",
                        severity="error",state="failed",trace_id=f"trace{i}",
                        attributes={"error_class":"HandshakeRejected","stage":"wss_upgrade"})
        rows = diag.incidents()["incidents"]
        self.assertEqual(len(rows),1)
        self.assertEqual(rows[0]["count"],5)
        self.assertEqual(diag.health()["event_count"],5)

    def test_application_and_trace_filters(self):
        diag.record("job_running",app="asterion.download",trace_id="a")
        first = diag.record("job_failed",app="asterion.art",trace_id="b")
        self.assertEqual(len(diag.events(app="asterion.download")["events"]),1)
        self.assertEqual(len(diag.events(trace_id="b")["events"]),1)
        self.assertEqual(len(diag.events(since=first["sequence"])["events"]),0)

    def test_concurrent_event_records_are_not_lost(self):
        threads = [threading.Thread(target=lambda: [
            diag.record("tick",app="asterion.control",attributes={"elapsed_ms":i})
            for i in range(20)]) for _ in range(6)]
        for t in threads:t.start()
        for t in threads:t.join(timeout=12)
        self.assertTrue(all(not t.is_alive() for t in threads))
        ticks = [entry for entry in diag.events(limit=500)["events"]
                 if entry["kind"] == "tick"]
        self.assertEqual(len(ticks),120)

    def test_reject_invalid_filters(self):
        with self.assertRaises(ValueError):diag.events(limit=1000)
        with self.assertRaises(ValueError):diag.incidents(limit=-1)

    def test_distinct_provider_status_and_transport_reason_do_not_merge(self):
        def fail(**attrs):
            return diag.record("http_failure",app="asterion.nexus",component="provider",
                state="failed",severity="error",attributes={"stage":"response",**attrs})
        a=fail(provider="one",status_code=403,reason="access_denied")
        self.assertEqual(a["incident_id"],fail(provider="one",status_code=403,reason="access_denied")["incident_id"])
        others=[fail(provider="two",status_code=403,reason="access_denied"),
                fail(provider="one",status_code=429,reason="access_denied"),
                fail(provider="one",status_code=403,reason="session_expired"),
                fail(provider="one",status_code=403,reason="access_denied",transport="native_wss")]
        self.assertEqual(len({a["incident_id"],*[x["incident_id"] for x in others]}),5)
        self.assertEqual(len(diag.incidents()["incidents"]),5)
        numeric=fail(provider="one",status_code=500,reason=13)
        self.assertTrue(numeric["ok"])
        self.assertEqual(diag.incident_bundle(numeric["incident_id"])["evidence"]["events"][-1]["attributes"]["reason"],13)

    def test_first_and_latest_evidence_retained_with_operation_context(self):
        app="asterion.nexus"
        first_pre=diag.record("request_start",app=app,component="provider",trace_id="trace-first",operation_id="first")
        for i in range(35):
            diag.record("unrelated",app=app,component="other",trace_id="noise")
        first=diag.record("http_failure",app=app,component="provider",trace_id="trace-first",
                         operation_id="first",attributes={"stage":"response","status_code":403})
        original=diag.incident_bundle(first["incident_id"])
        self.assertEqual(original["evidence"]["correlation_scope"],"same_app_trace")
        self.assertEqual([x["seq"] for x in original["evidence"]["events"]],[first_pre["sequence"],first["sequence"]])
        latest_pre=diag.record("request_start",app=app,component="provider",trace_id="trace-latest",operation_id="second")
        repeat=diag.record("http_failure",app=app,component="provider",trace_id="trace-latest",
                          operation_id="second",attributes={"stage":"response","status_code":403})
        self.assertEqual(first["incident_id"],repeat["incident_id"])
        result=diag.incident_bundle(first["incident_id"])
        self.assertEqual(result["evidence"],original["evidence"])
        self.assertEqual(result["evidence_sha256"],original["evidence_sha256"])
        self.assertEqual(result["occurrences"],2)
        self.assertEqual(result["latest_evidence"]["trigger_seq"],repeat["sequence"])
        self.assertEqual([x["seq"] for x in result["latest_evidence"]["events"]],[latest_pre["sequence"],repeat["sequence"]])
        self.assertNotEqual(result["latest_evidence_sha256"],result["evidence_sha256"])
        # Event retention is independent of evidence retention.
        con=diag._db()
        try:
            con.execute("DELETE FROM events")
        finally:con.close()
        self.assertEqual(diag.incident_bundle(first["incident_id"]),result)

    def test_repeated_legacy_incident_without_latest_snapshot_is_not_fabricated(self):
        first=diag.record("crash",state="crashed",attributes={"reason":"fixture"})
        con=diag._db()
        try:
            con.execute("UPDATE incidents SET count=2,last_seq=last_seq+1 WHERE incident_id=?",(first["incident_id"],))
        finally:con.close()
        result=diag.incident_bundle(first["incident_id"])
        self.assertFalse(result["latest_evidence_available"])
        self.assertIsNone(result["latest_evidence"])
        self.assertEqual(result["evidence"]["trigger_seq"],first["sequence"])

    def test_latest_incident_evidence_integrity_is_independent(self):
        first=diag.record("crash",state="crashed",attributes={"reason":"fixture"})
        diag.record("crash",state="crashed",attributes={"reason":"fixture"})
        con=diag._db()
        try:
            con.execute("UPDATE incident_latest_snapshots SET content_json='{}' WHERE incident_id=?",(first["incident_id"],))
        finally:con.close()
        with self.assertRaisesRegex(RuntimeError,"integrity"):
            diag.incident_bundle(first["incident_id"])


if __name__=="__main__":
    unittest.main()
