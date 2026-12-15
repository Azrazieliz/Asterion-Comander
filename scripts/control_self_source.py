#!/usr/bin/env python3
"""Package exact locally built Control sources for native self-observation, without device data."""
import argparse
import hashlib
import json
from pathlib import Path
from tempfile import SpooledTemporaryFile, TemporaryDirectory
import zipfile

ROOT = Path(__file__).resolve().parents[1]


SOURCE_GROUPS = (
    ('native/control-intelligence/src', '*.rs', 'lib.rs'),
    ('android/app/src/main/java', '*.java', 'com/asterion/control/ControlCognitionActivity.java'),
    ('android/app/src/nativeFiles/java', '*.java', 'com/asterion/control/ControlFilesActivity.java'),
    ('shared/asterion-files/native/src', '*.rs', 'lib.rs'),
    ('shared/asterion-files/asterion', '*.py', '__init__.py'),
)
CONTROLLING_FILES = (
    'docs/control-native-intelligence/OWNER_REQUIREMENTS.md',
    'docs/control-native-intelligence/DESIGN_CLARIFICATIONS.md',
    'docs/control-native-intelligence/REQUIREMENTS.json',
    'native/control-intelligence/wp09-integration.json',
)


def selected_sources():
    files = {ROOT / name for name in CONTROLLING_FILES}
    for group, glob, anchor in SOURCE_GROUPS:
        root = ROOT / group
        required = root / anchor
        if not required.is_file() or required.is_symlink() or required.stat().st_size == 0:
            raise ValueError(f'Exact source is unavailable: {required.relative_to(ROOT).as_posix()}')
        files.update(root.rglob(glob))
    for path in sorted(files):
        if path.is_symlink() or not path.is_file():
            raise ValueError(f'Exact source is unavailable: {path.relative_to(ROOT).as_posix()}')
    return sorted(files)


def source_record(path, content):
    return {'path': path.relative_to(ROOT).as_posix(), 'sha256': hashlib.sha256(content).hexdigest(),
            'bytes': len(content),
            'language': {'.java': 'java', '.rs': 'rust', '.py': 'python', '.json': 'json'}.get(path.suffix, 'text')}


def source_index(records):
    identity = hashlib.sha256(json.dumps(records, sort_keys=True, separators=(',', ':')).encode()).hexdigest()
    return {'schema': 'asterion.control.self-source/1', 'identity': identity, 'sources': records,
            'sourceAuthority': 'Exact sources selected by the local build; inspection does not establish comprehension or competence.',
            'upstreamReference': '0fdb60ae13975f1c1f4b2d9d5e711a82123082fe'}


def unique_index_fields(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError('APK self-source index has duplicate fields')
        result[key] = value
    return result


def verify_packaged_assets(package):
    """Match both Gradle-generated assets with the exact selected checkout."""
    index_name = 'assets/control/self-source-index.json'
    source_name = 'assets/control/self-source.zip'
    declared = [member for member in package.infolist() if member.filename in (index_name, source_name)]
    assets = {member.filename: member for member in declared}
    if (len(declared) != 2 or set(assets) != {index_name, source_name}
            or any(member.orig_filename != member.filename for member in declared)):
        raise ValueError('APK has missing or ambiguous control self-source assets')

    local_rows = [source_record(path, path.read_bytes()) for path in selected_sources()]
    expected = {row['path']: row for row in local_rows}
    index_limit = 2 * len(json.dumps(source_index(local_rows), indent=2).encode('utf-8')) + 4096
    if not 0 < assets[index_name].file_size <= index_limit:
        raise ValueError('APK self-source index is empty or unexpectedly large')
    try:
        with package.open(assets[index_name]) as source:
            index = json.loads(source.read(index_limit + 1), object_pairs_hook=unique_index_fields)
    except (OSError, UnicodeError, json.JSONDecodeError, RecursionError, zipfile.BadZipFile) as error:
        raise ValueError('APK self-source index is unreadable') from error
    rows = index.get('sources') if isinstance(index, dict) else None
    if not isinstance(rows, list) or len(rows) != len(expected):
        raise ValueError('APK self-source index does not match checked-out source selection')
    names = []
    remaining = set(expected)
    for row in rows:
        path = row.get('path') if isinstance(row, dict) else None
        if not isinstance(path, str) or path not in remaining or row != expected[path] or type(row['bytes']) is not int:
            raise ValueError('APK self-source index does not match checked-out source bytes')
        names.append(path)
        remaining.remove(path)
    # Index ordering follows the build host's Path ordering; compare by
    # pathname across hosts, then verify the producer's ordered identity.
    if index != source_index(rows):
        raise ValueError('APK self-source index identity or metadata differs from the generator')

    total = sum(row['bytes'] for row in rows)
    # Bound nested ZIP processing by the exact source inventory, allowing
    # archive metadata and DEFLATE expansion; spill large copies to scratch.
    source_limit = 2 * total + 1024 * len(rows) + (1 << 20)
    if not 0 < assets[source_name].file_size <= source_limit:
        raise ValueError('APK self-source archive is empty or unexpectedly large')
    try:
        with SpooledTemporaryFile(max_size=4 << 20) as spool:
            with package.open(assets[source_name]) as source:
                copied = 0
                while chunk := source.read(256 << 10):
                    copied += len(chunk)
                    if copied > source_limit:
                        raise ValueError('APK self-source archive exceeds its bounded extent')
                    spool.write(chunk)
            if copied != assets[source_name].file_size:
                raise ValueError('APK self-source archive has a truncated extent')
            spool.seek(0)
            with zipfile.ZipFile(spool) as nested:
                members = nested.infolist()
                if [member.filename for member in members] != names:
                    raise ValueError('APK self-source archive inventory differs from the index')
                for row, member in zip(rows, members):
                    if member.orig_filename != member.filename or member.file_size != row['bytes']:
                        raise ValueError('APK self-source archive member extent differs: ' + row['path'])
                    with nested.open(member) as source:
                        actual = hashlib.file_digest(source, 'sha256').hexdigest()
                    if actual != row['sha256']:
                        raise ValueError('APK self-source archive member differs: ' + row['path'])
    except (OSError, zipfile.BadZipFile) as error:
        raise ValueError('APK self-source archive is unreadable') from error
    return {'identity': index['identity'], 'files': len(rows), 'sourceBytes': total}


def build(output: Path):
    files = selected_sources()
    destination = output.resolve() / 'control'
    destination.mkdir(parents=True, exist_ok=True)
    records = []
    # Prepare both outputs before replacing existing build assets. In
    # particular a source-read failure must not truncate an earlier archive.
    with TemporaryDirectory(prefix='.self-source-', dir=destination) as stage:
        archive_path = Path(stage) / 'self-source.zip'
        index_path = Path(stage) / 'self-source-index.json'
        with zipfile.ZipFile(archive_path, 'w', compression=zipfile.ZIP_DEFLATED) as archive:
            for path in files:
                content = path.read_bytes()
                row = source_record(path, content)
                info = zipfile.ZipInfo(row['path'], (1980, 1, 1, 0, 0, 0))
                info.compress_type = zipfile.ZIP_DEFLATED
                archive.writestr(info, content)
                records.append(row)
        manifest = source_index(records)
        index_path.write_text(json.dumps(manifest, indent=2) + '\n', encoding='utf-8')
        archive_path.replace(destination / archive_path.name)
        index_path.replace(destination / index_path.name)
    return {'identity': manifest['identity'], 'files': len(records), 'sourceBytes': sum(row['bytes'] for row in records)}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path)
    print(json.dumps(build(parser.parse_args().output), sort_keys=True))
