"""Asterion Control: opt-in local file safety scanner and reversible quarantine.

No fake antivirus claim. A no-findings verdict only covers inspection that was
actually performed; missing ClamAV is reported, never silently counted as clean.
No network calls or scans of other apps' protected Android directories.
"""
from __future__ import annotations
import hashlib
import json
import os
import re
import shutil
import stat
import struct
import subprocess
import threading
import time
import uuid
import zipfile
from pathlib import Path
from contextlib import contextmanager
from typing import BinaryIO
from .bridge_worker_lock import worker_process_lock

_CHUNK = 1024 * 1024
_MAX_FILE = 512 * 1024 * 1024
_MAX_ARCHIVE_ITEMS = 2000
_MAX_DIRECTORY = 16 * 1024 * 1024
_MAX_UNPACKED = 512 * 1024 * 1024
_MAX_RATIO = 200
_RISKY = {".apk",".exe",".dll",".so",".ps1",".bat",".cmd",".sh",".js",
          ".jar",".dex",".scr",".msi",".vbs",".hta",".docm",".xlsm",
          ".pptm",".zip",".7z",".rar",".tar",".gz",".pdf",".epub"}
_EXEC = {".exe",".dll",".so",".ps1",".bat",".cmd",".sh",".js",".jar",
         ".dex",".scr",".msi",".vbs",".hta"}
_LOCK = threading.RLock()
_SAFE_ID = re.compile(r"^[0-9a-f]{32}$")


def _identity(st: os.stat_result) -> tuple:
    return (st.st_dev, st.st_ino, st.st_mode, st.st_size, st.st_mtime_ns, st.st_ctime_ns)


@contextmanager
def _regular_file(path: Path):
    before=path.lstat()
    if not stat.S_ISREG(before.st_mode):raise ValueError("regular_file_required")
    fd=os.open(path,os.O_RDONLY|getattr(os,"O_BINARY",0)|getattr(os,"O_NOFOLLOW",0)|getattr(os,"O_NONBLOCK",0))
    with os.fdopen(fd,"rb",buffering=0) as handle:
        initial=os.fstat(handle.fileno())
        if _identity(initial)!=_identity(before):raise ValueError("file_changed_before_scan")
        yield handle,initial


def _unchanged(path: Path, handle: BinaryIO, initial: os.stat_result) -> bool:
    try:
        return _identity(initial)==_identity(os.fstat(handle.fileno()))==_identity(path.lstat())
    except OSError:
        return False


def _digest(handle: BinaryIO, size_cap: int) -> str:
    handle.seek(0)
    digest=hashlib.sha256();total=0
    while part:=handle.read(min(_CHUNK,size_cap-total+1)):
        total+=len(part)
        if total>size_cap:raise ValueError("file_too_large_for_safe_scan")
        digest.update(part)
    return digest.hexdigest()


def _sha256(path: Path, size_cap: int = _MAX_FILE) -> str:
    with _regular_file(path) as (handle,initial):
        if initial.st_size>size_cap:raise ValueError("file_too_large_for_safe_scan")
        digest=_digest(handle,size_cap)
        if not _unchanged(path,handle,initial):raise ValueError("file_changed_during_scan")
        return digest


