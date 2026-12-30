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
import shutil
import subprocess
import tempfile
import zipfile
from verify_control_wp09 import verify as verify_foundation
from control_native_delivery import source_inventory, verify_stage, sha
from control_cellular_asset import CELLULAR_ASSET, read_cellular_asset
from control_compiler_resource_profile import profile as compiler_profile, owned_partition_profiles
ROOT=pathlib.Path(__file__).resolve().parents[1]
def run(args,env):subprocess.run([str(x) for x in args],cwd=ROOT,env=env,check=True)

def bind_windows_rust_host_linker(env, machine):
    """Keep host build scripts on the installed MSVC linker under Git Bash.

    Cargo compiles host build scripts even for an Android target. Git Bash
    prepends GNU utilities, including an incompatible executable named link.
    Bind the *host* target independently from the NDK target.
    """
    architecture = machine.lower()
    if architecture in ("amd64", "x86_64"):
        triple, host, target = "X86_64", "Hostx64", "x64"
    elif architecture in ("arm64", "aarch64"):
        triple, host, target = "AARCH64", "Hostarm64", "arm64"
    else:
        raise ValueError(f"Unsupported Windows Rust MSVC host architecture: {machine}")
    key = f"CARGO_TARGET_{triple}_PC_WINDOWS_MSVC_LINKER"
    explicit = env.get(key)
    installed = env.get("VCToolsInstallDir")
    linker = pathlib.Path(explicit) if explicit else (
        pathlib.Path(installed) / "bin" / host / target / "link.exe" if installed else None
    )
    if (linker is None or not linker.is_absolute() or
            linker.name.lower() not in ("link.exe", "lld-link.exe") or not linker.is_file()):
        raise ValueError("Installed MSVC host linker required; initialize the Visual Studio "
                         f"developer environment or set {key} to its absolute executable path")
    env[key] = linker.resolve().as_posix()
    excluded = [part for part in env.get("MSYS2_ENV_CONV_EXCL", "").split(";") if part]
    if "*" not in excluded and key not in excluded:
        env["MSYS2_ENV_CONV_EXCL"] = ";".join([*excluded, key])

LOW_MEMORY_RELEASE = {
    "CARGO_BUILD_JOBS": "1",
    "CARGO_PROFILE_RELEASE_LTO": "false",
    "CARGO_PROFILE_RELEASE_CODEGEN_UNITS": "32",
    "CARGO_PROFILE_RELEASE_DEBUG": "0",
}

