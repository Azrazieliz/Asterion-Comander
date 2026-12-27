#!/usr/bin/env python3
"""Pin original multilingual language acquisition partitions without inventing
source-document identity where an official corpus lacks such boundaries.

The fitting process sees fitting rows only. Evaluation receives separately
frozen, exact original rows. Official file separation is not represented as
proven independent document ancestry, and consecutive context is retained
only with an original explicit document identifier.
"""
import argparse
import hashlib
import json
from pathlib import Path


def sha(b):
    return hashlib.sha256(b).hexdigest()


def extract(path, source):
    raw = path.read_bytes()
    if sha(raw) != source['sha256']:
        raise ValueError(f'Original source identity changed: {path.name}')
    doc = record = previous = None
    seen = set()
    for line in raw.decode('utf-8').splitlines():
        if line.startswith('# newdoc id = '):
            doc, record, previous = line.removeprefix('# newdoc id = '), None, None
        elif line.startswith('# sent_id = '):
            record = line.removeprefix('# sent_id = ')
        elif line.startswith('# text = '):
            text = line.removeprefix('# text = ')
            if not record or not text or record in seen:
                raise ValueError('Missing or duplicate original sentence identity')
            seen.add(record)
            if source['partition'] == 'document-hash':
                if doc is None:
                    raise ValueError('Document hash partition requires an exact original document identity')
                group = source['sourceIdentity'] + '#document=' + doc
                part = int(sha(group.encode())[:8], 16) % 100
                partition = 'fit' if part < 85 else 'selection' if part < 93 else 'holdout'
            else:
                # French GSD's official files do not give complete newdoc
                # boundaries. Do not treat adjacent sentences as context.
                group = source['sourceIdentity'] + ('#document=' + doc if doc else '#official-source-file')
                partition = source['partition']
            if partition not in ('fit', 'selection', 'holdout'):
                raise ValueError('Unknown frozen source partition')
            yield partition, {'source': group, 'record': record, 'language': source['language'],
                              'text': text, 'prefix': previous if doc and previous else ''}
            previous = text if doc else None


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--manifest', type=Path, required=True)
    p.add_argument('--output', type=Path, required=True)
    args = p.parse_args()
    selected = json.loads(args.manifest.read_text())
    parts = {k: [] for k in ('fit', 'selection', 'holdout')}
    source_report = []
    for source in selected['sources']:
        if not source.get('license') or not source.get('sourceIdentity'):
            raise ValueError('Exact original provenance and reuse terms required')
        original = args.manifest.parent / source['localFile']
        counts = {k: 0 for k in parts}
        for name, row in extract(original, source):
            parts[name].append(row)
            counts[name] += 1
        source_report.append({**{k: v for k, v in source.items() if k != 'localFile'},
                              'originalSourceBytes': original.stat().st_size,
                              'originalRowsByPartition': counts,
                              'originalDocumentIdentityRequired': source['partition'] == 'document-hash'})
    prior_groups = set()
    prior_text = set()
    report = {}
    args.output.mkdir(parents=True, exist_ok=False)
    for name, rows in parts.items():
        groups = {r['source'] for r in rows}
        if prior_groups & groups:
            raise ValueError('Exact original source group overlap')
        eligible = [r for r in rows if not ({r['text'], r['prefix']} - {''}) & prior_text]
        if not eligible:
            raise ValueError('Independent selected partition is empty')
        prior_groups |= groups
        prior_text |= {x for r in rows for x in (r['text'], r['prefix']) if x}
        # Preserve a deterministic interleaving by source identity/record,
        # rather than making an entire language a late forgetting phase.
        # The original adjacent prefix is already frozen before interleaving.
        eligible.sort(key=lambda r: (sha((r['source'] + '\0' + r['record']).encode()), r['record']))
        raw = json.dumps(eligible, ensure_ascii=False, separators=(',', ':')).encode()
        (args.output / (name + '.json')).write_bytes(raw)
        langs = {}
        for language in sorted({r['language'] for r in eligible}):
            subset = [r for r in eligible if r['language'] == language]
            langs[language] = {'rows': len(subset), 'sourceGroups': len({r['source'] for r in subset}),
                               'contextRows': sum(bool(r['prefix']) for r in subset)}
        report[name] = {'sha256': sha(raw), 'originalRows': len(rows), 'rows': len(eligible),
                        'excludedExactCrossPartitionOverlapRows': len(rows)-len(eligible), 'sourceGroups': len({r['source'] for r in eligible}),
                        'textAndContextBytes': sum(len(r['text'].encode())+len(r['prefix'].encode()) for r in eligible), 'languages': langs}
    out = {'schema': 'asterion.control.frozen-original-multilingual-native-study/1',
           'originalSourceFiles': source_report, 'partitions': report,
           'partitionRule': 'document identity hash where original documents are identified; otherwise exact official source-file split; exact text/context cross-partition exclusions; deterministic interleaving before fit',
           'unknownDocumentAncestryNotClaimedIndependent': True, 'generatedTrainingLabels': False, 'weightsActivated': False}
    (args.output / 'manifest.json').write_text(json.dumps(out, indent=2)+'\n')
    print(json.dumps(out, indent=2))


if __name__ == '__main__':
    main()