def _zip_directory_budget(handle: BinaryIO) -> None:
    # Reject oversized central directories before ZipFile builds its in-memory
    # index. Check the same EOCD selection used by the stdlib. ZIP64 and split
    # archives remain explicitly unsupported by this bounded static inspector.
    size=handle.seek(0,os.SEEK_END)
    handle.seek(max(0,size-65557))
    tail=handle.read(65557)
    if len(tail)>=22 and tail[-22:-18]==b"PK\x05\x06" and tail[-2:]==b"\0\0":
        offset=len(tail)-22
    else:
        offset=tail.rfind(b"PK\x05\x06")
    if offset<0 or len(tail)-offset<22:raise ValueError("invalid_archive")
    _,disk,cd_disk,disk_count,count,cd_size,cd_offset,comment=struct.unpack_from("<4s4H2LH",tail,offset)
    if offset+22+comment!=len(tail):raise ValueError("invalid_archive")
    if disk or cd_disk or disk_count!=count:raise ValueError("split_archive_not_inspected")
    absolute_offset=size-len(tail)+offset
    if absolute_offset>=20:
        handle.seek(absolute_offset-20)
        if handle.read(4)==b"PK\x06\x07":raise ValueError("zip64_archive_not_inspected")
    if count==65535 or cd_size==0xffffffff or cd_offset==0xffffffff:raise ValueError("zip64_archive_not_inspected")
    if count>_MAX_ARCHIVE_ITEMS:raise ValueError("archive_entry_count_exceeds_limit")
    if cd_size>_MAX_DIRECTORY:raise ValueError("archive_directory_exceeds_limit")
    if cd_size>absolute_offset or cd_offset>absolute_offset-cd_size:raise ValueError("invalid_archive")

def _kind(head: bytes) -> str:
    if head.startswith(b"MZ"): return "pe_executable"
    if head.startswith(b"\x7fELF"): return "elf_binary"
    if head[:4] in (b"PK\x03\x04",b"PK\x05\x06"): return "zip_container"
    if head.startswith(b"%PDF-"): return "pdf"
    if head.startswith(b"#!"): return "script"
    if head.startswith(b"\xd0\xcf\x11\xe0"): return "compound_document"
    if head.startswith(b"Rar!\x1a\x07"): return "rar_container"
    if head.startswith(b"7z\xbc\xaf\x27\x1c"): return "sevenzip_container"
    return "other"


def _zip_findings(handle: BinaryIO) -> tuple[list[str],dict]:
    findings=[]
    meta={"entries_inspected":0,"declared_uncompressed_bytes":0,"nested_archives":0}
    try:
        _zip_directory_budget(handle)
        with zipfile.ZipFile(handle) as archive:
            entries=archive.infolist()
            if len(entries)>_MAX_ARCHIVE_ITEMS:
                return ["archive_entry_count_exceeds_limit"],meta
            total=0;seen=set()
            for entry in entries:
                total+=entry.file_size
                if total>_MAX_UNPACKED:
                    findings.append("archive_expansion_exceeds_limit");break
                ratio=entry.file_size/max(1,entry.compress_size)
                if entry.file_size>8*1024*1024 and ratio>_MAX_RATIO:
                    findings.append("suspicious_compression_ratio");break
                if stat.S_ISLNK(entry.external_attr >> 16):
                    findings.append("archive_contains_symbolic_link")
                if entry.flag_bits & 1:
                    findings.append("encrypted_archive_entry_not_inspected")
                name=entry.filename.replace("\\","/")
                segments=[x for x in name.split("/") if x]
                if name.startswith("/") or ".." in segments or re.match(r"^[a-zA-Z]:",name):
                    findings.append("archive_path_traversal")
                # Windows can alias names which look distinct in a ZIP. Report
                # ambiguous members without extracting or interpreting them.
                normalized="/".join(x.rstrip(" .").casefold() for x in segments)
                if normalized in seen:findings.append("archive_ambiguous_member_name")
                seen.add(normalized)
                if any(":" in x or x.rstrip(" .")!=x or x.rstrip(" .").split(".")[0].upper() in
                       {"CON","PRN","AUX","NUL",*(f"COM{i}" for i in range(1,10)),*(f"LPT{i}" for i in range(1,10))}
                       for x in segments):findings.append("archive_unsafe_windows_name")
                ext=Path(name).suffix.lower()
                if ext in _EXEC:
                    findings.append("archive_contains_executable")
                if ext in {".zip",".7z",".rar",".gz",".tar"}:
                    meta["nested_archives"]+=1
                    findings.append("nested_archive_not_inspected")
                meta["entries_inspected"]+=1
            meta["declared_uncompressed_bytes"]=total
    except ValueError as exc:
        known={"split_archive_not_inspected","zip64_archive_not_inspected","archive_entry_count_exceeds_limit","archive_directory_exceeds_limit"}
        findings.append(str(exc) if str(exc) in known else "invalid_archive")
    except (zipfile.BadZipFile,OSError,struct.error,UnicodeError):
        findings.append("invalid_archive")
    return sorted(set(findings)),meta


