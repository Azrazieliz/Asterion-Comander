#!/usr/bin/env python3
"""Prepare separately authorized French MLS Opus sources for the native learner.

Offline only. An independently reviewed publisher/work mapping, explicit grants,
private original files and a fresh evaluator exclusions seal are prerequisites.
Their pins establish byte identity, not the authenticity of the external review.
Never acquire files, read evaluator references, invent original lossless PCM,
fit a model, or confer acceptance. Outputs remain outside the checkout.
"""
from __future__ import annotations

import argparse
import json
from pathlib import Path
import subprocess
import sys
import urllib.parse

import control_opus_source as opus
import control_acoustic_evidence as common
from acquire_control_speech_evidence import AUTHORIZATION, AUTHORIZATION_SHA, LICENSE, ensure_outside_checkout
from control_temporal_evidence import OLD_EXCLUSIONS, OLD_EXCLUSION_PIN, invoke, read_json

DATASET = 'facebook/multilingual_librispeech'
REVISION = '2e83e61823b4c47dcbcb1980bb88601274127609'
PROFILE = 'pcm-s16le-mono-48000-rational16k/1'
PLAN = 'asterion.control.mls-fr-local-prepare/1'
MAP = 'asterion.control.mls-fr-reviewed-source-map/1'
SEAL = 'asterion.control.mls-fr-sealed-evaluation-exclusions/1'
FIELDS = {'id': 'clipIds', 'speakerId': 'speakerIds', 'chapterId': 'chapterIds',
          'librivoxProjectId': 'librivoxProjectIds', 'gutenbergBookId': 'gutenbergBookIds',
          'sourceSha256': 'sourceSha256', 'sourceRoot': 'sourceRoots'}
ROW_FIELDS = {'id', 'speakerId', 'chapterId', 'librivoxProjectId', 'gutenbergBookId', 'sourceRoot',
              'sourceSha256', 'transcriptSha256', 'publisherRowSha256', 'sourceUrl', 'rowIndex',
              'split', 'permissionId', 'permittedUses', 'attribution'}


def require(condition, reason):
    if not condition:
        common.fail(reason)


def validate_seal(seal, old):
    common.keys(seal, {'schema', 'dataset', 'datasetRevision', 'configuration', 'sealedAtUtc',
                       'sealedManifestSha256', 'noReferencesOrAudioPaths', 'freezeRequiredBeforeInputRelease',
                       'historicalEnglishExclusionsSha256', *FIELDS.values(), 'sourcePcmSha256', 'analysisPcmSha256'})
    require((seal['schema'], seal['dataset'], seal['datasetRevision'], seal['configuration']) ==
            (SEAL, DATASET, REVISION, 'french'), 'French evaluator seal source differs')
    require(seal['historicalEnglishExclusionsSha256'] == OLD_EXCLUSION_PIN and
            seal['noReferencesOrAudioPaths'] is True and seal['freezeRequiredBeforeInputRelease'] is True and
            isinstance(seal['sealedAtUtc'], str) and seal['sealedAtUtc'] > old['sealedAtUtc'] and
            seal['sealedManifestSha256'] != old['sealedManifestSha256'], 'Fresh independent metadata-only French seal required')
    common.hash_value(seal['sealedManifestSha256'], 'French sealed evaluator identity')
    for key in (*FIELDS.values(), 'sourcePcmSha256', 'analysisPcmSha256'):
        values = seal[key]
        require(isinstance(values, list) and bool(values) and all(isinstance(x, str) and x for x in values)
                and len(values) == len(set(values)), 'Explicit nonempty unique exclusion dimension required: ' + key)
        if 'Sha256' in key:
            for v in values:
                common.hash_value(v, key)


