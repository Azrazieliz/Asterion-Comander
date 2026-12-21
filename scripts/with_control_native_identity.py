#!/usr/bin/env python3
"""Run an existing build command with verified complete Control source pins.

This wrapper adds no SDK, license, compiler, signing or device behavior. It makes
the actual checkout, revision, tree and native input bytes explicit Cargo cache
inputs. Use verify_control_native_identity.py before host qualification; CLI and
JNI must independently agree. Raw Cargo builds remain explicitly unqualified.
"""
import argparse
import os
from pathlib import Path
import subprocess
import sys

sys.dont_write_bytecode = True
from verify_control_native_identity import ROOT, source_identity


def build_environment(root=ROOT):
    root = Path(root).resolve()
    identity = source_identity(root)
    if identity["sourceDirtyAtBuild"] != "false":
        raise ValueError("An isolated committed source checkout is required for a qualified native build")
    env = dict(os.environ)
    env.update({"ASTERION_CONTROL_SOURCE_ROOT": str(root),
                "ASTERION_CONTROL_SOURCE_REVISION": identity["controlSourceRevision"],
                "ASTERION_CONTROL_SOURCE_TREE": identity["controlSourceTree"],
                "ASTERION_CONTROL_NATIVE_INPUTS_SHA256": identity["controlNativeInputs"]["sha256"],
                "ASTERION_CONTROL_SOURCE_DIRTY": identity["sourceDirtyAtBuild"]})
    return identity, env


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", nargs=argparse.REMAINDER)
    args = parser.parse_args(argv)
    command = args.command[1:] if args.command[:1] == ["--"] else args.command
    if not command:
        parser.error("An existing build command is required after --")
    try:
        before, env = build_environment()
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        parser.error(str(error))
    result = subprocess.run(command, cwd=ROOT, env=env)
    if source_identity() != before:
        raise SystemExit("Source changed during native build; its outputs are not qualified")
    return result.returncode


if __name__ == "__main__":
    raise SystemExit(main())
