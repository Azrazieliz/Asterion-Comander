#!/usr/bin/env python3
"""Independent original-source baseline for exact aligned structural roles.

Predicts from observed lexical form and its previous observed surface token,
never from candidate weights or the supervised target during inference. Fit
and held source groups/text are disjoint; unavailable roles stay unavailable.
"""
import argparse, collections, json, math
from pathlib import Path
from compare_control_native_empirical_reference import checkpoint, load_rows, Tokenizer, Counts

def aligned(row,tok,labels):
    raw=row['text'].encode();offset=0;next_role=0;roles=row['structural_roles']
    for id in tok.encode(row['text']):
        offset+=len(tok.pieces[id])
        while next_role<len(roles) and roles[next_role]['byte_end']<offset:
            tail=raw[roles[next_role]['byte_end']:offset]
            try: whitespace=all(c.isspace() for c in tail.decode())
            except UnicodeDecodeError: whitespace=False
            if whitespace: break
            next_role+=1
        if next_role<len(roles) and roles[next_role]['byte_end']<=offset:
            role=roles[next_role]
            # Only actual preceding words; never the previous role label.
            previous=roles[next_role-1]['original_text'].casefold() if next_role else ''
            if role['role'] in labels:
                yield (row['language'],role['original_text'].casefold(),previous,role['role'])
            next_role+=1
    assert offset==len(raw)

def main():
    p=argparse.ArgumentParser()
    p.add_argument('--checkpoint',type=Path,required=True);p.add_argument('--checkpoint-sha256',required=True)
    for name in ('fit','evaluation'):
        p.add_argument('--'+name,type=Path,required=True);p.add_argument('--'+name+'-sha256',required=True)
    p.add_argument('--output',type=Path,required=True);a=p.parse_args()
    fit=load_rows(a.fit,a.fit_sha256);evaluation=load_rows(a.evaluation,a.evaluation_sha256)
    if {r['source'] for r in fit}&{r['source'] for r in evaluation} or {r['text'] for r in fit}&{r['text'] for r in evaluation}: raise ValueError('original fit and evaluation overlap')
    meta=checkpoint(a.checkpoint,a.checkpoint_sha256);tok=Tokenizer(meta)
    labels=sorted({x['role'] for row in fit for x in row['structural_roles']})
    label_set=set(labels); global_count=Counts();lang={};word={};context={}
    for row in fit:
        for l,w,prev,target in aligned(row,tok,label_set):
            global_count.add(target);lang.setdefault(l,Counts()).add(target)
            word.setdefault((l,w),Counts()).add(target);context.setdefault((l,w,prev),Counts()).add(target)
    assert global_count.total
    best=lambda c:min(c.next,key=lambda k:(-c.next[k],k))
    global_top=best(global_count)
    metrics=collections.defaultdict(lambda:[0,0,0.0])
    for row in evaluation:
        for l,w,prev,target in aligned(row,tok,label_set):
            distribution=[global_count,lang.get(l),word.get((l,w)),context.get((l,w,prev))]
            def probability(t):
                p=1/len(labels)
                for c in distribution:
                    if c is not None:p=c.interpolate(t,p)
                return p
            alternatives={global_top}
            for c in distribution[1:]:
                if c: alternatives.update(c.next)
            pred=min(alternatives,key=lambda t:(-probability(t),t))
            loss=-math.log(max(probability(target),1e-20))
            for key in ('all',l):
                m=metrics[key];m[0]+=1;m[1]+=pred==target;m[2]+=loss
    result={'schema':'asterion.control.independent-original-structural-reference/1','originalFittingSha256':a.fit_sha256,'originalEvaluationSha256':a.evaluation_sha256,'exactFrozenVocabularyCheckpointSha256':a.checkpoint_sha256,'originalRoles':len(labels),'actualAlignedFitTargets':global_count.total,'originalSourceAndTextDisjoint':True,'candidateWeightsUsedForPrediction':False,'candidateActivated':False,'scores':[{'language':l,'alignedTargets':n,'accuracy':k/n,'meanCrossEntropy':loss/n} for l,(n,k,loss) in metrics.items()]}
    with a.output.open('x') as f:json.dump(result,f,indent=2);f.write('\n')
    print(json.dumps(result))
if __name__=='__main__':main()