def partition(plan, reviewed, seal, old):
    common.keys(reviewed, {'schema', 'dataset', 'datasetRevision', 'configuration', 'license',
                           'authorizationCommit', 'authorizationDocumentSha256', 'reviewAuthority', 'reviewReceiptSha256', 'rows'})
    require((reviewed['schema'], reviewed['dataset'], reviewed['datasetRevision'], reviewed['configuration'], reviewed['license'],
             reviewed['authorizationCommit'], reviewed['authorizationDocumentSha256']) ==
            (MAP, DATASET, REVISION, 'french', LICENSE, AUTHORIZATION, AUTHORIZATION_SHA),
            'Reviewed source map does not match exact authorized French publisher revision')
    common.identifier(reviewed['reviewAuthority'], 'external source review authority')
    common.hash_value(reviewed['reviewReceiptSha256'], 'independent source review receipt')
    require(isinstance(reviewed['rows'], list) and 1 <= len(reviewed['rows']) <= 192, 'Bounded source map required')
    mapping = {}
    for row in reviewed['rows']:
        common.keys(row, ROW_FIELDS)
        for field in ('id', 'speakerId', 'chapterId', 'librivoxProjectId', 'gutenbergBookId', 'sourceRoot', 'permissionId', 'attribution'):
            common.identifier(row[field], field)
        for field in ('sourceSha256', 'transcriptSha256', 'publisherRowSha256'):
            common.hash_value(row[field], field)
        common.integer(row['rowIndex'], 'publisher row index', 0)
        require(row['split'] == 'train' and row['id'] not in mapping, 'Only distinct training-split rows can fit or develop')
        require(row['sourceRoot'] == DATASET + '@' + REVISION + ':french/train:' + row['id'], 'Exact publisher source root required')
        # Previously inspected French test metadata is not a new held-out source.
        require(row['id'] != '1406_1028_000000' and row['speakerId'] != '1406' and row['chapterId'] != '1028',
                'Previously exposed French identity excluded conservatively')
        require(all(row[f] not in seal[k] and row[f] not in old.get(k, []) for f, k in FIELDS.items()),
                'Original/speaker/chapter/work overlaps evaluator exclusions')
        url = urllib.parse.urlsplit(row['sourceUrl'])
        require(url.scheme == 'https' and url.hostname in {'huggingface.co', 'datasets-server.huggingface.co'}
                and url.username is None and url.password is None and url.fragment == '', 'Authorized public publisher URL required')
        require(isinstance(row['permittedUses'], list) and len(row['permittedUses']) == 1 and
                row['permittedUses'][0] in ('fit', 'development'), 'Separate exact purpose grant required')
        mapping[row['id']] = row
    parts = {}; all_ids = set(); originals = set(); roots = set(); permissions = set()
    for purpose in ('fit', 'development'):
        entries = plan[purpose]
        require(isinstance(entries, list) and 1 <= len(entries) <= 96, 'Bounded nonempty partition required')
        parts[purpose] = []
        for item in entries:
            common.keys(item, {'id', 'originalPath', 'transcriptPath', 'publisherRowPath'})
            row = mapping.get(item['id'])
            require(row is not None and row['permittedUses'] == [purpose], 'Missing explicit reviewed source grant')
            require(row['id'] not in all_ids and row['sourceSha256'] not in originals and row['sourceRoot'] not in roots
                    and row['permissionId'] not in permissions, 'Duplicate original or permission across French partitions')
            all_ids.add(row['id']); originals.add(row['sourceSha256']); roots.add(row['sourceRoot']); permissions.add(row['permissionId'])
            parts[purpose].append((item, row))
    require(all_ids == set(mapping), 'Reviewed source map must cover the exact declared partitions')
    for field in FIELDS:
        require(not ({r[field] for _, r in parts['fit']} & {r[field] for _, r in parts['development']}),
                'Fit and development partitions overlap: ' + field)
    return parts


def literal_strings(value):
    if isinstance(value, str):
        yield value
    elif isinstance(value, dict):
        for item in value.values():
            yield from literal_strings(item)
    elif isinstance(value, list):
        for item in value:
            yield from literal_strings(item)


