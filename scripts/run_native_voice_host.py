#!/usr/bin/env python3
"""Compile and execute the CI-040 PCM/lifecycle host regression with installed Java.

Uses real timed PCM buffers and controlled engine/dialogue doubles. This is not
speech recognition, intelligibility, AudioTrack, or Android/device qualification.
No package acquisition, SDK configuration, installation, or CI is performed.
"""
import argparse
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
SOURCES = [
    ROOT / "android/app/src/main/java/com/asterion/control/NativeVoicePlayback.java",
    ROOT / "android/app/src/main/java/com/asterion/control/NativeVoiceRuntime.java",
    ROOT / "tests/native_control/NativeVoiceRuntimeTest.java",
]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--java", default=shutil.which("java"), help="Existing Java with jdk.compiler module")
    parser.add_argument("--javac", help="Optional existing javac; no toolchain is downloaded")
    args = parser.parse_args()
    if not args.java:
        parser.error("An installed Java runtime with compiler is required")
    compiler = [args.javac] if args.javac else [args.java, "-m", "jdk.compiler/com.sun.tools.javac.Main"]
    with tempfile.TemporaryDirectory(prefix="asterion-native-voice-host-") as temporary:
        # Source/target explicitly used: this host's stripped JDK has the compiler
        # module but not ct.sym for --release. This is not Android API verification.
        subprocess.run(compiler + ["-source", "17", "-target", "17", "-d", temporary,
                                   *map(str, SOURCES)], check=True, timeout=60)
        subprocess.run([args.java, "-cp", temporary, "com.asterion.control.NativeVoiceRuntimeTest"],
                       check=True, timeout=30)


if __name__ == "__main__":
    main()
