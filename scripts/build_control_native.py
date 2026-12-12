#!/usr/bin/env python3
"""Build the unified native Control/WP09 Android delivery; never install it.
Uses installed tools and the owner's licensed local QAIRT SDK. Verifies the
immutable shared base and explicit corrections before and after the build.
"""
import argparse
import json
import os
import pathlib
import shutil
import subprocess
import tempfile
import zipfile
from verify_control_wp09 import verify as verify_foundation
from control_native_delivery import source_inventory, verify_stage, sha
ROOT=pathlib.Path(__file__).resolve().parents[1]
def run(args,env):subprocess.run([str(x) for x in args],cwd=ROOT,env=env,check=True)
def build(output,abis):
    if output.exists():raise ValueError("Build output must be a new directory")
    output=output.resolve()
    if output.is_relative_to(ROOT/"shared/asterion-files"):raise ValueError("Build artifacts must remain outside the imported source")
    foundation=verify_foundation();sources=source_inventory();env=os.environ.copy()
    phone=env.get("ASTERION_ANDROID_HOST")=="phone" or (os.uname().machine=="aarch64" and "PREFIX" in env and env.get("ANDROID_ROOT"))
    if not shutil.which("cargo") or not shutil.which("rustc"):raise ValueError("Installed Rust compiler and Cargo required")
    if not shutil.which("javac") or not shutil.which("jar"):raise ValueError("Installed JDK with javac and jar required for WP09 host SDK")
    if env.get("ASTERION_QAIRT_LOCAL_LICENSE_ACK")!="1":raise ValueError("Existing WP09 QAIRT build requires acknowledgment for the local licensed SDK")
    if phone and abis!=["arm64-v8a"]:raise ValueError("Phone builds must target the actual arm64-v8a ABI")
    if phone:tool_bin=pathlib.Path(env["PREFIX"])/"bin"
    else:
        ndk=env.get("ANDROID_NDK_HOME")
        if not ndk:raise ValueError("Android build needs installed ANDROID_NDK_HOME (or actual phone-host toolchain)")
        tool_bin=pathlib.Path(ndk)/"toolchains/llvm/prebuilt"/env.get("ANDROID_NDK_HOST","linux-x86_64")/"bin"
    readelf=tool_bin/"llvm-readelf"
    if not readelf.is_file():raise ValueError("Installed NDK/phone LLVM readelf required")
    api=env.get("ASTERION_ANDROID_API","29");env["ASTERION_ANDROID_API"]=api;output.parent.mkdir(parents=True,exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="control-native-",dir=output.parent) as temp:
        stage=pathlib.Path(temp)
        # The standalone root-pin check does not describe an embedded subtree
        # with explicit corrections. This wrapper binds the complete exact
        # baseline+patch identity above and below instead of weakening it.
        shared_env=dict(env,ASTERION_EXPECTED_SOURCE_REVISION="");shared_env.setdefault("CARGO_TARGET_DIR",str(stage/"wp09-target"))
        dependency=stage/"wp09";run(["bash",ROOT/"shared/asterion-files/native/android/build.sh",dependency,*abis],shared_env)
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
            triple={"arm64-v8a":"aarch64-linux-android","x86_64":"x86_64-linux-android"}[abi];cargo_key=triple.replace("-","_");native_dir=delivery/"jniLibs"/abi;native_env=dict(env)
            if phone:
                for compiler in ("clang","clang++"):
                    wrapper=stage/compiler;wrapper.write_text(f'#!/usr/bin/env bash\nexec "{tool_bin/compiler}" --target={triple}{api} "$@"\n');wrapper.chmod(0o700)
                cc,cxx=stage/"clang",stage/"clang++"
            else:cc,cxx=tool_bin/(triple+api+"-clang"),tool_bin/(triple+api+"-clang++")
            native_env.update({"CC_"+cargo_key:str(cc),"CXX_"+cargo_key:str(cxx),"AR_"+cargo_key:str(tool_bin/"llvm-ar"),"CARGO_TARGET_"+cargo_key.upper()+"_LINKER":str(cc),"ASTERION_CONTROL_ACCEL_LIB_DIR":str(native_dir),"RUSTFLAGS":env.get("RUSTFLAGS","")+" -C link-arg=-Wl,-z,max-page-size=16384"})
            native_env.setdefault("CARGO_TARGET_DIR",str(stage/"cargo-target"))
            run(["cargo","build","--locked","--release","--lib","--target",triple,"--manifest-path",ROOT/"native/control-intelligence/Cargo.toml"],native_env)
            library=pathlib.Path(native_env["CARGO_TARGET_DIR"])/triple/"release/libcontrol_intelligence.so";shutil.copyfile(library,native_dir/library.name)
            run([tool_bin/"llvm-strip","--strip-unneeded",native_dir/library.name],native_env)
        # Generated SDK host copies load the one unified runtime registry.
        for source in (ROOT/"shared/asterion-files/native/android/src").rglob("*.java"):
            target=delivery/"java"/source.relative_to(ROOT/"shared/asterion-files/native/android/src");target.parent.mkdir(parents=True,exist_ok=True)
            target.write_text(source.read_text().replace('System.loadLibrary("asterion_store")','System.loadLibrary("control_intelligence")'))
        if verify_foundation()!=foundation or source_inventory()!=sources:raise ValueError("Source changed during native build; rebuild the exact revision")
        rustc=subprocess.check_output(["rustc","--version","--verbose"],env=env,text=True)
        manifest={"schema":"asterion.control.native-delivery/1","foundation":foundation,"sources":sources,"abis":abis,"generalIntelligenceQualified":False,"deviceQualified":False,"sourceBuilt":True,"files":[],"build":{"rustc":rustc,"host":"phone" if phone else "ndk","api":int(api),"profile":"release","locked":True,"rustflags":env.get("RUSTFLAGS",""),"controlCargoLockSha256":sha(ROOT/"native/control-intelligence/Cargo.lock")}}
        for path in sorted(p for p in delivery.rglob("*") if p.is_file()):manifest["files"].append({"path":path.relative_to(delivery).as_posix(),"bytes":path.stat().st_size,"sha256":sha(path)})
        (delivery/"native-delivery.json").write_text(json.dumps(manifest,indent=2)+"\n");report=verify_stage(delivery,readelf);delivery.rename(output)
    return report
if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__);parser.add_argument("output",type=pathlib.Path);parser.add_argument("--abis",nargs="+",choices=("arm64-v8a","x86_64"),default=["arm64-v8a"])
    args=parser.parse_args();print(json.dumps(build(args.output,args.abis),sort_keys=True))
