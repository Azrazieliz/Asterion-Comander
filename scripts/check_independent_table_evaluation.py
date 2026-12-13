#!/usr/bin/env python3
"""Compare native observations with separately authored table drawing truth.

This process sees expected geometry. The native engine/JVM never receive it.
It accepts the observation shape shared by extracted and actual JNI probes.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import re
import struct


MAX_FIXTURES = 256
MANIFEST_SCHEMA = 'asterion.control.independent-table-fixtures/1'
INPUT_SCHEMA = 'asterion.control.independent-table-inputs/1'
CASE_ID = re.compile(r'[A-Za-z0-9][A-Za-z0-9_.-]{0,79}')
SHA256 = re.compile(r'[0-9a-f]{64}')


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError('duplicate JSON key: ' + key)
        result[key] = value
    return result


def invalid_constant(value):
    raise ValueError('non-finite JSON value: ' + value)


def read_json(path, snapshots):
    if path.is_symlink() or not path.is_file():
        raise ValueError('required evidence must be an existing regular file: ' + str(path))
    raw = path.read_bytes()
    snapshots[path] = hashlib.sha256(raw).hexdigest()
    return json.loads(raw, object_pairs_hook=unique_object, parse_constant=invalid_constant)


def indexed(rows, label, expected_ids=None):
    if not isinstance(rows, list) or not 1 <= len(rows) <= MAX_FIXTURES:
        raise ValueError(label + ' must contain 1..256 cases')
    result = {}
    for row in rows:
        name = row.get('id') if isinstance(row, dict) else None
        if not isinstance(name, str) or not CASE_ID.fullmatch(name) or name in result:
            raise ValueError(label + ' must have unique, safe case IDs')
        result[name] = row
    if expected_ids is not None and set(result) != expected_ids:
        raise ValueError(label + ' case set differs from the sealed manifest')
    return result


def directory_cases(directory, expected_ids):
    if directory.is_symlink() or not directory.is_dir():
        raise ValueError('required fixture directory is absent or not ordinary: ' + str(directory))
    names = {path.name for path in directory.iterdir() if path.suffix == '.json'}
    if names != {name + '.json' for name in expected_ids}:
        raise ValueError('fixture file set differs from sealed IDs: ' + str(directory))


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(',', ':'), allow_nan=False).encode('utf-8')


def admit(fixtures, observations_path, manifest_pin):
    """Bind every comparison input before inspecting any native observation."""
    if not isinstance(manifest_pin, str) or not SHA256.fullmatch(manifest_pin):
        raise ValueError('an exact lowercase SHA-256 pin for the sealed fixture manifest is required')
    if not fixtures.is_dir():
        raise ValueError('fixture directory does not exist')
    snapshots = {}
    manifest_path = fixtures / 'manifest.json'
    manifest = read_json(manifest_path, snapshots)
    if snapshots[manifest_path] != manifest_pin:
        raise ValueError('fixture manifest differs from the supplied seal')
    if not isinstance(manifest, dict) or manifest.get('schema') != MANIFEST_SCHEMA:
        raise ValueError('unsupported fixture manifest schema')
    count = manifest.get('fixtureCount')
    if type(count) is not int or not 1 <= count <= MAX_FIXTURES:
        raise ValueError('fixtureCount must be an integer from 1 through 256')
    entries = indexed(manifest.get('fixtures'), 'manifest fixtures')
    if count != len(entries):
        raise ValueError('fixtureCount differs from the exact unique manifest case count')
    case_ids = set(entries)
    for folder in ('inputs', 'expected'):
        directory_cases(fixtures / folder, case_ids)
    admitted = {}
    for name, entry in entries.items():
        paths = {kind: fixtures / folder / (name + '.json')
                 for kind, folder in (('request', 'inputs'), ('expected', 'expected'))}
        values = {kind: read_json(path, snapshots) for kind, path in paths.items()}
        for kind, path in paths.items():
            expected_hash = entry.get(kind + 'Sha256')
            if not isinstance(expected_hash, str) or not SHA256.fullmatch(expected_hash) \
                    or snapshots[path] != expected_hash:
                raise ValueError('sealed ' + kind + ' bytes changed for case ' + name)
            if not isinstance(values[kind], dict):
                raise ValueError('fixture ' + kind + ' must be a JSON object')
        request = values['request']
        source, rgb = request.get('source'), request.get('rgb')
        if not isinstance(source, dict):
            raise ValueError('request source must be a JSON object')
        width, height = entry.get('width'), entry.get('height')
        if type(width) is not int or type(height) is not int or width < 1 or height < 1 \
                or width * height > 65536 or source.get('width') != width or source.get('height') != height:
            raise ValueError('request dimensions differ from bounded manifest geometry')
        if not isinstance(rgb, list) or len(rgb) != 3 * width * height \
                or any(type(value) is not int or not 0 <= value <= 255 for value in rgb):
            raise ValueError('request RGB8 bytes do not match the sealed geometry')
        if hashlib.sha256(bytes(rgb)).hexdigest() != entry.get('rgbSha256'):
            raise ValueError('request pixels differ from the sealed RGB hash')
        admitted[name] = {**values, 'requestSha256': entry['requestSha256'], 'expectedSha256': entry['expectedSha256']}
    wrapper = read_json(fixtures / 'inputs.json', snapshots)
    if not isinstance(wrapper, dict) or wrapper.get('schema') != INPUT_SCHEMA:
        raise ValueError('unsupported reference-free input wrapper schema')
    inputs = indexed(wrapper.get('cases'), 'input wrapper', case_ids)
    for name, row in inputs.items():
        if canonical(row.get('request')) != canonical(admitted[name]['request']):
            raise ValueError('input wrapper request differs from the sealed case ' + name)
    observations = read_json(observations_path, snapshots)
    if not isinstance(observations, dict):
        raise ValueError('observations must be a JSON object')
    rows = indexed(observations.get('observations'), 'observations', case_ids)
    return admitted, rows, snapshots, manifest


def compare(request, expected, actual):
    failures = []

    def equal(name, observed, wanted):
        if observed != wanted:
            failures.append({'field': name, 'observed': observed, 'expected': wanted})

    source = request['source']
    observed_source = actual.get('source', {})
    for key, value in source.items():
        equal('source.' + key, observed_source.get(key), value)
    expected_hash = hashlib.sha256(struct.pack('<II', source['width'], source['height'])
                                   + bytes(request['rgb'])).hexdigest()
    equal('source.pixelSha256', observed_source.get('pixelSha256'), expected_hash)
    document = actual.get('document', {})
    equal('document.sourcePixelSha256', document.get('sourcePixelSha256'), expected_hash)
    equal('document.accessibilityTextUsed', document.get('accessibilityTextUsed'), False)
    equal('document.textContentRead', document.get('textContentRead'), False)
    equal('ocrAvailable', actual.get('ocrAvailable'), False)
    equal('actionsAuthorized', actual.get('actionsAuthorized'), False)
    equal('rawPixelsRetained', actual.get('rawPixelsRetained'), False)
    tables = document.get('tables', [])
    if expected.get('mustAbstainTable'):
        equal('document.available', document.get('available'), False)
        equal('document.tables', tables, [])
        equal('query.available', actual.get('query', {}).get('available'), False)
        if not document.get('reason'):
            failures.append({'field': 'document.reason', 'observed': None,
                             'expected': 'explicit refusal reason'})
        return failures, {'expectedTables': 0, 'expectedCells': 0, 'abstentionExpected': True}

    expected_tables = expected['tables']
    equal('document.available', document.get('available'), True)
    equal('document.tableCount', len(tables), len(expected_tables))
    equal('query.tableCount', actual.get('query', {}).get('tableCount'), len(expected_tables))
    remaining = list(tables)
    expected_cells = 0
    for table_index, truth in enumerate(expected_tables):
        prefix = f'table[{table_index}]'
        matches = [table for table in remaining if table.get('bounds') == truth['outer']]
        if len(matches) != 1:
            failures.append({'field': prefix + '.bounds', 'observed': [t.get('bounds') for t in remaining],
                             'expected': truth['outer']})
            continue
        table = matches[0]
        remaining.remove(table)
        equal(prefix + '.rowCount', table.get('rowCount'), truth['rows'])
        equal(prefix + '.columnCount', table.get('columnCount'), truth['columns'])
        equal(prefix + '.cellCount', len(table.get('cells', [])), len(truth['cells']))
        expected_cells += len(truth['cells'])
        cells = {(c['row'], c['column']): c for c in table.get('cells', [])}
        for truth_cell in truth['cells']:
            row, col = truth_cell['row'] + 1, truth_cell['column'] + 1
            cell = cells.get((row, col), {})
            cell_prefix = prefix + f'.cell[{row},{col}]'
            for field in ['rowSpan', 'columnSpan', 'inkPresent']:
                equal(cell_prefix + '.' + field, cell.get(field), truth_cell[field])
            equal(cell_prefix + '.interiorBounds', cell.get('interiorBounds'), truth_cell['interior'])
            equal(cell_prefix + '.nativeInteriorBounds', cell.get('nativeInteriorBounds'), truth_cell['interior'])
            equal(cell_prefix + '.tableId', cell.get('tableId'), table.get('id'))
            equal(cell_prefix + '.textContentRead', cell.get('textContentRead'), False)
            equal(cell_prefix + '.contentMeaning', cell.get('contentMeaning'), None)
            left, top, right, bottom = truth_cell['interior']
            background = request['rgb'][:3]
            occupied = sum(request['rgb'][3 * (y * source['width'] + x):3 * (y * source['width'] + x) + 3]
                           != background for y in range(top, bottom) for x in range(left, right))
            equal(cell_prefix + '.inkPixels', cell.get('inkPixels'), occupied)
    return failures, {'expectedTables': len(expected_tables), 'expectedCells': expected_cells,
                      'abstentionExpected': False}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--fixtures', type=Path, required=True)
    parser.add_argument('--fixture-manifest-sha256', required=True,
                        help='SHA-256 of the independently frozen manifest; changed evidence is refused')
    parser.add_argument('--observations', type=Path, required=True)
    parser.add_argument('--report', type=Path, required=True)
    parser.add_argument('--source-revision', required=True)
    parser.add_argument('--scope', required=True,
                        help='Exact actual environment, e.g. extracted native modules or actual Java/JNI')
    args = parser.parse_args()
    try:
        if args.report.exists() or args.report.is_symlink():
            raise ValueError('report already exists; preserve historical evidence and choose a fresh path')
        if args.report.resolve().is_relative_to(args.fixtures.resolve()):
            raise ValueError('report must be outside the sealed fixture directory')
        admitted, rows, snapshots, manifest = admit(args.fixtures, args.observations, args.fixture_manifest_sha256)
        results = []
        for name in sorted(admitted):
            case, row = admitted[name], rows[name]
            if 'error' in row or not isinstance(row.get('result'), dict):
                failures = [{'field': 'result', 'observed': row.get('error', 'missing'),
                             'expected': 'native observation'}]
                summary = {}
            else:
                failures, summary = compare(case['request'], case['expected'], row['result'])
            results.append({'id': name, 'passed': not failures, 'failures': failures, **summary,
                            'requestSha256': case['requestSha256'], 'expectedSha256': case['expectedSha256']})
        for path, digest in snapshots.items():
            if path.is_symlink() or not path.is_file() or sha(path) != digest:
                raise ValueError('evidence changed during comparison: ' + str(path))
        for folder in ('inputs', 'expected'):
            directory_cases(args.fixtures / folder, set(admitted))
    except (OSError, ValueError, TypeError, KeyError) as error:
        parser.error('evidence admission/comparison refused: ' + str(error))
    report = {'schema': 'asterion.control.independent-table-evaluation/1',
              'ok': all(row['passed'] for row in results),
              'passed': sum(row['passed'] for row in results), 'total': len(results),
              'sourceRevision': args.source_revision, 'executionScope': args.scope,
              'observationsSha256': snapshots[args.observations], 'fixtureManifestSha256': args.fixture_manifest_sha256,
              'fixtureInputWrapperSha256': snapshots[args.fixtures / 'inputs.json'],
              'sealedManifestPinVerified': True, 'exactCaseSetsVerified': True,
              'sealedRequestExpectedAndPixelHashesVerified': True, 'evidenceUnchangedDuringComparison': True,
              'provenance': manifest.get('provenance'),
              'ocrQualified': False, 'physicalDeviceExercised': False, 'cases': results}
    args.report.parent.mkdir(parents=True, exist_ok=True)
    with args.report.open('x', encoding='utf-8') as stream:
        json.dump(report, stream, indent=2); stream.write('\n')
    print(json.dumps(report, indent=2))
    raise SystemExit(0 if report['ok'] else 1)


if __name__ == '__main__':
    main()
