#!/usr/bin/env python3
"""Engineering schema fixtures only; no human recordings or qualification."""
import copy
import hashlib
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / 'scripts'))
import control_temporal_confidence as c


def h(s):
    return hashlib.sha256(s.encode()).hexdigest()


def case(id_, category, kind, features, correct=True):
    n = 2 if category == 'speech' else 0
    edits = dict(substitutions=0, deletions=0, insertions=0, referenceUnits=n, hypothesisUnits=n)
    if n and not correct:
        edits.update(deletions=n, hypothesisUnits=0)
    return dict(id=id_, category=category, evidenceKind=kind, speakerId=id_, sourceGroup=id_,
                sourceSha256=h('s'+id_), pcmSha256=h('p'+id_), candidateEligible=features is not None,
                decisionFeatures=None if features is None else dict(zip(c.FEATURES, features)),
                word=edits, character=dict(edits))


def fixtures():
    profile = 'pcm-s16le-mono-16000/1'
    r = dict(schema=c.SCHEMA, purpose='development_calibration', language='en', audioProfile=profile,
             artifactSha256=h('artifact'), manifestSha256=h('manifest'), fitDevelopmentIdentitySha256=h('identities'),
             exclusionsSha256=h('exclusions'), nativeInputsSha256=h('source'), recognitionAcquired=False,
             cases=[case('1', 'speech', 'human', (5,.9,.5,-.4,.3)),
                    case('2', 'speech', 'human', (4,.8,.4,-.5,.4)),
                    case('3', 'speech', 'human', None, False),
                    case('4', 'noise', 'synthetic_engineering', (.05,.4,.5,-1.2,2.1)),
                    case('5', 'unsupported_speech', 'human', (.1,.8,.7,-1.2,1.9)),
                    case('6', 'silence', 'synthetic_engineering', None)])
    p = dict(schema=c.POLICY, language='en', audioProfile=profile, minimumPositiveCases=3, minimumNegativeCases=3,
             minimumPositiveSpeakers=3, minimumPositiveWorks=3, minimumCoverage=2/3, maximumWer=.34, maximumCer=.34,
             maximumNegativeFalseAcceptance=0, requiredNegativeCategories=['silence','noise','unsupported_speech'],
             requireHumanUnsupportedSpeech=True)
    return r, p


class CalibrationTests(unittest.TestCase):
    def setUp(self):
        self.r, self.p = fixtures()

    def select(self):
        return c.select(self.r, self.p, h('receipt'), h('policy'))

    def test_exact_refusal_denominators_and_determinism(self):
        result = self.select()
        self.assertEqual(result, self.select())
        self.assertEqual(result['acceptedCaseIds'], ['1','2'])
        self.assertEqual((result['wordErrors'], result['wordReferenceUnits']), (2,6))
        self.assertEqual(result['wer'], 1/3)
        self.assertEqual(result['negativeFalseAcceptance'], 0)
        self.assertFalse(result['recognitionAcquired'])

    def test_duplicate_original_refused(self):
        self.r['cases'][1]['sourceSha256'] = self.r['cases'][0]['sourceSha256']
        with self.assertRaisesRegex(ValueError, 'duplicate'):
            self.select()

    def test_genuine_human_unsupported_required(self):
        self.r['cases'][4]['evidenceKind'] = 'synthetic_engineering'
        with self.assertRaisesRegex(ValueError, 'genuine unsupported human speech'):
            self.select()

    def test_impossible_quality_refused(self):
        self.p['maximumWer'] = .1
        with self.assertRaisesRegex(ValueError, 'no calibration gate'):
            self.select()

    def test_invalid_counts_refused(self):
        self.r['cases'][0]['word']['hypothesisUnits'] = 4
        with self.assertRaisesRegex(ValueError, 'inconsistent edit counts'):
            self.select()

    def test_all_abstention_policy_refused(self):
        self.p['minimumCoverage'] = 0
        with self.assertRaisesRegex(ValueError, 'all-abstention'):
            self.select()

    def test_nonfinite_scores_refused(self):
        self.r['cases'][0]['decisionFeatures']['sequenceMargin'] = float('nan')
        with self.assertRaisesRegex(ValueError, 'invalid native decision features'):
            self.select()


if __name__ == '__main__':
    unittest.main()
