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
import struct


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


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
    parser.add_argument('--observations', type=Path, required=True)
    parser.add_argument('--report', type=Path, required=True)
    parser.add_argument('--source-revision', required=True)
    parser.add_argument('--scope', required=True,
                        help='Exact actual environment, e.g. extracted native modules or actual Java/JNI')
    args = parser.parse_args()
    observations = json.loads(args.observations.read_text())
    rows = {r['id']: r for r in observations['observations']}
    results = []
    for expected_path in sorted((args.fixtures / 'expected').glob('*.json')):
        name = expected_path.stem
        request_path = args.fixtures / 'inputs' / expected_path.name
        request = json.loads(request_path.read_text())
        expected = json.loads(expected_path.read_text())
        row = rows.get(name, {})
        if 'error' in row or not isinstance(row.get('result'), dict):
            failures = [{'field': 'result', 'observed': row.get('error', 'missing'),
                         'expected': 'native observation'}]
            summary = {}
        else:
            failures, summary = compare(request, expected, row['result'])
        results.append({'id': name, 'passed': not failures, 'failures': failures, **summary,
                        'requestSha256': sha(request_path), 'expectedSha256': sha(expected_path)})
    report = {'schema': 'asterion.control.independent-table-evaluation/1',
              'ok': all(row['passed'] for row in results),
              'passed': sum(row['passed'] for row in results), 'total': len(results),
              'sourceRevision': args.source_revision, 'executionScope': args.scope,
              'observationsSha256': sha(args.observations), 'fixtureManifestSha256': sha(args.fixtures / 'manifest.json'),
              'provenance': 'Geometric fixtures and expected layouts frozen independently before detector source was revealed.',
              'ocrQualified': False, 'physicalDeviceExercised': False, 'cases': results}
    args.report.parent.mkdir(parents=True, exist_ok=True)
    args.report.write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps(report, indent=2))
    raise SystemExit(0 if report['ok'] else 1)


if __name__ == '__main__':
    main()
