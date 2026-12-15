#!/usr/bin/env python3
"""Build the unified native Control/WP09 Android delivery; never install it.
Uses installed tools and the owner's licensed local QAIRT SDK. Verifies the
immutable shared base and explicit corrections before and after the build.
"""
import argparse
import json
import os
import pathlib
import platform
import re
import shutil
import subprocess
import tempfile
import zipfile
from verify_control_wp09 import verify as verify_foundation
from control_native_delivery import adapted_java_bytes, default_ndk_host, source_inventory, verify_stage, sha
ROOT=pathlib.Path(__file__).resolve().parents[1]
def run(args,env):subprocess.run([str(x) for x in args],cwd=ROOT,env=env,check=True)

def cargo_stage_environments(env, stage, *, phone=False, offline=False):
    """Share the caller's registry cache, not intermediate or output trees."""
    if "CARGO_ENCODED_RUSTFLAGS" in env:
        # Even an empty encoded value wins over RUSTFLAGS in Cargo. The
        # immutable WP09 producer adds its native search path via RUSTFLAGS;
        # both builds add the Android page-alignment flag there. Do not lose
        # those additions or silently discard the caller's encoded settings.
        raise ValueError("CARGO_ENCODED_RUSTFLAGS overrides the required Android RUSTFLAGS; "
                         "unset it and explicitly review any user flags passed in RUSTFLAGS")
    base = dict(env)
    # WP09's phone profile is already offline. Apply that restriction, or
    # the caller's explicit request, to the second Cargo root and rustup too.
    if phone or offline or env.get("CARGO_NET_OFFLINE", "").strip().lower() in ("true", "1"):
        base.update(CARGO_NET_OFFLINE="true", RUSTUP_AUTO_INSTALL="0")
        for key in list(base):
            if key == "CARGO_REGISTRY_TOKEN" or (key.startswith("CARGO_REGISTRIES_") and key.endswith("_TOKEN")):
                del base[key]

    def child(target):
        # Cargo can place intermediates outside target-dir via build.build-dir.
        return dict(base, CARGO_TARGET_DIR=target, CARGO_BUILD_TARGET_DIR=target,
                    CARGO_BUILD_BUILD_DIR=target)

    shared = child((stage / "wp09-target").as_posix())
    shared["ASTERION_EXPECTED_SOURCE_REVISION"] = ""
    control = child(str(stage / "cargo-target"))
    return shared, control

def control_build_command(triple, env):
    flags = ["--offline"] if env.get("CARGO_NET_OFFLINE") == "true" else []
    return ["cargo", "build", "--locked", *flags, "--release", "--lib", "--target", triple,
            "--manifest-path", ROOT / "native/control-intelligence/Cargo.toml"]

# An emergency reserve, not a promise that a complete build will fit.
WINDOWS_BUILD_RESERVE = 1024 ** 3


def require_windows_build_space(output, env):
    volumes = [("build destination", output.parent)]
    if system_root := env.get("SystemRoot"):
        volumes.append(("Windows system volume", pathlib.Path(system_root)))
    if cargo_home := env.get("CARGO_HOME"):
        volumes.append(("Cargo cache", pathlib.Path(cargo_home)))
    for purpose, path in volumes:
        try:
            probe = path.resolve()
            while not probe.is_dir():
                if probe.exists() or probe == probe.parent:
                    raise OSError("no existing directory")
                probe = probe.parent
            free = shutil.disk_usage(probe).free
        except OSError as exc:
            raise ValueError(f"Cannot verify free space for the native build ({purpose}: {path})") from exc
        if free < WINDOWS_BUILD_RESERVE:
            raise ValueError(f"Not enough free space for the native build ({purpose}: {probe}); "
                             f"{free // (1024 ** 2)} MiB free, at least 1024 MiB reserved")


def stage_java_sdk(delivery):
    """Adapt only the SDK library loader; never transcode a host source file."""
    sdk = ROOT / "shared/asterion-files/native/android/src"
    for source in sdk.rglob("*.java"):
        target = delivery / "java" / source.relative_to(sdk)
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(adapted_java_bytes(source))