def scan(path: Path, *, level: str = "auto", antivirus: str | None = None) -> dict:
    """Bounded non-destructive scan. Passing files does not imply virus-free."""
    if level not in {"auto","quick","standard","deep"}:
        raise ValueError("unsupported_scan_level")
    path=Path(path)
    if path.is_symlink():raise ValueError("symbolic_link_not_scannable")
    path=path.resolve(strict=True)
    if not path.is_file() or not stat.S_ISREG(path.stat().st_mode):
        raise ValueError("regular_file_required")
    ext=path.suffix.lower()
    selected=("deep" if ext in _RISKY else "standard") if level=="auto" else level
    started=time.monotonic()
    with _regular_file(path) as (file,initial):
        size=initial.st_size
        if size>_MAX_FILE:
            return {"ok":False,"verdict":"unscannable","reason":"file_too_large",
                    "size":size,"max_bytes":_MAX_FILE,"profile":selected}
        def changed():
            return {"ok":False,"verdict":"incomplete","reason":"file_changed_during_scan","safe_guarantee":False}
        try:
            digest=_digest(file,size)
            file.seek(0);kind=_kind(file.read(4096));findings=[]
            if ext in {".txt",".jpg",".jpeg",".png",".mp4",".mp3"} and kind in {
                "pe_executable","elf_binary","script"}:
                findings.append("extension_content_mismatch")
            if kind=="compound_document" or ext in {".docm",".xlsm",".pptm"}:
                findings.append("macro_or_legacy_document_requires_review")
            zip_info=None
            if (selected in {"standard","deep"} and kind=="zip_container") or (
                selected=="deep" and ext in {".apk",".zip",".epub",".jar"}):
                zip_findings,zip_info=_zip_findings(file);findings+=zip_findings
            if selected!="quick" and (kind in {"rar_container","sevenzip_container"} or ext in {".tar",".gz"}):
                findings.append("archive_structure_not_inspected")
            engine_status="not_available"
            candidate=antivirus if antivirus is not None else shutil.which("clamscan")
            if not _unchanged(path,file,initial):return changed()
            if selected!="quick" and candidate:
                try:
                    file.seek(0)
                    # Supply the already opened content, not a separately
                    # resolved path. StreamMaxLength and engine limits can
                    # still restrict ClamAV coverage; no clean guarantee.
                    run=subprocess.run([candidate,"--no-summary","--infected","-"],
                        stdin=file,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,timeout=80,check=False)
                    if run.returncode==1:
                        engine_status="malware_detected";findings.append("antivirus_signature_match")
                    elif run.returncode==0:engine_status="scanned_no_signature"
                    else:engine_status="scanner_error"
                except (OSError,subprocess.TimeoutExpired):engine_status="scanner_error"
            if not _unchanged(path,file,initial) or _digest(file,size)!=digest or not _unchanged(path,file,initial):
                return changed()
        except (OSError,ValueError):
            if not _unchanged(path,file,initial):return changed()
            raise
    if "antivirus_signature_match" in findings:
        verdict="malicious"
    elif findings:
        verdict="suspicious"
    elif selected!="quick" and engine_status!="scanned_no_signature":
        verdict="incomplete"
    else:
        verdict="no_known_threat_detected"
    return {
        "ok":True,"profile":selected,"verdict":verdict,
        "file_sha256":digest,"size":size,"detected_type":kind,
        "antivirus":engine_status,"findings":sorted(set(findings)),
        "archive":zip_info,"duration_ms":round((time.monotonic()-started)*1000,2),
        "coverage":"read_only_static_and_optional_local_signature",
        "safe_guarantee":False,
        "cloud_upload":False,
    }


