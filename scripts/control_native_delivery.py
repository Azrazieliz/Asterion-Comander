#!/usr/bin/env python3
"""Verify native reconstruction build artifacts without asserting competence."""
import argparse
import hashlib
import json
import os
import platform
import pathlib
import re
import shutil
import struct
import subprocess
import zipfile
from verify_control_wp09 import verify as verify_foundation
ROOT=pathlib.Path(__file__).resolve().parents[1]
PUBLIC={"libc.so","libm.so","libdl.so","liblog.so","libandroid.so","libvulkan.so","libz.so","libOpenCL.so","libcdsprpc.so","libadsprpc.so","libGLESv2.so","libGLESv3.so","libEGL.so","libjnigraphics.so","libmediandk.so","libaaudio.so","libnativewindow.so"}
REQUIRED_QAIRT={"libQnnHtp.so","libQnnHtpPrepare.so","libQnnSystem.so","libQnnHtpV81Stub.so","libQnnHtpV81CalculatorStub.so"}
MANIFEST="native-delivery.json"
def load_json(path, *, expected_sha256=None):
    def unique(pairs):
        value={}
        for key,item in pairs:
            if key in value:raise ValueError("Duplicate native manifest field: "+key)
            value[key]=item
        return value
    raw = path.read_bytes()
    if expected_sha256 is not None and hashlib.sha256(raw).hexdigest() != expected_sha256:
        raise ValueError("Native stage changed during verification")
    return json.loads(raw, object_pairs_hook=unique)
def sha(path):
    if path.is_symlink() or not path.is_file():raise ValueError("Missing regular native artifact: "+str(path))
    with path.open("rb") as source:return hashlib.file_digest(source,"sha256").hexdigest()
def source_inventory():
    paths=[p for p in (ROOT/"native/control-intelligence").rglob("*") if p.is_file() and "target" not in p.relative_to(ROOT/"native/control-intelligence").parts and p.suffix in (".rs",".toml",".lock",".json")]
    paths += [ROOT/"scripts"/name for name in ("build_control_native.py","control_native_delivery.py","control_owner_native_abi_plan.py","verify_control_wp09.py","control_self_source.py")]
    # Rust includes both documents in the native language bootstrap.
    paths += [ROOT / "docs/control-native-intelligence" / name
              for name in ("OWNER_REQUIREMENTS.md", "DESIGN_CLARIFICATIONS.md")]
    return [{"path":p.relative_to(ROOT).as_posix(),"sha256":sha(p)} for p in sorted(paths)]
def inspect_elf(path,abi,tool):
    header=subprocess.check_output([str(tool),"-h",str(path)],text=True);dynamic=subprocess.check_output([str(tool),"-d",str(path)],text=True)
    symbols=subprocess.check_output([str(tool),"--dyn-syms","--wide",str(path)],text=True)
    machine={"arm64-v8a":"AArch64","x86_64":"Advanced Micro Devices X86-64"}.get(abi)
    if machine is None or not re.search(r"Machine:\s*"+re.escape(machine),header,re.I):raise ValueError("Native ELF ABI mismatch: "+str(path))
    if path.name=="libcontrol_intelligence.so":
        exported=set()
        for line in symbols.splitlines():
            fields=line.split()
            if (len(fields)>=8 and fields[0].endswith(":") and fields[3]=="FUNC" and fields[4] in ("GLOBAL","WEAK")
                    and fields[5] in ("DEFAULT","PROTECTED") and fields[6]!="UND"):
                exported.add(fields[7].split("@",1)[0])
        for symbol in (
            "Java_com_asterion_control_NativeControlKernel_invoke",
            "Java_com_asterion_control_NativeControlKernel_invokeAuthenticatedContinuation",
            "ast_abi_version",
            "Java_org_asterion_runtime_NativePackage_open0",
            "Java_org_asterion_runtime_NativePackage_request0",
            "Java_org_asterion_runtime_NativeAcceleration_initialize0",
            "Java_com_asterion_control_ElysiumCharacter_renderSelected",
            "Java_com_asterion_control_ElysiumCharacter_cancel",
        ):
            if symbol not in exported:raise ValueError("Missing actual native runtime export: "+symbol)
    for runpath in re.findall(r"\((?:RUNPATH|RPATH)\).*?\[([^]]+)\]",dynamic):
        if runpath!="$ORIGIN":raise ValueError("Nonportable native library search path: "+str(path))
    return re.findall(r"\(NEEDED\).*?\[([^]]+)\]",dynamic)