def require_wp09_release8_jdk():
    """Reject incomplete or incompatible PATH toolchains before any build."""
    javac = shutil.which("javac")
    if not javac or not shutil.which("jar"):
        raise ValueError("Installed JDK with javac and jar on PATH required for WP09 host SDK")
    # WP09's immutable AAR script uses --release 8. A Java runtime plus a
    # compiler shim using -source/-target can emit Java 8 class headers while
    # using newer APIs. Check the selected JDK's release signatures without
    # invoking the compiler, changing PATH, or downloading anything.
    reason = ("Selected WP09 javac has no usable Java 8 API signatures in lib/ct.sym. "
              "Put the bin of a complete approved JDK with javac --release 8 on PATH before any shim.")
    try:
        tool = pathlib.Path(javac).resolve(strict=True)
        with zipfile.ZipFile(tool.parent.parent / "lib/ct.sym") as signatures:
            release8_object = [row for row in signatures.infolist()
                               if re.fullmatch(r"[0-9A-Z]*8[0-9A-Z]*/java\.base/java/lang/Object\.sig",
                                               row.filename)]
            if len(release8_object) != 1 or release8_object[0].file_size < 24:
                raise ValueError(reason)
            with signatures.open(release8_object[0]) as source:
                if source.read(4) != bytes.fromhex("cafebabe"):
                    raise ValueError(reason)
    except (OSError, zipfile.BadZipFile) as error:
        raise ValueError(reason) from error


WP09_HOST_JAVA_API = 35


def require_implicit_wp09_platform_metadata(selected_jar, resolved_jar):
    """Check the selected installed package, not just its directory name."""
    folder = selected_jar.parent.resolve()
    properties = folder / "source.properties"
    api = WP09_HOST_JAVA_API
    repair = f"Use an approved installed platforms/android-{api}, or explicitly select an approved ANDROID_JAR."
    if resolved_jar.parent != folder:
        raise ValueError(f"Implicit Android API {api} android.jar resolves outside its SDK package. " + repair)
    try:
        if not properties.is_file() or properties.resolve(strict=True).parent != folder:
            raise OSError("no adjacent SDK descriptor")
        with properties.open("rb") as source:
            raw = source.read(8193)
    except OSError as error:
        raise ValueError(f"Implicit Android API {api} package needs readable adjacent source.properties. " + repair) from error
    if len(raw) > 8192:
        raise ValueError("Invalid oversized Android SDK source.properties. " + repair)
    expected = {"AndroidVersion.ApiLevel", "AndroidVersion.CodeName", "Pkg.Revision"}
    fields = {}
    for line in raw.decode("latin-1").splitlines():
        stripped = line.strip()
        if not stripped or stripped.startswith(("#", "!")):
            continue
        key, *value = re.split(r"\s*[=:]\s*|\s+", stripped, maxsplit=1)
        if key in expected:
            if key in fields:
                raise ValueError(f"Android SDK source.properties has duplicate {key}. " + repair)
            fields[key] = value[0].strip() if value else ""
    observed_api = fields.get("AndroidVersion.ApiLevel", "")
    revision = fields.get("Pkg.Revision", "")
    if not re.fullmatch(r"[1-9][0-9]{0,5}(?:\.[0-9]{1,6}){0,2}", revision):
        raise ValueError("Missing or invalid Pkg.Revision in Android SDK source.properties. " + repair)
    if not re.fullmatch(r"[1-9][0-9]{0,3}", observed_api):
        raise ValueError("Missing or invalid AndroidVersion.ApiLevel in Android SDK source.properties. " + repair)
    if int(observed_api) != api:
        raise ValueError(f"Implicit Android platform reports API {observed_api}, revision {revision}; "
                         f"WP09 requires API {api}. " + repair)
    if fields.get("AndroidVersion.CodeName", "REL") not in ("", "REL"):
        raise ValueError(f"Implicit Android API {api} platform revision {revision} is marked as a preview. " + repair)


def wp09_platform_path(env, *, phone=False):
    """Match WP09's standalone default. Never silently substitute Control's API."""
    if env.get("ANDROID_JAR"):
        return pathlib.Path(env["ANDROID_JAR"])
    if phone and env.get("HOME"):
        return pathlib.Path(env["HOME"]) / "asterion-probe-sdk/android.jar"
    sdk = env.get("ANDROID_HOME") or env.get("ANDROID_SDK_ROOT")
    if not phone and sdk:
        return pathlib.Path(sdk) / f"platforms/android-{WP09_HOST_JAVA_API}/android.jar"
    raise ValueError("Set ANDROID_JAR to an approved Android platform jar for WP09")


