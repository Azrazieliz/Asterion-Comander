#!/usr/bin/env python3
"""Collect an owner-approved Rounder TeraBox subtree through existing Control.

This is a CLIENT of the installed Control app, not a second phone controller.
Uses existing paired native WSS/LAN adapter and the already-present signed
AppBridge protocol. Only JSON/CSV metadata leaves Rounder; media is never read.

Before use: in Rounder, choose a TeraBox folder and approve 30-minute inventory
access; in Control, locally approve Rounder under app integrations.
Run from the original Asterion Control Windows Python environment:
  python scripts/export_rounder_inventory_20261122.py --format both

The export stays on the owner's PC, not in GitHub or ChatGPT messages.
"""
from __future__ import annotations

import argparse
import csv
import errno
import hashlib
import io
import json
import os
import re
import stat
import sys
import time
import uuid
from contextlib import contextmanager
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))
from asterion_remote.phone_bridge import request

PACKAGE = "com.openlocal.office"
APPROVAL_HINT = (
    "Approve Rounder in Control > Asterion app integrations > Manage app access; "
    "then in Rounder select a TeraBox folder > Allow Control inventory (30 min)."
)
FIELDS = ("path", "parent", "name", "type", "folder", "size", "modified", "md5")
PAGE_ACTION = "rounder.inventory.page"
REQUEST_ID = re.compile(r"rounder-export-[0-9a-f]{32}")
AUTHORITY_REVISION = re.compile(r"[0-9a-f]{64}")
CONTROL_REVISION = "_control_authority_revision"


class ExportError(RuntimeError):
    pass


class UncertainLookup(ExportError):
    """The bound Control envelope has no usable provider receipt yet."""


def inner(response: dict, receipt_id: str, action: str) -> tuple[str, dict]:
    """Accept inventory only from the originally requested, signed operation."""
    if (action not in ("rounder.inventory.meta", "rounder.inventory.page") or
            not isinstance(response, dict) or response.get("package") != PACKAGE or
            response.get("request_id") != receipt_id or response.get("action", action) != action):
        raise ExportError("Control inventory receipt did not match the original request")
    partner = response.get("result")
    if (response.get("ok") is False and response.get("status") == "outcome_unknown"
            and partner is None):
        raise UncertainLookup("Original inventory operation has no usable acknowledgement yet")
    if (not isinstance(partner, dict) or partner.get("request_id") != receipt_id or
            partner.get("package", PACKAGE) != PACKAGE or partner.get("action", action) != action or
            type(partner.get("ok")) is not bool or response.get("ok") is not partner["ok"] or
            not isinstance(partner.get("status"), str) or response.get("status") != partner["status"]):
        raise ExportError("Missing or conflicting signed inventory receipt: " + APPROVAL_HINT)
    state, body = partner["status"], partner.get("result")
    if state in ("accepted", "queued", "running", "in_progress") and partner["ok"]:
        return "accepted", {}  # Progress is not inventory output.
    if state == "completed" and partner["ok"] and isinstance(body, dict):
        actual = body.get("status")
        if actual == "completed":
            return "completed", body
        if actual in ("accepted", "queued", "running", "in_progress"):
            return "accepted", {}
    if (action == "rounder.inventory.meta" and isinstance(body, dict) and body.get("status") == "failed"
            and ((state == "completed" and partner["ok"]) or (state == "failed" and not partner["ok"]))
            and body.get("reason") == "index_error"):
        # An authorized indexer failure may be reconciled; never produce rows
        # or allow arbitrary provider text from a failed read into the export.
        detail = body.get("index_error", "")
        transient = isinstance(detail, str) and any(x in detail.lower() for x in (
            "unable to resolve host", "unknownhostexception", "temporary failure in name resolution",
            "no address associated with hostname"))
        return "failed", {"reason": "index_error", "index_building": body.get("index_building") is True,
                          "index_error": "temporary failure in name resolution" if transient else "provider index error"}
    raise ExportError("Partner did not confirm the requested inventory output: " + APPROVAL_HINT)


