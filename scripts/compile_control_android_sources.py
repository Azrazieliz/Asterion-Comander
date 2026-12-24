#!/usr/bin/env python3
"""Compile Control Java and .flat resources only, without Gradle, APKs, keys or phones.

Linux host: pass the authenticated public compiler inputs specified in the integrated
source workflow. This checks compilation, not a merged manifest, dex, native link,
SDK license, Android runtime, owner signer, install, accessibility or device behavior.
"""
import argparse
import hashlib
import json
import re
import sys
from pathlib import Path
import subprocess
import tempfile
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[1]
# Platform: AOSP prebuilts/sdk 37.2/public/android.jar from the explicit QPR2 commit
# a4fe57362cba2d33571a7ade0d96d84ba6d5f6b7, Git blob 24b131c67a1626b2d76852511c1f59f9a1c763d1.
# AARs: matching Maven runtime and API .module variants. AAPT2: the Linux binary
# published with AGP 9.4.0, publisher SHA-1 6ad07b566daaefa1c2721255637ec137c93580a6.
PINS = {
    'android.jar': '79259855e98230acbc9490ff9e74ee0d26fd8c1f78aa9c92912de5dabdeb3253',
    'hev.aar': '1bbdf035cf1185bcff63a3c8396b4949cff8cf385023d3f4d16dff786902ad34',
    'tor.aar': '9ffd3a8dab490733e1b29c7966922a9078989cd4ee386201a57d6c39d1403ddc',
    'tunnel.aar': '2b9c16db026496123e4db695d26d03d1958a201096c7c4c89b21077dc70f3119',
    'webkit.aar': '001c836ea612e835991288a7a66877f25288e4cf5ec89729ee7ae066e3491a35',
    'jtorctl.jar': '51bbed22de9fe0028095223ceeb4694d8731eda2fc01edee07b8c0c8a46681c3',
    'annotation.jar': '9aab326d9492800991854360ac248f493ce7f7c3183519309b78ace9e240f6f6',
    'kotlin-stdlib.jar': '9c67cc79efd6b9215b49d2a4308f5f3433537376c7c88e89bdd6729bd096e61a',
    'aapt2-linux.jar': 'f5bebd466ecf14d341fd465f2756a16d86052f29eb4532003d5ff7bcffd08de5',
}


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def source_identity(root, sources):
    rows = [[p.relative_to(root).as_posix(), digest(p)] for p in sorted(sources)]
    return hashlib.sha256(json.dumps(rows, separators=(',', ':')).encode()).hexdigest()


