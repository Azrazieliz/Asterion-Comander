#!/usr/bin/env python3
"""Deterministic development-only rejection calibration, never acceptance.

Input metrics must be collected by an authorized, PCM-only development runner.
This selector neither opens evaluator references nor asserts source authority.
The output is an unsigned candidate gate, bound to exact receipt/policy bytes.
"""
from __future__ import annotations

import argparse
import hashlib
import itertools
import json
import math
from pathlib import Path

SCHEMA = 'asterion.control.temporal-calibration-evidence/1'
POLICY = 'asterion.control.temporal-calibration-policy/1'
GATE = 'asterion.control.temporal-confidence-gate/1'
FEATURES = ('sequenceMargin', 'activeFrameFraction', 'greedyNonblankFraction',
            'meanBestSequenceLogMass', 'meanPosteriorEntropy')
LOWER = (0.0, 0.0, 0.0, -1000000.0, 0.0)
UPPER = (1000.0, 1.0, 1.0, 0.0, 5.0)
NEGATIVE = {'silence', 'noise', 'non_speech', 'multiple_speakers', 'ambiguity',
            'unsupported_speech', 'truncated', 'discontinuity'}
MAX_CASES = 2048
MAX_BYTES = 16 * 1024 * 1024


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def pin(value):
    return isinstance(value, str) and len(value) == 64 and all(c in '0123456789abcdef' for c in value)


def integer(value, low, high):
    return type(value) is int and low <= value <= high


def number(value, low, high):
    return type(value) in (int, float) and math.isfinite(value) and low <= value <= high


def exact_keys(value, keys):
    require(isinstance(value, dict) and set(value) == set(keys), 'unexpected calibration schema fields')


def no_duplicates(pairs):
    out = {}
    for key, value in pairs:
        require(key not in out, 'duplicate calibration JSON field')
        out[key] = value
    return out


def read_pinned(path, digest):
    require(pin(digest) and path.is_file() and path.stat().st_size <= MAX_BYTES, 'invalid calibration input pin or extent')
    raw = path.read_bytes()
    require(len(raw) <= MAX_BYTES and sha(raw) == digest, 'calibration input bytes changed')
    return json.loads(raw, object_pairs_hook=no_duplicates, parse_constant=lambda v: (_ for _ in ()).throw(ValueError(v)))


def counts(value):
    exact_keys(value, ('substitutions', 'deletions', 'insertions', 'referenceUnits', 'hypothesisUnits'))
    require(all(integer(x, 0, 100000) for x in value.values()), 'invalid exact edit count')
    s, d, i, r, h = (value[x] for x in ('substitutions', 'deletions', 'insertions', 'referenceUnits', 'hypothesisUnits'))
    require(s + d <= r and s + i <= h and r - d + i == h, 'inconsistent edit counts')
    return s + d + i, r