def verify_wp09_inputs(wp09, abis, files):
    """Reconcile the AAR receipt with the already hashed standalone inputs."""
    rows = wp09.get("libraryReceipts")
    if not isinstance(rows, list):
        raise ValueError("WP09 library receipts are missing")
    # Control replaces only the standalone store. All other AAR JNI files
    # must survive byte-for-byte, once each, under their original ABI.
    stores = {f"jniLibs/{abi}/libasterion_store.so" for abi in abis}
    control = {f"jniLibs/{abi}/libcontrol_intelligence.so" for abi in abis}
    retained = {path for path in files if path.startswith("jniLibs/")} - control
    outstanding = retained | stores
    for row in rows:
        if not isinstance(row, dict) or row.get("abi") not in abis:
            raise ValueError("WP09 library receipt has an undeclared ABI")
        name = row.get("name")
        if not isinstance(name, str) or "/" in name or "\\" in name or not name.endswith(".so"):
            raise ValueError("WP09 library receipt has an invalid name")
        if (type(row.get("bytes")) is not int or row["bytes"] <= 0
                or not isinstance(row.get("sha256"), str) or not re.fullmatch(r"[a-f0-9]{64}", row["sha256"])):
            raise ValueError("WP09 library receipt lacks an exact size or digest")
        path = f"jniLibs/{row['abi']}/{name}"
        if path not in outstanding:
            raise ValueError("WP09 library receipt is duplicated or not present in the delivery")
        outstanding.remove(path)
        if path in retained and (row.get("sha256") != files[path]["sha256"]
                                 or row.get("bytes") != files[path]["bytes"]):
            raise ValueError("WP09 library identity differs from the original AAR: " + path)
    if outstanding:
        raise ValueError("WP09 library receipts do not cover the staged ABI trees")

    dsp = "assets/asterion/qairt/v81/manifest.json"
    if "arm64-v8a" in abis:
        if dsp not in files or wp09.get("qairtDspManifestSha256") != files[dsp]["sha256"]:
            raise ValueError("WP09 DSP manifest identity differs from the original AAR")
    elif "qairtDspManifestSha256" in wp09 or any(p.startswith("assets/asterion/qairt/") for p in files):
        raise ValueError("WP09 DSP assets require an arm64-v8a delivery")

def verify_v81_dsp(dsp_path, profile):
    # Mirror the pinned WP09 package_qairt.py contract. Only an installed
    # NDK-host SDK may lack archive provenance; phone builds extract the pin.
    archive = "e821833cff67b0c55a413c920658cf9132a92e06309b6c26900149fd1a8809da"
    required = {"libQnnHtpV81Skel.so", "libQnnHtpV81.so", "libQnnSystem.so"}
    dsp = load_json(dsp_path)
    if (not isinstance(dsp, dict) or dsp.get("schema") != "asterion.qairt-dsp-assets/1"
            or dsp.get("architecture") != "hexagon-v81" or dsp.get("sdk") != "2.50.40.260831"
            or profile not in ("ndk", "phone") or "archiveSha256" not in dsp
            or dsp["archiveSha256"] not in ((archive, None) if profile == "ndk" else (archive,))):
        raise ValueError("DSP SDK or archive differs from pinned QAIRT packaging")
    rows = dsp.get("files")
    if (not isinstance(rows, list) or len(rows) != len(required)
            or {p.name for p in dsp_path.parent.iterdir()} != required | {dsp_path.name}):
        raise ValueError("DSP asset set differs from pinned QAIRT packaging")
    for row in rows:
        name = row.get("name") if isinstance(row, dict) else None
        if not isinstance(name, str) or name not in required:
            raise ValueError("Unexpected or duplicate DSP asset")
        required.remove(name)
        path = dsp_path.parent / name
        if path.stat().st_size != row.get("bytes") or sha(path) != row.get("sha256"):
            raise ValueError("DSP asset identity differs from pinned QAIRT packaging")