def compile_sources(root, inputs, javac):
    root = root.resolve()
    # Refuse to certify a compilation against earlier dependencies after the app moves on.
    project = (root / 'android/app/build.gradle').read_text(encoding='utf-8')
    coordinates = re.findall(r"(?m)^\s*implementation\s+['\"]([^'\"]+)['\"]\s*$", project)
    transport_project = (root / 'android/tor-egress/build.gradle').read_text(encoding='utf-8')
    if PINS['hev.aar'] not in transport_project or sorted(coordinates) != sorted(('info.guardianproject:tor-android:0.4.9.17','androidx.webkit:webkit:1.13.0','com.wireguard.android:tunnel:1.0.20260102')):
        raise ValueError('Android dependency declaration changed; update the verified classpath')
    from check_control_android_aar_sdk import declaration
    if declaration(root) != ((37,2),(9,4,0)):
        raise ValueError('Android platform or plugin declaration changed; reconcile compiler pins')
    foundation = json.loads(subprocess.check_output([sys.executable,str(root/'scripts/verify_control_wp09.py')],text=True))
    if foundation.get('ok') is not True:
        raise ValueError('Original WP09 source verification failed')
    with tempfile.TemporaryDirectory(prefix='control-compile-only-') as name:
        work = Path(name)
        jars = []
        for path, expected in PINS.items():
            src = inputs / path
            if digest(src) != expected:
                raise ValueError(f'Unpinned input: {path}')
            if path.endswith('.jar') and path != 'aapt2-linux.jar':
                jars.append(str(src.resolve()))
                continue
            binary = path == 'aapt2-linux.jar'
            target = work / ('aapt2' if binary else path.replace('.aar', '.jar'))
            with ZipFile(src) as z:
                target.write_bytes(z.read('aapt2' if binary else 'classes.jar'))
            if binary:
                target.chmod(0o700)
            else:
                jars.append(str(target))
        main = root / 'android/app/src/main'
        java = sorted((main / 'java').rglob('*.java'))
        native_files = root / 'android/app/src/nativeFiles'
        files_java = sorted((native_files / 'java').rglob('*.java'))
        files_manifest = native_files / 'AndroidManifest.xml'
        main_manifest = main / 'AndroidManifest.xml'
        if not files_java or not files_manifest.is_file():
            raise ValueError('Missing native-delivery Files workspace')
        res = sorted(p for p in (main / 'res').rglob('*') if p.is_file())
        sdk = root / 'shared/asterion-files/native/android/src'
        adapters = sorted(sdk.rglob('*.java'))
        if not java or not res or not adapters:
            raise ValueError('Missing actual app inputs')
        before = subprocess.check_output(['git','-C',str(root),'rev-parse','HEAD'],text=True).strip()
        egress = root / 'android/tor-egress'
        egress_java = sorted((egress/'src/main/java').rglob('*.java'))
        egress_manifest = egress/'src/main/AndroidManifest.xml'
        identity = source_identity(root, java + files_java + [main_manifest, files_manifest, egress_manifest] + res + adapters + egress_java)
        compiled_sources = list(java + files_java)
        # Same loader substitution used by the original Android delivery stage;
        # no native build, qualification fixture, model, or compiled AAR is staged.
        for original in adapters:
            dest = work / 'java' / original.relative_to(sdk)
            dest.parent.mkdir(parents=True,exist_ok=True)
            dest.write_text(original.read_text(encoding='utf-8').replace('System.loadLibrary("asterion_store")',
                                                                         'System.loadLibrary("control_intelligence")'),encoding='utf-8')
            compiled_sources.append(dest)
        classes = work / 'classes'; classes.mkdir()
        compiler = subprocess.check_output([javac,'-version'], text=True).strip()
        subprocess.run([javac,'--release','17','-proc:none','-encoding','UTF-8','-cp',':'.join(jars),
                        '-d',str(classes),*(str(p) for p in compiled_sources)], check=True)
        egress_classes=work/'egress_classes';egress_classes.mkdir()
        subprocess.run([javac,'--release','17','-proc:none','-encoding','UTF-8','-cp',':'.join(jars),'-d',str(egress_classes),*(str(p) for p in egress_java)],check=True)
        aapt = work / 'aapt2'
        resource_compiler = subprocess.check_output([str(aapt),'version'], text=True, stderr=subprocess.STDOUT).strip()
        flat = work / 'resources.zip'
        subprocess.run([str(aapt),'compile','--dir',str(main / 'res'),'-o',str(flat)],check=True)
        with ZipFile(flat) as z:
            compiled = z.namelist()
            if not compiled or any(not x.endswith('.flat') for x in compiled):
                raise ValueError('Unexpected resource compiler output')
        if (source_identity(root, java + files_java + [main_manifest, files_manifest, egress_manifest] + res + adapters + egress_java) != identity
                or sorted(sdk.rglob('*.java')) != adapters
                or sorted((main/'java').rglob('*.java')) != java
                or sorted((native_files/'java').rglob('*.java')) != files_java
                or sorted(p for p in (main/'res').rglob('*') if p.is_file()) != res):
            raise ValueError('Control sources changed during compilation; no receipt emitted')
        after = subprocess.check_output(['git','-C',str(root),'rev-parse','HEAD'],text=True).strip()
        clean = not subprocess.check_output(['git','-C',str(root),'status','--porcelain=v1','--untracked-files=all',
                                            '--','android/app/src/main/java','android/app/src/main/res','android/app/src/main/AndroidManifest.xml','android/app/src/nativeFiles','shared/asterion-files/native/android/src'],text=True).strip()
        return {'gitCommit':after if before == after and clean else None,'schema':'asterion.control.android-source-compile/1','javaCompiler':compiler,
                'androidApi':'37.2','javaRelease':17,'inputSha256':PINS,'sourceTreeSha256':identity,
                'javaFiles':len(java),'nativeFilesJava':len(files_java),'wp09JavaAdapters':len(adapters),'wp09IntegrationManifestSha256':foundation['integrationManifestSha256'],
                'compiledClasses':sum(1 for _ in classes.rglob('*.class')),'networkComponentCompiledClasses':sum(1 for _ in egress_classes.rglob('*.class')),
                'resourceCompiler':resource_compiler,'resourceFiles':len(res),'compiledFlatMembers':len(compiled),
                'apkAssembled':False,'signed':False,'installed':False,'androidExecuted':False}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root',type=Path,default=ROOT)
    parser.add_argument('--inputs',type=Path,required=True)
    parser.add_argument('--javac',default='javac')
    args = parser.parse_args()
    print(json.dumps(compile_sources(args.root, args.inputs, args.javac), sort_keys=True, indent=2))
