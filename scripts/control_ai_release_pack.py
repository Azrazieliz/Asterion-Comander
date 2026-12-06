"""Assemble and verify the actual native AI delivery set, not a donor APK.

Uses the existing signed Android profile and existing owner-import mechanism.
A diagnostic build can exercise a measured candidate without claiming quality.
A production package must carry reviewed, identity-matched qualification evidence.
No download, credential extraction, signing, installation or model promotion occurs here.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import stat
import subprocess
import tempfile
import zipfile

_NAME=re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]{0,119}\.gguf")
_SHA=re.compile(r"[0-9a-f]{64}")
_LEGACY_SHA="373db06783953f0981572d008f183eb2167b93304f5adbf7c4ce6ed6a91ee437"
_OWNER_CERT="9bc439712a0a460cc4703ebf254aaaf9bf3cc6e67b0ced6fc12162ed3ca3b9ad"
_NATIVE="jniLibs/arm64-v8a/libasterion_llm.so"
_TEXT="assets/models/control-model.json"
_VISION="assets/models/control-vision.json"
_MANIFEST="delivery-manifest.json"
_ROOT=Path(__file__).resolve().parents[1]
_CHUNK=1024*1024


def _unique(items):
    result={}
    for key,value in items:
        if key in result:
            raise ValueError("duplicate_json_key:"+key)
        result[key]=value
    return result


def _json(path):
    if not path.is_file() or path.is_symlink() or path.stat().st_size>8*1024*1024:
        raise ValueError("invalid_manifest_file:"+path.name)
    with path.open("r",encoding="utf-8") as source:
        return json.load(source,object_pairs_hook=_unique)


def _canonical(value):
    return json.dumps(value,ensure_ascii=False,sort_keys=True,separators=(",",":")).encode("utf-8")


def _digest(path):
    if path.is_symlink() or not path.is_file():
        raise ValueError("missing_regular_artifact:"+path.name)
    with path.open("rb") as source:
        return hashlib.file_digest(source,"sha256").hexdigest()


def _write(path,value):
    path.parent.mkdir(parents=True,exist_ok=True)
    with path.open("xb") as target:
        target.write(_canonical(value)+b"\n")
        target.flush()
        os.fsync(target.fileno())


def _artifact(row):
    name=row.get("file")
    size=row.get("bytes")
    sha=row.get("sha256")
    if (not isinstance(name,str) or not _NAME.fullmatch(name)
        or type(size) is not int or not 1024*1024<=size<=15_000_000_000
        or not isinstance(sha,str) or not _SHA.fullmatch(sha)):
        raise ValueError("invalid_signed_artifact")
    if sha==_LEGACY_SHA or re.search(r"qwen3[-_. ]?0[._]6b",name,re.I):
        raise ValueError("rejected_legacy_model")
    return name,size,sha


def _distribution(row):
    value=row.get("distribution")
    if value not in ("bundled","owner_import"):
        raise ValueError("explicit_model_distribution_required")
    return value


def _validate_profile(text,vision):
    if text.get("schema_version")!=1 or vision.get("schema_version")!=1:
        raise ValueError("unsupported_profile_schema")
    artifacts={}
    tiers=[text]+text.get("fallback_profiles",[])
    if not 1<=len(tiers)<=4:
        raise ValueError("invalid_model_tier_count")
    identities=set()
    def register(row,distribution,kind):
        name,size,sha=_artifact(row)
        key=name.casefold()
        item={"file":name,"bytes":size,"sha256":sha,"distribution":distribution,"kind":kind}
        if key in artifacts and artifacts[key]!=item:
            raise ValueError("model_artifact_collision:"+name)
        artifacts[key]=item
        return name,sha
    for tier in tiers:
        dist=_distribution(tier)
        base_name,base_sha=register(tier,dist,"text")
        if base_sha in identities:
            raise ValueError("duplicate_model_tier")
        identities.add(base_sha)
        adapter=tier.get("adapter")
        if adapter is not None:
            if adapter.get("base_sha256")!=base_sha:
                raise ValueError("adapter_base_binding_mismatch")
            register(adapter,dist,"adapter")
    vdist=_distribution(vision)
    name,base_sha=register(vision["base"],vdist,"vision")
    if vision["projector"].get("base_sha256")!=base_sha:
        raise ValueError("projector_base_binding_mismatch")
    register(vision["projector"],vdist,"projector")
    return sorted(artifacts.values(),key=lambda x:x["file"])


def _check_native(path):
    with path.open("rb") as source:
        head=source.read(64)
    if (len(head)<64 or head[:6]!=b"\x7fELF\x02\x01"
        or int.from_bytes(head[18:20],"little")!=183):
        raise ValueError("native_runtime_not_arm64_elf")


def _check_gguf(path):
    with path.open("rb") as source:
        head=source.read(24)
    if (len(head)!=24 or head[:4]!=b"GGUF"
        or int.from_bytes(head[4:8],"little") not in (2,3)
        or int.from_bytes(head[8:16],"little")==0):
        raise ValueError("invalid_gguf_header:"+path.name)


def _copy(source,target,expected_size=None,expected_sha=None):
    if source.is_symlink() or not source.is_file():
        raise ValueError("missing_regular_artifact:"+source.name)
    before=source.stat()
    if not stat.S_ISREG(before.st_mode):
        raise ValueError("invalid_artifact_type")
    target.parent.mkdir(parents=True,exist_ok=True)
    h=hashlib.sha256()
    total=0
    with source.open("rb") as inp,target.open("xb") as out:
        while chunk:=inp.read(_CHUNK):
            out.write(chunk)
            h.update(chunk)
            total+=len(chunk)
            if expected_size is not None and total>expected_size:
                raise ValueError("artifact_size_mismatch:"+source.name)
        out.flush()
        os.fsync(out.fileno())
    after=source.stat()
    if (before.st_size,before.st_mtime_ns,before.st_ino)!=(after.st_size,after.st_mtime_ns,after.st_ino):
        raise ValueError("artifact_changed_during_copy:"+source.name)
    digest=h.hexdigest()
    if ((expected_size is not None and total!=expected_size)
        or (expected_sha is not None and digest!=expected_sha)):
        raise ValueError("artifact_integrity_mismatch:"+source.name)
    return {"bytes":total,"sha256":digest}


def _tree_files(root):
    if not root.exists():
        return []
    if not root.is_dir() or root.is_symlink():
        raise ValueError("invalid_delivery_directory")
    result=[]
    for path in root.rglob("*"):
        if path.is_symlink():
            raise ValueError("delivery_symlink:"+path.name)
        if path.is_file():
            result.append(path)
    return sorted(result)


def _profile_configuration(profile):
    # Evidence is an output of qualification, not an input to inference.
    # Excluding its own hash prevents a circular identity dependency.
    return hashlib.sha256(_canonical({k:v for k,v in profile.items()
        if k not in ("qualification_evidence_sha256","fallback_profiles")})).hexdigest()


def _verify_qualification(text,vision,evidence_dir,runtime_sha,purpose):
    evidence={}
    profiles=[(tier,"text") for tier in [text]+text.get("fallback_profiles",[])]
    profiles.append((vision,"vision"))
    for profile,kind in profiles:
        digest=profile.get("qualification_evidence_sha256","")
        if not digest:
            if purpose=="production":
                raise ValueError("qualified_evidence_missing:"+kind)
            continue
        if not isinstance(digest,str) or not _SHA.fullmatch(digest):
            raise ValueError("invalid_qualification_digest")
        path=evidence_dir/(digest+".json")
        if _digest(path)!=digest:
            raise ValueError("qualification_evidence_digest_mismatch")
        data=_json(path)
        # Match the actual bytes and configuration, including a different
        # quantization or projector. Do not promote by model name.
        if kind=="text":
            base=profile["sha256"]
            secondary=profile.get("adapter",{}).get("sha256","")
        else:
            base=profile["base"]["sha256"]
            secondary=profile["projector"]["sha256"]
        identity={"base_sha256":base,"adapter_sha256":secondary,
                  "runtime_sha256":runtime_sha,
                  "configuration_sha256":_profile_configuration(profile)}
        if data.get("execution_identity")!=identity:
            raise ValueError("qualification_execution_identity_mismatch:"+kind)
        if purpose=="production":
            # The signed profile may reference a reviewed qualification,
            # never a conversion report or a bare claimed score. This gate
            # checks the retained report's scope; its substantive judgments
            # remain subject to the actual independent owner review.
            if (data.get("schema")!="asterion.control.qualified-execution/1"
                or data.get("quality_gate_passed") is not True
                or data.get("physical_device_verified") is not True
                or data.get("training_overlap_checked") is not True):
                raise ValueError("unqualified_execution:"+kind)
        evidence[digest]=path
    return evidence


def stage(destination,model_dir,text_profile,vision_profile,native_library,
          *,purpose="diagnostic",evidence_dir=None,source_root=None):
    if purpose not in ("diagnostic","production"):
        raise ValueError("invalid_delivery_purpose")
    source_root=Path(source_root or _ROOT/"android/app/src/main")
    model_dir=Path(model_dir)
    text=_json(Path(text_profile))
    vision=_json(Path(vision_profile))
    artifacts=_validate_profile(text,vision)
    native_library=Path(native_library)
    _check_native(native_library)
    native_sha=_digest(native_library)
    proof_dir=Path(evidence_dir) if evidence_dir else model_dir
    evidence=_verify_qualification(text,vision,proof_dir,native_sha,purpose)
    destination=Path(destination).absolute()
    if destination.exists() or destination.is_symlink():
        raise FileExistsError(destination)
    destination.parent.mkdir(parents=True,exist_ok=True)
    tmp=Path(tempfile.mkdtemp(prefix=".control-ai-stage-",dir=destination.parent))
    try:
        # Preserve non-model assets and other existing JNI libraries, but
        # never inherit old model weights or manifests from a donor build.
        for folder in ("assets","jniLibs"):
            origin=source_root/folder
            for source in _tree_files(origin):
                rel=folder+"/"+source.relative_to(origin).as_posix()
                if rel in (_TEXT,_VISION,_NATIVE) or source.suffix.lower()==".gguf":
                    continue
                _copy(source,tmp/rel)
        _copy(native_library,tmp/_NATIVE,expected_sha=native_sha)
        _write(tmp/_TEXT,text)
        _write(tmp/_VISION,vision)
        for item in artifacts:
            source=model_dir/item["file"]
            _check_gguf(source)
            prefix="assets/models/" if item["distribution"]=="bundled" else "delivery/models/"
            _copy(source,tmp/(prefix+item["file"]),item["bytes"],item["sha256"])
        for digest,path in evidence.items():
            _copy(path,tmp/("qualification/"+digest+".json"),expected_sha=digest)
        files={}
        for folder in ("assets","jniLibs","delivery","qualification"):
            for path in _tree_files(tmp/folder):
                files[path.relative_to(tmp).as_posix()]={"bytes":path.stat().st_size,"sha256":_digest(path)}
        _write(tmp/_MANIFEST,{"schema":"asterion.control.ai-delivery/1",
            "purpose":purpose,"runtime_sha256":native_sha,
            "artifacts":artifacts,"files":files,
            "installed":False,"owner_accepted":False})
        verify_stage(tmp,purpose=purpose)
        if destination.exists():
            raise FileExistsError(destination)
        os.rename(tmp,destination)
        return _json(destination/_MANIFEST)
    finally:
        if tmp.exists():
            shutil.rmtree(tmp)


def verify_stage(root,*,purpose=None):
    root=Path(root)
    manifest=_json(root/_MANIFEST)
    if manifest.get("schema")!="asterion.control.ai-delivery/1" or manifest.get("purpose") not in ("diagnostic","production"):
        raise ValueError("invalid_delivery_manifest")
    if purpose is not None and manifest["purpose"]!=purpose:
        raise ValueError("delivery_purpose_mismatch")
    files=manifest["files"]
    actual={p.relative_to(root).as_posix():p for folder in ("assets","jniLibs","delivery","qualification")
            for p in _tree_files(root/folder)}
    if set(actual)!=set(files):
        raise ValueError("delivery_file_inventory_changed")
    for rel,path in actual.items():
        row=files[rel]
        if path.stat().st_size!=row["bytes"] or _digest(path)!=row["sha256"]:
            raise ValueError("delivery_file_changed:"+rel)
    text=_json(root/_TEXT)
    vision=_json(root/_VISION)
    artifacts=_validate_profile(text,vision)
    if manifest["artifacts"]!=artifacts:
        raise ValueError("delivery_profile_inventory_mismatch")
    native_sha=files[_NATIVE]["sha256"]
    if native_sha!=manifest["runtime_sha256"]:
        raise ValueError("delivery_runtime_identity_changed")
    _check_native(root/_NATIVE)
    required=set()
    for item in artifacts:
        rel=("assets/models/" if item["distribution"]=="bundled" else "delivery/models/")+item["file"]
        if files.get(rel)!={"bytes":item["bytes"],"sha256":item["sha256"]}:
            raise ValueError("delivery_model_missing_or_mismatched:"+item["file"])
        required.add(rel)
        _check_gguf(root/rel)
    if {rel for rel in actual if rel.lower().endswith(".gguf")}!=required:
        raise ValueError("unexpected_model_artifact")
    _verify_qualification(text,vision,root/"qualification",native_sha,manifest["purpose"])
    return manifest


def _tool_output(executable,*args):
    tool=Path(executable).resolve(strict=True)
    if not tool.is_file():
        raise ValueError("invalid_android_verification_tool")
    command=[str(tool),*(str(x) for x in args)]
    if os.name=="nt" and tool.suffix.lower() in (".bat",".cmd"):
        command=["cmd.exe","/d","/c",subprocess.list2cmdline(command)]
    result=subprocess.run(command,capture_output=True,text=True,encoding="utf-8",
                          errors="replace",check=True,timeout=180)
    return result.stdout


def _verify_owner_apk_identity(apk,apksigner,aapt,version_code,version_name):
    if (apksigner is None or aapt is None or type(version_code) is not int
        or version_code<=941 or not isinstance(version_name,str)
        or not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+",version_name)):
        raise ValueError("owner_signer_and_new_version_verification_required")
    report=_tool_output(apksigner,"verify","--print-certs",apk)
    certs=re.findall(r"(?m)^\s*(?:Signer #\d+|V[234](?:\.\d+)? Signer):?\s+certificate SHA-256 digest:\s*([0-9a-fA-F]{64})\s*$",report)
    if not certs or set(x.lower() for x in certs)!={_OWNER_CERT}:
        raise ValueError("apk_original_signer_mismatch")
    badging=_tool_output(aapt,"dump","badging",apk)
    if (not re.search(r"(?m)^package: name='com\.asterion\.control' versionCode='"+str(version_code)+
                      r"' versionName='"+re.escape(version_name)+r"'(?:\s|$)",badging)
        or "application-debuggable" in badging):
        raise ValueError("apk_package_version_or_debuggable_mismatch")
    return _OWNER_CERT


def verify_apk(apk,root,*,purpose=None,apksigner=None,aapt=None,version_code=None,version_name=None):
    manifest=verify_stage(root,purpose=purpose)
    certificate=None
    if manifest["purpose"]=="production" or apksigner is not None:
        certificate=_verify_owner_apk_identity(apk,apksigner,aapt,version_code,version_name)
    expected={}
    for rel,row in manifest["files"].items():
        if rel.startswith("assets/"):
            expected[rel]=row
        elif rel.startswith("jniLibs/"):
            expected["lib/"+rel[len("jniLibs/"):]]=row
    with zipfile.ZipFile(apk) as archive:
        names=archive.namelist()
        if len(set(names))!=len(names):
            raise ValueError("duplicate_apk_member")
        # No stale donor weight may be packaged even if the new profile is correct.
        if {n for n in names if n.startswith("assets/") and n.lower().endswith(".gguf")} != {
            n for n in expected if n.lower().endswith(".gguf")}:
            raise ValueError("unexpected_apk_model_inventory")
        if {n for n in names if n.startswith("assets/models/") and n in (_TEXT,_VISION)}!={_TEXT,_VISION}:
            raise ValueError("apk_profile_missing")
        for name,row in expected.items():
            entry=archive.getinfo(name)
            if entry.file_size!=row["bytes"]:
                raise ValueError("apk_asset_size_mismatch:"+name)
            if name.lower().endswith(".gguf") and entry.compress_type!=zipfile.ZIP_STORED:
                raise ValueError("apk_model_not_uncompressed:"+name)
            with archive.open(entry) as source:
                if hashlib.file_digest(source,"sha256").hexdigest()!=row["sha256"]:
                    raise ValueError("apk_asset_digest_mismatch:"+name)
    return {"state":"exact_delivery_content_verified","purpose":manifest["purpose"],
            "apk_sha256":_digest(Path(apk)),"runtime_sha256":manifest["runtime_sha256"],
            "bundled":[x["file"] for x in manifest["artifacts"] if x["distribution"]=="bundled"],
            "required_owner_import":[x["file"] for x in manifest["artifacts"] if x["distribution"]=="owner_import"],
            "signature_verified":certificate is not None,"signer_sha256":certificate,
            "installed":False,"owner_accepted":False}


def main():
    parser=argparse.ArgumentParser()
    commands=parser.add_subparsers(dest="command",required=True)
    make=commands.add_parser("stage")
    for name in ("destination","model-dir","text-profile","vision-profile","native-library"):
        make.add_argument("--"+name,type=Path,required=True)
    make.add_argument("--evidence-dir",type=Path)
    make.add_argument("--purpose",choices=("diagnostic","production"),default="diagnostic")
    verify=commands.add_parser("verify-stage")
    verify.add_argument("root",type=Path)
    verify.add_argument("--purpose",choices=("diagnostic","production"))
    apk=commands.add_parser("verify-apk")
    apk.add_argument("apk",type=Path)
    apk.add_argument("root",type=Path)
    apk.add_argument("--purpose",choices=("diagnostic","production"))
    apk.add_argument("--apksigner",type=Path)
    apk.add_argument("--aapt",type=Path)
    apk.add_argument("--version-code",type=int)
    apk.add_argument("--version-name")
    args=parser.parse_args()
    if args.command=="stage":
        report=stage(args.destination,args.model_dir,args.text_profile,args.vision_profile,args.native_library,
                     purpose=args.purpose,evidence_dir=args.evidence_dir)
    elif args.command=="verify-stage":
        report=verify_stage(args.root,purpose=args.purpose)
    else:
        report=verify_apk(args.apk,args.root,purpose=args.purpose,apksigner=args.apksigner,
            aapt=args.aapt,version_code=args.version_code,version_name=args.version_name)
    print(json.dumps(report,indent=2))


if __name__=="__main__":
    main()
