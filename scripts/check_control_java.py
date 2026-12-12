#!/usr/bin/env python3
"""Compile incumbent Control and native reconstruction Java sources without packaging or installing an app."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]


def sha(path):
    digest = hashlib.sha256()
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            digest.update(chunk)
    return digest.hexdigest()


def dependency_inventory(jars):
    return [{'filename': jar.name, 'sha256': sha(jar)} for jar in jars]


def source_files():
    return sorted((ROOT / 'android/app/src/main/java').rglob('*.java'))


def source_inventory(sources):
    return [{'path': p.relative_to(ROOT).as_posix(), 'sha256': sha(p)} for p in sources]


def check(javac, android_jar, dependencies, report):
    sources = source_files()
    inventory = source_inventory(sources)
    jars = [android_jar.resolve(strict=True), *[p.resolve(strict=True) for p in dependencies]]
    dependency_evidence = dependency_inventory(jars)
    compiler = subprocess.check_output([str(javac), '-version'], text=True).strip()
    with tempfile.TemporaryDirectory(prefix='control-java-source-check-') as output:
        result = subprocess.run([str(javac), '--release', '17', '-cp', os.pathsep.join(map(str, jars)),
                                 '-d', output, *map(str, sources)], capture_output=True, text=True)
    try:
        sources_unchanged = inventory == source_inventory(source_files())
    except OSError as error:
        raise RuntimeError('Source changed during compilation; no exact source receipt can be issued') from error
    if not sources_unchanged:
        raise RuntimeError('Source changed during compilation; no exact source receipt can be issued')
    try:
        unchanged = dependency_inventory(jars) == dependency_evidence
    except OSError as error:
        raise RuntimeError('Android or dependency jar became unavailable; no exact source receipt can be issued') from error
    if not unchanged:
        raise RuntimeError('Android or dependency jar changed during compilation; no exact source receipt can be issued')
    evidence = {'schema': 'asterion.control.java-source-check/1', 'exitCode': result.returncode,
                'sourceCompiled': result.returncode == 0, 'sourceCount': len(sources), 'sources': inventory,
                'compiler': compiler,
                'languageRelease': 17,
                'dependencies': dependency_evidence,
                'diagnostics': result.stdout + result.stderr, 'apkBuilt': False, 'deviceExecuted': False,
                'scope': 'Production Java compilation against the exact supplied Android/dependency jars; no packaging, signing, installation or intelligence qualification.'}
    if report:
        report.parent.mkdir(parents=True, exist_ok=True)
        report.write_text(json.dumps(evidence, indent=2) + '\n')
    print(json.dumps({k: evidence[k] for k in ('sourceCompiled', 'sourceCount', 'exitCode', 'compiler')}))
    return result.returncode


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--javac', type=Path, required=True)
    parser.add_argument('--android-jar', type=Path, required=True)
    parser.add_argument('--dependency-jar', type=Path, action='append', default=[])
    parser.add_argument('--report', type=Path)
    args = parser.parse_args()
    raise SystemExit(check(args.javac, args.android_jar, args.dependency_jar, args.report))
