#!/usr/bin/env python3
"""Exercise actual native source analysis on Control's production repository.

This verifies exact source identities and independently checks returned spans.
It measures lexical graph construction, not compiler resolution or general
software-engineering intelligence. No acquired source text enters the receipt.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import platform
import subprocess
import time
from datetime import datetime, timezone
from pathlib import Path


def sha256(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--kernel", type=Path, required=True)
    parser.add_argument("--repository", type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument("--receipt", type=Path, required=True)
    args = parser.parse_args()
    repository = args.repository.resolve()
    kernel = args.kernel.resolve()
    roots = ["android/app/src/main/java/com/asterion/control", "native/control-intelligence/src"]
    paths = subprocess.check_output(["rg", "--files", *roots], cwd=repository, text=True).splitlines()
    paths = sorted(path for path in paths if path.endswith((".java", ".rs")))
    if not paths:
        raise AssertionError("Production source enumeration returned no files")
    raw_sources = {path: (repository / path).read_bytes() for path in paths}
    sources = {path: data.decode("utf-8") for path, data in raw_sources.items()}
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=repository, text=True).strip()
    dirty = bool(subprocess.check_output(["git", "status", "--porcelain"], cwd=repository, text=True))
    request = {
        "operation": "reasoning.analyze_source",
        "requestId": "control-production-source-structure-workload",
        "files": [
            {"path": path, "language": "java" if path.endswith(".java") else "rust", "source": sources[path], "revision": revision}
            for path in paths
        ],
    }
    payload = (json.dumps({"operation": "foundation.inspect"}) + "\n" + json.dumps(request) + "\n").encode("utf-8")
    began = time.perf_counter()
    process = subprocess.run([str(kernel)], input=payload, stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True)
    elapsed = time.perf_counter() - began
    lines = process.stdout.decode("utf-8").splitlines()
    if len(lines) != 2:
        raise AssertionError(f"Expected two actual native receipts, received {len(lines)}")
    inspected, envelope = (json.loads(line) for line in lines)
    if not inspected.get("ok") or not envelope.get("ok"):
        raise AssertionError(f"Native operation failed: {inspected.get('error')} / {envelope.get('error')}")
    result = envelope["result"]
    if len(result["files"]) != len(paths):
        raise AssertionError("Native analysis omitted a submitted file")
    file_receipts = []
    symbol_ids = set()
    symbols = 0
    checked_spans = 0
    for file in result["files"]:
        path = file["path"]
        if path not in raw_sources:
            raise AssertionError(f"Native graph invented source {path}")
        raw = raw_sources[path]
        digest = sha256(raw)
        if file["source_sha256"] != digest:
            raise AssertionError(f"Source digest mismatch: {path}")
        local = {symbol["id"]: symbol for symbol in file["symbols"]}
        if len(local) != len(file["symbols"]):
            duplicates = [symbol for symbol in file["symbols"] if sum(other["id"] == symbol["id"] for other in file["symbols"]) > 1]
            raise AssertionError(f"Source symbol identity collision: {path}: {duplicates}")
        for symbol in file["symbols"]:
            if symbol["id"] in symbol_ids:
                raise AssertionError(f"Cross-file source symbol identity collision: {path}")
            symbol_ids.add(symbol["id"])
            start, end = symbol["byte_start"], symbol["byte_end"]
            if not (0 <= start < end <= len(raw)):
                raise AssertionError(f"Invalid byte range: {path}: {symbol}")
            fragment = raw[start:end].decode("utf-8")
            if symbol["name"] not in fragment:
                raise AssertionError(f"Symbol name absent from its source span: {path}: {symbol}")
            if raw[:start].count(b"\n") + 1 != symbol["line"]:
                raise AssertionError(f"Source start-line mismatch: {path}: {symbol}")
            if raw[:end].count(b"\n") + 1 != symbol["end_line"]:
                raise AssertionError(f"Source end-line mismatch: {path}: {symbol}")
            if symbol.get("parent"):
                parent = local[symbol["parent"]]
                if not (parent["byte_start"] < start and end <= parent["byte_end"]):
                    raise AssertionError(f"Parent containment mismatch: {path}: {symbol}")
            checked_spans += 1
        symbols += len(file["symbols"])
        file_receipts.append({"path": path, "sha256": digest, "bytes": len(raw), "symbols": len(file["symbols"])})
    resolutions = {name: 0 for name in ("candidate", "ambiguous", "unresolved")}
    for call in result["calls"]:
        if call["caller"] not in symbol_ids:
            raise AssertionError("Call graph caller does not refer to an observed source symbol")
        resolution = call["resolution"]
        if resolution not in resolutions:
            raise AssertionError(f"Unexpected call-resolution claim: {resolution}")
        resolutions[resolution] += 1
        for candidate in call.get("candidates", []):
            if candidate["symbol"] not in symbol_ids:
                raise AssertionError("Call graph candidate refers to an absent symbol")
    # Ensure no input was changed during the operation or verification pass.
    for path, raw in raw_sources.items():
        if (repository / path).read_bytes() != raw:
            raise AssertionError(f"Source changed during workload: {path}; rerun against a stable checkpoint")
    receipt = {
        "schema": "asterion.control.applied-source-structure-evidence/1",
        "recordedAtUtc": datetime.now(timezone.utc).isoformat(),
        "repositoryRevision": revision,
        "workingTreeDirty": dirty,
        "kernelSha256": sha256(kernel.read_bytes()),
        "nativeRuntime": inspected["result"],
        "host": {"system": platform.system(), "architecture": platform.machine()},
        "measuredScope": "fresh native process startup, runtime inspection, production source analysis and JSON receipts",
        "elapsedSeconds": elapsed,
        "filesAnalyzed": len(paths),
        "sourceBytes": sum(len(raw) for raw in raw_sources.values()),
        "symbols": symbols,
        "calls": len(result["calls"]),
        "callResolution": resolutions,
        "dependencies": len(result["dependencies"]),
        "independentChecks": {"sourceDigests": True, "utf8ByteBoundaries": True, "exactLineSpans": True, "symbolIdentities": True, "parentContainment": True, "callReferences": True, "unchangedSourceInputs": True, "symbolSpansChecked": checked_spans},
        "resultSha256": sha256(json.dumps(result, sort_keys=True, separators=(",", ":")).encode("utf-8")),
        "files": file_receipts,
        "qualification": {"lexicalAppliedWorkloadExecuted": True, "compilerCallResolutionEstablished": False, "generalEngineeringIntelligenceEstablished": False, "phonePerformanceEstablished": False},
    }
    args.receipt.parent.mkdir(parents=True, exist_ok=True)
    args.receipt.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({key: receipt[key] for key in ("filesAnalyzed", "sourceBytes", "symbols", "calls", "callResolution", "dependencies", "elapsedSeconds", "independentChecks")}, indent=2))


if __name__ == "__main__":
    main()
