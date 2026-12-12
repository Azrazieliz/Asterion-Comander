#!/usr/bin/env python3
"""Check both Android Cargo roots without building, installing or downloading.

The imported AAR is built separately before the unified Control library. A
successful resolution of the latter as a Cargo root says nothing about the
standalone AAR lockfile, including optional packages needed by its resolver.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
DRIVERS = {"wp09-aar": "shared/asterion-files/native", "control": "native/control-intelligence"}
TARGETS = {"arm64-v8a": "aarch64-linux-android", "x86_64": "x86_64-linux-android"}


def snapshot():
    inputs = {}
    for role, relative in DRIVERS.items():
        try:
            inputs[role] = {
                field: hashlib.sha256((ROOT / relative / path).read_bytes()).hexdigest()
                for field, path in (("manifestSha256", "Cargo.toml"), ("lockSha256", "Cargo.lock"))
            }
        except OSError:
            inputs[role] = None
    return inputs


def resolve(manifest, target):
    # --frozen enforces both offline and locked operation. Do not retry with
    # weaker flags or report private paths from Cargo's error stream.
    command = ["cargo", "metadata", "--frozen", "--format-version", "1",
               "--filter-platform", target, "--manifest-path", str(manifest)]
    try:
        result = subprocess.run(command, cwd=ROOT, capture_output=True, text=True, encoding="utf-8", errors="replace",
                                env=dict(os.environ, CARGO_NET_OFFLINE="true", RUSTUP_AUTO_INSTALL="0"))
    except OSError:
        return {"resolved": False, "reason": "cargo-unavailable"}
    if result.returncode:
        error = {"resolved": False, "reason": "frozen-metadata-failed", "exitCode": result.returncode}
        missing = re.search(r"no matching package named `([a-zA-Z0-9_-]+)` found", result.stderr)
        if missing:
            error.update(reason="unresolved-offline-package", package=missing.group(1))
        return error
    try:
        data = json.loads(result.stdout)
        graph = data["resolve"]
        root = graph["root"]
        nodes = graph["nodes"]
        if not (data["version"] == 1 and isinstance(root, str) and root and isinstance(nodes, list)
                and any(node["id"] == root for node in nodes)
                and any(p["id"] == root and Path(p["manifest_path"]).resolve() == manifest.resolve()
                        for p in data["packages"])):
            raise ValueError("unexpected Cargo root")
    except (ValueError, KeyError, TypeError, OSError):
        return {"resolved": False, "reason": "invalid-cargo-metadata"}
    return {"resolved": True, "nodeCount": len(nodes)}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--abis", nargs="+", choices=TARGETS, default=["arm64-v8a"])
    args = parser.parse_args(argv)
    before = snapshot()
    rows = []
    for role, relative in DRIVERS.items():
        manifest = ROOT / relative / "Cargo.toml"
        for abi in dict.fromkeys(args.abis):
            target = TARGETS[abi]
            row = {"component": role, "abi": abi, "target": target,
                   "manifest": manifest.relative_to(ROOT).as_posix()}
            if before[role] is None:
                row.update(resolved=False, reason="missing-cargo-input")
            else:
                row.update(before[role])
                row.update(resolve(manifest, target))
            rows.append(row)
    unchanged = before == snapshot()
    if not unchanged:
        # Control consumes WP09 as a path dependency. A change to either root
        # prevents certifying this pair of observations as one stable input.
        for row in rows:
            if row["resolved"]:
                row.pop("nodeCount")
                row.update(resolved=False, reason="cargo-inputs-changed")
    ok = unchanged and all(row["resolved"] for row in rows)
    print(json.dumps({
        "schema": "asterion.control.android-cargo-metadata/1",
        "scope": "Frozen Cargo metadata only. Does not verify Rust target libraries, SDK, QAIRT, licenses or packaging.",
        "inputsUnchanged": unchanged, "allMetadataResolved": ok, "results": rows,
        "nativeCompiled": False, "apkBuilt": False, "deviceExecuted": False,
    }, sort_keys=True))
    return 0 if ok else 1


if __name__ == "__main__":
    raise SystemExit(main())
