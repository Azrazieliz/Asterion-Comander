#!/usr/bin/env python3
"""Run an owner-reviewed exact Control self-upgrade verification on its paired worker.

The local owner review JSON pins the original built-source identity, exact
reviewed transaction transport digest, immutable Git baseline, and independent
container profiles. It is not created by the candidate. This tool performs no
installation, publication, or production source modification.
"""
from __future__ import annotations
import argparse
import json
from pathlib import Path
import sys

ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT))
from asterion_remote.isolated_test_runner import IsolatedGradleBuilds, IsolatedRustBuilds
from asterion_remote.native_self_upgrade_gate import NativeSelfUpgradeGate
from asterion_remote.native_intelligence_behavior_gate import NativeIntelligenceBehaviorGate


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--review',required=True,type=Path,help='Exact local owner-reviewed evaluator configuration, outside the source checkout')
    p.add_argument('--transaction',required=True,type=Path,help='Exported Control self-source evolution transaction or result JSON')
    p.add_argument('--output',required=True,type=Path,help='Receipt file outside source and isolated working trees')
    args=p.parse_args()
    review=json.loads(args.review.read_text(encoding='utf-8'));received=json.loads(args.transaction.read_text(encoding='utf-8'))
    transaction=received.get('selfSourceEvolutionTransaction',received)
    if review.get('schema')!='asterion.control.trusted-local-self-upgrade-review/1':raise ValueError('exact local owner self-upgrade review required')
    canonical=Path(review['canonicalRoot']).resolve(strict=True);isolated=Path(review['isolatedRoot']).resolve(strict=True)
    for path in (args.review.resolve(),args.output.resolve()):
        if any(path==r or r in path.parents for r in (canonical,isolated)):
            raise ValueError('trusted review and received outcome must remain outside source and disposable worktrees')
    pairs=[]
    for profile in review.get('independentVerificationProfiles',[]):
        kind=profile['kind'];cls={'rust':IsolatedRustBuilds,'android':IsolatedGradleBuilds}.get(kind)
        if cls is None:raise ValueError('unknown independently configured verification profile')
        name=profile['taskId'];resources=profile.get('resources',{})
        # One original independently authored profile is enough. Derive
        # both candidate and predecessor pins from the exact reviewed
        # transaction rather than asking the owner to describe both manually.
        baseline=dict(profile['originalIndependentProfile']);baseline['candidate_sha256']={}
        successor=dict(baseline);candidate_pins={}
        for row in transaction['body']['exactChangedFileTransaction']:
            path=row['path'];suffix=Path(path).suffix
            if kind=='rust' and path.startswith('native/') and suffix=='.rs' or kind=='android' and path.startswith('android/') and suffix in {'.java','.kt','.xml'}:
                candidate_pins[path]=row['afterSha256']
        successor['candidate_sha256']=candidate_pins
        if set(resources)-{'timeout_s','memory_mb','work_mb','cpus'}:raise ValueError('unknown trusted gate resource field')
        pairs.append((cls(profile['imageDigest'],{name:baseline},**resources),cls(profile['imageDigest'],{name:successor},**resources),name))
    behavior=NativeIntelligenceBehaviorGate(**review["independentBehaviorSuite"]) if "independentBehaviorSuite" in review else None
    gate=NativeSelfUpgradeGate(canonical,isolated,pairs,behavior_gate=behavior)
    receipt=gate.verify(transaction=transaction,approved_transport_sha256=review['approvedTransportSha256'],baseline_commit=review['baselineCommit'],trusted_built_source_identity=review['actualBuiltSourceIdentity'])
    args.output.parent.mkdir(parents=True,exist_ok=True)
    # Exclusive publication of the receipt; no accidental replace of earlier independent evidence.
    with args.output.open('x',encoding='utf-8') as out:json.dump(receipt,out,ensure_ascii=False,indent=2);out.write('\n')
    print(json.dumps({'receiptSha256':receipt['receiptSha256'],'configuredCandidateGatesPassed':receipt['body']['allCandidateConfiguredGatesPassed'],'retainedWorkerObservation':receipt.get('retainedWorkerObservation',False),'productionKernelActivated':False}))

if __name__=='__main__':main()