def exact_inventory_revision() -> str:
    """Discover the actual signed Rounder actions, not a local declaration."""
    try:
        pack = request("/app-bridge/capabilities", "POST", {"package": PACKAGE}, timeout=8.0).json()
    except Exception as exc:
        raise ExportError("Signed Rounder capability pack unavailable") from exc
    if not isinstance(pack, dict) or pack.get("package") != PACKAGE or any(
            pack.get(key) is not True for key in ("ok", "owner_approved", "capabilities_available")):
        raise ExportError("Rounder signed inventory capability is not currently approved")
    revision, actions = pack.get("authority_revision"), pack.get("actions")
    if (not isinstance(revision, str) or not AUTHORITY_REVISION.fullmatch(revision) or
            not isinstance(actions, list) or not all(isinstance(item, dict) for item in actions) or
            any(sum(item.get("name") == name for item in actions) != 1
                for name in ("rounder.inventory.meta", PAGE_ACTION))):
        raise ExportError("Rounder did not publish the exact inventory capability pair")
    return revision


def require_inventory_revision(expected: str) -> None:
    if not isinstance(expected, str) or not AUTHORITY_REVISION.fullmatch(expected) or exact_inventory_revision() != expected:
        raise ExportError("Original signed Rounder capability revision changed; existing export preserved")


def call(action: str, payload: dict | None = None, *, receipt_id: str | None = None,
         authority_revision: str | None = None) -> tuple[str, dict, str]:
    if action not in ("rounder.inventory.meta", PAGE_ACTION):
        raise ExportError("Not a read-only inventory action")
    if receipt_id is None:
        receipt_id = "rounder-export-" + uuid.uuid4().hex
    if not REQUEST_ID.fullmatch(receipt_id):
        raise ExportError("Invalid inventory operation ID")
    body = {
        "package": PACKAGE, "action": action,
        "request_id": receipt_id, "payload": payload or {},
    }
    # The current CLI always supplies the reviewed signed revision; preserve
    # compatibility for earlier direct clients without silently upgrading an
    # existing unpinned checkpoint into that reviewed identity.
    route = "/app-bridge/invoke"
    if authority_revision is not None:
        if not isinstance(authority_revision, str) or not AUTHORITY_REVISION.fullmatch(authority_revision):
            raise ExportError("Invalid signed Rounder capability revision")
        body["expected_authority_revision"] = authority_revision
        route = "/app-bridge/invoke-pinned"
    # Never automatically replay an uncertain POST, including a read-only one.
    try:
        result = request(route, "POST", body, timeout=11.0).json()
    except Exception:
        result = None
    if result is not None:
        try:
            status, response = inner(result, receipt_id, action)
        except UncertainLookup:
            pass
        else:
            return status, response, receipt_id
    try:
        status, response = status_for(receipt_id, action, authority_revision=authority_revision) if authority_revision is not None else status_for(receipt_id, action)
    except ExportError as exc:
        raise ExportError("Inventory action needs reconciliation; original receipt " + receipt_id) from exc
    return status, response, receipt_id


def status_for(receipt_id: str, action: str, *, authority_revision: str | None = None) -> tuple[str, dict]:
    # Read-only status queries can be retried; the original call never is.
    for attempt in range(4):
        if authority_revision is not None:
            require_inventory_revision(authority_revision)
        try:
            response = request("/app-bridge/operation", "POST",
                               {"package": PACKAGE, "request_id": receipt_id, "cancel": False}, timeout=10.0).json()
            return inner(response, receipt_id, action)
        except UncertainLookup:
            pass
        except ExportError:
            raise
        except Exception:
            pass
        if attempt + 1 < 4:
            time.sleep(min(2.0 ** attempt, 3.0))
    raise ExportError("Operation status unknown after four read-only probes; original receipt " + receipt_id)


