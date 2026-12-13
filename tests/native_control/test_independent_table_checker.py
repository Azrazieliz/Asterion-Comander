#!/usr/bin/env python3
"""Exercise evidence admission with inert one-pixel observations, never a detector.

The legacy option exists solely to reproduce the retained false-green baseline.
It omits the newly required outer manifest pin from that historical CLI.
"""
from __future__ import annotations

import argparse
import copy
import hashlib
import json
from pathlib import Path
import shutil
import struct
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
CHECKER = ROOT / "scripts/check_independent_table_evaluation.py"
LEGACY_UNPINNED = False


def encoded(value):
    return (json.dumps(value, sort_keys=True, separators=(",", ":")) + "\n").encode()


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


class Bundle:
    def __init__(self):
        self.temporary = tempfile.TemporaryDirectory(prefix="inert-table-checker-")
        self.root = Path(self.temporary.name)
        self.fixtures = self.root / "fixtures"
        self.fixtures.mkdir()
        for folder in ("inputs", "expected"):
            (self.fixtures / folder).mkdir()
        self.request = {"operation": "perception.layout", "source": {
            "sourceId": "inert-checker-only", "generation": 1,
            "capturedElapsedMs": 0, "nowElapsedMs": 1, "width": 1, "height": 1,
            "nativeWidth": 1, "nativeHeight": 1}, "rgb": [0, 0, 0], "query": {"kind": "table_summary"}}
        self.expected = {"mustAbstainTable": True}
        self.write("inputs/inert.json", self.request)
        self.write("expected/inert.json", self.expected)
        self.manifest = {"schema": "asterion.control.independent-table-fixtures/1", "fixtureCount": 1,
                         "provenance": "Inert checker regression; not native output or original layout evidence",
                         "fixtures": [{"id": "inert", "width": 1, "height": 1,
                                       "requestSha256": digest(self.fixtures / "inputs/inert.json"),
                                       "expectedSha256": digest(self.fixtures / "expected/inert.json"),
                                       "rgbSha256": hashlib.sha256(bytes(self.request["rgb"])).hexdigest()}]}
        self.inputs = {"schema": "asterion.control.independent-table-inputs/1",
                       "cases": [{"id": "inert", "request": self.request}]}
        pixel_hash = hashlib.sha256(struct.pack("<II", 1, 1) + bytes(self.request["rgb"])).hexdigest()
        result = {"source": {**self.request["source"], "pixelSha256": pixel_hash},
                  "document": {"available": False, "tables": [], "reason": "inert refusal",
                               "sourcePixelSha256": pixel_hash, "accessibilityTextUsed": False, "textContentRead": False},
                  "query": {"available": False}, "ocrAvailable": False,
                  "actionsAuthorized": False, "rawPixelsRetained": False}
        self.observations = {"observations": [{"id": "inert", "result": result}]}
        self.report = self.root / "report.json"
        self.manifest_pin = None

    def write(self, name, value):
        (self.fixtures / name).write_bytes(encoded(value))

    def run(self):
        self.write("manifest.json", self.manifest)
        self.write("inputs.json", self.inputs)
        observations = self.root / "observations.json"
        observations.write_bytes(encoded(self.observations))
        command = [sys.executable, "-B", str(CHECKER), "--fixtures", str(self.fixtures),
                   "--observations", str(observations), "--report", str(self.report),
                   "--source-revision", "0" * 40, "--scope", "inert checker regression only; no native execution"]
        if not LEGACY_UNPINNED:
            command += ["--fixture-manifest-sha256", self.manifest_pin or digest(self.fixtures / "manifest.json")]
        return subprocess.run(command, capture_output=True, text=True, timeout=15)

    def close(self):
        self.temporary.cleanup()


