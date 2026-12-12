"""Portable, bounded Control folder bundles; no extraction of arbitrary ZIPs.

ZIP is only the byte container. The mandatory manifest describes the exact
hierarchy (including empty directories) and SHA-256 of every file. Both
platforms validate the whole bundle before creating any destination content.
"""
from __future__ import annotations

import hashlib
import json
import os
import re
import stat
import struct
import threading
import unicodedata
import uuid
import zipfile
from pathlib import Path, PureWindowsPath

FORMAT = "asterion-control-folder-v1"
MANIFEST = "CONTROL-FOLDER-MANIFEST.json"
SUFFIX = ".control-folder.zip"
MAX_ENTRIES = 4096
MAX_MANIFEST = 4 * 1024 * 1024
MAX_CENTRAL = 16 * 1024 * 1024
MAX_BYTES = (1 << 53) - 1
BLOCK = 256 * 1024
_REPARSE = getattr(stat, "FILE_ATTRIBUTE_REPARSE_POINT", 0x400)


class FolderError(ValueError):
    """A refused, incomplete, or inconsistent folder operation."""


def segment(value):
    if (not isinstance(value, str) or not value or value in (".", "..") or
        len(value.encode("utf-8")) > 180 or value[-1] in ". " or
        any(c in value for c in '/\\:<>\"|?*') or
        any(ord(c) < 32 or ord(c) == 127 for c in value) or
        unicodedata.normalize("NFC", value) != value or PureWindowsPath(value).is_reserved()):
        raise FolderError("Folder contains a nonportable name; no names are silently changed")
    return value


def relative_parts(value):
    if not isinstance(value, str) or len(value.encode("utf-8")) > 1024:
        raise FolderError("Folder path exceeds the portable extent")
    parts = value.split("/")
    if not 1 <= len(parts) <= 32:
        raise FolderError("Folder depth exceeds the portable extent")
    return tuple(segment(part) for part in parts)


def _key(value):
    return unicodedata.normalize("NFC", value).lower()


def _manifest(root, entries):
    segment(root)
    if _key(root) == _key(MANIFEST):
        raise FolderError("Root name conflicts with the bundle manifest")
    if not isinstance(entries, list) or len(entries) > MAX_ENTRIES:
        raise FolderError("Folder entry budget exceeded")
    names = {}
    total = files = directories = 0
    for entry in entries:
        if not isinstance(entry, dict):
            raise FolderError("Invalid manifest entry")
        parts = relative_parts(entry.get("path"))
        path = "/".join(parts)
        kind = entry.get("kind")
        key = _key(path)
        if key in names:
            raise FolderError("Duplicate or case-conflicting folder entry")
        if kind == "directory" and set(entry) == {"path", "kind"}:
            directories += 1
        elif kind == "file" and set(entry) == {"path", "kind", "size", "sha256"}:
            size, digest = entry["size"], entry["sha256"]
            if type(size) is not int or not 0 <= size <= MAX_BYTES or not isinstance(digest, str) or not re.fullmatch(r"[a-f0-9]{64}", digest):
                raise FolderError("Invalid file size or checksum in manifest")
            total += size
            files += 1
        else:
            raise FolderError("Invalid manifest entry type")
        names[key] = (path, kind)
    for path, _ in names.values():
        if "/" in path:
            parent = path.rsplit("/", 1)[0]
            if names.get(_key(parent)) != (parent, "directory"):
                raise FolderError("Missing or conflicting parent directory")
    if total > MAX_BYTES:
        raise FolderError("Folder bytes exceed exact transfer range")
    return {"format": FORMAT, "root": root, "entries": entries}, {
        "root": root, "files": files, "directories": directories+1, "bytes": total}


def _encode(manifest):
    raw = json.dumps(manifest, ensure_ascii=False, separators=(",", ":"), allow_nan=False).encode("utf-8")
    if len(raw) > MAX_MANIFEST:
        raise FolderError("Folder manifest exceeds metadata budget")
    return raw