def wait_for_inventory(max_wait: float, interval: float, authority_revision: str | None = None) -> dict:
    state, meta, receipt = call("rounder.inventory.meta", authority_revision=authority_revision) if authority_revision is not None else call("rounder.inventory.meta")
    start = time.monotonic()

    def retryable_index_error() -> bool:
        # A TeraBox DNS outage can leave the existing pending-page index marked
        # failed even after connectivity returns. Status queries trigger the
        # signed Rounder provider's resumable selected-subtree retry.
        if state != "failed" or meta.get("reason") != "index_error":
            return False
        detail = str(meta.get("index_error", "")).lower()
        return bool(meta.get("index_building")) and any(
            marker in detail for marker in (
                "unable to resolve host", "unknownhostexception",
                "temporary failure in name resolution",
                "no address associated with hostname",
            )
        )

    while state == "accepted" or retryable_index_error():
        if time.monotonic() - start >= max_wait:
            detail = str(meta.get("index_error") or meta.get("reason") or state)
            raise ExportError(
                "Selected-folder inventory not yet complete (bounded retry): "
                + detail[:180] + "; receipt " + receipt
            )
        time.sleep(interval)
        state, meta = status_for(receipt, "rounder.inventory.meta", authority_revision=authority_revision) if authority_revision is not None else status_for(receipt, "rounder.inventory.meta")
    if state != "completed" or meta.get("complete_for_index_generation") is not True:
        raise ExportError("Index is not complete: " + str(meta.get("index_error") or meta.get("reason", state)))
    if type(meta.get("generation")) is not int or meta["generation"] < 1:
        raise ExportError("Index generation missing")
    if not str(meta.get("root", "")).startswith("/"):
        raise ExportError("Approved directory missing")
    if not re.fullmatch(r"[0-9a-f]{24}", str(meta.get("account_fingerprint", ""))):
        raise ExportError("Account identity fingerprint missing")
    return dict(meta, **{CONTROL_REVISION: authority_revision}) if authority_revision is not None else meta


def default_directory() -> Path:
    # Original PC's C: is space constrained. Prefer D: without altering files.
    drive = Path("D:/")
    if os.name == "nt" and drive.exists():
        return drive / "AsterionControl" / "exports" / "rounder"
    return Path(os.getenv("LOCALAPPDATA", str(Path.home()))) / "AsterionControl" / "exports" / "rounder"


def safe_cell(value: object) -> str:
    text = "" if value is None else str(value)
    # Prevent spreadsheet formula evaluation without changing canonical JSON.
    if text.lstrip().startswith(("=", "+", "-", "@")) or text[:1] in ("\t", "\r", "\n"):
        return "'" + text
    return text


def write_checkpoint(path: Path, value: dict) -> None:
    temp = path.with_suffix(path.suffix + ".tmp")
    with temp.open("w", encoding="utf-8") as dest:
        json.dump(value, dest, ensure_ascii=False, indent=2)
        dest.flush()
        os.fsync(dest.fileno())
    temp.replace(path)


def file_receipt(path: Path) -> dict:
    if path.is_symlink() or not path.is_file():
        raise ExportError("A local export artifact is missing or is not a regular file")
    digest = hashlib.sha256()
    size = 0
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
            size += len(chunk)
    return {"bytes": size, "sha256": digest.hexdigest()}


def checked_outputs(summary: dict, finals: dict, wanted: tuple, *, already_checked: bool = False) -> dict:
    proofs = summary.get("outputs")
    if not isinstance(proofs, dict) or any(kind not in proofs for kind in wanted):
        raise ExportError("No recorded integrity proof for the requested format")
    result = dict(summary, outputs={})
    for kind, path in finals.items():
        result[kind + "_path"] = None
        if kind in wanted:
            if not already_checked and file_receipt(path) != proofs[kind]:
                raise ExportError("Final " + kind.upper() + " failed independent readback; existing files were preserved")
            result["outputs"][kind] = proofs[kind]
            result[kind + "_path"] = str(path)
    return result