def default_ndk_host(system):
    return {"Windows": "windows-x86_64", "Darwin": "darwin-x86_64"}.get(system, "linux-x86_64")


def select_readelf(explicit, profile):
    """Match the configured NDK for Gradle's implicit repeat verification."""
    if explicit:
        return explicit
    if profile == "ndk":
        home = os.environ.get("ANDROID_NDK_HOME")
        host = os.environ.get("ANDROID_NDK_HOST", default_ndk_host(platform.system()))
        if home and pathlib.Path(home).is_absolute() and re.fullmatch(r"[a-zA-Z0-9][a-zA-Z0-9_.-]*", host):
            binary = "llvm-readelf.exe" if platform.system() == "Windows" else "llvm-readelf"
            tool = pathlib.Path(home) / "toolchains/llvm/prebuilt" / host / "bin" / binary
            if tool.is_file() and os.access(tool, os.X_OK):
                return str(tool)
    return shutil.which("llvm-readelf") or shutil.which("readelf")


def verify_owner_stage_profile(build, wp09, abis):
    # Only existing build receipts qualify. Never infer license acceptance
    # from an SDK location, or allow the phone's isolated fixture profile.
    if wp09.get("sdkLicenseLocalPackagingAcknowledged") is not True:
        raise ValueError("Missing WP09 local packaging acknowledgement")
    if wp09.get("qualificationFixtures") is not False:
        raise ValueError("Owner delivery must exclude WP09 qualification fixtures")
    host = build.get("host")
    if (host not in ("ndk", "phone") or wp09.get("profile") != host
            or (host == "phone" and abis != ["arm64-v8a"])):
        raise ValueError("Owner delivery WP09 build profile or ABI mismatch")
    api = build.get("api")
    # Match the two independent receipts to the supported WP09 native range.
    if (type(api) is not int or not 26 <= api <= 37
            or type(wp09.get("nativeApi")) is not int or wp09["nativeApi"] != api):
        raise ValueError("Owner WP09 native API differs from Control or is unsupported")


