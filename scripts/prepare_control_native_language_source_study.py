#!/usr/bin/env python3
"""Freeze a local original CoNLL-U corpus into disjoint document scopes.

No generated labels or task templates. Never publish original text or model
weights: the manifest records exact original file and selected byte identities.
The fit executable is given only fitting rows; frozen candidates subsequently
receive separately admitted selection and holdout files.
"""
import argparse
import hashlib
import json
from pathlib import Path


def digest(data):
    return hashlib.sha256(data).hexdigest()


def original_rows(raw, language, source_identity):
    group = record = prefix = None
    for line in raw.decode('utf-8').splitlines():
        if line.startswith('# newdoc id = '):
            group = line.removeprefix('# newdoc id = ')
            record = prefix = None
        elif line.startswith('# sent_id = '):
            record = line.removeprefix('# sent_id = ')
        elif line.startswith('# text = '):
            text = line.removeprefix('# text = ')
            if group is None or record is None or not text:
                raise ValueError('Missing exact document/sentence identity')
            yield {'source': source_identity + '#document=' + group,
                   'record': record, 'language': language,
                   'prefix': prefix or '', 'text': text}
            prefix = text


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--original', type=Path, required=True)
    p.add_argument('--sha256', required=True)
    p.add_argument('--source-identity', required=True)
    p.add_argument('--license', required=True)
    p.add_argument('--language', required=True)
    p.add_argument('--output', type=Path, required=True)
    args = p.parse_args()
    raw = args.original.read_bytes()
    if digest(raw) != args.sha256:
        raise ValueError('Original source identity changed')
    rows = list(original_rows(raw, args.language, args.source_identity))
    if len({r['record'] for r in rows}) != len(rows):
        raise ValueError('Duplicate original sentence identities')
    partitions = {'fit': [], 'selection': [], 'holdout': []}
    for r in rows:
        bucket = int(digest(r['source'].encode())[:8], 16) % 100
        partitions['fit' if bucket < 85 else 'selection' if bucket < 93 else 'holdout'].append(r)
    # Freeze all source groups before removing exact cross-partition text or
    # context overlap. Never select by model result or remove a failed case.
    assigned_text = set()
    report = {}
    groups_seen = set()
    args.output.mkdir(parents=True, exist_ok=False)
    for name, candidates in partitions.items():
        groups = {r['source'] for r in candidates}
        if groups_seen & groups:
            raise ValueError('Document scope leakage')
        groups_seen |= groups
        eligible = [r for r in candidates if not ({r['text'], r['prefix']} - {''}) & assigned_text]
        assigned_text |= {s for r in candidates for s in (r['text'], r['prefix']) if s}
        data = json.dumps(eligible, ensure_ascii=False, separators=(',', ':')).encode()
        (args.output / (name + '.json')).write_bytes(data)
        report[name] = {'sha256': digest(data), 'originalRows': len(candidates),
                        'rows': len(eligible), 'sourceGroups': len({r['source'] for r in eligible}),
                        'excludedExactCrossPartitionOverlapRows': len(candidates) - len(eligible),
                        'textAndContextBytes': sum(len(r['text'].encode()) + len(r['prefix'].encode()) for r in eligible)}
        if not eligible or report[name]['sourceGroups'] < 2:
            raise ValueError('Insufficient independently partitioned original groups')
    manifest = {'schema': 'asterion.control.frozen-original-language-study/1',
                'originalSourceIdentity': args.source_identity, 'originalSourceSha256': args.sha256,
                'originalSourceBytes': len(raw), 'language': args.language, 'license': args.license,
                'partitionRule': 'exact original document SHA256 bucket 85/8/7; transparent exact cross-partition text/context exclusions before fitting',
                'originalSentences': len(rows), 'originalGroups': len(groups_seen), 'partitions': report,
                'generatedTrainingLabels': False, 'weightsActivated': False}
    (args.output / 'manifest.json').write_text(json.dumps(manifest, indent=2) + '\n')
    print(json.dumps(manifest, indent=2))


if __name__ == '__main__':
    main()
