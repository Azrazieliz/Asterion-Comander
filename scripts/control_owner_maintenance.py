"""Private 0.9.43 maintenance packaging with the exact incumbent 0.9.42 payload.

No device, network, key handling, publishing, inference or production promotion.
Run only on the owner's existing protected build host.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import shutil
import stat
import subprocess
import tempfile
import zipfile

if __package__:
    from .control_ai_release_pack import _OWNER_CERT, _verify_owner_apk_identity
else:
    from control_ai_release_pack import _OWNER_CERT, _verify_owner_apk_identity

DONOR_REV = "5869acc2f5f5715e43720d6df69471db31b4a9a7"
DONOR_CODE, DONOR_VERSION = 942, "0.9.42"
TARGET_CODE, TARGET_VERSION = 943, "0.9.43"
ENDPOINT = "assets/control-cellular-endpoint.json"
TEXT = "assets/models/control-model.json"
LLM = "lib/arm64-v8a/libasterion_llm.so"
PINNED_INTERFACE = ("android/app/src/main/cpp", "android/app/proguard-rules.pro",
    "android/app/src/main/java/com/asterion/control/OnDeviceLlm.java",
    "android/app/src/main/java/com/asterion/control/OnDeviceModelProfile.java")
ROOT = Path(__file__).resolve().parents[1]
META = "owner-maintenance-manifest.json"
MAX_PAYLOAD = 16_000_000_000
DIGEST = re.compile(r"[a-f0-9]{64}")
REV = re.compile(r"[a-f0-9]{40}")
PART = re.compile(r"[a-zA-Z0-9_-][a-zA-Z0-9._-]{0,169}")


def need(ok, reason):
    if not ok:
        raise ValueError(reason)


def json_read(path):
    def unique(items):
        obj = {}
        for key, value in items:
            need(key not in obj, "duplicate_private_receipt_key")
            obj[key] = value
        return obj
    need(path.is_file() and not path.is_symlink() and path.stat().st_size <= 1_000_000,
         "missing_or_invalid_private_receipt")
    result = json.loads(path.read_text(encoding="utf-8-sig"), object_pairs_hook=unique)
    need(isinstance(result, dict), "invalid_private_receipt")
    return result


def blob(path):
    need(path.is_file() and not path.is_symlink(), "private_apk_missing_or_not_regular")
    first = path.stat()
    need(0 < first.st_size <= MAX_PAYLOAD, "apk_size_invalid")
    with path.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    after = path.stat()
    need((first.st_dev, first.st_ino, first.st_mtime_ns, first.st_size) ==
         (after.st_dev, after.st_ino, after.st_mtime_ns, after.st_size), "apk_changed_during_read")
    return {"bytes": first.st_size, "sha256": digest}


def git(root, *args):
    return subprocess.check_output(["git", "-C", str(root), *args], text=True,
        encoding="utf-8", stderr=subprocess.PIPE, timeout=60,
        env={**os.environ, "GIT_NO_REPLACE_OBJECTS": "1"}).strip()


def source(root, revision):
    need(isinstance(revision, str) and REV.fullmatch(revision) and
         git(root, "rev-parse", "HEAD") == revision, "unconfirmed_target_source_revision")
    need(not git(root, "status", "--porcelain", "--untracked-files=no")
        and not git(root, "ls-files", "--others", "--exclude-standard", "--", "android/app/src")
        and not git(root, "ls-files", "--others", "--ignored", "--exclude-standard", "--", "android/app/src"),
        "target_checkout_has_dirty_or_shadow_source")
    need(git(root, "merge-base", DONOR_REV, revision) == DONOR_REV, "incumbent_source_not_ancestor")
    donor = git(root, "ls-tree", "-r", DONOR_REV, "--", *PINNED_INTERFACE)
    need(len(donor.splitlines()) >= len(PINNED_INTERFACE) and
         donor == git(root, "ls-tree", "-r", revision, "--", *PINNED_INTERFACE),
         "incumbent_native_jni_or_profile_contract_changed")


def donor_identity(donor, receipt, signer, aapt):
    proof = json_read(receipt)
    need(proof.get("source") == DONOR_REV and proof.get("version") == DONOR_VERSION
         and type(proof.get("version_code")) is int and proof["version_code"] == DONOR_CODE
         and proof.get("signer") == _OWNER_CERT and type(proof.get("size")) is int
         and isinstance(proof.get("sha256"), str) and DIGEST.fullmatch(proof["sha256"]),
         "incumbent_receipt_identity_mismatch")
    found = blob(donor)
    need(found == {"bytes": proof["size"], "sha256": proof["sha256"]}, "incumbent_apk_changed_or_wrong")
    _verify_owner_apk_identity(donor, signer, aapt, DONOR_CODE, DONOR_VERSION)
    return found


def is_payload(name):
    return name.startswith(("assets/models/", "lib/")) or name == ENDPOINT


def inventory(apk, extract=None):
    """Hash all incumbent model assets and all native library members. Only the
    app-owned JNI library is added to the overlay: Maven/AAR libraries must
    remain byte-identical in the resulting APK, not be injected a second time."""
    payload = {}
    total = 0
    with zipfile.ZipFile(apk) as archive:
        members = archive.infolist()
        need(len(members) <= 100_000 and len({m.filename for m in members}) == len(members),
             "duplicate_or_excessive_apk_entries")
        seen = set()
        for member in members:
            name = member.filename
            if member.is_dir():
                continue
            need(not name.lower().endswith(".gguf") or name.startswith("assets/models/"),
                 "unscoped_model_in_apk")
            if not is_payload(name):
                continue
            parts = name.split("/")
            need(all(PART.fullmatch(x) and not x.endswith(".") for x in parts) and
                 not any(re.fullmatch(r"(?i)(?:CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])(?:\..*)?",x) for x in parts)
                 and name.casefold() not in seen, "unsafe_or_aliased_apk_member")
            seen.add(name.casefold())
            mode = (member.external_attr >> 16) & 0xFFFF
            need(stat.S_IFMT(mode) in (0, stat.S_IFREG) and not (member.flag_bits & 1),
                 "unreadable_apk_member")
            total += member.file_size
            need(member.file_size > 0 and total <= MAX_PAYLOAD, "invalid_apk_member_size")
            need(not name.endswith(".gguf") or member.compress_type == zipfile.ZIP_STORED,
                 "model_not_mmap_compatible")
            if name.startswith("lib/"):
                need(len(parts) == 3 and name.endswith(".so"), "unsupported_native_member")
            target = extract / staged_name(name) if extract is not None and staged_name(name) is not None else None
            if target is not None:
                target.parent.mkdir(parents=True, exist_ok=True)
            out = target.open("xb") if target is not None else None
            try:
                digest, count = hashlib.sha256(), 0
                with archive.open(member) as inp:
                    while chunk := inp.read(1024 * 1024):
                        count += len(chunk)
                        need(count <= member.file_size, "apk_member_expanded_length_disagrees")
                        digest.update(chunk)
                        if out is not None:
                            out.write(chunk)
                need(count == member.file_size, "apk_member_length_disagrees")
                payload[name] = {"sha256": digest.hexdigest(), "bytes": count}
                if out is not None:
                    out.flush()
                    os.fsync(out.fileno())
            finally:
                if out is not None:
                    out.close()
    need(TEXT in payload and ENDPOINT in payload and LLM in payload,
         "incumbent_model_profile_endpoint_or_runtime_missing")
    return payload


def staged_name(name):
    if name.startswith("assets/"):
        return PurePosixPath(name)
    if name.rsplit("/", 1)[-1] == "libasterion_llm.so":
        return PurePosixPath("jniLibs", *name.split("/")[1:])
    return None


def stage(root, revision, donor, receipt, signer, aapt, output):
    source(root, revision)
    donor_hash = donor_identity(donor, receipt, signer, aapt)
    need(not output.exists() and not output.is_symlink(), "private_stage_already_exists")
    output.parent.mkdir(parents=True, exist_ok=True)
    scratch = Path(tempfile.mkdtemp(prefix=".owner-maintenance-", dir=output.parent))
    try:
        payload = inventory(donor, scratch)
        need(blob(donor) == donor_hash, "incumbent_apk_changed_during_stage")
        record = {"schema": "asterion.control.owner-maintenance/1", "target_revision": revision,
                  "donor_revision": DONOR_REV, "donor": donor_hash, "payload": payload}
        with (scratch / META).open("x", encoding="utf-8") as file:
            json.dump(record, file, sort_keys=True)
            file.flush()
            os.fsync(file.fileno())
        need(not output.exists(), "private_stage_already_exists")
        scratch.rename(output)
    finally:
        if scratch.exists():
            shutil.rmtree(scratch)
    return {"private_maintenance_stage_ready": True, "target_revision": revision,
            "donor_revision": DONOR_REV, "payload_entries": len(payload), "production": False}


def verify_stage(root, revision, donor, receipt, signer, aapt, staged):
    source(root, revision)
    donor_hash = donor_identity(donor, receipt, signer, aapt)
    manifest = json_read(staged / META)
    need(manifest.get("schema") == "asterion.control.owner-maintenance/1" and
         manifest.get("target_revision") == revision and manifest.get("donor_revision") == DONOR_REV and
         manifest.get("donor") == donor_hash, "private_stage_identity_mismatch")
    payload = inventory(donor)
    need(manifest.get("payload") == payload and blob(donor) == donor_hash, "private_stage_payload_mismatch")
    expected = {p.as_posix(): row for name, row in payload.items() if (p := staged_name(name)) is not None}
    actual = {}
    for folder in ("assets", "jniLibs"):
        base = staged / folder
        need(base.is_dir() and not base.is_symlink(), "invalid_private_stage_directory")
        for path in base.rglob("*"):
            need(not path.is_symlink(), "private_stage_symlink")
            if path.is_file():
                actual[path.relative_to(staged).as_posix()] = blob(path)
    need(expected == actual, "private_stage_files_changed")
    return payload


def verify_apk(root, revision, donor, receipt, signer, aapt, staged, apk):
    payload = verify_stage(root, revision, donor, receipt, signer, aapt, staged)
    before = blob(apk)
    _verify_owner_apk_identity(apk, signer, aapt, TARGET_CODE, TARGET_VERSION)
    need(inventory(apk) == payload and blob(apk) == before,
         "maintenance_apk_model_runtime_or_pairing_payload_changed")
    return {"schema": "asterion.control.owner-maintenance-receipt/1", "source": revision,
            "version": TARGET_VERSION, "version_code": TARGET_CODE,
            "size": before["bytes"], "sha256": before["sha256"], "signer": _OWNER_CERT,
            "donor_source": DONOR_REV, "preserved_payload_entries": len(payload),
            "owner_only": True, "production": False, "installed": False, "owner_accepted": False}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=("stage", "verify-stage", "verify-apk"))
    parser.add_argument("--root", type=Path, default=ROOT)
    parser.add_argument("--revision", required=True)
    parser.add_argument("--donor", type=Path, required=True)
    parser.add_argument("--donor-receipt", type=Path, required=True)
    parser.add_argument("--apksigner", type=Path, required=True)
    parser.add_argument("--aapt", type=Path, required=True)
    parser.add_argument("--staged", type=Path, required=True)
    parser.add_argument("--apk", type=Path)
    args = parser.parse_args()
    base = (args.root, args.revision, args.donor, args.donor_receipt, args.apksigner, args.aapt, args.staged)
    if args.action == "stage":
        result = stage(*base)
    elif args.action == "verify-apk":
        need(args.apk is not None, "maintenance_apk_path_required")
        result = verify_apk(*base, args.apk)
    else:
        verify_stage(*base)
        result = {"private_maintenance_stage_verified": True, "production": False}
    print(json.dumps(result, sort_keys=True))


if __name__ == "__main__":
    main()