def prepare(a):
    for path in (a.plan, a.reviewed_map, a.review_receipt, a.exclusions, a.output_dir):
        ensure_outside_checkout(path)
    plan = read_json(a.plan, a.plan_sha256)
    common.keys(plan, {'schema', 'reviewedMapSha256', 'exclusionsSha256', 'learnerSha256', 'decoderExecutableSha256', 'fit', 'development'})
    require(plan['schema'] == PLAN and plan['reviewedMapSha256'] == a.reviewed_map_sha256 and
            plan['exclusionsSha256'] == a.exclusions_sha256 and common.file_sha(a.learner) == plan['learnerSha256'],
            'Exact private plan, source map, seal and native learner required')
    common.hash_value(plan['decoderExecutableSha256'], 'exact codec executable')
    reviewed = read_json(a.reviewed_map, a.reviewed_map_sha256)
    common.read_pinned(a.review_receipt, reviewed['reviewReceiptSha256'], {}, 4*1024*1024)
    old = read_json(OLD_EXCLUSIONS, OLD_EXCLUSION_PIN)
    seal = read_json(a.exclusions, a.exclusions_sha256, 1024*1024); validate_seal(seal, old)
    parts = partition(plan, reviewed, seal, old)
    authority = subprocess.run(['git', 'show', AUTHORIZATION + ':AGENTS.md'], cwd=common.ROOT,
                               check=True, capture_output=True).stdout
    require(common.sha(authority) == AUTHORIZATION_SHA, 'Owner source authorization changed')
    profile = invoke(a.learner, ['profile'], a.timeout)
    require(profile['sourceDirty'] == 'false' and profile['explicitSourcePin'] == 'true', 'Exact pinned clean native build required')
    a.output_dir.mkdir(parents=True, exist_ok=False)
    source_pcm_hashes, analysis_pcm_hashes, vocabulary = set(), set(), set()
    prepared = {'fit': [], 'development': []}
    base = a.plan.resolve().parent
    for purpose, entries in parts.items():
        for index, (item, row) in enumerate(entries):
            original = common.local_path(base, item['originalPath']); transcript = common.local_path(base, item['transcriptPath'])
            publisher = common.local_path(base, item['publisherRowPath'])
            for path in (original, transcript, publisher):
                ensure_outside_checkout(path)
            row_raw = common.read_pinned(publisher, row['publisherRowSha256'], {}, 256*1024)
            # External review resolves the publisher's actual schema and work map;
            # this program never guesses a book identity from a clip ID.
            publisher_values = set(literal_strings(common.parse_json(row_raw)))
            text = common.read_pinned(transcript, row['transcriptSha256'], {}, 4096).decode('utf-8', 'strict')
            require(bool(text.strip()) and len(text) <= 1024 and all(ord(x) >= 32 and ord(x) != 127 for x in text),
                    'Bounded literal Unicode transcript required; no invented labels or normalization')
            require(row['id'] in publisher_values and text in publisher_values,
                    'Reviewed publisher row does not contain the exact clip and literal transcript')
            case_dir = a.output_dir / (purpose + '-' + str(index).zfill(3)); case_dir.mkdir()
            decoded = opus.decode(original, row['sourceSha256'], transcript, row['transcriptSha256'], case_dir/'codec', a.ffmpeg)
            require(decoded['decoderExecutableSha256'] == plan['decoderExecutableSha256'], 'Pinned Opus decoder executable changed')
            pcm = case_dir/'codec'/'decoded.pcm'; codec_pin = common.file_sha(case_dir/'codec'/'receipt.json')
            conversion = invoke(a.learner, ['convert', PROFILE, pcm, decoded['decodedPcmSha256'], 2048, case_dir/'analysis'], a.timeout)
            receipt = conversion['receipt']; clock = receipt['clock']; analysis_hash = receipt['analysisPcmSha256']
            require(receipt['sourcePcmSha256'] == decoded['decodedPcmSha256'] and clock['profile'] == PROFILE and
                    clock['sourceRate'] == 48000 and clock['sourceChannels'] == 1 and clock['observedSourceFrames'] == decoded['decodedSamples'] and
                    clock['analysisRate'] == 16000 and clock['complete'] is True and clock['truncated'] is False and
                    common.file_sha(case_dir/'analysis'/'conversion.json') == conversion['conversionReceiptSha256'] and
                    common.file_sha(case_dir/'analysis'/'analysis.pcm') == analysis_hash, 'Native conversion receipt differs from exact source clock')
            src_hash = decoded['decodedPcmSha256']
            require(src_hash not in source_pcm_hashes | analysis_pcm_hashes and analysis_hash not in source_pcm_hashes | analysis_pcm_hashes and
                    src_hash not in seal['sourcePcmSha256'] + seal['analysisPcmSha256'] and analysis_hash not in seal['sourcePcmSha256'] + seal['analysisPcmSha256'] and
                    src_hash not in old['pcmSha256'] and analysis_hash not in old['pcmSha256'], 'Duplicate or excluded decoded/analysis PCM')
            source_pcm_hashes.add(src_hash); analysis_pcm_hashes.add(analysis_hash)
            provenance_pin = common.write_new(case_dir/'source-provenance.json', {
                'schema':'asterion.control.mls-fr-converted-source-provenance/1', 'reviewedMapSha256':a.reviewed_map_sha256,
                'reviewReceiptSha256':reviewed['reviewReceiptSha256'], 'row':row, 'exclusionsSha256':a.exclusions_sha256,
                'codecReceiptSha256':codec_pin, 'nativeConversionReceiptSha256':conversion['conversionReceiptSha256'],
                'losslessOriginalPcm':False, 'nativeInputsSha256':profile['nativeInputsSha256'], 'recognitionAcquired':False})
            evidence = {'schema':'asterion.control.temporal-converted-evidence/1', 'sourceProfile':PROFILE,
                        'sourcePcmSha256':src_hash, 'sourceFrames':decoded['decodedSamples'],
                        'sourceProvenanceSha256':provenance_pin, 'conversionReceiptSha256':conversion['conversionReceiptSha256'],
                        'analysisEvidence':{'id':row['id'], 'sourceRoot':row['sourceRoot'], 'sourceSha256':row['sourceSha256'],
                            'pcmSha256':analysis_hash, 'transcriptSha256':row['transcriptSha256'], 'speakerId':row['speakerId'],
                            'sourceGroup':'gutenberg:'+row['gutenbergBookId'], 'permissionId':row['permissionId'],
                            'permittedUse':purpose, 'kind':'human', 'startSample':0, 'endSample':clock['analysisSamples'], 'labelKind':'utterance_text'}}
            prepared[purpose].append({'evidence':evidence, 'pcmPath':str(pcm.resolve()), 'transcript':text})
            if purpose == 'fit':
                vocabulary.update(text)
    require(1 <= len(vocabulary) <= 95, 'Fit-only French Unicode inventory exceeds native bound; no evaluation-derived vocabulary')
    for purpose, rows in prepared.items():
        common.write_new(a.output_dir/(purpose+'-source-refs.json'), rows)
    summary = {'schema':'asterion.control.mls-fr-local-prepared/1', 'planSha256':a.plan_sha256,
               'exclusionsSha256':a.exclusions_sha256, 'audioProfile':PROFILE, 'language':'fr',
               'vocabulary':['']+sorted(vocabulary), 'fitCount':len(prepared['fit']), 'developmentCount':len(prepared['development']),
               'fitRefsSha256':common.file_sha(a.output_dir/'fit-source-refs.json'),
               'developmentRefsSha256':common.file_sha(a.output_dir/'development-source-refs.json'),
               'nativeInputsSha256':profile['nativeInputsSha256'], 'independentSourceReviewExternallyRequired':True,
               'recognitionAcquired':False, 'humanQualification':False, 'newRetrievalBytes':0}
    common.write_new(a.output_dir/'prepared.json', summary); return summary


def main():
    p = argparse.ArgumentParser(description=__doc__)
    for name in ('plan', 'reviewed-map', 'review-receipt', 'exclusions', 'learner', 'output-dir'):
        p.add_argument('--'+name, type=Path, required=True)
    for name in ('plan-sha256', 'reviewed-map-sha256', 'exclusions-sha256'):
        p.add_argument('--'+name, required=True)
    p.add_argument('--ffmpeg', default='ffmpeg'); p.add_argument('--timeout', type=float, default=1800)
    try:
        a = p.parse_args(); a.learner = a.learner.resolve(strict=True); print(json.dumps(prepare(a)))
    except (ValueError, KeyError, TypeError, OSError, subprocess.SubprocessError) as error:
        print(json.dumps({'error':str(error),'recognitionAcquired':False}), file=sys.stderr); return 2
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
