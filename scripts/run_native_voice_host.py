#!/usr/bin/env python3
"""Compile and execute the CI-040 PCM/lifecycle host regressions with installed Java.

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
HARNESS_NAMES = (
    "NativeVoiceRuntimeTest",
    "NativeVoiceIndependentLifecycleTest",
    "EH01VoicePlaybackRegressionTest",
    "EH01VoiceTerminalRegressionTest",
)
SOURCES = [
    ROOT / "android/app/src/main/java/com/asterion/control/NativeVoicePlayback.java",
    ROOT / "android/app/src/main/java/com/asterion/control/NativeVoiceRuntime.java",
    *(ROOT / "tests/native_control" / (name + ".java") for name in HARNESS_NAMES),
]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--java", default=shutil.which("java"), help="Existing Java with jdk.compiler module")
    parser.add_argument("--javac", help="Optional existing javac; no toolchain is downloaded")
    parser.add_argument("--strict-release", action="store_true", help="Require --release 17 (full JDK with ct.sym)")
    args = parser.parse_args()
    if not args.java:
        parser.error("An installed Java runtime with compiler is required")
    compiler = [args.javac] if args.javac else [args.java, "-m", "jdk.compiler/com.sun.tools.javac.Main"]
    # Preserve support for stripped JDKs without ct.sym. Strict release checking
    # is explicit and never silently falls back. Neither mode checks Android APIs.
    language = ["--release", "17"] if args.strict_release else ["-source", "17", "-target", "17"]
    with tempfile.TemporaryDirectory(prefix="asterion-native-voice-host-") as temporary:
        print("Host Java compile: " + " ".join(language) + "; Android=false", flush=True)
        subprocess.run(compiler + language + ["-encoding", "UTF-8", "-d", temporary,
                                             *map(str, SOURCES)], check=True, timeout=60)
        for name in HARNESS_NAMES:
            subprocess.run([args.java, "-cp", temporary, "com.asterion.control." + name],
                           check=True, timeout=30)
        print("PASS voice host harnesses=" + str(len(HARNESS_NAMES)) + "; Android=false", flush=True)


if __name__ == "__main__":
    main()