def validate(receipt, policy):
    exact_keys(receipt, ('schema', 'purpose', 'language', 'audioProfile', 'artifactSha256', 'manifestSha256',
                         'fitDevelopmentIdentitySha256', 'exclusionsSha256', 'nativeInputsSha256', 'cases', 'recognitionAcquired'))
    require(receipt['schema'] == SCHEMA and receipt['purpose'] == 'development_calibration'
            and receipt['recognitionAcquired'] is False and receipt['language'] in ('en', 'fr'), 'development-only evidence required')
    for key in ('artifactSha256', 'manifestSha256', 'fitDevelopmentIdentitySha256', 'exclusionsSha256', 'nativeInputsSha256'):
        require(pin(receipt[key]), 'invalid calibration identity pin: ' + key)
    exact_keys(policy, ('schema', 'language', 'audioProfile', 'minimumPositiveCases', 'minimumNegativeCases',
                       'minimumPositiveSpeakers', 'minimumPositiveWorks', 'minimumCoverage', 'maximumWer', 'maximumCer',
                       'maximumNegativeFalseAcceptance', 'requiredNegativeCategories', 'requireHumanUnsupportedSpeech'))
    require(policy['schema'] == POLICY and policy['language'] == receipt['language']
            and policy['audioProfile'] == receipt['audioProfile'], 'calibration policy scope mismatch')
    for key in ('minimumPositiveCases', 'minimumNegativeCases', 'minimumPositiveSpeakers', 'minimumPositiveWorks'):
        require(integer(policy[key], 1, MAX_CASES), 'invalid minimum sample count')
    for key in ('minimumCoverage', 'maximumWer', 'maximumCer', 'maximumNegativeFalseAcceptance'):
        require(number(policy[key], 0.0, 1.0), 'invalid quantitative gate')
    require(policy['minimumCoverage'] > 0 and policy['maximumWer'] < 1 and policy['maximumCer'] < 1,
            'all-abstention or no-competence targets cannot calibrate a gate')
    required = policy['requiredNegativeCategories']
    require(isinstance(required, list) and bool(required) and all(c in NEGATIVE for c in required)
            and len(set(required)) == len(required) and type(policy['requireHumanUnsupportedSpeech']) is bool,
            'explicit distinct negative categories required')
    require(isinstance(receipt['cases'], list) and 0 < len(receipt['cases']) <= MAX_CASES, 'bounded nonempty cases required')
    ids, originals, pcm = set(), set(), set()
    positive, negative = [], []
    for case in receipt['cases']:
        exact_keys(case, ('id', 'category', 'evidenceKind', 'speakerId', 'sourceGroup', 'sourceSha256', 'pcmSha256',
                          'candidateEligible', 'decisionFeatures', 'word', 'character'))
        require(isinstance(case['id'], str) and bool(case['id']) and case['id'] not in ids, 'duplicate or invalid case ID')
        require(pin(case['sourceSha256']) and case['sourceSha256'] not in originals and pin(case['pcmSha256'])
                and case['pcmSha256'] not in pcm, 'duplicate or invalid original/PCM identity')
        ids.add(case['id']); originals.add(case['sourceSha256']); pcm.add(case['pcmSha256'])
        require(type(case['candidateEligible']) is bool and case['evidenceKind'] in ('human', 'synthetic_engineering', 'inert_recording')
                and isinstance(case['speakerId'], str) and case['speakerId'] and isinstance(case['sourceGroup'], str)
                and case['sourceGroup'], 'invalid evidence classification')
        w, wr = counts(case['word']); c, cr = counts(case['character'])
        if case['candidateEligible']:
            exact_keys(case['decisionFeatures'], FEATURES)
            require(all(number(case['decisionFeatures'][k], lo, hi) for k, lo, hi in zip(FEATURES, LOWER, UPPER)),
                    'invalid native decision features')
            f = tuple(float(case['decisionFeatures'][k]) for k in FEATURES)
        else:
            require(case['decisionFeatures'] is None, 'hard refusals must not masquerade as eligible scores')
            f = None
        item = (f, w, wr, c, cr, case)
        if case['category'] == 'speech':
            require(case['evidenceKind'] == 'human' and wr > 0 and cr > 0, 'positive calibration needs literal human speech')
            positive.append(item)
        else:
            require(case['category'] in NEGATIVE, 'unknown negative category')
            negative.append(item)
    require(len(positive) >= policy['minimumPositiveCases'] and len(negative) >= policy['minimumNegativeCases']
            and len({x[5]['speakerId'] for x in positive}) >= policy['minimumPositiveSpeakers']
            and len({x[5]['sourceGroup'] for x in positive}) >= policy['minimumPositiveWorks']
            and set(required) <= {x[5]['category'] for x in negative}, 'insufficient independent development calibration coverage')
    if policy['requireHumanUnsupportedSpeech']:
        require(any(x[5]['category'] == 'unsupported_speech' and x[5]['evidenceKind'] == 'human' for x in negative),
                'genuine unsupported human speech is required')
    return positive, negative