def finish_publication(checkpoint: Path, record: dict, staged: dict, finals: dict, *, prepared: bool = False) -> dict:
    summary = record["summary"]
    proofs = summary.get("outputs")
    if not isinstance(proofs, dict) or not proofs or not proofs.keys() <= finals.keys():
        raise ExportError("Incomplete publication manifest")
    # Use only the scoped paths derived by this process, never paths from the
    # checkpoint. A final whose bytes no longer match is an owner conflict.
    for kind, expected in proofs.items():
        target = finals[kind]
        if target.exists() or target.is_symlink():
            continue  # Checked below. Never replace an already-present output.
        if not prepared and file_receipt(staged[kind]) != expected:
            raise ExportError("Staged " + kind.upper() + " differs from the publication manifest")
        try:
            if os.name == "nt":
                # Windows rename fails rather than replacing an existing target.
                os.rename(staged[kind], target)
            else:
                # On POSIX, rename would replace a file created after the
                # existence check above. Hard-link first: both paths share a
                # directory/filesystem, and creation fails if the name exists.
                os.link(staged[kind], target)
        except FileExistsError:
            pass  # Another publisher or the owner won. Verify; never overwrite.
    result = checked_outputs(summary, finals, tuple(proofs))
    write_checkpoint(checkpoint, dict(record, stage="published", done=True, summary=result))
    if os.name != "nt":
        for kind in proofs:
            try:
                if staged[kind].samefile(finals[kind]):
                    staged[kind].unlink()
            except OSError:
                pass  # A harmless staging link cannot invalidate confirmed finals.
    return result


def legacy_proofs(source: Path, scope: str, generation: int, account: str, expected: int, kinds: tuple) -> dict:
    # Old successful exports retained exact JSONL but no output digest. Recreate
    # only the byte fingerprints from that independent log; never bless a final
    # just because it exists, or repeat a signed provider request for this.
    if source.is_symlink() or not source.is_file():
        raise ExportError("Legacy export lacks its retained JSONL; no output was accepted")
    digests = {kind: hashlib.sha256() for kind in kinds}
    sizes = dict.fromkeys(kinds, 0)
    def feed(kind, data):
        if kind in digests:
            digests[kind].update(data)
            sizes[kind] += len(data)
    def row(fields):
        out = io.StringIO(newline="")
        csv.writer(out).writerow(fields)
        return out.getvalue().encode("utf-8")
    feed("csv", row(FIELDS))
    prefix = ('{"schema":"rounder-inventory-v1","root":' + json.dumps(scope, ensure_ascii=False) +
              ',"generation":' + str(generation) + ',"account_fingerprint":' + json.dumps(account) + ',"entries":[')
    feed("json", prefix.encode("utf-8"))
    count = 0
    with source.open(encoding="utf-8") as log:
        for line in log:
            if not line.strip():
                continue
            feed("json", (("," if count else "") + line.rstrip("\n")).encode("utf-8"))
            if "csv" in digests:
                item = json.loads(line)
                feed("csv", row(safe_cell(item[k]) for k in FIELDS))
            count += 1
    if count != expected:
        raise ExportError("Retained staging entries do not match the saved inventory")
    feed("json", ("]}" + os.linesep).encode("utf-8"))
    return {k: {"bytes": sizes[k], "sha256": digests[k].hexdigest()} for k in kinds}


@contextmanager
def export_lock(path: Path):
    # The lock file stays; only the OS-owned handle is the lock. A process
    # crash closes it so the next run can reconcile the saved page.
    if path.is_symlink():
        raise ExportError("Inventory lock is not a regular file")
    fd = os.open(path, os.O_CREAT | os.O_RDWR | getattr(os, "O_NOFOLLOW", 0), 0o600)
    try:
        if not stat.S_ISREG(os.fstat(fd).st_mode):
            raise ExportError("Inventory lock is not a regular file")
        try:
            if os.name == "nt":
                import msvcrt
                msvcrt.locking(fd, msvcrt.LK_NBLCK, 1)
            else:
                import fcntl
                fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except OSError as exc:
            if exc.errno not in (errno.EACCES, errno.EAGAIN, errno.EDEADLK):
                raise
            raise ExportError("Another process is already collecting this inventory") from exc
        yield
    finally:
        os.close(fd)


