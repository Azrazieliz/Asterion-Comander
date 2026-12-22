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


def source_documents(manifest: Path, language: str, memory: int, construction_profile: str | None = None):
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
        if construction_profile is not None:
            documents[-1]["constructionProfile"] = construction_profile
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


def invoke(kernel: Path, request, timeout: int, directory: Path, checkpoint: Path | None = None,
           checkpoint_sha256: str | None = None):
    # File-backed input/output avoids retaining a second checkpoint DOM in
    # Python while native owns its memory. Stream the immutable exact JSON
    # checkpoint into the request, verifying every byte before child launch.
    if (checkpoint is None) != (checkpoint_sha256 is None) or "checkpoint" in request:
        raise ValueError("Exact file-backed native checkpoint and digest required")
    with tempfile.TemporaryFile(dir=directory, mode="w+", encoding="utf-8", newline="\n") as incoming, \
         tempfile.TemporaryFile(dir=directory, mode="w+", encoding="utf-8", newline="\n") as outgoing:
        if checkpoint is None:
            json.dump(request, incoming, ensure_ascii=False, separators=(",", ":"))
        else:
            incoming.write("{")
            for index, (key, value) in enumerate(request.items()):
                if index:
                    incoming.write(",")
                json.dump(key, incoming, ensure_ascii=False)
                incoming.write(":")
                json.dump(value, incoming, ensure_ascii=False, separators=(",", ":"))
            incoming.write(',"checkpoint":' if request else '"checkpoint":')
            actual = hashlib.sha256()
            with checkpoint.open("r", encoding="utf-8", newline="") as original:
                chunk = original.read(1024 * 1024)
                if not chunk:
                    raise ValueError("Empty retained native checkpoint")
                while chunk:
                    following = original.read(1024 * 1024)
                    actual.update(chunk.encode("utf-8"))
                    # seal_new writes one compact JSON record plus its LF.
                    # Keep that LF in the verified file digest but not in the
                    # embedded object: the native CLI is line framed.
                    if not following:
                        if not chunk.endswith("\n"):
                            raise ValueError("Retained checkpoint lacks canonical line terminator")
                        chunk = chunk[:-1]
                    if "\n" in chunk or "\r" in chunk:
                        raise ValueError("Retained checkpoint is not a single compact JSON record")
                    incoming.write(chunk)
                    chunk = following
            if actual.hexdigest() != checkpoint_sha256:
                raise ValueError("Retained native learning cursor changed during streaming")
            incoming.write("}")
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


def retained_receipt(directory: Path, expected: str | None = None):
    pointer = json.loads(local_file(directory, "latest.json").read_text(encoding="utf-8"))
    receipt_path = local_file(directory, pointer["receipt"])
    receipt_sha = digest(receipt_path)
    if receipt_sha != pointer["receiptSha256"] or (expected is not None and receipt_sha != expected):
        raise ValueError("Retained corpus receipt changed")
    receipt = json.loads(receipt_path.read_text(encoding="utf-8"))
    if receipt.get("schema") != "asterion.control.local-corpus-learning-receipt/1":
        raise ValueError("Original native acquisition receipt required")
    return receipt_sha, receipt


def retained_checkpoint(directory: Path, receipt):
    checkpoint = local_file(directory, receipt["checkpointFile"])
    if digest(checkpoint) != receipt["checkpointSha256"]:
        raise ValueError("Retained native learning cursor changed")
    return checkpoint