def verify_stage(directory,readelf=None,*,owner=False):
    directory=pathlib.Path(directory).resolve();foundation=verify_foundation();manifest_path=directory/MANIFEST
    manifest_sha = sha(manifest_path)
    manifest = load_json(manifest_path, expected_sha256=manifest_sha)
    if manifest.get("schema")!="asterion.control.native-delivery/1":raise ValueError("Wrong native delivery schema")
    if manifest.get("foundation")!=foundation or manifest.get("sources")!=source_inventory():raise ValueError("Native delivery was built from different source or integration corrections")
    if manifest.get("generalIntelligenceQualified") is not False or manifest.get("deviceQualified") is not False:raise ValueError("Build receipt must not impersonate independent competence qualification")
    if manifest.get("sourceBuilt") is not True:raise ValueError("An actual native build receipt is required")
    expected={p["path"]:p for p in manifest["files"]}
    if len(expected)!=len(manifest["files"]):raise ValueError("Duplicate delivery file")
    actual={p.relative_to(directory).as_posix() for p in directory.rglob("*") if p.is_file()}
    if actual!=set(expected)|{MANIFEST}:raise ValueError("Unrecorded or missing native delivery files")
    sdk=ROOT/"shared/asterion-files/native/android/src";expected_java={"java/"+p.relative_to(sdk).as_posix():p for p in sdk.rglob("*.java")}
    if {p for p in expected if p.startswith("java/")}!=set(expected_java):raise ValueError("Native Java host SDK source closure differs")
    for relative,source in expected_java.items():
        if (directory/relative).read_text()!=source.read_text().replace('System.loadLibrary("asterion_store")','System.loadLibrary("control_intelligence")'):raise ValueError("Native Java SDK differs from its single-runtime adaptation: "+relative)
    for relative,item in expected.items():
        if pathlib.PurePosixPath(relative).is_absolute() or ".." in pathlib.PurePosixPath(relative).parts:raise ValueError("Invalid delivery path")
        path=directory/relative
        if path.stat().st_size!=item["bytes"] or sha(path)!=item["sha256"]:raise ValueError("Changed compiled delivery: "+relative)
        if path.suffix.lower() in (".gguf",".tflite",".onnx") or re.search(r"lib(asterion_llm|llama|ggml)",path.name):raise ValueError("Legacy neural payload is not a native reconstruction delivery")
    # The AAR was built as its own Cargo root, before Control linked WP09
    # as a path dependency. Its file hash alone does not bind that build
    # to the standalone lock, and the Control lock cannot substitute for it.
    build = manifest.get("build")
    if (not isinstance(build, dict) or build.get("locked") is not True
            or build.get("controlCargoLockSha256") != sha(ROOT / "native/control-intelligence/Cargo.lock")):
        raise ValueError("Control Cargo.lock receipt is missing, unlocked or stale")
    receipt = "assets/asterion/wp09-dependency-build-receipt.json"
    if receipt not in expected:
        raise ValueError("WP09 Cargo.lock receipt is absent from the delivery")
    wp09 = load_json(directory / receipt, expected_sha256=expected[receipt]["sha256"])
    if (not isinstance(wp09, dict) or wp09.get("schema") != "asterion.phone-native-build/1"
            or wp09.get("cargoLockSha256") != sha(ROOT / "shared/asterion-files/native/Cargo.lock")):
        raise ValueError("WP09 Cargo.lock receipt is invalid or stale")
    tool=select_readelf(readelf,build.get("host"))
    if not tool:raise ValueError("ELF dependency verification needs installed readelf")
    abis=manifest.get("abis")
    if (not isinstance(abis, list) or not abis or any(abi not in ("arm64-v8a", "x86_64") for abi in abis)
            or len(set(abis)) != len(abis)):
        raise ValueError("Actual native ABIs required")
    verify_wp09_inputs(wp09, abis, expected)
    if owner:
        verify_owner_stage_profile(build, wp09, abis)
    for abi in abis:
        libraries={p.name for p in (directory/"jniLibs"/abi).glob("*.so")}
        if not {"libcontrol_intelligence.so","libasterion_accel.so"}<=libraries or "libasterion_store.so" in libraries:raise ValueError("Native runtime must use one unified WP09/Control registry")
        if abi=="arm64-v8a" and not REQUIRED_QAIRT<=libraries:raise ValueError("Incomplete pinned WP09 V81 dependency closure")
        allowed={"libcontrol_intelligence.so","libasterion_accel.so","libc++_shared.so"}
        if abi=="arm64-v8a":allowed|=REQUIRED_QAIRT
        if libraries-allowed:raise ValueError("Unexpected native code in delivery: "+str(sorted(libraries-allowed)))
        for library in libraries:
            for needed in inspect_elf(directory/"jniLibs"/abi/library,abi,tool):
                if needed not in libraries|PUBLIC:raise ValueError("Unpackaged or nonpublic native dependency: "+needed)
    if "arm64-v8a" in abis:
        if wp09.get("profile") != build.get("host"):
            raise ValueError("WP09 DSP host profile differs from Control")
        verify_v81_dsp(directory / "assets/asterion/qairt/v81/manifest.json", wp09.get("profile"))
    if sha(manifest_path) != manifest_sha:
        raise ValueError("Native stage changed during verification")
    return {"ok":True,"nativeApi":build.get("api"),"nativeFilesVerified":len(expected),"abis":abis,"qualificationFixtures":wp09.get("qualificationFixtures"),"deliverySha256":manifest_sha,"compiledArtifactVerified":True,"deviceExecutionPerformed":False,"intelligenceQualified":False}

