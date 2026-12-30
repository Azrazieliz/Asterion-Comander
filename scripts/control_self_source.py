#!/usr/bin/env python3
"""Package exact locally built Control sources for native self-observation, without device data."""
import argparse
import hashlib
import json
from pathlib import Path
import zipfile

ROOT = Path(__file__).resolve().parents[1]


def build(output: Path, native_files: bool = False):
    files = sorted(set(list((ROOT / 'native/control-intelligence/src').rglob('*.rs')) +
                       list((ROOT / 'native/control-language-structure/src').rglob('*.rs')) +
                       list((ROOT / 'native/control-voice-core/src').rglob('*.rs')) +
                       [ROOT / 'native/control-voice-core/Cargo.toml', ROOT / 'native/control-voice-core/build.rs'] +
                       [ROOT / 'native/control-intelligence/Cargo.toml', ROOT / 'native/control-intelligence/Cargo.lock', ROOT / 'native/control-intelligence/build.rs',
                        ROOT / 'native/control-language-structure/Cargo.toml', ROOT / 'native/control-language-structure/Cargo.lock'] +
                       list((ROOT / 'native/control-source-compiler/src').rglob('*.rs')) +
                       list((ROOT / 'native/control-perception-core/src').rglob('*.rs')) +
                       list((ROOT / 'native/control-engineering-core/src').rglob('*.rs')) +
                       list((ROOT / 'native/control-semantic-core/src').rglob('*.rs')) + [ROOT / 'native/control-semantic-core/Cargo.toml'] +
                       list((ROOT / 'native/control-cognitive-execution-core/src').rglob('*.rs')) + [ROOT / 'native/control-cognitive-execution-core/Cargo.toml'] +
                       [ROOT / 'native/control-engineering-core/Cargo.toml', ROOT / 'native/control-engineering-core/build.rs'] +
                       list((ROOT / 'native/control-python-syntax/src').rglob('*.rs')) +
                       [ROOT / 'native/control-python-syntax/Cargo.toml'] +
                       [ROOT / 'native/control-perception-core/Cargo.toml'] +
                       [ROOT / 'native/control-source-compiler/Cargo.toml'] +
                       list((ROOT / 'android/app/src/main/java').rglob('*.java')) +
                       (list((ROOT / 'android/app/src/nativeFiles/java').rglob('*.java')) if native_files else []) +
                       list((ROOT / 'shared/asterion-files/native/src').rglob('*.rs')) +
                       list((ROOT / 'shared/asterion-files/asterion').rglob('*.py')) +
                       [ROOT / 'docs/control-native-intelligence/OWNER_REQUIREMENTS.md',
                        ROOT / 'docs/control-native-intelligence/REQUIREMENTS.json',
                        ROOT / 'native/control-intelligence/wp09-integration.json']))
    # Include the actual authored non-Rust runtime and original assessment
    # sources as well. A self-upgrade cannot reason from an incomplete source
    # archive that omits its JavaScript visual engines, Kotlin/Java host,
    # build declarations and separately authored native/device checks.
    extra_roots = [ROOT / 'native/control-intelligence/src', ROOT / 'native/control-intelligence/tests',
                   ROOT / 'native/control-language-structure/src', ROOT / 'native/control-perception-core/src',
                   ROOT / 'native/control-source-compiler/src', ROOT / 'native/control-voice-core/src', ROOT / 'native/control-engineering-core/src', ROOT / 'native/control-semantic-core/src', ROOT / 'native/control-cognitive-execution-core/src', ROOT / 'android/app/src/main/java',
                   ROOT / 'android/app/src/test', ROOT / 'android/app/src/androidTest']
    source_suffixes = {'.rs', '.java', '.kt', '.kts', '.js', '.cjs', '.mjs', '.ts', '.tsx', '.c', '.cpp', '.h', '.hpp', '.py', '.xml', '.toml', '.gradle', '.html', '.css', '.json', '.txt', '.md'}
    extra = {path for base in extra_roots if base.is_dir() for path in base.rglob('*')
             if path.is_file() and not path.is_symlink() and path.suffix in source_suffixes
             and not any(part in {'build', 'target', '.git', '__pycache__'} for part in path.relative_to(base).parts)}
    extra.update(path for path in [ROOT / 'android/app/build.gradle', ROOT / 'android/app/build.gradle.kts',
                                    ROOT / 'android/build.gradle', ROOT / 'android/settings.gradle',
                                    ROOT / 'android/settings.gradle.kts', ROOT / 'android/app/src/main/AndroidManifest.xml'] if path.is_file())
    # Source evolution must also see the actual build, source provenance and
    # dependency partition machinery of the installed application, not only
    # language and UI code. No user-device or external data is added.
    owned_build_scripts = (
        "build_control_native.py","control_compiler_resource_profile.py",
        "control_native_delivery.py","control_self_source.py",
        "control_host_reuse_locked_dependencies.py","verify_control_native_identity.py",
        "with_control_native_identity.py","verify_control_wp09.py",
        "control_network_package.py","control_owner_native_abi_plan.py",
    )
    extra.update(ROOT/"scripts"/name for name in owned_build_scripts if (ROOT/"scripts"/name).is_file())
    for name in ("DESIGN_CLARIFICATIONS.md","OWNER_REQUIREMENTS.md","REQUIREMENTS.json"):
        path=ROOT/"docs/control-native-intelligence"/name
        if path.is_file():extra.add(path)
    files = sorted(set(files) | extra)
    # Large owned learned/native assets are inventoried by actual byte
    # identity, rather than silently pretending they are source code or
    # duplicating all compiled weights in the inspectable source archive.
    owned_asset_pins=[]
    for base in (ROOT/"native/control-intelligence/assets",ROOT/"native/control-language-structure/assets"):
        for path in sorted(base.rglob("*")):
            if not path.is_file() or path.is_symlink():continue
            with path.open("rb") as stream:digest=hashlib.file_digest(stream,"sha256").hexdigest()
            owned_asset_pins.append({"path":path.relative_to(ROOT).as_posix(),"sha256":digest,"bytes":path.stat().st_size,"actualSourceBytesInSelfSourceArchive":False})
    asset_inventory_digest=hashlib.sha256(json.dumps(owned_asset_pins,sort_keys=True,separators=(",",":")).encode()).hexdigest()
    destination = output.resolve() / 'control'
    destination.mkdir(parents=True, exist_ok=True)
    records = []
    with zipfile.ZipFile(destination / 'self-source.zip', 'w', compression=zipfile.ZIP_DEFLATED) as archive:
        for path in files:
            if path.is_symlink() or not path.is_file():
                raise ValueError(f'Exact source is unavailable: {path}')
            relative = path.relative_to(ROOT).as_posix()
            content = path.read_bytes()
            info = zipfile.ZipInfo(relative, (1980, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            archive.writestr(info, content)
            records.append({'path': relative, 'sha256': hashlib.sha256(content).hexdigest(),
                            'bytes': len(content), 'language': {'.java': 'java', '.rs': 'rust', '.py': 'python', '.json': 'json', '.kt': 'kotlin', '.js': 'javascript', '.cjs': 'javascript', '.mjs': 'javascript', '.ts': 'typescript', '.tsx': 'typescript', '.html': 'html', '.css': 'css', '.c': 'c', '.cpp': 'cpp', '.h': 'c', '.hpp': 'cpp'}.get(path.suffix, 'text')})
    identity = hashlib.sha256(json.dumps(records, sort_keys=True, separators=(',', ':')).encode()).hexdigest()
    manifest = {'schema': 'asterion.control.self-source/1', 'identity': identity, 'sources': records,
                'sourceAuthority': 'Exact sources selected by the local build; inspection does not establish comprehension or competence.',
                'actualOwnedNativeAssetInventory': owned_asset_pins, 'actualOwnedNativeAssetInventorySha256': asset_inventory_digest,
                'assetBytesAreSeparateFromSourceCodeArchive': True,
                'scope': 'Exact selected local build-owned source and original assessment files, not a claim about a remote branch or binary equivalence.'}
    (destination / 'self-source-index.json').write_text(json.dumps(manifest, indent=2) + '\n')
    return {'identity': identity, 'files': len(records), 'sourceBytes': sum(row['bytes'] for row in records)}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    parser.add_argument('--native-files', action='store_true', help='Include the native-delivery Files workspace source')
    args = parser.parse_args()
    print(json.dumps(build(args.output, args.native_files), sort_keys=True))
