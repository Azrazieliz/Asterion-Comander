#!/usr/bin/env python3
"""Archive raw engineering evidence without changing its recoverable bytes."""
from __future__ import annotations

import argparse
import gzip
import hashlib
import io
import json
from pathlib import Path


SUFFIXES = (".checkpoint.json", "-checkpoint.json", ".search-checkpoint.json",
            ".calls.json", ".events.jsonl", "-call.json", "-probe.jsonl")


def sha(value):
    return hashlib.sha256(value).hexdigest()


def archive_bytes(value):
    buffer = io.BytesIO()
    with gzip.GzipFile(filename="", mode="wb", fileobj=buffer, compresslevel=9, mtime=0) as stream:
        stream.write(value)
    result = buffer.getvalue()
    if gzip.decompress(result) != value:
        raise AssertionError("Evidence archive changed original bytes")
    return result


def update_references(value, archived):
    changed = False
    if isinstance(value, list):
        for item in value:
            changed = update_references(item, archived) or changed
    elif isinstance(value, dict):
        if isinstance(value.get("path"), str) and value["path"] in archived:
            row = archived[value["path"]]
            if "sha256" in value and value["sha256"] != row["sourceSha256"]:
                raise ValueError(f"Reference digest does not identify original evidence: {value['path']}")
            value.update({"path": row["archivePath"], "encoding": "gzip",
                          "sha256": row["archiveSha256"], "uncompressedSha256": row["sourceSha256"],
                          "uncompressedBytes": row["sourceBytes"], "archiveBytes": row["archiveBytes"]})
            changed = True
        for item in value.values():
            changed = update_references(item, archived) or changed
    return changed


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--directory", type=Path, default=Path(__file__).parent / "evidence" / "engineering")
    args = parser.parse_args()
    manifest_path = args.directory / "pro02-evidence-archives.json"
    manifest = json.loads(manifest_path.read_text()) if manifest_path.exists() else {
        "schema": "asterion.control.engineering-evidence-archives/1", "encoding": "gzip",
        "gzipMtime": 0, "gzipFilename": "", "compressionLevel": 9,
        "originalBytesRecoverable": True, "artifacts": []}
    archived = {row["sourcePath"]: row for row in manifest["artifacts"]}
    originals = [p for p in sorted(args.directory.iterdir()) if p.is_file() and p.name.endswith(SUFFIXES)]
    for path in originals:
        original = path.read_bytes()
        encoded = archive_bytes(original)
        target = path.with_name(path.name + ".gz")
        if target.exists() and target.read_bytes() != encoded:
            raise ValueError(f"An immutable archive already exists; choose a new evidence name: {target}")
        target.write_bytes(encoded)
        archived[path.name] = {"sourcePath": path.name, "archivePath": target.name,
            "sourceSha256": sha(original), "archiveSha256": sha(encoded),
            "sourceBytes": len(original), "archiveBytes": len(encoded)}
    for path in sorted(args.directory.glob("*.json")):
        if path in originals or path == manifest_path:
            continue
        report = json.loads(path.read_text())
        if update_references(report, archived):
            path.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    manifest["artifacts"] = [archived[name] for name in sorted(archived)]
    manifest_path.write_text(json.dumps(manifest, indent=2) + "\n")
    for path in originals:
        path.unlink()
    print(json.dumps({"artifacts": len(archived),
        "originalBytes": sum(row["sourceBytes"] for row in archived.values()),
        "archiveBytes": sum(row["archiveBytes"] for row in archived.values())}))


if __name__ == "__main__":
    main()