def manifest_dump_args(aapt, apk):
    option = ["--file"] if pathlib.Path(aapt).stem.lower().startswith("aapt2") else []
    return ["dump", "xmltree", apk, *option, "AndroidManifest.xml"]

def verify_native_manifest_tree(tree, *, native_api=None):
    """Require the final application contract, not just JNI files in the ZIP."""
    applications, libraries, sdk_declarations, stack = [], [], [], []
    seen_manifest = False
    for raw in tree.splitlines():
        line = raw.lstrip()
        depth = len(raw) - len(line)
        if line.startswith(("E: ", "N: ")):
            # AAPT and AAPT2 print each local namespace at the element's
            # original depth, then indent the E: line. Pop to its real parent
            # before that extra indentation can turn a sibling into a child.
            while stack and depth <= stack[-1][0]:
                stack.pop()
            if line.startswith("N: "):
                continue
            name = line[3:].split(" ", 1)[0]
            if not stack:
                if seen_manifest or name != "manifest":
                    raise ValueError("Expected one Android manifest root")
                seen_manifest = True
            elif name == "manifest":
                raise ValueError("Nested Android manifest")
            attrs = {}
            stack.append((depth, name, attrs))
            path = tuple(item[1] for item in stack)
            if path == ("manifest", "application"):
                applications.append(attrs)
            elif path == ("manifest", "application", "uses-native-library"):
                libraries.append(attrs)
            elif path == ("manifest", "uses-sdk"):
                sdk_declarations.append(attrs)
            elif name in ("application", "uses-native-library", "uses-sdk"):
                raise ValueError("Invalid Android manifest parent for " + name)
        elif stack and depth > stack[-1][0] and line.startswith("A: "):
            match = re.fullmatch(
                r"A: (?:android|http://schemas\.android\.com/apk/res/android):"
                r"(extractNativeLibs|hasCode|required|name|minSdkVersion)(?:\((0x[0-9a-fA-F]+)\))?="
                r"(.+?)(?: \(Raw: \".*\"\))?", line)
            if match:
                key, resource_id, value = match.groups()
                if key == "minSdkVersion" and (not resource_id or int(resource_id, 16) != 0x0101020C):
                    raise ValueError("APK minSdkVersion is not the compiled Android attribute")
                attrs = stack[-1][2]
                if key in attrs:
                    raise ValueError("Duplicate Android manifest attribute: " + key)
                attrs[key] = value
    # AAPT prints compiled TYPE_INT_BOOLEAN; AAPT2 prints true/false.
    enabled = ("true", "(type 0x12)0xffffffff", "(type 0x12)0x1")
    if len(applications) != 1 or applications[0].get("extractNativeLibs") not in enabled:
        raise ValueError("WP09 requires explicit native extraction in the packaged application")
    if applications[0].get("hasCode", "true") not in enabled:
        raise ValueError("Control requires android:hasCode enabled in the packaged application")
    for name in ("libcdsprpc.so", "libadsprpc.so"):
        declarations = [attrs for attrs in libraries if attrs.get("name") == f'"{name}"']
        if len(declarations) != 1 or declarations[0].get("required") not in ("false", "(type 0x12)0x0"):
            raise ValueError("Packaged application requires one optional FastRPC declaration for " + name)
    if native_api is None:
        return None
    if len(sdk_declarations) != 1:
        raise ValueError("APK needs one explicit minSdkVersion on the manifest's uses-sdk")
    value = sdk_declarations[0].get("minSdkVersion", "")
    # aapt2 prints the compiled integer; legacy aapt shows type and hex.
    # Do not use any decorative Raw value or resolve a package reference.
    if re.fullmatch(r"[0-9]{1,10}", value):
        minimum = int(value)
    else:
        hex_value = re.fullmatch(r"(?:\(type 0x1[01]\)\s*)?(0x[0-9a-fA-F]{1,8})", value)
        minimum = int(hex_value[1], 16) if hex_value else 0
    if not 1 <= minimum <= 0x7FFFFFFF:
        raise ValueError("APK minSdkVersion must be a positive compiled Android API level")
    if native_api > minimum:
        raise ValueError(f"Native stage API {native_api} exceeds packaged Android minSdkVersion {minimum}")
    return minimum