def fork_candidate(parent: Path, expected: str, provenance, directory: Path):
    # A successor never mutates the predecessor, and cannot change the
    # original corpus or held-out criteria. Native checkpoint validation
    # independently rejects an incompatible successor before publication.
    parent = parent.resolve(strict=True)
    if parent == directory or parent in directory.parents or directory in parent.parents:
        raise ValueError("Independent successor directory required")
    receipt_sha, receipt = retained_receipt(parent, expected)
    if receipt.get("state") != "suspended" or receipt.get("activationAuthorized") is not False:
        raise ValueError("Only a non-activated suspended original acquisition can be forked")
    old = receipt["provenance"]
    for field in ("manifestSha256", "language", "policySha256", "constructionProfile"):
        if old.get(field) != provenance.get(field):
            raise ValueError("Fork cannot change original corpus, language or acceptance policy")
    if old.get("kernelSha256") == provenance.get("kernelSha256"):
        raise ValueError("Unchanged kernel must resume its original directory")
    checkpoint = retained_checkpoint(parent, receipt)
    origin = {"receiptSha256": receipt_sha, "checkpointSha256": receipt["checkpointSha256"],
              "provenance": old, "generation": receipt["generation"], "progress": receipt["progress"],
              "scope": "independent successor; native checkpoint compatibility required; no activation"}
    return checkpoint, origin


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--kernel", required=True, type=Path)
    parser.add_argument("--manifest", required=True, type=Path)
    parser.add_argument("--language", required=True)
    parser.add_argument("--output", required=True, type=Path)
    parser.add_argument("--memory-mib", required=True, type=int)
    parser.add_argument("--construction-profile", choices=("source-tree-v1","relational-attachments-v1","relational-adjacent-attachments-v2"),
                        help="Explicit new original-source construction profile; omitted keeps the prior default")
    parser.add_argument("--work", type=int, default=4096)
    parser.add_argument("--checkpoint-after-sources", action="store_true",
                        help="Durably checkpoint original alignment before first grammar allocation")
    parser.add_argument("--primitive-work", type=int, default=50_000_000)
    parser.add_argument("--grants", type=int, default=1)
    parser.add_argument("--timeout-seconds", type=int, default=300)
    parser.add_argument("--fork-from", type=Path, help="Explicit independent successor of a suspended native corpus run")
    parser.add_argument("--parent-receipt-sha256", help="Exact immutable predecessor receipt, required with --fork-from")
    args = parser.parse_args()
    if not re.fullmatch(r"[a-z]{2,3}", args.language) or min(args.memory_mib,args.work,args.primitive_work,args.grants,args.timeout_seconds) < 1:
        parser.error("Explicit positive renewable physical grants and language are required")
    if (args.fork_from is None) != (args.parent_receipt_sha256 is None) or (
            args.parent_receipt_sha256 is not None and not re.fullmatch(r"[a-f0-9]{64}", args.parent_receipt_sha256)):
        parser.error("Fork requires both predecessor directory and exact receipt digest")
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
        documents, policy, extent = source_documents(manifest, args.language, memory, args.construction_profile)
        provenance = {"manifestSha256": digest(manifest), "language": args.language, "kernelSha256": kernel_pin,
                      "sourceRevision": build["controlSourceRevision"], "sourceTree": build["controlSourceTree"],
                      "nativeInputsSha256": build["controlNativeInputs"]["sha256"],
                      "policySha256": hashlib.sha256(json_bytes(policy)).hexdigest()}
        if args.construction_profile is not None:
            provenance["constructionProfile"] = args.construction_profile
        request = {"operation": "cognition.language.learn", "documents": documents, "policy": policy,
                   "limits": {"work": args.primitive_work, "read_bytes": memory, "output_bytes": memory,
                              "memory_bytes": memory, "depth": 256, "branches": args.primitive_work},
                   "grant": {"work": args.work, "primitiveWork": args.primitive_work, "memoryBytes": memory}}
        if args.checkpoint_after_sources:
            request["grant"]["checkpointAfterSources"] = True
        latest = directory / "latest.json"
        previous = None
        generation = 0
        forked_from = None
        checkpoint_path = None
        checkpoint_pin = None
        if latest.exists():
            if args.fork_from is not None:
                raise ValueError("A published successor must resume its own exact provenance")
            previous, receipt = retained_receipt(directory)
            if receipt["provenance"] != provenance:
                raise ValueError("Original corpus, policy or native build changed")
            generation = receipt["generation"]
            forked_from = receipt.get("forkedFrom")
            if receipt["state"] != "suspended":
                print(json.dumps({"state": receipt["state"], "receiptSha256": previous, "alreadySettled": True}))
                return
            checkpoint_path = retained_checkpoint(directory, receipt)
            checkpoint_pin = receipt["checkpointSha256"]
        elif args.fork_from is not None:
            checkpoint_path, forked_from = fork_candidate(args.fork_from, args.parent_receipt_sha256, provenance, directory)
            checkpoint_pin = forked_from["checkpointSha256"]
            previous = forked_from["receiptSha256"]
        for _ in range(args.grants):
            current = kernel.stat()
            if (current.st_dev,current.st_ino,current.st_size,current.st_mtime_ns) != (identity.st_dev,identity.st_ino,identity.st_size,identity.st_mtime_ns):
                raise ValueError("Native kernel changed during the acquisition")
            started = time.monotonic()
            result = invoke(kernel, request, args.timeout_seconds, directory, checkpoint_path, checkpoint_pin)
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
            if forked_from is not None:
                receipt["forkedFrom"] = forked_from
                if result["progress"].get("totalWork", -1) < forked_from["progress"]["totalWork"]:
                    raise ValueError("Successor lost committed original-source work")
            if result["state"] == "suspended":
                checkpoint = result.pop("checkpoint")
                filename = f"checkpoint-{suffix}.json"
                receipt["checkpointFile"] = filename
                checkpoint_path = directory / filename
                checkpoint_pin = seal_new(checkpoint_path, checkpoint)
                receipt["checkpointSha256"] = checkpoint_pin
                del checkpoint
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