def cargo_stage_environments(env, stage, *, phone=False, offline=False, low_memory=False):
    """Share the caller's registry cache, not intermediate or output trees."""
    base = dict(env)
    if low_memory:
        # Process-local compiler settings, not system-wide changes. Keep
        # release optimization enabled; reduce simultaneous LLVM work.
        base.update(LOW_MEMORY_RELEASE)
        partitions=owned_partition_profiles(ROOT)
        scheduling=partitions["control-intelligence"]
        base.update(CARGO_BUILD_JOBS=str(scheduling["compilerWorkers"]),
                    CONTROL_NATIVE_COMPILER_PARTITIONS=json.dumps(partitions,separators=(",",":")))
        # Each separately owned crate gets the partition count derived from
        # its own canonical source extent; unrelated dependencies keep the
        # established low-memory profile rather than recompiling unnecessarily.
        local_temp = (stage / "compiler-temp").as_posix()
        base.update(TEMP=local_temp, TMP=local_temp, TMPDIR=local_temp)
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
    partitions=json.loads(env.get("CONTROL_NATIVE_COMPILER_PARTITIONS","{}"))
    overrides=[]
    for name in ("control-intelligence","control-engineering-core","control-cognitive-execution-core","control-semantic-core","control-voice-core"):
        if name in partitions:
            units=int(partitions[name]["codegenUnits"])
            if units<1:raise ValueError("Invalid owned compiler partition count")
            overrides.extend(["--config",f"profile.release.package.{name}.codegen-units={units}"])
    return ["cargo", "build", "--locked", *flags, *overrides, "--release", "--lib", "--target", triple,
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


def build(output,abis,*,offline=False,cellular_endpoint=None,low_memory=False):
    owner_endpoint = read_cellular_asset(cellular_endpoint) if cellular_endpoint is not None else None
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
    if not shutil.which("javac") or not shutil.which("jar"):raise ValueError("Installed JDK with javac and jar required for WP09 host SDK")
    if env.get("ASTERION_QAIRT_LOCAL_LICENSE_ACK")!="1":raise ValueError("Existing WP09 QAIRT build requires acknowledgment for the local licensed SDK")
    if windows:bind_windows_rust_host_linker(env,platform.machine())
    if phone and abis!=["arm64-v8a"]:raise ValueError("Phone builds must target the actual arm64-v8a ABI")
    if phone:
        if windows or not env.get("PREFIX"):raise ValueError("Phone profile requires a local Android host with PREFIX")
        tool_bin=pathlib.Path(env["PREFIX"])/"bin"
    else:
        ndk=env.get("ANDROID_NDK_HOME")
        if not ndk:raise ValueError("Android build needs installed ANDROID_NDK_HOME (or actual phone-host toolchain)")
        host=env.get("ANDROID_NDK_HOST") or {"Windows":"windows-x86_64","Darwin":"darwin-x86_64"}.get(system,"linux-x86_64")
        env["ANDROID_NDK_HOST"]=host
        ndk=pathlib.Path(ndk)
        if windows:env["ANDROID_NDK_HOME"]=ndk.as_posix()
        tool_bin=ndk/"toolchains/llvm/prebuilt"/host/"bin"
    executable_suffix=".exe" if windows else ""
    readelf=tool_bin/("llvm-readelf"+executable_suffix)
    if not readelf.is_file():raise ValueError("Installed NDK/phone LLVM readelf required")
    api=env.get("ASTERION_ANDROID_API","29");env["ASTERION_ANDROID_API"]=api;output.parent.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="control-native-",dir=output.parent) as temp:
        stage=pathlib.Path(temp)
        # The standalone root-pin check does not describe an embedded subtree
        # with explicit corrections. This wrapper binds the complete exact
        # baseline+patch identity above and below instead of weakening it.
        if low_memory:
            (stage / "compiler-temp").mkdir()
        shared_env,control_env=cargo_stage_environments(env,stage,phone=phone,offline=offline,low_memory=low_memory)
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
        if (delivery/CELLULAR_ASSET).exists():
            raise ValueError("Shared dependency cannot supply the private owner cellular asset")
        if owner_endpoint is not None:
            # Do not log, generate, or independently relocate the owner endpoint.
            with (delivery/CELLULAR_ASSET).open("xb") as asset:
                asset.write(owner_endpoint)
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
        for source in (ROOT/"shared/asterion-files/native/android/src").rglob("*.java"):
            target=delivery/"java"/source.relative_to(ROOT/"shared/asterion-files/native/android/src");target.parent.mkdir(parents=True,exist_ok=True)
            target.write_text(source.read_text().replace('System.loadLibrary("asterion_store")','System.loadLibrary("control_intelligence")'))
        if verify_foundation()!=foundation or source_inventory()!=sources:raise ValueError("Source changed during native build; rebuild the exact revision")
        rustc=subprocess.check_output(["rustc","--version","--verbose"],env=control_env,text=True)
        manifest={"schema":"asterion.control.native-delivery/1","foundation":foundation,"sources":sources,"abis":abis,"generalIntelligenceQualified":False,"deviceQualified":False,"sourceBuilt":True,"files":[],"build":{"rustc":rustc,"host":"phone" if phone else "ndk","api":int(api),"profile":"release","locked":True,"lowMemoryReleaseRequested":low_memory,"cargoReleaseEnvironmentOverrides":{k:control_env[k] for k in LOW_MEMORY_RELEASE if k in control_env},"actualOwnedCompilerPartitions":json.loads(control_env.get("CONTROL_NATIVE_COMPILER_PARTITIONS","{}")),"rustflags":env.get("RUSTFLAGS",""),"controlCargoLockSha256":sha(ROOT/"native/control-intelligence/Cargo.lock")}}
        for path in sorted(p for p in delivery.rglob("*") if p.is_file()):manifest["files"].append({"path":path.relative_to(delivery).as_posix(),"bytes":path.stat().st_size,"sha256":sha(path)})
        (delivery/"native-delivery.json").write_text(json.dumps(manifest,indent=2)+"\n");report=verify_stage(delivery,readelf);delivery.rename(output)
    return report

def main(argv=None):
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument("output",type=pathlib.Path);parser.add_argument("--abis",nargs="+",choices=("arm64-v8a","x86_64"),default=["arm64-v8a"])
    parser.add_argument("--offline",action="store_true",help="Require both Cargo roots to use the installed toolchain and local dependency cache")
    parser.add_argument("--low-memory",action="store_true",help="Use isolated temporary files and one Cargo job with no release LTO and more codegen units; device performance still requires evaluation")
    parser.add_argument("--cellular-endpoint",type=pathlib.Path,help="Existing owner-provisioned Android asset; required by final private APK verification")
    args=parser.parse_args(argv)
    options = {"offline": args.offline}
    if args.low_memory:
        options["low_memory"] = True
    if args.cellular_endpoint is not None:
        options["cellular_endpoint"] = args.cellular_endpoint
    print(json.dumps(build(args.output, args.abis, **options), sort_keys=True))

if __name__=="__main__":
    main()
