#!/usr/bin/env python3
"""Run the actual native renewable language learner on pinned original corpora.

A grant is finite; the lifetime of the retained computation is not. Source
bytes and policy are independently pinned, held-out rows never become fitting
rows, and a model artifact is only a candidate, not an activation or general
language qualification. No network, external model, or remote execution.
"""
from __future__ import annotations

import argparse
import contextlib
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import time
import uuid


def digest(path: Path) -> str:
    sha = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            sha.update(chunk)
    return sha.hexdigest()


def json_bytes(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode("utf-8")


def local_file(root: Path, name: str) -> Path:
    if not isinstance(name, str) or Path(name).name != name or name in ("", ".", ".."):
        raise ValueError("Exact source basename required")
    target = root / name
    if target.is_symlink() or not target.is_file() or target.resolve().parent != root:
        raise ValueError("Source must be a regular file in the frozen corpus directory")
    return target


def seal_new(path: Path, value) -> str:
    """Immutable generation; a crash before pointer publication is not a commit."""
    with path.open("x", encoding="utf-8", newline="\n") as out:
        json.dump(value, out, ensure_ascii=False, separators=(",", ":"))
        out.write("\n")
        out.flush()
        os.fsync(out.fileno())
    return digest(path)


def publish_pointer(directory: Path, value):
    pending = directory / (".latest-" + uuid.uuid4().hex)
    seal_new(pending, value)
    os.replace(pending, directory / "latest.json")
    if os.name != "nt":
        fd = os.open(directory, os.O_RDONLY)
        try:
            os.fsync(fd)
        finally:
            os.close(fd)


@contextlib.contextmanager
def run_lock(directory: Path):
    with (directory / "work.lock").open("a+b") as lock:
        if os.name == "nt":
            import msvcrt
            if lock.seek(0, os.SEEK_END) == 0:
                lock.write(b"\0")
                lock.flush()
            lock.seek(0)
            msvcrt.locking(lock.fileno(), msvcrt.LK_NBLCK, 1)
        else:
            import fcntl
            fcntl.flock(lock.fileno(), fcntl.LOCK_EX | fcntl.LOCK_NB)
        yield


def source_documents(manifest: Path, language: str, memory: int):
    value = json.loads(manifest.read_text(encoding="utf-8"))
    if value.get("schema") != "asterion.control.native-original-corpus/1":
        raise ValueError("Pinned original corpus manifest required")
    references = [row for row in value["sources"] if row["language"] == language]
    if not references or set(row["partition"] for row in references) != {"fit", "selection"}:
        raise ValueError("Both original fit and protected selection files are required")
    if sum(row["partition"] == "fit" for row in references) < 2:
        raise ValueError("At least two distinct original fitting works required")
    root = manifest.parent.resolve()
    seen, works, documents = set(), set(), []
    bytes_total = lines = largest_block = 0
    for row in references:
        source = local_file(root, row["file"])
        license_file = local_file(root, row["licenseFile"])
        if digest(license_file) != row["licenseSha256"]:
            raise ValueError("Original source permission/license notice changed")
        if "readmeSha256" in row:
            attribution=local_file(root,row.get("readmeFile",row["language"]+"-README.md"))
            if digest(attribution)!=row["readmeSha256"]:raise ValueError("Original source authorship/provenance changed")
        if not row.get("license") or not row.get("sourceWork") or row["sourceWork"] in works:
            raise ValueError("Distinct attributed works and license provenance required")
        if source.stat().st_size != row["bytes"] or row["bytes"] < 1:
            raise ValueError("Original corpus size changed")
        bytes_total += row["bytes"]
        if bytes_total * 4 > memory:
            raise MemoryError("Original corpus itself exceeds native memory admission")
        original = source.read_bytes()
        pin = hashlib.sha256(original).hexdigest()
        if pin != row["sourceSha256"] or pin in seen:
            raise ValueError("Original corpus changed or overlaps another partition")
        seen.add(pin)
        works.add(row["sourceWork"])
        lines += original.count(b"\n") + 1
        previous = 0
        for match in re.finditer(rb"\r?\n\r?\n", original):
            largest_block = max(largest_block, original.count(b"\n", previous, match.end()))
            previous = match.end()
        largest_block = max(largest_block, original.count(b"\n", previous) + 1)
        documents.append({"id": row["file"], "sourceWork": row["sourceWork"], "sourceRoots": [pin],
                          "sourceSha256": pin, "partition": row["partition"], "language": language,
                          "text": original.decode("utf-8", errors="strict")})
    policy = {
        "maximumObservations": max(256, lines), "minimumFitWorks": 2, "minimumSelectionWorks": 1,
        "maximumRules": max(8192, lines * 2), "maximumLexemes": max(8192, lines * 2),
        "costScale": 1000, "minimumSelectionExactFraction": 1.0,
        "grammarLimits": {"maximumNodes": max(1024, largest_block * 4 + 16),
                          "maximumStatesPerNode": max(4096, lines),
                          "maximumCombinations": max(1_000_000, min(2**63 - 1, lines * lines)),
                          "maximumSegments": max(32, largest_block * 4 + 16),
                          "maximumTextBytes": max(65536, max(row["bytes"] for row in references))}
    }
    return documents, policy, {"bytes": bytes_total, "fitFiles": sum(d["partition"] == "fit" for d in documents),
                               "selectionFiles": sum(d["partition"] == "selection" for d in documents)}


def invoke(kernel: Path, request, timeout: int, directory: Path):
    # File-backed request and response avoid another live pipe-sized copy of
    # a large checkpoint. Temporary inputs are not the durable result.
    with tempfile.TemporaryFile(dir=directory, mode="w+", encoding="utf-8", newline="\n") as incoming, \
         tempfile.TemporaryFile(dir=directory, mode="w+", encoding="utf-8", newline="\n") as outgoing:
        json.dump(request, incoming, ensure_ascii=False, separators=(",", ":"))
        incoming.write("\n")
        incoming.flush()
        incoming.seek(0)
        execution = subprocess.run([str(kernel), "--host-continuation"], stdin=incoming, stdout=outgoing,
                                   stderr=subprocess.PIPE, timeout=timeout, check=False)
        if execution.returncode:
            raise RuntimeError(f"Native process exited {execution.returncode}: {execution.stderr[-600:].decode(errors='replace')}")
        outgoing.seek(0)
        response = json.load(outgoing)
    if response.get("ok") is not True:
        raise RuntimeError(str(response.get("error", "Native request refused"))[:600])
    return response["result"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--kernel", required=True, type=Path)
    parser.add_argument("--manifest", required=True, type=Path)
    parser.add_argument("--language", required=True)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--memory-mib", required=True, type=int)
    parser.add_argument("--work", type=int, default=4096)
    parser.add_argument("--primitive-work", type=int, default=50_000_000)
    parser.add_argument("--grants", type=int, default=1)
    parser.add_argument("--timeout-seconds", type=int, default=300)
    args = parser.parse_args()
    if not re.fullmatch(r"[a-z]{2,3}", args.language) or min(args.memory_mib,args.work,args.primitive_work,args.grants,args.timeout_seconds) < 1:
        parser.error("Explicit positive renewable physical grants and language are required")
    kernel = args.kernel.resolve(strict=True)
    manifest = args.manifest.resolve(strict=True)
    directory = args.output.resolve()
    directory.mkdir(parents=True, exist_ok=True)
    memory = args.memory_mib * 1024 * 1024
    kernel_pin = digest(kernel)
    identity = kernel.stat()
    with run_lock(directory):
        build = invoke(kernel, {"operation": "foundation.inspect"}, args.timeout_seconds, directory)
        if build.get("explicitSourceIdentityPin") is not True or build.get("sourceDirtyAtBuild") != "false":
            raise ValueError("Independently pinned clean native kernel required")
        documents, policy, extent = source_documents(manifest, args.language, memory)
        provenance = {"manifestSha256": digest(manifest), "language": args.language, "kernelSha256": kernel_pin,
                      "sourceRevision": build["controlSourceRevision"], "sourceTree": build["controlSourceTree"],
                      "nativeInputsSha256": build["controlNativeInputs"]["sha256"],
                      "policySha256": hashlib.sha256(json_bytes(policy)).hexdigest()}
        request = {"operation": "cognition.language.learn", "documents": documents, "policy": policy,
                   "limits": {"work": args.primitive_work, "read_bytes": memory, "output_bytes": memory,
                              "memory_bytes": memory, "depth": 256, "branches": args.primitive_work},
                   "grant": {"work": args.work, "primitiveWork": args.primitive_work, "memoryBytes": memory}}
        latest = directory / "latest.json"
        previous = None
        generation = 0
        if latest.exists():
            pointer = json.loads(latest.read_text(encoding="utf-8"))
            receipt_path = local_file(directory, pointer["receipt"])
            previous = digest(receipt_path)
            if previous != pointer["receiptSha256"]:
                raise ValueError("Retained corpus receipt changed")
            receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
            if receipt["provenance"] != provenance:
                raise ValueError("Original corpus, policy or native build changed")
            generation = receipt["generation"]
            if receipt["state"] != "suspended":
                print(json.dumps({"state": receipt["state"], "receiptSha256": previous, "alreadySettled": True}))
                return
            checkpoint = local_file(directory, receipt["checkpointFile"])
            if digest(checkpoint) != receipt["checkpointSha256"]:
                raise ValueError("Retained native learning cursor changed")
            request["checkpoint"] = json.loads(checkpoint.read_text(encoding="utf-8"))
        for _ in range(args.grants):
            current = kernel.stat()
            if (current.st_dev,current.st_ino,current.st_size,current.st_mtime_ns) != (identity.st_dev,identity.st_ino,identity.st_size,identity.st_mtime_ns):
                raise ValueError("Native kernel changed during the acquisition")
            started = time.monotonic()
            result = invoke(kernel, request, args.timeout_seconds, directory)
            if result.get("generalLanguageQualified") is not False or result.get("worldFactsAsserted") is not False or result.get("selectionParametersUpdated") is not False:
                raise ValueError("Acquisition returned unverified qualification or fit authority")
            generation += 1
            suffix = f"{generation:06d}-{uuid.uuid4().hex}"
            receipt = {"schema": "asterion.control.local-corpus-learning-receipt/1", "generation": generation,
                       "previousReceiptSha256": previous, "provenance": provenance, "extent": extent,
                       "state": result["state"], "phase": result["phase"], "progress": result["progress"],
                       "suspension": result.get("suspension"), "diagnostic": result.get("diagnostic"),
                       "grant": request["grant"], "wallSeconds": time.monotonic() - started,
                       "generalLanguageQualified": False, "worldFactsAsserted": False, "activationAuthorized": False}
            if result["state"] == "suspended":
                checkpoint = result["checkpoint"]
                filename = f"checkpoint-{suffix}.json"
                receipt["checkpointFile"] = filename
                receipt["checkpointSha256"] = seal_new(directory / filename, checkpoint)
                request["checkpoint"] = checkpoint
            else:
                filename = f"candidate-{suffix}.json"
                receipt["candidateFile"] = filename
                receipt["candidateSha256"] = seal_new(directory / filename, result)
            name = f"receipt-{suffix}.json"
            previous = seal_new(directory / name, receipt)
            publish_pointer(directory, {"receipt": name, "receiptSha256": previous})
            print(json.dumps({key: receipt[key] for key in ("generation", "state", "phase", "progress", "suspension", "diagnostic", "wallSeconds")}|{"receiptSha256":previous}),flush=True)
            if result["state"] != "suspended" or result.get("suspension") != "work":
                break


if __name__ == "__main__":
    main()