def legacy_payload(name):
    return (name.lower().endswith((".gguf", ".tflite", ".onnx"))
            or re.search(r"lib(asterion_llm|llama|ggml)", name, re.I) is not None)


def verify_primary_dex_envelope(archive, entry):
    # Matching JNI libraries alone do not prove that the package contains its
    # Java host code. Inspect a bounded envelope, not compressed class bodies.
    if entry is None:
        raise ValueError("APK is missing primary classes.dex application bytecode")
    with archive.open(entry) as stream:
        header = stream.read(0x70)
    # DEX 041 containers are experimental and not for production Android apps.
    if len(header) != 0x70 or not re.fullmatch(rb"dex\n(?:03[5789]|040)\0", header[:8]):
        raise ValueError("APK primary DEX has a missing or invalid production header")
    version = int(header[4:7])
    file_size, header_size, endian = struct.unpack_from("<III", header, 32)
    class_count, class_offset = struct.unpack_from("<II", header, 96)
    if header_size != 0x70 or endian != 0x12345678 or file_size != entry.file_size:
        raise ValueError("APK primary DEX has an invalid extent or endianness")
    # Standard class_def_item entries are 32 bytes and four-byte aligned.
    if (class_count < 1 or class_offset < header_size or class_offset % 4
            or class_offset + 32 * class_count > file_size):
        raise ValueError("APK primary DEX has no complete declared class table")
    return {"version": version, "memberBytes": file_size, "declaredClasses": class_count}


def verify_native_members(archive, files, *, staged_abis=None, require_app_code=False):
    # Validate the complete inventory before any payload lookup. ZIP's
    # name lookup alone does not establish a one-to-one member identity.
    paths, members = set(), {}
    for entry in archive.infolist():
        name = entry.filename
        path = name.removesuffix("/")
        if (entry.orig_filename != name or "\\" in name or "\x00" in name
                or re.match(r"^[A-Za-z]:", name)
                or any(part in ("", ".", "..") for part in path.split("/"))):
            raise ValueError("Noncanonical native package member")
        if path in paths:
            raise ValueError("Duplicate or ambiguous native package member")
        paths.add(path)
        if path == name:
            members[path] = entry
    if any(parent.as_posix() in members for path in paths for parent in pathlib.PurePosixPath(path).parents):
        raise ValueError("Native package member is both a file and directory")
    staged = {}
    for item in files:
        source = item["path"]
        if source.startswith("jniLibs/"):
            staged["lib/" + source[len("jniLibs/"):]] = item
        elif source.startswith("assets/"):
            staged[source] = item
    runtime_abis = {match[1] for name in staged
                    if (match := re.fullmatch(r"lib/([^/]+)/libcontrol_intelligence\.so", name))}
    if staged_abis is not None and runtime_abis != set(staged_abis):
        raise ValueError("Control library ABI roster differs from verified stage")
    if staged_abis is not None or runtime_abis:
        # Android can choose an APK ABI based on any standard native member,
        # not only libraries from Control's own stage. Dependencies alone
        # must not advertise an ABI that lacks the verified Control runtime.
        packaged_abis = {match[1] for name in members if name.startswith("lib/")
                         and (match := re.fullmatch(r"lib/([^/]+)/lib[^/]*\.so", name))}
        expected_abis = runtime_abis
        if packaged_abis != expected_abis:
            unsupported = ", ".join(sorted(packaged_abis - expected_abis)) or "none"
            missing = ", ".join(sorted(expected_abis - packaged_abis)) or "none"
            raise ValueError(f"APK native ABI roster differs from verified runtime stage: "
                             f"unsupported {unsupported}; missing {missing}. "
                             "Package only ABIs with a complete verified Control runtime.")
    # The Gradle merger also brings in Tor, WireGuard and app assets. Only the
    # unified runtime, its accelerators and DSP tree belong to this stage.
    for name in members:
        basename = name.rsplit("/", 1)[-1]
        if legacy_payload(basename):
            raise ValueError("APK retained a conventional-model fallback")
        runtime = (name.startswith("lib/") and basename.endswith(".so")
                   and (basename.startswith(("libasterion_", "libcontrol_intelligence", "libQnn"))
                        or basename == "libc++_shared.so"))
        if (runtime or name.startswith("assets/asterion/qairt/")) and name not in staged:
            raise ValueError("APK contains an unrecorded native runtime member: " + name)
    dex_envelope = verify_primary_dex_envelope(archive, members.get("classes.dex")) if require_app_code else None
    for target, item in staged.items():
        if target not in members:
            raise ValueError("Native delivery member missing from APK: " + target)
        with archive.open(members[target]) as stream:
            if hashlib.file_digest(stream, "sha256").hexdigest() != item["sha256"]:
                raise ValueError("APK differs from verified native delivery: " + target)
    return dex_envelope

