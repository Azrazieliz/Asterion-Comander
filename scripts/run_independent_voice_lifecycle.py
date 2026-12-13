#!/usr/bin/env python3
"""Run independent Java voice lifecycle cases and preserve red/green receipts."""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import platform
import shutil
import subprocess
import tempfile
import time

ROOT = Path(__file__).resolve().parents[1]
PRODUCTION = ['android/app/src/main/java/com/asterion/control/NativeVoiceRuntime.java',
              'android/app/src/main/java/com/asterion/control/NativeVoicePlayback.java']
HARNESS = ROOT / 'tests/native_control/NativeVoiceIndependentLifecycleTest.java'


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source-root', type=Path, default=ROOT)
    parser.add_argument('--java', default=shutil.which('java'))
    parser.add_argument('--report', type=Path, required=True)
    args = parser.parse_args()
    source = args.source_root.resolve(strict=True)
    if not args.java:
        parser.error('Installed Java with jdk.compiler is required')
    paths = [source / name for name in PRODUCTION] + [HARNESS]
    before = {str(path): sha(path) for path in paths}
    revision = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=source, text=True).strip()
    tree = subprocess.check_output(['git', 'rev-parse', 'HEAD^{tree}'], cwd=source, text=True).strip()
    dirty = bool(subprocess.check_output(['git', 'status', '--porcelain'], cwd=source, text=True).strip())
    with tempfile.TemporaryDirectory(prefix='control-independent-voice-') as classes:
        compiler = [args.java, '-XX:-UsePerfData', '-m', 'jdk.compiler/com.sun.tools.javac.Main',
                    '-source', '17', '-target', '17', '-encoding', 'UTF-8', '-d', classes, *map(str, paths)]
        compile_result = subprocess.run(compiler, cwd=source, text=True, capture_output=True, timeout=60)
        if compile_result.returncode:
            raise RuntimeError('Host compilation failed:\n' + compile_result.stdout + compile_result.stderr)
        command = [args.java, '-XX:-UsePerfData', '-cp', classes,
                   'com.asterion.control.NativeVoiceIndependentLifecycleTest']
        started = time.monotonic()
        executed = subprocess.run(command, cwd=source, text=True, capture_output=True, timeout=45)
        seconds = time.monotonic() - started
        result = json.loads(executed.stdout.strip().splitlines()[-1])
    if before != {str(path): sha(path) for path in paths}:
        raise RuntimeError('Executed source changed during run')
    result.update(source={'revision': revision, 'tree': tree, 'workingTreeDirty': dirty, 'sha256': before},
                  execution={'compilerCommand': compiler, 'command': command, 'exitCode': executed.returncode,
                             'wallSeconds': seconds, 'platform': platform.platform(),
                             'compilerStderr': compile_result.stderr, 'runtimeStderr': executed.stderr})
    args.report.parent.mkdir(parents=True, exist_ok=True)
    args.report.write_text(json.dumps(result, indent=2) + '\n')
    print(json.dumps(result, indent=2))
    raise SystemExit(executed.returncode)


if __name__ == '__main__':
    main()
