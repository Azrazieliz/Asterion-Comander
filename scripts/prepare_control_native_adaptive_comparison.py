#!/usr/bin/env python3
"""Freeze a predecessor-preserving numerical evolution study before fitting.
Uses the exact prior fitting source, a newly admitted source-disjoint comparison
partition, and the original unopened final holdout. No held outcomes are used
for candidate construction or optimizer changes.
"""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
from prepare_control_native_multilingual_study import extract, sha


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('--predecessor-study',type=Path,required=True)
    p.add_argument('--new-source-manifest',type=Path,required=True)
    p.add_argument('--previous-source-documents',type=Path,nargs='*',default=[])
    p.add_argument('--output',type=Path,required=True)
    args=p.parse_args();prior=args.predecessor_study
    original_manifest=json.loads((prior/'manifest.json').read_text());protected_text=set();protected_groups=set()
    for name in ('fit','selection','holdout'):
        raw=(prior/(name+'.json')).read_bytes()
        if sha(raw)!=original_manifest['partitions'][name]['sha256']:raise ValueError('Original predecessor partition changed')
        rows=json.loads(raw);protected_text|={x for r in rows for x in (r['text'],r['prefix']) if x};protected_groups|={r['source'] for r in rows}
    # Original document names are separately excluded across previous files;
    # a different file URL does not manufacture an independent document.
    old_docs=set()
    for path in args.previous_source_documents:
        for line in path.read_text().splitlines():
            if line.startswith('# newdoc id = '):old_docs.add(line.removeprefix('# newdoc id = '))
            if line.startswith('# text = '):protected_text.add(line.removeprefix('# text = '))
    source_manifest=json.loads(args.new_source_manifest.read_text());selected=[];exclusions=0;original_sources=[]
    for source in source_manifest['sources']:
        if source['partition']!='selection':raise ValueError('New original files are independent comparison sources only')
        path=args.new_source_manifest.parent/source['localFile'];count=0
        for _,r in extract(path,source):
            doc=r['source'].split('#document=',1)[-1] if '#document=' in r['source'] else None
            overlap=({r['text'],r['prefix']}-{''})&protected_text
            if r['source'] in protected_groups or (source['language']=='en' and doc in old_docs) or overlap:
                exclusions+=1;continue
            selected.append(r);count+=1
        original_sources.append({**{k:v for k,v in source.items() if k!='localFile'},'originalSourceBytes':path.stat().st_size,'eligibleOriginalComparisonRows':count})
    if len({r['source'] for r in selected})<20 or {r['language'] for r in selected}!={'en','fr'}:raise ValueError('Fresh multilingual original comparison inadequate')
    selected.sort(key=lambda r:(sha((r['source']+'\0'+r['record']).encode()),r['record']));out=args.output;out.mkdir(parents=True,exist_ok=False)
    for name in ('fit','holdout'):shutil.copyfile(prior/(name+'.json'),out/(name+'.json'))
    raw=json.dumps(selected,ensure_ascii=False,separators=(',',':')).encode();(out/'selection.json').write_bytes(raw)
    predecessor=json.loads((prior/'candidate/candidate.latest.json').read_text());assert predecessor['fitComplete']==True and predecessor['candidateActivated']==False
    manifest={'schema':'asterion.control.frozen-adaptive-evolution-study/1','originalPredecessorNativeSha256':predecessor['checkpointSha256'],'actualNewOriginalComparisonSources':original_sources,'exactOriginalFitSha256':original_manifest['partitions']['fit']['sha256'],'exactPreservedFinalHoldoutSha256':original_manifest['partitions']['holdout']['sha256'],'newIndependentSelectionSha256':sha(raw),'newOriginalSelectionRows':len(selected),'newOriginalSelectionGroups':len({r['source'] for r in selected}),'excludedCrossPartitionSourceOrTextRows':exclusions,'newSelectionLanguages':{l:sum(r['language']==l for r in selected) for l in ('en','fr')},'sameFittingRowsPreservedForOptimizerStudy':True,'predecessorSelectionScoresNotUsedAsFreshAssessment':True,'originalFinalHoldoutNotOpenedForNumericalAssessment':True,'candidateActivated':False}
    (out/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n');print(json.dumps(manifest,indent=2))

if __name__=='__main__':main()
