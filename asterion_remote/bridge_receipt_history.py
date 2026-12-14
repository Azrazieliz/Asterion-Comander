"""Local replay fence for the existing Git receipt transport.

Git remains the full receipt/history store. This index retains only identity,
phase, digest, an exact admission marker and file stat evidence. It does not
execute or authorize any operation. Missing or corrupt index evidence fails
closed, including after a remote removes a result from its current tree.
"""
from __future__ import annotations

import hashlib
import json
import os
import re
import sqlite3
from contextlib import contextmanager
from pathlib import Path

NAME = re.compile(r"^[A-Za-z0-9][A-Za-z0-9_.-]{2,95}$")
DIGEST = re.compile(r"^[a-f0-9]{64}$")
ACTIVE = frozenset(("running", "accepted"))
TERMINAL = frozenset(("complete", "error", "uncertain", "failed", "skipped"))
MAX_RECEIPT_BYTES = 2 * 1024 * 1024


class ReceiptConflict(RuntimeError):
    pass


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False,
                      allow_nan=False)


def digest(value):
    return hashlib.sha256(canonical(value).encode("utf-8")).hexdigest()


def validate(identity, receipt):
    if (not NAME.fullmatch(identity) or not isinstance(receipt, dict)
            or receipt.get("id") != identity or receipt.get("status") not in ACTIVE | TERMINAL):
        raise ReceiptConflict("Invalid exact receipt identity or phase")
    value = receipt.get("bridge_fingerprint")
    if value is not None and (not isinstance(value, str) or not DIGEST.fullmatch(value)):
        raise ReceiptConflict("Invalid immutable request fingerprint")
    return receipt


def read_receipt(path):
    if path.is_symlink() or not path.is_file():
        raise ReceiptConflict("Receipt is not a regular file")
    with path.open("rb") as stream:
        raw = stream.read(MAX_RECEIPT_BYTES + 1)
    if len(raw) > MAX_RECEIPT_BYTES:
        raise ReceiptConflict("Receipt exceeds retained transport extent")
    try:
        return validate(path.stem, json.loads(raw))
    except (ValueError, TypeError) as exc:
        raise ReceiptConflict("Malformed retained receipt") from exc


def compatible(old, new):
    """Check progression without allowing a newer acknowledgement to erase proof."""
    validate(old["id"], old)
    validate(old["id"], new)
    for field in ("bridge_fingerprint", "operation"):
        a, b = old.get(field), new.get(field)
        if a is not None and b is not None and a != b:
            raise ReceiptConflict("Conflicting immutable receipt binding")
        if field == "bridge_fingerprint" and a is not None and b is None:
            raise ReceiptConflict("Receipt dropped immutable fingerprint")
    a, b = old.get("result"), new.get("result")
    if isinstance(a, dict) and isinstance(b, dict):
        for field in ("id", "request_fingerprint"):
            if a.get(field) is not None and b.get(field) is not None and a[field] != b[field]:
                raise ReceiptConflict("Conflicting exact native receipt")
    if old["status"] in TERMINAL:
        if digest(old) != digest(new):
            raise ReceiptConflict("Terminal receipt cannot be replaced")
        return False
    if old["status"] == "accepted" and new["status"] == "running":
        return False
    return True


def fsync_directory(path):
    if os.name == "nt":
        return
    descriptor = os.open(path, os.O_RDONLY)
    try:
        os.fsync(descriptor)
    finally:
        os.close(descriptor)


def stat_key(path):
    info = path.stat()
    return ":".join(str(v) for v in (info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns))


