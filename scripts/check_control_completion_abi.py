#!/usr/bin/env python3
"""Check this campaign's Java/native linkage before Dot's packaging step.

This read-only inspection never loads native code, builds Android, accepts an
SDK license or qualifies a device. It supplements the existing delivery gate
without changing the packaging work owned by the integration lane.
"""
import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess

REQUIRED = (
    "Java_com_asterion_control_NativeControlKernel_invoke",
    "Java_com_asterion_control_NativeControlKernel_invokeAuthenticatedContinuation",
    "Java_com_asterion_control_NativeControlKernel_invokeVoiceHost",
    "Java_com_asterion_control_NativeControlKernel_invokePerceptionHost",
    "Java_com_asterion_control_NativeControlKernel_invokeArtifactHost",
    "Java_com_asterion_control_ElysiumCharacter_renderSelected",
    "Java_com_asterion_control_ElysiumCharacter_cancel",
    "Java_com_asterion_control_ElysiumCharacter_reserveProjection",
    "Java_com_asterion_control_ElysiumCharacter_releaseProjection",
)


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def defined_exports(symbols):
    result = set()
    for line in symbols.splitlines():
        fields = line.split()
        if (len(fields) >= 8 and fields[0].endswith(":") and fields[3] == "FUNC"
                and fields[4] in {"GLOBAL", "WEAK"} and fields[5] in {"DEFAULT", "PROTECTED"}
                and fields[6] != "UND"):
            result.add(fields[7].split("@", 1)[0])
    return result


def inspect(library, expected, abi, tool):
    library = library.resolve(strict=True)
    if not library.is_file() or not re.fullmatch("[0-9a-f]{64}", expected) or sha(library) != expected:
        raise ValueError("Exact regular native library and SHA-256 pin required")
    header = subprocess.check_output([str(tool), "-h", str(library)], text=True, timeout=30)
    architecture = {"x86_64": "Advanced Micro Devices X86-64", "arm64-v8a": "AArch64"}[abi]
    if not re.search(r"Machine:\s*" + re.escape(architecture), header, re.I):
        raise ValueError("Library machine does not match the explicitly selected ABI")
    text = subprocess.check_output([str(tool), "--dyn-syms", "--wide", str(library)], text=True, timeout=30)
    exports = defined_exports(text)
    if sha(library) != expected:
        raise ValueError("Native library changed during symbol inspection")
    missing = [symbol for symbol in REQUIRED if symbol not in exports]
    return {"schema": "asterion.control.completion-jni-contract/1", "librarySha256": expected,
            "abi": abi, "required": list(REQUIRED), "missing": missing, "ok": not missing,
            "method": "actual ELF defined public function exports; no native execution",
            "nativeCodeLoaded": False, "androidCompiled": False, "deviceQualified": False,
            "scope": "linkage surface only; Java and native source must still be built and delivered together"}


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--library", type=Path, required=True)
    parser.add_argument("--sha256", required=True)
    parser.add_argument("--abi", choices=("x86_64", "arm64-v8a"), required=True)
    parser.add_argument("--readelf", default=shutil.which("llvm-readelf") or shutil.which("readelf"))
    parser.add_argument("--receipt", type=Path)
    args = parser.parse_args(argv)
    try:
        if args.readelf is None:
            raise ValueError("An existing llvm-readelf or readelf is required")
        result = inspect(args.library, args.sha256, args.abi, args.readelf)
        if args.receipt:
            args.receipt.parent.mkdir(parents=True, exist_ok=True)
            with args.receipt.open("x", encoding="utf-8") as output:
                json.dump(result, output, indent=2)
                output.write("\n")
        print(json.dumps(result, indent=2))
        return 0 if result["ok"] else 1
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    raise SystemExit(main())