def collect(metadata: dict, directory: Path, formats: str, max_pages: int) -> dict:
    fingerprint = hashlib.sha256(
        (metadata["account_fingerprint"] + "|" + metadata["root"] + "|" + str(metadata["generation"])).encode("utf-8")
    ).hexdigest()[:20]
    directory.mkdir(parents=True, exist_ok=True)
    stem = directory / ("rounder-" + fingerprint)
    with export_lock(Path(str(stem) + ".lock")):
        return _collect(metadata, stem, formats, max_pages)


def project_page_rows(items: list, scope: str, after: str) -> list:
    prefix = scope.rstrip("/") + "/"
    rows = []
    # The owning provider's path > ? ORDER BY path uses a bare SQLite
    # TEXT column (UTF-8 BINARY), not Android/Java UTF-16 String ordering.
    previous = after.encode("utf-8")
    for item in items:
        if not isinstance(item, dict) or any(key not in item for key in FIELDS):
            raise ExportError("Incomplete inventory metadata row")
        path = item["path"]
        if (not isinstance(path, str) or not path.startswith(prefix)
                or any(part in ("", ".", "..") for part in path[len(prefix):].split("/"))
                or "\x00" in path):
            raise ExportError("Escaped granted TeraBox subtree")
        try:
            path_key = path.encode("utf-8")
        except UnicodeError as exc:
            raise ExportError("Inventory path is not representable in the owner's UTF-8 index") from exc
        if path_key <= previous:
            raise ExportError("Inventory page repeated a path or returned unordered rows")
        # Rounder's index stores the listed ancestor, which need not be the
        # immediate parent, and retains -1 when the provider did not know size.
        parent, size, modified = item["parent"], item["size"], item["modified"]
        if (not isinstance(parent, str) or (parent != scope and not parent.startswith(prefix))
                or not path.startswith(parent.rstrip("/") + "/") or (parent != "/" and parent.endswith("/"))
                or not isinstance(item["name"], str) or not isinstance(item["type"], str)
                or type(item["folder"]) is not bool
                or (size is not None and (type(size) is not int or size < -1))
                or (modified is not None and type(modified) is not int)
                or (item["md5"] is not None and not isinstance(item["md5"], str))):
            raise ExportError("Inventory metadata row has a mismatched parent or invalid field type")
        rows.append({key: item[key] for key in FIELDS})
        previous = path_key
    return rows


