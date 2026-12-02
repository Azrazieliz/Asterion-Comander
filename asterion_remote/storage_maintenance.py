"""Bounded Windows storage inspection and cleanup of known disposable data."""
from __future__ import annotations

import hashlib
import json
import os
import re
import shutil
import stat
import time
from pathlib import Path
from threading import Lock


PIP_HTTP_CACHE = "pip_http_downloads"
# pip's CacheControl store uses five hexadecimal fan-out directories.
_CACHE_FILE = re.compile(r"[0-9a-f]{56}(?:\.body)?")
_REPARSE_POINT = getattr(stat, "FILE_ATTRIBUTE_REPARSE_POINT", 0x400)
_CLEANUP_LOCK = Lock()


class StorageFailure(Exception):
    def __init__(self, code: str, message: str, status: int = 409):
        super().__init__(message)
        self.code, self.status = code, status


def _linked(info: os.stat_result) -> bool:
    return stat.S_ISLNK(info.st_mode) or bool(
        getattr(info, "st_file_attributes", 0) & _REPARSE_POINT
    )


def inventory() -> list[dict]:
    import psutil

    drives = []
    seen = set()
    for volume in psutil.disk_partitions(all=False):
        if volume.mountpoint in seen:
            continue
        seen.add(volume.mountpoint)
        drive = {"mount": volume.mountpoint, "filesystem": volume.fstype}
        try:
            usage = shutil.disk_usage(volume.mountpoint)
            drive.update(total_bytes=usage.total, free_bytes=usage.free, used_bytes=usage.used)
        except PermissionError:
            drive["error_code"] = "filesystem_permission_denied"
        except OSError:
            drive["error_code"] = "volume_unavailable"
        drives.append(drive)
    return drives


def analyze(root: Path, *, seconds: float = 6, max_entries: int = 50000) -> dict:
    """Summarize top-level entries and report boundaries of the measurement."""
    deadline = time.monotonic() + seconds
    totals: dict[str, int] = {}
    scanned = denied = skipped = 0
    truncated = False

    def files(directory, group=None):
        nonlocal scanned, denied, skipped, truncated
        try:
            entries = os.scandir(directory)
        except PermissionError:
            denied += 1
            if group is None:
                raise
            return
        except OSError:
            skipped += 1
            if group is None:
                raise
            return
        with entries:
            for entry in entries:
                if scanned >= max_entries or time.monotonic() >= deadline:
                    truncated = True
                    return
                scanned += 1
                name = group if group is not None else entry.name
                try:
                    info = entry.stat(follow_symlinks=False)
                    if _linked(info):
                        skipped += 1
                    elif stat.S_ISDIR(info.st_mode):
                        totals.setdefault(name, 0)
                        yield Path(entry.path), name
                    elif stat.S_ISREG(info.st_mode):
                        totals[name] = totals.get(name, 0) + info.st_size
                except PermissionError:
                    denied += 1
                except OSError:
                    skipped += 1

    # Start with every root entry, then walk each real directory. The iterator
    # is bounded by the same budget at every level and does not follow junctions.
    directories = list(files(root))
    while directories and not truncated:
        directory, name = directories.pop()
        directories.extend(files(directory, name))
    largest = sorted(totals.items(), key=lambda item: (-item[1], item[0]))[:25]
    return {"ok": True, "entries": [{"name": name, "bytes": size} for name, size in largest],
            "scanned": scanned, "access_denied": denied, "skipped": skipped,
            "truncated": truncated, "total_bytes_scanned": sum(totals.values())}


def _plain_directory(path: Path) -> bool:
    try:
        info = path.lstat()
        return stat.S_ISDIR(info.st_mode) and not _linked(info)
    except FileNotFoundError:
        return False


def cache_directory() -> Path:
    local = os.environ.get("LOCALAPPDATA")
    if os.name != "nt" or not local or not Path(local).is_absolute():
        raise StorageFailure("windows_cache_unavailable", "The Windows user cache is unavailable", 503)
    return Path(local) / "pip" / "Cache" / "http-v2"


def _entries(root: Path, min_age_days: int):
    for directory in (*reversed(root.parents), root):
        if not _plain_directory(directory):
            return []
    cutoff = time.time() - min_age_days * 86400
    deadline = time.monotonic() + 10
    candidates = []
    def failed(exc):
        raise exc

    for directory, subdirs, names in os.walk(root, onerror=failed, followlinks=False):
        if time.monotonic() >= deadline:
            raise StorageFailure("storage_scan_timeout", "Cache inspection timed out before it finished", 503)
        path = Path(directory)
        parts = path.relative_to(root).parts
        subdirs[:] = [name for name in subdirs
                      if len(parts) < 5 and re.fullmatch(r"[a-f0-9]", name)
                      and _plain_directory(path / name)]
        if len(parts) != 5:
            continue
        for name in names:
            if not _CACHE_FILE.fullmatch(name) or not name.startswith("".join(parts)):
                continue
            target = path / name
            try:
                info = target.lstat()
            except FileNotFoundError:
                continue
            if (not stat.S_ISREG(info.st_mode) or _linked(info) or info.st_nlink != 1
                    or info.st_mtime >= cutoff):
                continue
            candidates.append((target.relative_to(root).as_posix(), info.st_size,
                               info.st_mtime_ns, info.st_ino, info.st_dev))
    return sorted(candidates)


def _plan(candidates, min_age_days: int) -> dict:
    digest = hashlib.sha256(json.dumps([min_age_days, candidates]).encode()).hexdigest()
    return {"ok": True, "profile": PIP_HTTP_CACHE, "min_age_days": min_age_days,
            "plan_id": digest, "files": len(candidates),
            "candidate_bytes": sum(item[1] for item in candidates)}


def cache_plan(root: Path, min_age_days: int) -> dict:
    return _plan(_entries(root, min_age_days), min_age_days)


def _unlink_unchanged(root: Path, candidate) -> None:
    relative, size, mtime_ns, inode, device = candidate
    path = root / relative
    if not all(_plain_directory(directory) for directory in path.parents):
        raise StorageFailure("cache_path_changed", "A cache directory changed after inspection")
    info = path.lstat()
    if (not stat.S_ISREG(info.st_mode) or _linked(info) or info.st_nlink != 1
            or (info.st_size, info.st_mtime_ns, info.st_ino, info.st_dev)
            != (size, mtime_ns, inode, device)):
        raise StorageFailure("cache_path_changed", "A cache file changed after inspection")
    path.unlink()


def clean_cache(root: Path, min_age_days: int, plan_id: str) -> dict:
    with _CLEANUP_LOCK:
        candidates = _entries(root, min_age_days)
        plan = _plan(candidates, min_age_days)
        if plan["plan_id"] != plan_id:
            raise StorageFailure("maintenance_plan_changed", "Cache contents changed. Inspect the new plan.")
        volume = root.anchor
        before = shutil.disk_usage(volume).free
        removed = bytes_removed = changed = denied = errors = 0
        for candidate in candidates:
            try:
                _unlink_unchanged(root, candidate)
                removed += 1
                bytes_removed += candidate[1]
            except (FileNotFoundError, StorageFailure):
                changed += 1
            except PermissionError:
                denied += 1
            except OSError:
                errors += 1
        after = shutil.disk_usage(volume).free
        return {**plan, "ok": not (changed or denied or errors), "removed_files": removed,
                "removed_file_bytes": bytes_removed, "volume": volume, "free_before_bytes": before,
                "free_after_bytes": after, "observed_free_change_bytes": after - before,
                "changed": changed, "access_denied": denied, "other_errors": errors}