def verify_apk(apk,directory,apksigner,aapt,version_code,version_name,readelf=None):
    report=verify_stage(directory,readelf,owner=True)
    native_api = report.get("nativeApi")
    if type(native_api) is not int or native_api < 1:
        raise ValueError("Missing or invalid native API in the verified stage")
    manifest_path = pathlib.Path(directory) / MANIFEST
    manifest = load_json(manifest_path, expected_sha256=report["deliverySha256"])
    from control_ai_release_pack import _tool_output, _verify_owner_apk_identity
    from control_self_source import verify_packaged_assets
    apk = pathlib.Path(apk)
    apk_digest = sha(apk)
    certificate = _verify_owner_apk_identity(apk, apksigner, aapt, version_code, version_name)
    minimum = verify_native_manifest_tree(_tool_output(aapt, *manifest_dump_args(aapt, apk)),
                                         native_api=native_api)
    with zipfile.ZipFile(apk) as archive:
        dex_envelope = verify_native_members(archive, manifest["files"], staged_abis=report["abis"],
                                             require_app_code=True)
        self_source = verify_packaged_assets(archive)
    if sha(apk) != apk_digest:
        raise ValueError("Owner APK changed during signer or package verification")
    return dict(report, signerSha256=certificate, apkSha256=apk_digest, apkVerified=True,
                apkNativeAbis=sorted(report["abis"]), apkMinSdkVersion=minimum,
                primaryDexEnvelope=dex_envelope, bundledSelfSource=self_source)
if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__);sub=parser.add_subparsers(dest="command",required=True)
    stage=sub.add_parser("verify-stage");stage.add_argument("root",type=pathlib.Path);stage.add_argument("--readelf")
    apk=sub.add_parser("verify-apk");apk.add_argument("apk",type=pathlib.Path);apk.add_argument("root",type=pathlib.Path)
    apk.add_argument("--apksigner",required=True);apk.add_argument("--aapt",required=True);apk.add_argument("--version-code",type=int,required=True);apk.add_argument("--version-name",required=True);apk.add_argument("--readelf")
    args=parser.parse_args()
    result=verify_stage(args.root,args.readelf) if args.command=="verify-stage" else verify_apk(args.apk,args.root,args.apksigner,args.aapt,args.version_code,args.version_name,args.readelf)
    print(json.dumps(result,sort_keys=True))