def _collect(metadata: dict, stem: Path, formats: str, max_pages: int) -> dict:
    scope_root = metadata["root"]
    generation = metadata["generation"]
    account = metadata["account_fingerprint"]
    revision = metadata.get(CONTROL_REVISION)
    if revision is not None and (not isinstance(revision, str) or not AUTHORITY_REVISION.fullmatch(revision)):
        raise ExportError("Invalid signed Rounder capability revision")
    revision_binding = {CONTROL_REVISION: revision} if revision is not None else {}
    jsonl_part = Path(str(stem) + ".jsonl.part")
    csv_part = Path(str(stem) + ".csv.part")
    checkpoint = Path(str(stem) + ".checkpoint.json")
    final_json = Path(str(stem) + ".json")
    final_csv = Path(str(stem) + ".csv")
    finals = {"json": final_json, "csv": final_csv}
    staged = {"json": Path(str(final_json) + ".tmp"), "csv": csv_part}
    wanted = ("json", "csv") if formats == "both" else (formats,)
    if any(kind not in finals for kind in wanted):
        raise ExportError("Invalid export format")
    done = False
    if checkpoint.exists():
        stored = json.loads(checkpoint.read_text(encoding="utf-8"))
        if (stored.get("root") != scope_root or
                stored.get("generation") != generation or
                stored.get("account_fingerprint") != account):
            raise ExportError("Checkpoint belongs to another root or index generation")
        if stored.get(CONTROL_REVISION) != revision:
            raise ExportError("Checkpoint belongs to another or unpinned signed Rounder capability revision; existing export preserved")
        if stored.get("done") is True:
            summary = stored["summary"]
            if "outputs" not in summary:
                kinds = tuple(kind for kind in finals if summary.get(kind + "_path"))
                proofs = legacy_proofs(jsonl_part, scope_root, generation, account, summary["entries"], kinds)
                summary = checked_outputs(dict(summary, outputs=proofs), finals, kinds)
                write_checkpoint(checkpoint, dict(stored, stage="published", summary=summary))
            return checked_outputs(summary, finals, wanted)
        if stored.get("stage") == "publishing":
            return checked_outputs(finish_publication(checkpoint, stored, staged, finals), finals, wanted, already_checked=True)
        done = stored.get("pages_complete") is True
        if not jsonl_part.is_file() or not csv_part.is_file():
            raise ExportError("Checkpoint exists but one staging file is missing")
        # A crash after an append but before the checkpoint must not duplicate
        # entries on resume. Restore the last fully committed byte offsets.
        for file_path, key in ((jsonl_part, "jsonl_bytes"), (csv_part, "csv_bytes")):
            last = stored.get(key)
            if not isinstance(last, int) or last < 0 or file_path.stat().st_size < last:
                raise ExportError("Cannot safely resume an incomplete staging file")
            with file_path.open("r+b") as file_handle:
                file_handle.truncate(last)
        cursor = stored["after"]
        count = stored["entries"]
        pages = stored["pages"]
    else:
        if jsonl_part.exists() or csv_part.exists():
            raise ExportError("Unrecognized partial inventory exists; owner review required")
        jsonl_part.touch()
        with csv_part.open("w", encoding="utf-8", newline="") as f:
            csv.writer(f).writerow(FIELDS)
        cursor = ""
        count = 0
        pages = 0
        stored = {"root": scope_root, "account_fingerprint": account, "generation": generation,
                  "after": cursor, "entries": count, "pages": pages,
                  "jsonl_bytes": jsonl_part.stat().st_size, "csv_bytes": csv_part.stat().st_size, **revision_binding}
        write_checkpoint(checkpoint, stored)
    while not done:
        if pages >= max_pages:
            raise ExportError("Stopped at requested page limit; checkpoint is resumable")
        if "pending_page" in stored:
            pending = stored["pending_page"]
            receipt = pending.get("request_id") if isinstance(pending, dict) else None
            if (not isinstance(receipt, str) or not REQUEST_ID.fullmatch(receipt)
                    or pending.get("after") != cursor or pending.get("page") != pages + 1):
                raise ExportError("Saved page identity does not match the export checkpoint")
            # A crash can happen before Binder admission; lack of evidence
            # never authorizes a second invoke, even with a new request ID.
            state, response = status_for(receipt, PAGE_ACTION, authority_revision=revision) if revision is not None else status_for(receipt, PAGE_ACTION)
        else:
            receipt = "rounder-export-" + uuid.uuid4().hex
            write_checkpoint(checkpoint, dict(stored, pending_page={"request_id": receipt, "after": cursor, "page": pages + 1}))
            state, response, _ = call(PAGE_ACTION, {"generation": generation, "after": cursor, "format": "json"},
                                      receipt_id=receipt, **({"authority_revision": revision} if revision is not None else {}))
        if state != "completed":
            raise ExportError("Rounder page not complete; receipt " + receipt)
        if (response.get("generation") != generation or
            response.get("root") != scope_root or
            response.get("account_fingerprint") != account):
            raise ExportError("TeraBox account/root/generation changed during collection")
        items = response.get("items")
        if (not isinstance(items, list) or type(response.get("count")) is not int or
                response.get("count") != len(items) or type(response.get("has_more")) is not bool):
            raise ExportError("Page count does not match verified entries")
        next_cursor = response.get("next_after")
        if not isinstance(next_cursor, str):
            raise ExportError("Missing page continuation cursor")
        # Validate and project the entire page before writing either output.
        items = project_page_rows(items, scope_root, cursor)
        if items and next_cursor != items[-1]["path"]:
            raise ExportError("Invalid or non-advancing cursor")
        if not items and response["has_more"]:
            raise ExportError("Rounder returned a non-progressing page")
        with jsonl_part.open("a", encoding="utf-8", newline="\n") as f:
            for item in items:
                f.write(json.dumps(item, ensure_ascii=False, separators=(",", ":")) + "\n")
            f.flush()
            os.fsync(f.fileno())
        with csv_part.open("a", encoding="utf-8", newline="") as f:
            writer = csv.writer(f)
            for item in items:
                writer.writerow([safe_cell(item[key]) for key in FIELDS])
            f.flush()
            os.fsync(f.fileno())
        count += len(items)
        pages += 1
        cursor = next_cursor
        done = not bool(response.get("has_more"))
        # Crash-safe resume requires committing both append logs before cursor.
        stored = {"root": scope_root, "account_fingerprint": account, "generation": generation,
                  "after": cursor, "entries": count, "pages": pages, "pages_complete": done,
                  "jsonl_bytes": jsonl_part.stat().st_size, "csv_bytes": csv_part.stat().st_size, **revision_binding}
        write_checkpoint(checkpoint, stored)
    expected = metadata.get("entries")
    if expected is not None and count != expected:
        raise ExportError(
            "File count does not match complete index: " + str(count) + " / " + str(expected)
        )
    if formats in ("both", "json"):
        tmp_json = Path(str(final_json) + ".tmp")
        with tmp_json.open("w", encoding="utf-8") as out:
            out.write('{"schema":"rounder-inventory-v1","root":')
            out.write(json.dumps(scope_root, ensure_ascii=False))
            out.write(',"generation":' + str(generation))
            out.write(',"account_fingerprint":' + json.dumps(account))
            out.write(',"entries":[')
            first = True
            with jsonl_part.open("r", encoding="utf-8") as source:
                for line in source:
                    if not line.strip():
                        continue
                    if not first:
                        out.write(",")
                    out.write(line.rstrip("\n"))
                    first = False
            out.write("]}\n")
            out.flush()
            os.fsync(out.fileno())
    # Commit the staged hashes before either rename. A crash after the first
    # rename needs only local readback, not a second page call or publication.
    proofs = {kind: file_receipt(staged[kind]) for kind in wanted}
    summary = {
        "ok": True, "status": "complete", "source": "Rounder via Control",
        "root_sha256_prefix": hashlib.sha256(scope_root.encode("utf-8")).hexdigest()[:16],
        "account_fingerprint": account,
        "generation": generation, "entries": count, "pages": pages,
        "files": metadata.get("files"), "folders": metadata.get("folders"),
        "json_path": str(final_json) if formats in ("both", "json") else None,
        "csv_path": str(final_csv) if formats in ("both", "csv") else None,
        "private_local_export": True, "outputs": proofs,
    }
    record = {"done": False, "stage": "publishing", "root": scope_root,
              "account_fingerprint": account, "generation": generation, "summary": summary, **revision_binding}
    write_checkpoint(checkpoint, record)
    return finish_publication(checkpoint, record, staged, finals, prepared=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--format", choices=("both", "json", "csv"), default="both")
    parser.add_argument("--directory", type=Path, default=None)
    parser.add_argument("--max-pages", type=int, default=100000)
    parser.add_argument("--index-wait", type=float, default=1800.0)
    parser.add_argument("--poll-interval", type=float, default=3.0)
    args = parser.parse_args()
    try:
        if args.max_pages < 1 or args.index_wait < 0 or args.poll_interval < 0.5:
            raise ExportError("Invalid bounded polling limits")
        revision = exact_inventory_revision()
        metadata = wait_for_inventory(args.index_wait, args.poll_interval, revision)
        summary = collect(metadata, args.directory or default_directory(),
                          args.format, args.max_pages)
        print(json.dumps(summary, ensure_ascii=False))
        return 0
    except (ExportError, OSError, ValueError) as exc:
        print(json.dumps({"ok": False, "status": "incomplete",
                          "error": str(exc)[:600]}, ensure_ascii=False))
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