class EvidenceAdmissionTests(unittest.TestCase):
    def bundle(self):
        result = Bundle()
        self.addCleanup(result.close)
        return result

    def rejects(self, bundle):
        result = bundle.run()
        self.assertNotEqual(result.returncode, 0, "invalid evidence was reported green")
        self.assertFalse(bundle.report.exists(), "invalid evidence produced a qualification report")

    def test_valid_single_inert_case_is_compared(self):
        bundle = self.bundle()
        result = bundle.run()
        self.assertEqual(result.returncode, 0, result.stderr)
        report = json.loads(bundle.report.read_bytes())
        self.assertTrue(report["ok"])
        self.assertEqual(report["total"], 1)
        self.assertEqual(report["passed"], 1)

    def test_zero_cases_cannot_pass_vacuously(self):
        bundle = self.bundle()
        bundle.manifest.update(fixtureCount=0, fixtures=[])
        bundle.inputs["cases"] = []
        bundle.observations["observations"] = []
        for folder in ("inputs", "expected"):
            (bundle.fixtures / folder / "inert.json").unlink()
        self.rejects(bundle)

    def test_missing_expected_directory_cannot_pass_zero_of_sealed_cases(self):
        bundle = self.bundle()
        shutil.rmtree(bundle.fixtures / "expected")
        self.rejects(bundle)

    def test_manifest_schema_count_and_bound_are_required(self):
        for field, value in (("schema", "unrelated/1"), ("fixtureCount", 2), ("fixtureCount", True), ("fixtureCount", 257)):
            with self.subTest(field=field, value=value):
                bundle = self.bundle()
                bundle.manifest[field] = value
                self.rejects(bundle)

    def test_manifest_case_ids_are_unique_and_safe(self):
        for mode in ("duplicate", "unsafe"):
            with self.subTest(mode=mode):
                bundle = self.bundle()
                if mode == "duplicate":
                    bundle.manifest["fixtureCount"] = 2
                    bundle.manifest["fixtures"].append(copy.deepcopy(bundle.manifest["fixtures"][0]))
                else:
                    bundle.manifest["fixtures"][0]["id"] = "../inert"
                self.rejects(bundle)

    def test_observation_case_set_is_exact_and_unique(self):
        for mode in ("extra", "duplicate", "missing"):
            with self.subTest(mode=mode):
                bundle = self.bundle()
                row = copy.deepcopy(bundle.observations["observations"][0])
                if mode == "extra":
                    row["id"] = "unsealed"
                    bundle.observations["observations"].append(row)
                elif mode == "duplicate":
                    bundle.observations["observations"].append(row)
                else:
                    bundle.observations["observations"] = []
                self.rejects(bundle)

    def test_per_case_bytes_must_match_sealed_hashes(self):
        for folder, original in (("inputs", "request"), ("expected", "expected")):
            with self.subTest(folder=folder):
                bundle = self.bundle()
                changed = copy.deepcopy(getattr(bundle, original))
                changed["unsealedUnusedAnnotation"] = True
                bundle.write(folder + "/inert.json", changed)
                self.rejects(bundle)

    def test_manifest_dimensions_and_rgb_hash_are_bound(self):
        for field, value in (("width", 2), ("rgbSha256", "0" * 64)):
            with self.subTest(field=field):
                bundle = self.bundle()
                bundle.manifest["fixtures"][0][field] = value
                self.rejects(bundle)

    def test_input_wrapper_matches_exact_sealed_requests_and_case_set(self):
        for mode in ("request", "extra", "duplicate", "missing", "schema"):
            with self.subTest(mode=mode):
                bundle = self.bundle()
                bundle.inputs = copy.deepcopy(bundle.inputs)
                if mode == "request":
                    bundle.inputs["cases"][0]["request"]["source"]["sourceId"] = "different-input"
                elif mode in ("extra", "duplicate"):
                    row = copy.deepcopy(bundle.inputs["cases"][0])
                    if mode == "extra":
                        row["id"] = "unsealed"
                    bundle.inputs["cases"].append(row)
                elif mode == "missing":
                    bundle.inputs["cases"] = []
                else:
                    bundle.inputs["schema"] = "unrelated/1"
                self.rejects(bundle)

    def test_extra_unsealed_input_files_are_refused(self):
        bundle = self.bundle()
        bundle.write("inputs/unsealed.json", bundle.request)
        self.rejects(bundle)

    def test_outer_manifest_pin_must_match(self):
        bundle = self.bundle()
        bundle.manifest_pin = "0" * 64
        self.rejects(bundle)

    def test_existing_historical_report_is_never_overwritten(self):
        bundle = self.bundle()
        historical = b"historical evidence must remain byte-identical\n"
        bundle.report.write_bytes(historical)
        result = bundle.run()
        self.assertNotEqual(result.returncode, 0, "existing report was treated as a fresh output")
        self.assertEqual(bundle.report.read_bytes(), historical)


def main():
    global CHECKER, LEGACY_UNPINNED
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--checker", type=Path, default=CHECKER)
    parser.add_argument("--legacy-unpinned", action="store_true", help="historical baseline reproduction only")
    parser.add_argument("--receipt", type=Path)
    args = parser.parse_args()
    CHECKER = args.checker.resolve(strict=True)
    LEGACY_UNPINNED = args.legacy_unpinned
    before = digest(CHECKER)
    result = unittest.TextTestRunner(verbosity=2).run(unittest.defaultTestLoader.loadTestsFromTestCase(EvidenceAdmissionTests))
    assert digest(CHECKER) == before
    if args.receipt:
        args.receipt.parent.mkdir(parents=True, exist_ok=True)
        receipt = {"schema": "asterion.control.table-checker-evidence-admission/1", "ok": result.wasSuccessful(),
                   "checkerSha256": before, "testSha256": digest(Path(__file__)), "testsRun": result.testsRun,
                   "failures": [str(case) for case, _ in result.failures], "errors": [str(case) for case, _ in result.errors],
                   "legacyUnpinnedBaseline": LEGACY_UNPINNED,
                   "fixtureProvenance": "Inert one-pixel handcrafted objects created in temporary directories; no detector execution",
                   "originalLayoutsOrSpeechInputsRead": False, "nativeOrJavaExecuted": False,
                   "command": [sys.executable, "-B", str(Path(__file__).resolve()), *sys.argv[1:]],
                   "checkerUnchangedDuringTests": True}
        with args.receipt.open("x", encoding="utf-8") as stream:
            json.dump(receipt, stream, indent=2); stream.write("\n")
    return 0 if result.wasSuccessful() else 1


if __name__ == "__main__":
    raise SystemExit(main())
