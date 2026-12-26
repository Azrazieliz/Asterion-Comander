#!/usr/bin/env python3
"""Verify one exact original project candidate on the owner-reviewed paired worker.

The local trusted review pins the source plan, image, compiler profile and
separately authored acceptance harness. The proposed project does not choose
the command, approval, or original expected behavior. No release or install.
"""
from __future__ import annotations
import argparse
import json
from pathlib import Path
import sys

ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT))
from asterion_remote.whole_project_verification_gate import WholeProjectVerificationGate, source_path

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--review',required=True,type=Path)
    parser.add_argument('--plan',required=True,type=Path)
    parser.add_argument('--output',required=True,type=Path)
    args=parser.parse_args()
    review=json.loads(args.review.read_text(encoding='utf-8'))
    received=json.loads(args.plan.read_text(encoding='utf-8'))
    plan=received.get('nextReviewedWorkerPlan',received.get('plan',received))
    if review.get('schema')!='asterion.control.trusted-local-whole-project-verification/1':
        raise ValueError('exact local owner compiler review required')
    isolated=Path(review['isolatedRoot']).resolve(strict=True)
    for path in (args.review.resolve(),args.plan.resolve(),args.output.resolve()):
        if path.is_relative_to(isolated):
            raise ValueError('review, plan and output must remain outside disposable workspaces')
    profile=review['trustedProfile']
    files=None
    if profile.get('independentAcceptanceSourcePins') is not None:
        acceptance=Path(review['independentAcceptanceRoot']).resolve(strict=True)
        if acceptance.is_relative_to(isolated) or isolated.is_relative_to(acceptance):
            raise ValueError('independent acceptance root must be separate from disposable candidate')
        files={}
        for name in profile['independentAcceptanceSourcePins']:
            path=acceptance.joinpath(*source_path(name).parts).resolve(strict=True)
            if not path.is_relative_to(acceptance) or not path.is_file() or path.stat().st_size>2*1024*1024:
                raise ValueError('exact original independent acceptance source unavailable')
            files[name]=path.read_bytes()
    gate=WholeProjectVerificationGate(isolated,profile)
    receipt=gate.verify(plan=plan,approved_plan_sha256=review['approvedPlanSha256'],
        approved_source_manifest=review['approvedSourceManifest'],trusted_owner_approval=review['trustedOwnerApproval'],
        original_acceptance_files=files)
    args.output.parent.mkdir(parents=True,exist_ok=True)
    with args.output.open('x',encoding='utf-8') as out:
        json.dump(receipt,out,ensure_ascii=False,indent=2);out.write('\n')
    print(json.dumps({'receiptSha256':receipt['receiptSha256'],'actualCompilerExit':receipt['body']['exitCode'],
                      'actualIndependentAcceptanceExit':receipt['body']['independentAcceptanceExitCode'],
                      'pairedObservationRetained':receipt['pairedObservationRetained'],'releaseAuthorized':False}))

if __name__=='__main__':main()
