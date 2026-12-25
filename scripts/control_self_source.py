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
                       [ROOT / 'native/control-intelligence/Cargo.toml', ROOT / 'native/control-intelligence/Cargo.lock', ROOT / 'native/control-intelligence/build.rs',
                        ROOT / 'native/control-language-structure/Cargo.toml', ROOT / 'native/control-language-structure/Cargo.lock'] +
                       list((ROOT / 'native/control-source-compiler/src').rglob('*.rs')) +
                       list((ROOT / 'native/control-perception-core/src').rglob('*.rs')) +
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
                            'bytes': len(content), 'language': {'.java': 'java', '.rs': 'rust', '.py': 'python', '.json': 'json'}.get(path.suffix, 'text')})
    identity = hashlib.sha256(json.dumps(records, sort_keys=True, separators=(',', ':')).encode()).hexdigest()
    manifest = {'schema': 'asterion.control.self-source/1', 'identity': identity, 'sources': records,
                'sourceAuthority': 'Exact sources selected by the local build; inspection does not establish comprehension or competence.',
                'upstreamReference': '0fdb60ae13975f1c1f4b2d9d5e711a82123082fe'}
    (destination / 'self-source-index.json').write_text(json.dumps(manifest, indent=2) + '\n')
    return {'identity': identity, 'files': len(records), 'sourceBytes': sum(row['bytes'] for row in records)}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    parser.add_argument('--native-files', action='store_true', help='Include the native-delivery Files workspace source')
    args = parser.parse_args()
    print(json.dumps(build(args.output, args.native_files), sort_keys=True))