def threshold_options(rows, index):
    vals = sorted({r[0][index] for r in rows if r[0] is not None})
    # Include neutral bounds plus deterministic empirical quantiles; use
    # nextafter for boundaries where equality would otherwise admit a tie.
    if index == 4:
        opts = {UPPER[index], LOWER[index]}
    else:
        opts = {LOWER[index], UPPER[index]}
    if vals:
        for q in (0, 1, 2, 3, 4):
            v = vals[(len(vals)-1)*q//4]
            opts.add(v)
            other = math.nextafter(v, -math.inf if index == 4 else math.inf)
            if LOWER[index] <= other <= UPPER[index]:
                opts.add(other)
    return sorted(opts)


def select(receipt, policy, evidence_sha256, policy_sha256):
    require(pin(evidence_sha256) and pin(policy_sha256), 'exact receipt and policy pins required')
    positive, negative = validate(receipt, policy)
    rows = positive + negative
    pcount = len(positive)
    ncount = len(negative)
    wr = sum(r[2] for r in positive); cr = sum(r[4] for r in positive)
    # Python integer bitsets bound the search without storing a Cartesian
    # product of per-case predictions. Every admitted hypothesis is acoustic.
    eligible = sum(1 << i for i, r in enumerate(rows) if r[0] is not None)
    pmask = (1 << pcount) - 1
    nmask = ((1 << ncount) - 1) << pcount
    opts = []
    for i in range(len(FEATURES)):
        choices = []
        seen_masks = set()
        for threshold in threshold_options(rows, i):
            mask = sum(1 << j for j, r in enumerate(rows) if r[0] is not None and
                       (r[0][i] <= threshold if i == 4 else r[0][i] >= threshold))
            if mask not in seen_masks:
                choices.append((threshold, mask)); seen_masks.add(mask)
        opts.append(choices)
    # Cache counts by actual positive acceptance mask. Refusals count as all
    # reference units deleted; no negative reference is treated as zero WER.
    cache = {}
    best = None; evaluated = 0
    for combo in itertools.product(*opts):
        mask = eligible
        for _, m in combo:
            mask &= m
        pa = mask & pmask; na = mask & nmask
        coverage = pa.bit_count() / pcount
        false_acceptance = na.bit_count() / ncount
        evaluated += 1
        if coverage < policy['minimumCoverage'] or false_acceptance > policy['maximumNegativeFalseAcceptance']:
            continue
        if pa not in cache:
            we, ce = wr, cr
            todo = pa
            while todo:
                bit = todo & -todo; i = bit.bit_length() - 1; todo ^= bit
                _, w, r, c, rr, _ = positive[i]
                we += w-r; ce += c-rr
            cache[pa] = (we, ce)
        we, ce = cache[pa]
        wer, cer = we/wr, ce/cr
        if wer > policy['maximumWer'] or cer > policy['maximumCer']:
            continue
        thresholds = tuple(x[0] for x in combo)
        rank = (wer, cer, false_acceptance, -coverage, thresholds)
        if best is None or rank < best[0]:
            best = (rank, thresholds, mask, we, ce)
    require(best is not None, 'no calibration gate satisfies prespecified development targets; retain unaccepted model')
    rank, thresholds, mask, we, ce = best
    gate = {'schema': GATE, 'baseArtifactSha256': receipt['artifactSha256'],
            'developmentEvidenceSha256': evidence_sha256, 'developmentManifestSha256': receipt['manifestSha256'],
            'calibrationPolicySha256': policy_sha256,
            'minimumSequenceMargin': thresholds[0], 'minimumActiveFraction': thresholds[1],
            'minimumGreedyNonblankFraction': thresholds[2], 'minimumMeanBestSequenceLogMass': thresholds[3],
            'maximumMeanPosteriorEntropy': thresholds[4]}
    return {'gate': gate, 'positiveCases': pcount, 'negativeCases': ncount, 'wordErrors': we, 'wordReferenceUnits': wr,
            'characterErrors': ce, 'characterReferenceUnits': cr, 'wer': rank[0], 'cer': rank[1],
            'negativeFalseAcceptance': rank[2], 'coverage': -rank[3], 'thresholdCombinations': evaluated,
            'acceptedCaseIds': [r[5]['id'] for i, r in enumerate(rows) if mask & (1 << i)],
            'classification': 'development-selected rejection policy; not probability calibration or independent qualification',
            'recognitionAcquired': False}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--evidence', required=True, type=Path)
    p.add_argument('--evidence-sha256', required=True)
    p.add_argument('--policy', required=True, type=Path)
    p.add_argument('--policy-sha256', required=True)
    p.add_argument('--output-dir', required=True, type=Path)
    a = p.parse_args()
    try:
        root = Path(__file__).resolve().parents[1]
        out = a.output_dir.resolve()
        require(out != root and root not in out.parents, 'development calibration stays outside checkout')
        result = select(read_pinned(a.evidence, a.evidence_sha256), read_pinned(a.policy, a.policy_sha256),
                        a.evidence_sha256, a.policy_sha256)
        out.mkdir(parents=True, exist_ok=False)
        for name, value in (('gate.json', result['gate']), ('selection.json', result)):
            with (out / name).open('x', encoding='utf-8') as f:
                json.dump(value, f, ensure_ascii=False, sort_keys=True, indent=2, allow_nan=False); f.write('\n')
        print(json.dumps(result, ensure_ascii=False, allow_nan=False))
    except (ValueError, KeyError, TypeError, OSError) as exc:
        p.exit(2, 'calibration refused: ' + str(exc) + '\n')


if __name__ == '__main__':
    main()