def wp09_java_platform(env, *, phone=False):
    """Check selected classpath structure, not SDK licensing or device readiness."""
    selected = wp09_platform_path(env, phone=phone)
    if not selected.is_file() or selected.stat().st_size == 0:
        default = ("$HOME/asterion-probe-sdk/android.jar" if phone
                   else f"platforms/android-{WP09_HOST_JAVA_API}/android.jar")
        raise ValueError("Missing or empty WP09 Android platform. Provide " + default
                         + " or explicitly set ANDROID_JAR to an approved installed platform.")
    jar = selected.resolve(strict=True)
    if not phone and not env.get("ANDROID_JAR"):
        require_implicit_wp09_platform_metadata(selected, jar)
    try:
        with zipfile.ZipFile(jar) as archive:
            for name in ("android/app/Activity.class", "android/view/View.class", "android/os/Build.class"):
                with archive.open(name) as stream:
                    if stream.read(4) != bytes.fromhex("cafebabe"):
                        raise ValueError("Invalid WP09 Android platform class header: " + name)
    except (OSError, KeyError, zipfile.BadZipFile) as error:
        raise ValueError("WP09 Android platform is incomplete; check ANDROID_JAR") from error
    return jar, sha(jar)


def build(output,abis,*,offline=False):
    if output.exists():raise ValueError("Build output must be a new directory")
    output=output.resolve()
    if output.is_relative_to(ROOT/"shared/asterion-files"):raise ValueError("Build artifacts must remain outside the imported source")
    env=os.environ.copy()
    system=platform.system()
    if system=="Windows":require_windows_build_space(output,env)
    foundation=verify_foundation();sources=source_inventory()
    profile=env.get("ASTERION_ANDROID_HOST","")
    if profile not in ("","phone","ndk"):raise ValueError("Unsupported Android host profile")
    phone=profile=="phone" or (not profile and system!="Windows" and platform.machine()=="aarch64" and bool(env.get("PREFIX") and env.get("ANDROID_ROOT")))
    windows=system=="Windows"
    if not shutil.which("cargo") or not shutil.which("rustc"):raise ValueError("Installed Rust compiler and Cargo required")
    if phone:
        # The standalone phone profile prepends its own JAVA_HOME in Bash.
        # Keep its existing gates; the host PATH check below would not
        # describe the compiler selected by that phone-only profile.
        if not shutil.which("javac") or not shutil.which("jar"):
            raise ValueError("Installed JDK with javac and jar required for WP09 host SDK")
    else:
        require_wp09_release8_jdk()
    if env.get("ASTERION_QAIRT_LOCAL_LICENSE_ACK")!="1":raise ValueError("Existing WP09 QAIRT build requires acknowledgment for the local licensed SDK")
    if phone and abis!=["arm64-v8a"]:raise ValueError("Phone builds must target the actual arm64-v8a ABI")
    if phone:
        if windows or not env.get("PREFIX"):raise ValueError("Phone profile requires a local Android host with PREFIX")
        tool_bin=pathlib.Path(env["PREFIX"])/"bin"
    else:
        ndk=env.get("ANDROID_NDK_HOME")
        if not ndk:raise ValueError("Android build needs installed ANDROID_NDK_HOME (or actual phone-host toolchain)")
        host=env.get("ANDROID_NDK_HOST") or default_ndk_host(system)
        env["ANDROID_NDK_HOST"]=host
        ndk=pathlib.Path(ndk)
        if windows:env["ANDROID_NDK_HOME"]=ndk.as_posix()
        tool_bin=ndk/"toolchains/llvm/prebuilt"/host/"bin"
    executable_suffix=".exe" if windows else ""
    readelf=tool_bin/("llvm-readelf"+executable_suffix)
    if not readelf.is_file():raise ValueError("Installed NDK/phone LLVM readelf required")
    platform_jar, platform_digest = wp09_java_platform(env, phone=phone)
    api=env.get("ASTERION_ANDROID_API","29");env["ASTERION_ANDROID_API"]=api;output.parent.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="control-native-",dir=output.parent) as temp:
        stage=pathlib.Path(temp)
        # The standalone root-pin check does not describe an embedded subtree
        # with explicit corrections. This wrapper binds the complete exact
        # baseline+patch identity above and below instead of weakening it.
        shared_env,control_env=cargo_stage_environments(env,stage,phone=phone,offline=offline)
        shared_env["ANDROID_JAR"] = platform_jar.as_posix()
        dependency=stage/"wp09";dependency_builder=ROOT/"shared/asterion-files/native/android/build.sh"
        run(["bash",dependency_builder.as_posix(),dependency.as_posix(),*abis],shared_env)
        if windows:require_windows_build_space(output,env)
        delivery=stage/"delivery";delivery.mkdir(mode=0o700)
        with zipfile.ZipFile(dependency/"asterion-runtime.aar") as archive:
            for entry in archive.infolist():
                path=pathlib.PurePosixPath(entry.filename)
                if path.is_absolute() or ".." in path.parts or "\\" in entry.filename:raise ValueError("Unsafe generic SDK archive entry")
                if entry.is_dir() or not (entry.filename.startswith("jni/") or entry.filename.startswith("assets/")):continue
                relative=pathlib.Path("jniLibs",*path.parts[1:]) if path.parts[0]=="jni" else pathlib.Path(*path.parts)
                if relative.name=="libasterion_store.so":continue
                target=delivery/relative;target.parent.mkdir(parents=True,exist_ok=True)
                with archive.open(entry) as source,target.open("xb") as dest:shutil.copyfileobj(source,dest)
        old_receipt=delivery/"assets/asterion/native-build-receipt.json";old_receipt.rename(old_receipt.with_name("wp09-dependency-build-receipt.json"))
        for abi in abis:
            triple={"arm64-v8a":"aarch64-linux-android","x86_64":"x86_64-linux-android"}[abi];cargo_key=triple.replace("-","_");native_dir=delivery/"jniLibs"/abi;native_env=dict(control_env)
            if phone:
                for compiler in ("clang","clang++"):
                    wrapper=stage/compiler;wrapper.write_text(f'#!/usr/bin/env bash\nexec "{tool_bin/compiler}" --target={triple}{api} "$@"\n');wrapper.chmod(0o700)
                cc,cxx=stage/"clang",stage/"clang++"
            else:
                compiler_suffix=".cmd" if windows else ""
                cc,cxx=(tool_bin/(triple+api+compiler+compiler_suffix) for compiler in ("-clang","-clang++"))
            native_env.update({"CC_"+cargo_key:str(cc),"CXX_"+cargo_key:str(cxx),"AR_"+cargo_key:str(tool_bin/("llvm-ar"+executable_suffix)),"CARGO_TARGET_"+cargo_key.upper()+"_LINKER":str(cc),"ASTERION_CONTROL_ACCEL_LIB_DIR":str(native_dir),"RUSTFLAGS":env.get("RUSTFLAGS","")+" -C link-arg=-Wl,-z,max-page-size=16384"})
            run(control_build_command(triple,native_env),native_env)
            library=pathlib.Path(native_env["CARGO_TARGET_DIR"])/triple/"release/libcontrol_intelligence.so";shutil.copyfile(library,native_dir/library.name)
            run([tool_bin/("llvm-strip"+executable_suffix),"--strip-unneeded",native_dir/library.name],native_env)
        # Generated SDK host copies load the one unified runtime registry.
        stage_java_sdk(delivery)
        if verify_foundation()!=foundation or source_inventory()!=sources:raise ValueError("Source changed during native build; rebuild the exact revision")
        rustc=subprocess.check_output(["rustc","--version","--verbose"],env=control_env,text=True)
        manifest={"schema":"asterion.control.native-delivery/1","foundation":foundation,"sources":sources,"abis":abis,"generalIntelligenceQualified":False,"deviceQualified":False,"sourceBuilt":True,"files":[],"build":{"rustc":rustc,"host":"phone" if phone else "ndk","api":int(api),"profile":"release","locked":True,"rustflags":env.get("RUSTFLAGS",""),"controlCargoLockSha256":sha(ROOT/"native/control-intelligence/Cargo.lock")}}
        if sha(platform_jar) != platform_digest:
            raise ValueError("WP09 Android platform changed during the native build")
        manifest["build"]["androidJavaPlatformSha256"] = platform_digest
        for path in sorted(p for p in delivery.rglob("*") if p.is_file()):manifest["files"].append({"path":path.relative_to(delivery).as_posix(),"bytes":path.stat().st_size,"sha256":sha(path)})
        (delivery/"native-delivery.json").write_text(json.dumps(manifest,indent=2)+"\n");report=verify_stage(delivery,readelf);delivery.rename(output)
    return report

def main(argv=None):
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument("output",type=pathlib.Path);parser.add_argument("--abis",nargs="+",choices=("arm64-v8a","x86_64"),default=["arm64-v8a"])
    parser.add_argument("--offline",action="store_true",help="Require both Cargo roots to use the installed toolchain and local dependency cache")
    args=parser.parse_args(argv);print(json.dumps(build(args.output,args.abis,offline=args.offline),sort_keys=True))

if __name__=="__main__":
    main()
