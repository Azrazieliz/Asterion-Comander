"""Regression for Control's existing WSS AppBridge Rounder inventory collector.

Uses a fake phone receipt transport; no network, user files or credentials.
"""
import csv
import hashlib
import importlib.util
import json
import sqlite3
import sys
import tempfile
import types
import unittest
from pathlib import Path
from unittest.mock import patch

SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "export_rounder_inventory_20261122.py"
fake_pkg = types.ModuleType("asterion_remote")
fake_pkg.__path__ = []
fake_phone = types.ModuleType("asterion_remote.phone_bridge")
fake_phone.request = lambda *args, **kwargs: None
# The collector captures its import-time request binding. A scoped module stub
# keeps standalone stdlib-only tests independent without contaminating the
# real phone_bridge module for every other test in the full pytest run.
existing_pkg=sys.modules.get("asterion_remote",fake_pkg)
with patch.dict(sys.modules,{"asterion_remote":existing_pkg,
                             "asterion_remote.phone_bridge":fake_phone}):
    spec = importlib.util.spec_from_file_location("rounder_inventory", SCRIPT)
    inventory = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(inventory)


class Reply:
    def __init__(self, value):
        self.value = value

    def json(self):
        return self.value


def envelope(body, receipt, action):
    return {"ok": True, "status": body["status"], "package": inventory.PACKAGE, "request_id": receipt,
            "result": {"ok": True, "status": body["status"], "request_id": receipt, "action": action, "result": body}}