def _vault(root: Path) -> Path:
    vault=root.resolve()/ "quarantine"
    if vault.is_symlink():raise ValueError("unsafe_quarantine_vault")
    vault.mkdir(parents=True,exist_ok=True,mode=0o700)
    if os.name!="nt":vault.chmod(0o700)
    return vault


def _write_meta(path:Path,entry:dict):
    temp=path.with_name(path.name+"."+uuid.uuid4().hex+".pending")
    try:
        with temp.open("x",encoding="utf-8") as handle:
            if os.name!="nt":os.chmod(temp,0o600)
            json.dump(entry,handle,sort_keys=True)
            handle.flush();os.fsync(handle.fileno())
        os.replace(temp,path)
    finally:
        temp.unlink(missing_ok=True)


def _entry(root:Path,item_id:str):
    if not _SAFE_ID.fullmatch(item_id):raise ValueError("invalid_quarantine_id")
    meta=root/(item_id+".json");blob=root/(item_id+".blob")
    if meta.is_symlink() or blob.is_symlink():raise ValueError("unsafe_quarantine_record")
    data=json.loads(meta.read_text("utf-8"))
    if (not isinstance(data,dict) or data.get("id")!=item_id or not isinstance(data.get("sha256"),str)
        or not re.fullmatch(r"[0-9a-f]{64}",data["sha256"]) or not isinstance(data.get("source"),str)
        or not Path(data["source"]).is_absolute() or type(data.get("size")) is not int or data["size"]<0
        or type(data.get("created_at_ms")) is not int or data.get("state") not in
        {"move_pending","quarantined","integrity_review","restore_pending","restored"}
        or ("restore_destination" in data and (not isinstance(data["restore_destination"],str)
            or not Path(data["restore_destination"]).is_absolute()))):
        raise ValueError("quarantine_metadata_invalid")
    return meta,blob,data