def _unique_pairs(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise FolderError("Duplicate manifest field")
        result[key] = value
    return result


def _checkpoint(cancel):
    if cancel is not None and cancel.is_set():
        raise InterruptedError("Folder operation cancelled")


def _safe_info(path, directory=None):
    info = path.lstat()
    if stat.S_ISLNK(info.st_mode) or getattr(info, "st_file_attributes", 0) & _REPARSE:
        raise FolderError("Symbolic links and reparse points are not followed")
    is_dir = stat.S_ISDIR(info.st_mode)
    if not is_dir and not stat.S_ISREG(info.st_mode):
        raise FolderError("Folder contains a special file")
    if directory is not None and directory != is_dir:
        raise FolderError("Folder entry type changed")
    return info


def _signature(info):
    return (info.st_dev, info.st_ino, info.st_mode, info.st_size, info.st_mtime_ns, info.st_ctime_ns)


def _identity(info):
    return (info.st_dev, info.st_ino)


def _resolved(path, safe_path):
    if safe_path(str(path)) != path:
        raise FolderError("Authorized path changed")
    return path


def _scan(root, safe_path, cancel):
    """Admit the exact tree; no links, aliases, cycles or silent truncation."""
    plans = []
    directories = {}
    seen_dirs = set()
    def visit(path, rel):
        _checkpoint(cancel)
        _resolved(path, safe_path)
        info = _safe_info(path, True)
        ident = _identity(info)
        if ident in seen_dirs:
            raise FolderError("Directory alias or cycle refused")
        seen_dirs.add(ident)
        children = []
        with os.scandir(path) as iterator:
            for child in iterator:
                if len(plans)+len(children) >= MAX_ENTRIES:
                    raise FolderError("Folder entry budget exceeded")
                children.append(child.name)
        children.sort()
        directories[path] = (_signature(info), tuple(children))
        for name in children:
            _checkpoint(cancel)
            segment(name)
            item = path/name
            entry = name if not rel else rel+"/"+name
            relative_parts(entry)
            _resolved(item, safe_path)
            observed = _safe_info(item)
            is_dir = stat.S_ISDIR(observed.st_mode)
            if len(plans) >= MAX_ENTRIES:
                raise FolderError("Folder entry budget exceeded")
            plans.append((entry, item, is_dir, _signature(observed)))
            if is_dir:
                visit(item, entry)
    visit(root, "")
    entries = [{"path": rel, "kind": "directory"} if directory else {
        "path": rel, "kind": "file", "size": sig[3], "sha256": "0"*64}
        for rel, _, directory, sig in plans]
    _manifest(root.name, entries)
    return plans, directories


def _check_tree(plans, directories, safe_path, cancel):
    for path, (sig, names) in directories.items():
        _checkpoint(cancel)
        _resolved(path, safe_path)
        if _signature(_safe_info(path, True)) != sig:
            raise FolderError("Source directory changed during packaging")
        with os.scandir(path) as iterator:
            actual = sorted(child.name for child in iterator)
        if tuple(actual) != names:
            raise FolderError("Source directory contents changed during packaging")
    for _, path, directory, sig in plans:
        _checkpoint(cancel)
        _resolved(path, safe_path)
        if _signature(_safe_info(path, directory)) != sig:
            raise FolderError("Source entry changed during packaging")


def _read_file(path, signature, safe_path, cancel):
    _resolved(path, safe_path)
    if _signature(_safe_info(path, False)) != signature:
        raise FolderError("Source changed before read")
    fd = os.open(path, os.O_RDONLY | getattr(os, "O_BINARY", 0) | getattr(os, "O_NOFOLLOW", 0))
    with os.fdopen(fd, "rb") as source:
        if _signature(os.fstat(source.fileno())) != signature:
            raise FolderError("Opened source differs from admitted entry")
        while True:
            _checkpoint(cancel)
            data = source.read(BLOCK)
            if not data:
                break
            yield data
        if _signature(os.fstat(source.fileno())) != signature or _signature(_safe_info(path, False)) != signature:
            raise FolderError("Source changed during read")


def _check_zip_entry(info, directory, size):
    # The supported producers use stored entries or DEFLATE level zero.
    # Refuse compressed payload expansion rather than allowing a ZIP bomb.
    if (info.is_dir() != directory or info.file_size != size or
        info.compress_type not in (zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED) or
        info.compress_size < info.file_size or info.flag_bits & 1):
        raise FolderError("Unexpected archive entry size, type or compression")
    mode = (info.external_attr >> 16) & 0xFFFF
    kind = stat.S_IFMT(mode)
    if kind not in (0, stat.S_IFDIR if directory else stat.S_IFREG):
        raise FolderError("Unsupported archive entry type")


def _copy_verified(source, size, digest, cancel, destination=None, progress=None):
    count = 0
    hash_value = hashlib.sha256()
    while True:
        _checkpoint(cancel)
        data = source.read(BLOCK)
        if not data:
            break
        count += len(data)
        if count > size:
            raise FolderError("File exceeds declared size")
        hash_value.update(data)
        if destination is not None:
            destination.write(data)
        if progress is not None:
            progress(len(data))
    if count != size or hash_value.hexdigest() != digest:
        raise FolderError("File checksum or size does not match manifest")


def _inspect(archive, data_extent, cancel=None, progress=None):
    info = archive.infolist()
    if not 2 <= len(info) <= MAX_ENTRIES+2:
        raise FolderError("Archive entry budget exceeded")
    if sum(row.compress_size for row in info) > data_extent:
        raise FolderError("Archive declares more payload than the physical container")
    by_name = {}
    for row in info:
        if row.filename in by_name or row.orig_filename != row.filename:
            raise FolderError("Duplicate or invalid archive entry name")
        by_name[row.filename] = row
    if MANIFEST not in by_name:
        raise FolderError("Not a Control folder bundle")
    header = by_name[MANIFEST]
    if not 0 < header.file_size <= MAX_MANIFEST:
        raise FolderError("Invalid folder manifest extent")
    _check_zip_entry(header, False, header.file_size)
    with archive.open(header) as stream:
        raw = stream.read(MAX_MANIFEST+1)
    if len(raw) != header.file_size:
        raise FolderError("Incomplete manifest")
    obj = json.loads(raw.decode("utf-8"), object_pairs_hook=_unique_pairs)
    if not isinstance(obj, dict) or set(obj) != {"format", "root", "entries"} or obj["format"] != FORMAT:
        raise FolderError("Unsupported folder bundle format")
    manifest, summary = _manifest(obj["root"], obj["entries"])
    root = manifest["root"]
    expected = {MANIFEST, root+"/"}
    if root+"/" not in by_name:
        raise FolderError("Root directory entry missing")
    _check_zip_entry(by_name[root+"/"], True, 0)
    for entry in manifest["entries"]:
        _checkpoint(cancel)
        directory = entry["kind"] == "directory"
        name = root+"/"+entry["path"]+("/" if directory else "")
        expected.add(name)
        if name not in by_name:
            raise FolderError("Manifest entry missing from archive")
        _check_zip_entry(by_name[name], directory, 0 if directory else entry["size"])
    if expected != set(by_name):
        raise FolderError("Unlisted archive content")
    for entry in manifest["entries"]:
        if entry["kind"] == "file":
            with archive.open(by_name[root+"/"+entry["path"]]) as stream:
                _copy_verified(stream, entry["size"], entry["sha256"], cancel, progress=progress)
    return manifest, summary


def _zip_extent(file):
    """Bound ZIP metadata before ZipFile allocates central-directory data."""
    length = file.seek(0, os.SEEK_END)
    if not 22 <= length <= MAX_BYTES:
        raise FolderError("Invalid archive extent")
    file.seek(length-22)
    magic, disk, cd_disk, local, count, size, offset, comment = struct.unpack("<4s4H2LH", file.read(22))
    if magic != b"PK\x05\x06" or disk or cd_disk or local != count or comment:
        raise FolderError("Unsupported archive end record")
    end = length-22
    locator = None
    if end >= 20:
        file.seek(end-20)
        candidate = struct.unpack("<4sLQL", file.read(20))
        if candidate[0] == b"PK\x06\x07":
            locator = candidate
    if locator is not None:
        _, disk, position, disks = locator
        if end < 76 or disk or disks != 1 or position != end-76:
            raise FolderError("Invalid ZIP64 locator")
        count32, size32, offset32 = count, size, offset
        file.seek(position)
        magic, record_size, _, _, disk, cd_disk, local, count, size, offset = struct.unpack("<4sQ2H2L4Q", file.read(56))
        if (magic != b"PK\x06\x06" or record_size != 44 or disk or cd_disk or local != count or
            count32 not in (0xffff, count) or size32 not in (0xffffffff, size) or offset32 not in (0xffffffff, offset)):
            raise FolderError("Unsupported or inconsistent ZIP64 end record")
        end = position
    elif count == 0xffff or size == 0xffffffff or offset == 0xffffffff:
        raise FolderError("Required ZIP64 metadata missing")
    if not 2 <= count <= MAX_ENTRIES+2 or not 1 <= size <= MAX_CENTRAL or offset+size != end:
        raise FolderError("Archive central directory exceeds bounded format")
    file.seek(0)
    return offset


def inspect(bundle, cancel=None, progress=None):
    signature = _signature(_safe_info(bundle, False))
    with bundle.open("rb") as file:
        if _signature(os.fstat(file.fileno())) != signature:
            raise FolderError("Opened bundle changed")
        data_extent = _zip_extent(file)
        with zipfile.ZipFile(file, "r") as archive:
            summary = _inspect(archive, data_extent, cancel, progress)[1]
        if _signature(os.fstat(file.fileno())) != signature or _signature(_safe_info(bundle, False)) != signature:
            raise FolderError("Bundle changed during verification")
        return summary


def _container_digest(path, signature, cancel):
    digest=hashlib.sha256()
    count=0
    with path.open("rb") as file:
        if _signature(os.fstat(file.fileno()))!=signature:
            raise FolderError("Prepared bundle changed before identity verification")
        while data:=file.read(BLOCK):
            _checkpoint(cancel)
            digest.update(data);count+=len(data)
            if count>signature[3]:
                raise FolderError("Prepared bundle grew during identity verification")
        if count!=signature[3] or _signature(os.fstat(file.fileno()))!=signature:
            raise FolderError("Prepared bundle changed during identity verification")
    if _signature(_safe_info(path,False))!=signature:
        raise FolderError("Prepared bundle changed during identity verification")
    return digest.hexdigest()


def _publish_prepared(temp,target):
    if os.name=="nt":
        os.rename(temp,target)  # Windows refuses an existing destination.
    else:
        os.link(temp,target)    # Atomic no-clobber publication.


def _sync_prepared_parent(parent,identity):
    if os.name=="nt":
        return
    flags=os.O_RDONLY|getattr(os,"O_DIRECTORY",0)|getattr(os,"O_NOFOLLOW",0)
    fd=os.open(parent,flags)
    try:
        if _identity(os.fstat(fd))!=identity:
            raise FolderError("Prepared archive destination directory changed")
        os.fsync(fd)
    finally:
        os.close(fd)


def recover_prepared(intent,safe_path):
    """Verify an already-published archive without starting or repeating a write."""
    target=Path(intent["bundle_path"])
    size,digest=intent["bundle_bytes"],intent["bundle_sha256"]
    stage,parent=intent["staged_signature"],intent["parent_identity"]
    summary=intent["summary"]
    if (type(size) is not int or not 1<=size<=MAX_BYTES or not isinstance(digest,str)
        or not re.fullmatch(r"[a-f0-9]{64}",digest)
        or not isinstance(stage,list) or len(stage)!=6 or any(type(v) is not int for v in stage)
        or stage[1]<=0 or stage[3]!=size or not isinstance(parent,list) or len(parent)!=2
        or any(type(v) is not int for v in parent) or parent[1]<=0
        or not isinstance(summary,dict) or set(summary)!={"root","files","directories","bytes"}):
        raise FolderError("Invalid prepared archive publication evidence")
    segment(summary["root"])
    files,dirs,bytes_=(summary[k] for k in ("files","directories","bytes"))
    if (any(type(v) is not int for v in (files,dirs,bytes_)) or files<0 or dirs<1
        or files+dirs>MAX_ENTRIES+1 or not 0<=bytes_<=MAX_BYTES):
        raise FolderError("Invalid prepared archive summary evidence")
    _resolved(target,safe_path)
    if _identity(_safe_info(target.parent,True))!=tuple(parent):
        raise FolderError("Prepared archive destination directory changed")
    current=_signature(_safe_info(target,False))
    # Publication may change ctime, but no independently created file with
    # the same bytes can prove that the originally staged archive arrived.
    if current[:5]!=tuple(stage[:5]) or _container_digest(target,current,None)!=digest:
        raise FolderError("Published archive does not match the originally verified stage")
    _resolved(target,safe_path)
    if (_identity(_safe_info(target.parent,True))!=tuple(parent)
        or _signature(_safe_info(target,False))!=current):
        raise FolderError("Prepared archive changed during recovery verification")
    return dict(summary,bundle_bytes=size,bundle_path=str(target),bundle_sha256=digest,
                bundle_signature=list(current),verified=True,reconciled_local=True)


def prepare(source, target, safe_path, cancel=None, progress=None, publication_intent=None):
    """Build and verify a new archive outside its source, never overwrite."""
    source = Path(source)
    target = Path(target)
    _resolved(source, safe_path)
    _resolved(target, safe_path)
    parent = target.parent
    parent_identity = _identity(_safe_info(parent, True))
    _safe_info(source, True)
    segment(source.name)
    if target.is_relative_to(source) or target.exists() or target.is_symlink() or not target.name.endswith(SUFFIX):
        raise FolderError("Choose a new bundle destination outside the selected source")
    plans, directories = _scan(source, safe_path, cancel)
    temp = parent/(".control-folder-"+uuid.uuid4().hex+".part")
    entries = []
    produced = 0
    published = False
    owned = False
    try:
        _resolved(parent, safe_path)
        if _identity(_safe_info(parent, True)) != parent_identity:
            raise FolderError("Bundle destination changed")
        with temp.open("xb") as file:
            owned = True
            with zipfile.ZipFile(file, "w", compression=zipfile.ZIP_STORED, allowZip64=True) as archive:
                archive.writestr(source.name+"/", b"")
                for rel, path, directory, signature in plans:
                    _checkpoint(cancel)
                    name = source.name+"/"+rel
                    if directory:
                        archive.writestr(name+"/", b"")
                        entries.append({"path": rel, "kind": "directory"})
                        continue
                    digest = hashlib.sha256()
                    count = 0
                    with archive.open(name, "w", force_zip64=True) as dest:
                        for block in _read_file(path, signature, safe_path, cancel):
                            count += len(block)
                            produced += len(block)
                            if count > signature[3] or produced > MAX_BYTES:
                                raise FolderError("Source size changed or exceeds bundle limit")
                            dest.write(block)
                            digest.update(block)
                            if progress is not None:
                                progress("packing", produced)
                    if count != signature[3]:
                        raise FolderError("Source size changed")
                    entries.append({"path": rel, "kind": "file", "size": count, "sha256": digest.hexdigest()})
                _check_tree(plans, directories, safe_path, cancel)
                manifest, summary = _manifest(source.name, entries)
                archive.writestr(MANIFEST, _encode(manifest))
            file.flush()
            os.fsync(file.fileno())
        if temp.stat().st_size > MAX_BYTES:
            raise FolderError("Bundle exceeds exact transfer range")
        checked = 0
        def verified_bytes(amount):
            nonlocal checked
            checked += amount
            if progress is not None:
                progress("verifying", checked)
        verified_signature = _signature(_safe_info(temp, False))
        if inspect(temp, cancel, verified_bytes) != summary:
            raise FolderError("Prepared archive does not match manifest")
        digest=_container_digest(temp,verified_signature,cancel)
        _checkpoint(cancel)
        _resolved(parent, safe_path)
        _resolved(target, safe_path)
        if (_identity(_safe_info(parent, True)) != parent_identity or
            _signature(_safe_info(temp, False)) != verified_signature):
            raise FolderError("Bundle or destination changed before publication")
        if publication_intent is not None:
            publication_intent({"summary":summary,"bundle_path":str(target),"bundle_bytes":verified_signature[3],
                "bundle_sha256":digest,"staged_signature":list(verified_signature),"parent_identity":list(parent_identity)})
            _checkpoint(cancel)
            _resolved(target,safe_path)
            if (_identity(_safe_info(parent,True))!=parent_identity or
                _signature(_safe_info(temp,False))!=verified_signature):
                raise FolderError("Bundle or destination changed after verified publication intent")
        _publish_prepared(temp,target)
        published=True
        if os.name!="nt":
            temp.unlink()
        _sync_prepared_parent(parent,parent_identity)
        published_signature=_signature(_safe_info(target,False))
        # Link/rename may update ctime, but the verified inode and bytes
        # must be the same object. Capture its final post-publication state.
        if published_signature[:5]!=verified_signature[:5]:
            raise FolderError("Final prepared bundle is not the verified staged object")
        return dict(summary,bundle_bytes=published_signature[3],bundle_path=str(target),
                    bundle_sha256=digest,bundle_signature=list(published_signature),verified=True)
    finally:
        if owned and not published:
            # Only delete this operation's exclusively created staging file.
            try:
                temp.unlink()
            except FileNotFoundError:
                pass


def restore(bundle, parent, safe_path, cancel=None, progress=None):
    """Create a fresh destination tree and verify its actual bytes and names.

    Never replace a target, merge into user files, or delete an interrupted
    destination. A failure leaves only the newly created partial tree for
    explicit inspection. The source bundle is retained.
    """
    bundle, parent = Path(bundle), Path(parent)
    _resolved(bundle, safe_path)
    _resolved(parent, safe_path)
    parent_id = _identity(_safe_info(parent, True))
    signature = _signature(_safe_info(bundle, False))
    restored = 0
    checked = 0
    def verify_progress(amount):
        nonlocal checked
        checked += amount
        if progress is not None:
            progress("verifying", checked)
    with bundle.open("rb") as file:
        if _signature(os.fstat(file.fileno())) != signature:
            raise FolderError("Opened bundle changed")
        data_extent = _zip_extent(file)
        with zipfile.ZipFile(file, "r") as archive:
            manifest, summary = _inspect(archive, data_extent, cancel, verify_progress)
            root = parent/manifest["root"]
            _resolved(root, safe_path)
            if _identity(_safe_info(parent, True)) != parent_id:
                raise FolderError("Restore destination changed")
            _checkpoint(cancel)
            root.mkdir()  # No overwrite; an existing root is always refused.
            dirs = {"": (root, _identity(_safe_info(root, True)))}
            def check_dir(rel):
                path, ident = dirs[rel]
                _resolved(parent, safe_path)
                _resolved(path, safe_path)
                if _identity(_safe_info(parent, True)) != parent_id or _identity(_safe_info(path, True)) != ident:
                    raise FolderError("Created destination directory changed")
                return path
            entries = sorted(manifest["entries"], key=lambda x: (x["path"].count("/"), x["path"]))
            expected = {"": set()}
            restored_files = []
            for entry in entries:
                _checkpoint(cancel)
                rel = entry["path"]
                parent_rel, _, name = rel.rpartition("/")
                dest = check_dir(parent_rel)/name
                _resolved(dest, safe_path)
                expected[parent_rel].add(name)
                if entry["kind"] == "directory":
                    dest.mkdir()
                    dirs[rel] = (dest, _identity(_safe_info(dest, True)))
                    expected[rel] = set()
                    continue
                def restored_bytes(amount):
                    nonlocal restored
                    restored += amount
                    if progress is not None:
                        progress("restoring", restored)
                with dest.open("xb") as output, archive.open(manifest["root"]+"/"+rel) as stream:
                    _copy_verified(stream, entry["size"], entry["sha256"], cancel, output, restored_bytes)
                    output.flush()
                    os.fsync(output.fileno())
                check_dir(parent_rel)
                _resolved(dest, safe_path)
                restored_files.append((entry, dest, _signature(_safe_info(dest, False))))
            rechecked = 0
            def checked_bytes(amount):
                nonlocal rechecked
                rechecked += amount
                if progress is not None:
                    progress("checking_restored_bytes", rechecked)
            for entry, dest, sig in restored_files:
                check_dir(entry["path"].rpartition("/")[0])
                _resolved(dest, safe_path)
                if _signature(_safe_info(dest, False)) != sig:
                    raise FolderError("Restored file identity changed")
                with dest.open("rb") as actual:
                    if _signature(os.fstat(actual.fileno())) != sig:
                        raise FolderError("Restored file identity changed")
                    _copy_verified(actual, entry["size"], entry["sha256"], cancel, progress=checked_bytes)
                    if _signature(os.fstat(actual.fileno())) != sig:
                        raise FolderError("Restored file changed during verification")
            for rel, names in expected.items():
                _checkpoint(cancel)
                with os.scandir(check_dir(rel)) as iterator:
                    actual = {child.name for child in iterator}
                if actual != names:
                    raise FolderError("Restored directory differs from manifest")
            # An earlier file can be edited while later files are still being
            # hashed. Directory names alone do not prove those bytes remained.
            for _, dest, sig in restored_files:
                _checkpoint(cancel)
                _resolved(dest, safe_path)
                if _signature(_safe_info(dest, False)) != sig:
                    raise FolderError("Restored file changed before completion")
            if _signature(os.fstat(file.fileno())) != signature or _signature(_safe_info(bundle, False)) != signature:
                raise FolderError("Bundle changed during restore")
    return dict(summary, restored_path=str(root), verified=True)