class InventoryExportTest(unittest.TestCase):
    def test_collector_does_not_replace_other_tests_native_transport(self):
        self.assertIsNot(sys.modules.get('asterion_remote.phone_bridge'),fake_phone)

    def setUp(self):
        self.root = "/Apps/Koikatsu"
        self.meta = {
            "status": "completed", "root": self.root, "generation": 7,
            "account_fingerprint": "d54c50b6ad0e2edcb1f2ade3",
            "complete_for_index_generation": True, "entries": 2,
            "files": 1, "folders": 1,
        }
        self.items = [
            {"path": self.root + "/Mods", "parent": self.root,
             "name": "Mods", "type": "folder", "folder": True,
             "size": 0, "modified": 0, "md5": None},
            {"path": self.root + '/Mods/日本語,mod.zip',
             "parent": self.root + "/Mods",
             "name": "日本語,mod.zip", "type": "archive", "folder": False,
             "size": 456, "modified": 171111, "md5": "a" * 32},
        ]
        self.cursors = []
        self.receipts = []

    def transport(self, route, method, payload, timeout):
        assert route == "/app-bridge/invoke"
        assert method == "POST"
        assert payload["package"] == "com.openlocal.office"
        self.receipts.append(payload["request_id"])
        def bound(body):
            return envelope(body, payload["request_id"], payload["action"])
        if payload["action"] == "rounder.inventory.meta":
            return Reply(bound(self.meta))
        self.assertEqual(payload["action"], "rounder.inventory.page")
        after = payload["payload"]["after"]
        self.cursors.append(after)
        if not after:
            return Reply(bound({
                "status": "completed", "root": self.root,
                "generation": 7, "account_fingerprint": "d54c50b6ad0e2edcb1f2ade3", "items": [self.items[0]], "count": 1,
                "next_after": self.items[0]["path"], "has_more": True,
            }))
        return Reply(bound({
            "status": "completed", "root": self.root,
            "generation": 7, "account_fingerprint": "d54c50b6ad0e2edcb1f2ade3", "items": [self.items[1]], "count": 1,
            "next_after": self.items[1]["path"], "has_more": False,
        }))

    def test_reviewed_revision_is_pinned_through_every_page_and_resume(self):
        revision="a"*64
        calls=[]
        pack={"ok":True,"owner_approved":True,"capabilities_available":True,
              "package":inventory.PACKAGE,"authority_revision":revision,
              "actions":[{"name":"rounder.inventory.meta"},{"name":inventory.PAGE_ACTION}]}
        def transport(route,method,payload,timeout):
            calls.append((route,dict(payload)))
            if route=="/app-bridge/capabilities":return Reply(pack)
            self.assertEqual(route,"/app-bridge/invoke-pinned")
            self.assertEqual(payload["expected_authority_revision"],revision)
            return self.transport("/app-bridge/invoke",method,payload,timeout)
        with tempfile.TemporaryDirectory() as work, patch.object(inventory,"request",side_effect=transport):
            selected=inventory.exact_inventory_revision()
            meta=inventory.wait_for_inventory(5,0.5,selected)
            with self.assertRaisesRegex(inventory.ExportError,"page limit"):
                inventory.collect(meta,Path(work),"both",1)
            before=len(calls)
            with self.assertRaisesRegex(inventory.ExportError,"capability revision"):
                inventory.collect(dict(meta,**{inventory.CONTROL_REVISION:"b"*64}),Path(work),"both",4)
            self.assertEqual(len(calls),before)
            result=inventory.collect(meta,Path(work),"both",4)
            self.assertEqual(result["entries"],2)
            self.assertEqual(self.cursors,["",self.items[0]["path"]])
            self.assertEqual(len([c for c in calls if c[0]=="/app-bridge/invoke-pinned"]),3)

    def test_changed_revision_cannot_reconcile_original_page(self):
        pack={"ok":True,"owner_approved":True,"capabilities_available":True,
              "package":inventory.PACKAGE,"authority_revision":"b"*64,
              "actions":[{"name":"rounder.inventory.meta"},{"name":inventory.PAGE_ACTION}]}
        with patch.object(inventory,"request",return_value=Reply(pack)) as transport:
            with self.assertRaisesRegex(inventory.ExportError,"capability revision"):
                inventory.status_for("rounder-export-"+"c"*32,inventory.PAGE_ACTION,authority_revision="a"*64)
            self.assertEqual(transport.call_count,1)
            self.assertEqual(transport.call_args.args[0],"/app-bridge/capabilities")

    def test_complete_json_and_csv_with_existing_control_route(self):
        with tempfile.TemporaryDirectory() as work:
            with patch.object(inventory, "request", side_effect=self.transport):
                meta = inventory.wait_for_inventory(5, 0.5)
                summary = inventory.collect(meta, Path(work), "both", 4)
            self.assertEqual(summary["status"], "complete")
            self.assertEqual(summary["entries"], 2)
            self.assertEqual(len(set(self.receipts)), 3)
            values = json.loads(Path(summary["json_path"]).read_text("utf-8"))
            self.assertEqual(values["entries"], self.items)
            with open(summary["csv_path"], newline="", encoding="utf-8") as f:
                rows = list(csv.DictReader(f))
            self.assertEqual(len(rows), 2)
            self.assertEqual(rows[1]["name"], "日本語,mod.zip")

    def test_resume_after_page_boundary_without_duplicates(self):
        with tempfile.TemporaryDirectory() as work:
            with patch.object(inventory, "request", side_effect=self.transport):
                with self.assertRaisesRegex(inventory.ExportError, "page limit"):
                    inventory.collect(self.meta, Path(work), "both", 1)
                summary = inventory.collect(self.meta, Path(work), "both", 4)
            items = json.loads(Path(summary["json_path"]).read_text("utf-8"))["entries"]
            self.assertEqual(len(items), 2)
            self.assertEqual(self.cursors, ["", self.items[0]["path"]])

    def test_status_read_only_retries_same_receipt_after_wss_errors(self):
        final = {"status": "completed", "generation": 1, "items": []}
        receipt = "rounder-export-original-123456"
        with patch.object(inventory, "request", side_effect=[
                TimeoutError("WSS lost"), ConnectionError("WSS reconnection"),
                Reply(envelope(final, receipt, "rounder.inventory.page"))]) as lookup, \
             patch.object(inventory.time, "sleep") as delay:
            state, body = inventory.status_for(receipt, "rounder.inventory.page")
        self.assertEqual(state, "completed")
        self.assertEqual(body, final)
        self.assertEqual(lookup.call_count, 3)
        self.assertEqual(delay.call_count, 2)
        for args, kwargs in lookup.call_args_list:
            self.assertEqual(args[0], "/app-bridge/operation")
            self.assertEqual(args[2]["request_id"], receipt)

    def test_only_exact_typed_signed_reads_can_supply_export_rows(self):
        action, ident = "rounder.inventory.page", "rounder-export-proof"
        body = {"status": "completed", "items": self.items, "count": 2}
        for target, key, wrong in (
            ("outer", "request_id", "another"), ("outer", "package", "other"), ("outer", "ok", 1),
            ("outer", "action", "rounder.inventory.meta"), ("outer", "status", "running"),
            ("partner", "request_id", None), ("partner", "request_id", "another"), ("partner", "package", "other"),
            ("partner", "ok", "true"), ("partner", "action", "rounder.inventory.meta"), ("partner", "status", "accepted"),
        ):
            with self.subTest(target=target,key=key,wrong=wrong):
                response = envelope(body, ident, action)
                layer = response if target == "outer" else response["result"]
                if wrong is None:
                    layer.pop(key)
                else:
                    layer[key] = wrong
                with self.assertRaises(inventory.ExportError):
                    inventory.inner(response, ident, action)
        active = envelope(body, ident, action)
        active["status"] = active["result"]["status"] = "running"
        self.assertEqual(inventory.inner(active, ident, action), ("accepted", {}))

    def test_json_uncertain_ack_is_reconciled_without_a_second_invoke(self):
        seen = []
        def transport(route, method, data, timeout):
            seen.append((route, data["request_id"]))
            self.assertEqual(method, "POST")
            if len(seen) < 3:
                return Reply({"ok": False, "package": inventory.PACKAGE, "request_id": data["request_id"],
                              "status": "outcome_unknown"})
            return Reply(envelope(self.meta, data["request_id"], "rounder.inventory.meta"))
        with patch.object(inventory, "request", side_effect=transport), patch.object(inventory.time, "sleep"):
            state, observed, receipt = inventory.call("rounder.inventory.meta")
        self.assertEqual((state, observed), ("completed", self.meta))
        self.assertEqual(seen, [("/app-bridge/invoke", receipt), ("/app-bridge/operation", receipt), ("/app-bridge/operation", receipt)])

    def test_index_failure_only_releases_reconcilable_diagnostic_not_rows(self):
        action, ident = "rounder.inventory.meta", "rounder-export-proof"
        for state, ok in (("completed", True), ("failed", False)):
            failed = envelope({"status": state}, ident, action)
            failed["ok"] = failed["result"]["ok"] = ok
            failed["result"]["result"] = dict(self.meta, status="failed", index_building=True, reason="index_error",
                                              index_error="unknownhostexception for private-host", rows=self.items)
            state, safe = inventory.inner(failed, ident, action)
            self.assertEqual((state, safe), ("failed", {"index_building": True, "reason": "index_error",
                                                         "index_error": "temporary failure in name resolution"}))

    def test_uncertain_native_page_ack_queries_original_receipt_without_replay(self):
        complete = {"status": "completed", "generation": 7,
                    "root": self.root, "items": [], "has_more": False}
        with patch.object(inventory, "request",
                          side_effect=RuntimeError("Lost native WSS acknowledgement")) as invoke, \
             patch.object(inventory, "status_for",
                          return_value=("completed", complete)) as status:
            state, body, receipt_id = inventory.call(
                "rounder.inventory.page",
                {"generation": 7, "after": "/Apps/Koikatsu/a", "format": "json"})
        self.assertEqual(state, "completed")
        self.assertIs(body, complete)
        self.assertTrue(receipt_id.startswith("rounder-export-"))
        invoke.assert_called_once()
        status.assert_called_once_with(receipt_id, "rounder.inventory.page")

    def test_transient_phone_dns_failure_recovers_without_restart(self):
        temporarily_failed = dict(self.meta,
            status="failed", reason="index_error", index_building=True,
            index_error='Unable to resolve host "www.terabox.com": No address associated with hostname',
            complete_for_index_generation=False)
        resumed = dict(self.meta, status="accepted", index_building=True,
                       complete_for_index_generation=False)
        with patch.object(inventory, "call", return_value=(
                "failed", temporarily_failed, "rounder-dns-retry-123")) as invoke, \
             patch.object(inventory, "status_for", side_effect=[
                ("accepted", resumed), ("completed", self.meta)]) as status, \
             patch.object(inventory.time, "sleep"):
            result = inventory.wait_for_inventory(20.0, 0.5)
        self.assertEqual(result["generation"], 7)
        invoke.assert_called_once()
        self.assertEqual(status.call_count, 2)

    def test_final_readback_detects_same_size_corruption_without_contacting_rounder(self):
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            with patch.object(inventory, "request", side_effect=self.transport):
                summary = inventory.collect(self.meta, folder, "both", 4)
            for kind in ("json", "csv"):
                data = Path(summary[kind + "_path"]).read_bytes()
                self.assertEqual(summary["outputs"][kind], {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()})
            target = Path(summary["json_path"])
            data = target.read_bytes()
            target.write_bytes(data.replace(b"Mods", b"XXXX", 1))
            with patch.object(inventory, "request", side_effect=AssertionError("must not dispatch")):
                with self.assertRaisesRegex(inventory.ExportError, "independent readback"):
                    inventory.collect(self.meta, folder, "json", 4)
            self.assertNotEqual(data, target.read_bytes())

    def test_resume_crash_at_both_sides_of_the_final_renames(self):
        for stop in ("manifest", "between-renames", "done"):
            with self.subTest(stop=stop), tempfile.TemporaryDirectory() as work:
                folder = Path(work)
                name = "rename" if inventory.os.name == "nt" else "link"
                writer, publish = inventory.write_checkpoint, getattr(inventory.os, name)
                def checkpoint(path, record):
                    if (stop == "manifest" and record.get("stage") == "publishing") or (stop == "done" and record.get("done")):
                        raise InterruptedError("power interrupted")
                    writer(path, record)
                def replace(path, target):
                    if stop == "between-renames" and Path(target).suffix == ".csv":
                        raise InterruptedError("power interrupted")
                    return publish(path, target)
                with patch.object(inventory, "request", side_effect=self.transport), patch.object(
                        inventory, "write_checkpoint", checkpoint), patch.object(inventory.os, name, replace):
                    with self.assertRaises(InterruptedError):
                        inventory.collect(self.meta, folder, "both", 4)
                with patch.object(inventory, "request", side_effect=AssertionError("replayed completed page")):
                    final = inventory.collect(self.meta, folder, "both", 4)
                self.assertEqual(final["entries"], 2)
                self.assertEqual(set(final["outputs"]), {"json", "csv"})
                self.assertEqual(self.cursors[-2:], ["", self.items[0]["path"]])

    def test_destination_created_after_existence_check_is_never_overwritten(self):
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            name = "rename" if inventory.os.name == "nt" else "link"
            publish = getattr(inventory.os, name)
            def collide(source, target):
                if Path(target).suffix == ".csv":
                    Path(target).write_bytes(b"owner output that must survive")
                return publish(source, target)
            with patch.object(inventory, "request", side_effect=self.transport), patch.object(inventory.os, name, collide):
                with self.assertRaisesRegex(inventory.ExportError, "independent readback"):
                    inventory.collect(self.meta, folder, "both", 4)
            self.assertEqual(next(folder.glob("*.csv")).read_bytes(), b"owner output that must survive")
            stored = json.loads(next(folder.glob("*.checkpoint.json")).read_text())
            self.assertFalse(stored["done"])
            self.assertEqual(stored["stage"], "publishing")
            with patch.object(inventory, "request", side_effect=AssertionError("conflict replayed provider call")):
                with self.assertRaises(inventory.ExportError):
                    inventory.collect(self.meta, folder, "both", 4)
            self.assertEqual(next(folder.glob("*.csv")).read_bytes(), b"owner output that must survive")

    def test_legacy_digestless_receipt_migrates_only_from_the_retained_row_log(self):
        for corrupt in (False, True):
            with self.subTest(corrupt=corrupt), tempfile.TemporaryDirectory() as work:
                folder = Path(work)
                with patch.object(inventory, "request", side_effect=self.transport):
                    first = inventory.collect(self.meta, folder, "both", 4)
                checkpoint = next(folder.glob("*.checkpoint.json"))
                old = json.loads(checkpoint.read_text(encoding="utf-8"))
                del old["summary"]["outputs"]
                old.pop("stage")
                inventory.write_checkpoint(checkpoint, old)
                if corrupt:
                    file = Path(first["csv_path"])
                    file.write_bytes(file.read_bytes().replace(b"Mods", b"MOds", 1))
                with patch.object(inventory, "request", side_effect=AssertionError("legacy proof initiated a provider call")):
                    if corrupt:
                        with self.assertRaisesRegex(inventory.ExportError, "independent readback"):
                            inventory.collect(self.meta, folder, "both", 4)
                        self.assertNotIn("outputs", json.loads(checkpoint.read_text())["summary"])
                    else:
                        result = inventory.collect(self.meta, folder, "both", 4)
                        self.assertEqual(first["outputs"], result["outputs"])

    def test_restart_reconciles_original_page_after_checkpoint_interruption(self):
        for loss in ("signed_reply", "ack"):
            with self.subTest(loss=loss), tempfile.TemporaryDirectory() as work:
                folder = Path(work)
                ids = {}
                writes = []
                reads = []
                writer = inventory.write_checkpoint
                def before_cursor(path, record):
                    if record.get("pages") == 1 and not record.get("pending_page"):
                        raise InterruptedError("power lost after local append")
                    return writer(path, record)
                def interrupted(route, method, data, timeout):
                    self.assertEqual(route, "/app-bridge/invoke", "first process cannot observe after simulated process death")
                    ident = data["request_id"]
                    ids["first"] = ident
                    writes.append(ident)
                    if loss == "ack":
                        raise KeyboardInterrupt("power lost without provider acknowledgement")
                    return self.transport(route, method, data, timeout)
                with patch.object(inventory, "request", side_effect=interrupted), patch.object(
                        inventory, "write_checkpoint", before_cursor):
                    with self.assertRaises((InterruptedError, KeyboardInterrupt)):
                        inventory.collect(self.meta, folder, "both", 4)
                saved = json.loads(next(folder.glob("*.checkpoint.json")).read_text())
                self.assertEqual(saved["pending_page"]["request_id"], ids["first"])
                self.assertEqual(saved["after"], "")
                def recovered(route, method, data, timeout):
                    if route == "/app-bridge/invoke":
                        writes.append(data["request_id"])
                        self.assertEqual(data["payload"]["after"], self.items[0]["path"],
                                         "completed/uncertain page was invoked again")
                        return self.transport(route, method, data, timeout)
                    self.assertEqual(route, "/app-bridge/operation")
                    self.assertIs(data["cancel"], False)
                    reads.append(data["request_id"])
                    return Reply(envelope({"status": "completed", "root": self.root, "generation": 7,
                        "account_fingerprint": self.meta["account_fingerprint"], "items": [self.items[0]],
                        "count": 1, "next_after": self.items[0]["path"], "has_more": True},
                        ids["first"], "rounder.inventory.page"))
                with patch.object(inventory, "request", side_effect=recovered):
                    output = inventory.collect(self.meta, folder, "both", 4)
                self.assertEqual(reads, [ids["first"]])
                self.assertEqual(len(set(writes)), 2)  # Two distinct pages, once each.
                self.assertEqual(json.loads(Path(output["json_path"]).read_text())["entries"], self.items)

    def test_unreconciled_page_stays_pending_and_never_uses_another_id(self):
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            traffic = []
            def unavailable(route, method, data, timeout):
                ident = data["request_id"]
                traffic.append((route, ident))
                return Reply({"ok": False, "package": inventory.PACKAGE, "request_id": ident, "status": "outcome_unknown"})
            with patch.object(inventory, "request", side_effect=unavailable), patch.object(inventory.time, "sleep"):
                for _ in range(2):
                    with self.assertRaises(inventory.ExportError):
                        inventory.collect(self.meta, folder, "both", 4)
            self.assertEqual(sum(route == "/app-bridge/invoke" for route, _ in traffic), 1)
            self.assertEqual(len({ident for _, ident in traffic}), 1)
            self.assertFalse(any(folder.glob("*.csv")))

    def test_parallel_collectors_do_not_touch_another_collector_checkpoint(self):
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            inside = False
            def second_collector(route, method, data, timeout):
                nonlocal inside
                if inside:
                    raise RuntimeError("another collector reached the signed transport")
                inside = True
                try:
                    with self.assertRaisesRegex(inventory.ExportError, "already collecting"):
                        inventory.collect(self.meta, folder, "both", 4)
                    return self.transport(route, method, data, timeout)
                finally:
                    inside = False
            with patch.object(inventory, "request", side_effect=second_collector), patch.object(inventory.time, "sleep"):
                result = inventory.collect(self.meta, folder, "both", 4)
            self.assertEqual(result["entries"], 2)

    def test_only_documented_metadata_fields_are_written(self):
        with tempfile.TemporaryDirectory() as work:
            folder = Path(work)
            self.items[1]["private_extension"] = {"unapproved": "not for export"}
            expected = [{name: row[name] for name in inventory.FIELDS} for row in self.items]
            with patch.object(inventory, "request", side_effect=self.transport):
                result = inventory.collect(self.meta, folder, "both", 4)
            self.assertEqual(json.loads(Path(result["json_path"]).read_text())["entries"], expected)
            self.assertNotIn("not for export", next(folder.glob("*.jsonl.part")).read_text())

    def test_wrong_row_shape_or_cursor_chain_does_not_commit_any_page(self):
        first, second = self.items
        for items in (
            [dict(first, name={"unapproved": "not for export"}), second],
            [dict(first, path=self.root + "/../Elsewhere"), second],
            [dict(first, parent="/Elsewhere"), second],
            [dict(first, size=True), second],
            [second, first, dict(second, path=self.root + "/Z", parent=self.root)],
            [first, first, second],
        ):
            with self.subTest(items=items), tempfile.TemporaryDirectory() as work:
                folder = Path(work)
                meta = dict(self.meta, entries=len(items))
                def mock_page(route, method, data, timeout):
                    return Reply(envelope({"status": "completed", "root": self.root, "generation": 7,
                        "account_fingerprint": meta["account_fingerprint"], "items": items, "count": len(items),
                        "next_after": items[-1]["path"], "has_more": False}, data["request_id"], data["action"]))
                with patch.object(inventory, "request", side_effect=mock_page):
                    with self.assertRaises(inventory.ExportError):
                        inventory.collect(meta, folder, "both", 4)
                record = json.loads(next(folder.glob("*.checkpoint.json")).read_text())
                self.assertEqual(record["entries"], 0)
                self.assertEqual(next(folder.glob("*.jsonl.part")).read_bytes(), b"")

    def test_inventory_order_matches_the_owners_sqlite_utf8_binary_cursor(self):
        names = ["😀.zip", "\ue000.zip", "日本語.zip", "a.zip"]
        owner_order = ["a.zip", "日本語.zip", "\ue000.zip", "😀.zip"]
        with sqlite3.connect(":memory:") as db:
            self.assertEqual(db.execute("PRAGMA encoding").fetchone()[0], "UTF-8")
            # Owning Java provider orders its plain SQLite TEXT path column
            # with WHERE path > ? ORDER BY path, not String.compareTo.
            db.execute("CREATE TABLE objects(path TEXT NOT NULL PRIMARY KEY)")
            db.executemany("INSERT INTO objects(path) VALUES(?)", ((self.root + "/" + n,) for n in names))
            after = ""
            for expected in [owner_order[:3], owner_order[3:]]:
                paths = [item[0] for item in db.execute("SELECT path FROM objects WHERE path > ? ORDER BY path LIMIT 3", (after,))]
                rows = [dict(self.items[1], path=path, parent=self.root) for path in paths]
                kept = inventory.project_page_rows(rows, self.root, after)
                self.assertEqual([item["path"].split("/")[-1] for item in kept], expected)
                after = kept[-1]["path"]

    def test_inventory_contract_preserves_unknown_size_and_listed_ancestor(self):
        file = dict(self.items[1], path=self.root + "/nested/unknown.bin", parent=self.root, size=-1, modified=-2000)
        self.assertEqual(inventory.project_page_rows([file], self.root, ""), [file])
        with self.assertRaises(inventory.ExportError):
            inventory.project_page_rows([dict(file, size=-2)], self.root, "")

    def test_subtree_escape_is_rejected(self):
        with tempfile.TemporaryDirectory() as work:
            def malicious(route, method, payload, timeout):
                return Reply(envelope({
                    "status": "completed", "root": self.root,
                    "generation": 7, "account_fingerprint": "d54c50b6ad0e2edcb1f2ade3", "items": [
                        {**self.items[0], "path": "/Private/other.txt"}],
                    "count": 1, "next_after": "/Private/other.txt",
                    "has_more": False,
                }, payload["request_id"], payload["action"]))
            with patch.object(inventory, "request", side_effect=malicious):
                with self.assertRaises(inventory.ExportError):
                    inventory.collect(self.meta, Path(work), "json", 2)


if __name__ == "__main__":
    unittest.main()