def quarantine(source:Path,vault_root:Path,expected_sha256:str)->dict:
    """Owner-approved same-filesystem atomic move with durable pre-move receipt."""
    source=Path(source)
    if source.is_symlink():raise ValueError("invalid_source")
    source=source.resolve(strict=True)
    if not re.fullmatch(r"[0-9a-f]{64}",expected_sha256):raise ValueError("expected_sha256_required")
    root=_vault(Path(vault_root))
    if not source.is_file() or source.is_relative_to(root):raise ValueError("invalid_source")
    with _LOCK,worker_process_lock(root/".quarantine.lock"):
        if source.stat().st_nlink!=1:raise ValueError("source_has_multiple_hardlinks")
        if _sha256(source)!=expected_sha256:raise ValueError("file_changed_before_quarantine")
        if source.stat().st_dev!=root.stat().st_dev:raise ValueError("quarantine_requires_same_filesystem")
        token=uuid.uuid4().hex
        destination=root/(token+".blob");meta=root/(token+".json")
        if os.path.lexists(destination) or os.path.lexists(meta):raise FileExistsError("quarantine_id_collision")
        entry={"id":token,"source":str(source),"sha256":expected_sha256,"size":source.stat().st_size,
            "created_at_ms":time.time_ns()//1000000,"state":"move_pending"}
        _write_meta(meta,entry)
        try:
            # Atomic no-clobber publication of the vault copy. Retain the
            # pending receipt if interruption occurs before unlinking source.
            os.link(source,destination,follow_symlinks=False)
            if not os.path.samefile(source,destination) or _sha256(destination)!=expected_sha256:
                raise ValueError("file_changed_during_quarantine")
            source.unlink()
        except BaseException:
            # Keep durable pending receipt; never remove potential evidence.
            raise
        if _sha256(destination)!=expected_sha256:
            entry["state"]="integrity_review";_write_meta(meta,entry)
            raise ValueError("file_changed_during_quarantine")
        entry["state"]="quarantined";_write_meta(meta,entry)
    return {"ok":True,"id":token,"sha256":expected_sha256,"state":"quarantined","reversible":True}


def original_destination(item_id:str,vault_root:Path)->Path:
    _,_,entry=_entry(_vault(Path(vault_root)),item_id)
    return Path(entry["source"])


def restore(item_id:str,vault_root:Path,approved_destination:Path|None=None)->dict:
    """No-clobber restore. Retain the receipt even after successful restoration."""
    root=_vault(Path(vault_root))
    with _LOCK,worker_process_lock(root/".quarantine.lock"):
        meta,blob,entry=_entry(root,item_id)
        original=Path(entry["source"])
        dest=original if approved_destination is None else Path(approved_destination)
        if dest.is_symlink() or dest.resolve().is_relative_to(root):raise ValueError("unsafe_restore_destination")
        dest=dest.resolve()
        state=entry["state"]
        if state=="integrity_review":raise ValueError("quarantine_integrity_review_required")
        if state in {"restore_pending","restored"} and dest!=Path(entry.get("restore_destination",entry["source"])):
            raise ValueError("restore_destination_changed")
        if state=="move_pending" and dest!=original and original.exists():
            raise ValueError("interrupted_move_original_requires_review")
        if state=="restored":
            if dest.is_file() and _sha256(dest)==entry["sha256"]:
                if blob.exists():
                    if not os.path.samefile(blob,dest):raise ValueError("restored_blob_identity_changed")
                    blob.unlink()
                return {"ok":True,"id":item_id,"state":"restored","sha256":entry["sha256"]}
            raise ValueError("restored_destination_changed")
        if not dest.parent.is_dir():raise FileNotFoundError("destination_parent_missing")
        if not blob.is_file() or _sha256(blob)!=entry["sha256"]:raise ValueError("quarantine_integrity_failed")
        # Hard-link creation fails atomically if destination exists. No silent
        # overwrite, cross-volume copy, or deletion of original bytes on failure.
        if entry.get("state") in {"restore_pending","move_pending"} and dest.exists():
            if not os.path.samefile(blob,dest):raise FileExistsError("destination_already_exists")
        else:
            if dest.exists():raise FileExistsError("destination_already_exists")
            entry["state"]="restore_pending";entry["restore_destination"]=str(dest);_write_meta(meta,entry)
            os.link(blob,dest)
        if not os.path.samefile(blob,dest) or _sha256(dest)!=entry["sha256"]:
            raise ValueError("restore_integrity_failed")
        entry["state"]="restored";entry["restore_destination"]=str(dest);_write_meta(meta,entry)
        # Only the duplicate vault link is removed; destination is retained.
        blob.unlink()
    return {"ok":True,"id":item_id,"state":"restored","sha256":entry["sha256"]}


def inventory(vault_root:Path,limit:int=50)->dict:
    if not 1<=limit<=100:raise ValueError("invalid_limit")
    root=_vault(Path(vault_root));rows=[];unreadable=0
    for file in sorted(root.glob("*.json"),key=lambda p:p.stat().st_mtime,reverse=True)[:limit]:
        try:
            _,blob,entry=_entry(root,file.stem)
            state=entry.get("state","quarantined")
            if state=="move_pending":
                original=Path(entry["source"])
                state=("move_interrupted_source_retained" if blob.is_file() and original.exists() and os.path.samefile(blob,original)
                       else "move_receipt_pending" if blob.is_file() else "move_not_observed")
            if state=="quarantined" and not blob.is_file():state="missing_blob_review"
            rows.append({"id":entry["id"],"sha256":entry["sha256"],"size":entry["size"],
                "created_at_ms":entry["created_at_ms"],"state":state})
        except (ValueError,KeyError,OSError):unreadable+=1
    return {"ok":True,"items":rows,"count":len(rows),"unreadable_in_page":unreadable}