class ReceiptHistory:
    def __init__(self, root):
        self.root = Path(root).resolve()
        # Stable owner-local sibling of the worktree, not a published file or
        # a second payload journal. Survives worktree re-cloning.
        self.db_path = self.root.with_name(self.root.name + ".receipt-history.sqlite3")
        self.seal = self.db_path.with_suffix(".initialized")
        self.db_path.parent.mkdir(parents=True, exist_ok=True)
        if self.seal.exists() and not self.db_path.is_file():
            raise ReceiptConflict("Retained Bridge identity index missing; no replay")
        if self.db_path.is_symlink() or self.seal.is_symlink():
            raise ReceiptConflict("Unexpected Bridge index alias")
        if not self.db_path.exists() and any(
                Path(str(self.db_path) + suffix).exists() for suffix in ("-wal", "-shm", "-journal")):
            raise ReceiptConflict("Orphaned Bridge identity index evidence")
        with self.transaction() as db:
            version = db.execute("PRAGMA user_version").fetchone()[0]
            tables = db.execute("SELECT name FROM sqlite_master WHERE type='table'").fetchall()
            if version == 0 and not tables and not self.seal.exists():
                db.execute("""CREATE TABLE receipts(
                    id TEXT PRIMARY KEY,phase TEXT NOT NULL,request TEXT,
                    digest TEXT NOT NULL,marker TEXT,stamp TEXT)""")
                db.execute("CREATE INDEX unresolved ON receipts(phase,id)")
                db.execute("PRAGMA user_version=1")
            elif version != 1:
                raise ReceiptConflict("Unsupported or damaged Bridge identity index")
            db.execute("SELECT id,phase,request,digest,marker,stamp FROM receipts LIMIT 0")
        if not self.seal.exists():
            try:
                with self.seal.open("x", encoding="ascii") as out:
                    out.write("asterion-bridge-receipt-index-v1\n")
                    out.flush()
                    os.fsync(out.fileno())
                fsync_directory(self.seal.parent)
            except FileExistsError:
                pass

    @contextmanager
    def transaction(self):
        db = sqlite3.connect(str(self.db_path), timeout=5, isolation_level=None)
        db.row_factory = sqlite3.Row
        try:
            db.execute("PRAGMA synchronous=FULL")
            db.execute("BEGIN IMMEDIATE")
            yield db
            db.commit()
        except BaseException:
            db.rollback()
            raise
        finally:
            db.close()

    def _marker(self, receipt):
        if receipt["status"] != "running":
            return None
        # Only the precommit marker is needed to reconstruct an exact status
        # query. Never copy full terminal output or command request payloads.
        result = receipt.get("result")
        marker = {k: receipt[k] for k in ("id", "operation", "bridge_fingerprint")
                  if k in receipt}
        marker.update(status="running", ok=False)
        if isinstance(result, dict):
            marker["result"] = {k: result[k] for k in
                ("id", "request_fingerprint", "kind", "direction", "files_total",
                 "action", "mode", "children_total") if k in result}
        encoded = canonical(marker)
        if len(encoded.encode("utf-8")) > 8192:
            raise ReceiptConflict("Unexpected precommit marker extent")
        return encoded

    def _observe(self, db, receipt, stamp=None, reserve=False):
        identity = receipt["id"]
        validate(identity, receipt)
        row = db.execute("SELECT * FROM receipts WHERE id=?", (identity,)).fetchone()
        value = digest(receipt)
        phase = receipt["status"]
        request = receipt.get("bridge_fingerprint")
        marker = self._marker(receipt)
        if row:
            if reserve:
                return False
            if row["request"] is not None and request != row["request"]:
                raise ReceiptConflict("Recorded request identity changed")
            if row["phase"] in TERMINAL and value != row["digest"]:
                raise ReceiptConflict("Recorded terminal receipt changed")
            if row["phase"] == "accepted" and phase == "running":
                raise ReceiptConflict("Receipt regressed to running")
            if row["marker"] and phase not in TERMINAL:
                original = json.loads(row["marker"])
                compatible(original, receipt)
            marker = row["marker"] or marker
            request = row["request"] or request
        if phase in TERMINAL:
            marker = None  # Full receipt already belongs to the Git journal.
        db.execute("""INSERT INTO receipts(id,phase,request,digest,marker,stamp)
            VALUES(?,?,?,?,?,?) ON CONFLICT(id) DO UPDATE SET
            phase=excluded.phase,request=excluded.request,digest=excluded.digest,
            marker=excluded.marker,stamp=excluded.stamp""",
            (identity, phase, request, value, marker, stamp))
        return True

    def observe(self, receipt, stamp=None, reserve=False):
        with self.transaction() as db:
            return self._observe(db, receipt, stamp, reserve)

    def check(self, receipt):
        # Validate a proposed upstream receipt without advancing the durable
        # fence until its Git tree is actually installed.
        with self.transaction() as db:
            db.execute("SAVEPOINT prospective_receipt")
            try:self._observe(db,receipt)
            finally:db.execute("ROLLBACK TO prospective_receipt");db.execute("RELEASE prospective_receipt")

    def blocked(self, identities):
        keys = list(identities)
        found = set()
        with self.transaction() as db:
            for start in range(0, len(keys), 500):
                batch = keys[start:start + 500]
                placeholders = ",".join("?" for _ in batch)
                found.update(row[0] for row in db.execute(
                    "SELECT id FROM receipts WHERE id IN (" + placeholders + ")", batch))
        return found

    def recover_pending(self):
        folder = self.root / "results"
        folder.mkdir(parents=True, exist_ok=True)
        for pending in sorted(folder.glob("*.pending")):
            if not NAME.fullmatch(pending.stem):
                continue
            target = pending.with_suffix(".json")
            try:
                proposed = read_receipt(pending)
            except (OSError, ReceiptConflict):
                # An incomplete write is not evidence that dispatch failed.
                # Preserve the bytes and keep the filename as a replay fence.
                continue
            if target.exists():
                old = read_receipt(target)
                if digest(old) == digest(proposed):
                    pending.unlink()
                    fsync_directory(folder)
                    continue
                if not compatible(old, proposed):
                    raise ReceiptConflict("Pending receipt cannot replace current receipt")
            self.observe(proposed)
            os.replace(pending, target)
            fsync_directory(folder)

    def scan(self):
        folder = self.root / "results"
        if not folder.is_dir():
            return []
        pending = []
        with self.transaction() as db:
            with os.scandir(folder) as entries:
                for entry in entries:
                    if not entry.name.endswith(".json") or not NAME.fullmatch(entry.name[:-5]):
                        continue
                    path = Path(entry.path)
                    if not entry.is_file(follow_symlinks=False):
                        raise ReceiptConflict("Invalid result file type")
                    stamp = stat_key(path)
                    row = db.execute("SELECT phase,stamp FROM receipts WHERE id=?", (path.stem,)).fetchone()
                    if row and row["stamp"] == stamp and row["phase"] in TERMINAL:
                        continue
                    receipt = read_receipt(path)
                    self._observe(db, receipt, stamp)
                    if receipt["status"] in ACTIVE:
                        pending.append((path, receipt))
        return sorted(pending, key=lambda item: item[0].name)

    def restore_unresolved(self):
        """Reconstruct only a status-observation marker, never a new mutation."""
        folder = self.root / "results"
        folder.mkdir(parents=True, exist_ok=True)
        with self.transaction() as db:
            rows = db.execute("SELECT id,phase,request,marker FROM receipts WHERE phase IN ('running','accepted')").fetchall()
        for row in rows:
            target = folder / (row["id"] + ".json")
            temporary = target.with_suffix(".pending")
            if target.exists() or temporary.exists():
                continue
            if not row["marker"]:
                # A legacy accepted receipt without an original exact marker
                # is still a retained unresolved identity, not a new job.
                continue
            marker = json.loads(row["marker"])
            marker["status"] = row["phase"]
            marker["error"] = "Restored original observation marker; no replay"
            with temporary.open("x", encoding="utf-8") as out:
                out.write(canonical(marker))
                out.flush()
                os.fsync(out.fileno())
            fsync_directory(folder)
            self.observe(marker)
            os.replace(temporary, target)
            fsync_directory(folder)
