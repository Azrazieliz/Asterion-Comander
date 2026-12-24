#!/usr/bin/env python3
"""Learn independent source-pointer edits from multi-span human rewrites.
Identity means no supported original source edit, not a confirmed meaning.
No held data is opened until selection calibration is frozen."""
import argparse,collections,hashlib,json,pathlib,numpy as np
from sklearn.linear_model import SGDClassifier
from fit_context_pointer_edits import rows_of,norm,history_tokens,occurrences,sites,spans,site_features,pointer_features,sample_negatives,matrix,Packed,score_model,sha
from analyze_context_edit_structure import align
def examples(rows):
 max_site=max_span=0;out=[]
 for r in rows:
  q=norm(r['Question']);gold=norm(r['Rewrite']);h=history_tokens(r)
  es=[]
  for a,b,fragment in align(q,gold):
   pos=occurrences(h,fragment)
   if pos:es.append((a,b,fragment,pos));max_site=max(max_site,b-a);max_span=max(max_span,len(fragment))
  out.append((q,h,es,gold,r['QuAC_dialog_id']+':'+str(r['Question_no'])))
 return out,max_site,max_span
def fit(rows,dim_site,dim_span,out):
 rng=np.random.default_rng(20261224);order=rng.permutation(len(rows))
 site=SGDClassifier(loss='log_loss',alpha=.0001,fit_intercept=False,average=True,random_state=20261224)
 pointer=SGDClassifier(loss='log_loss',alpha=.0001,fit_intercept=False,average=True,random_state=20261225)
 for start in range(0,len(order),128):
  sf=[];sy=[];pf=[];py=[]
  for ix in order[start:start+128]:
   q,h,edits,gold,_=rows[ix];positive={(a,b)for a,b,_,_ in edits} or {(-1,-1)}
   for s in sorted(positive):sf.append(site_features(q,s));sy.append(1)
   for s in sample_negatives(list(sites(q,dim_site)),positive,12):sf.append(site_features(q,s));sy.append(0)
   for a,b,fragment,pos in edits:
    correct=(a,b)
    for p in pos:pf.append(pointer_features(q,correct,h,p));py.append(1)
    for p in sample_negatives(list(spans(h,dim_span)),set(pos),16):pf.append(pointer_features(q,correct,h,p));py.append(0)
  site.partial_fit(matrix(sf),np.asarray(sy),classes=np.array([0,1]),sample_weight=np.where(np.asarray(sy)==1,3.,1.))
  if py:pointer.partial_fit(matrix(pf),np.asarray(py),classes=np.array([0,1]),sample_weight=np.where(np.asarray(py)==1,4.,1.))
  if start%4096==0:print('original aligned fit questions',start,'of',len(rows),flush=True)
 np.savez_compressed(out/'fit-checkpoint.npz',site=site.coef_[0].astype('<f4'),pointer=pointer.coef_[0].astype('<f4'))
 return Packed(site.coef_[0].astype('<f4')),Packed(pointer.coef_[0].astype('<f4'))
def choose_sites(candidates,values,identity_bias):
 # Graph optimization: compatible edit intervals occupy token/boundary slots.
 # Insertion occupies its own boundary and can coexist with distant changes.
 # Dynamic programming finds exact maximum additive positive margin.
 rows=[]
 for (a,b),score in zip(candidates[1:],values[1:]):
  gain=float(score)-float(values[0])-identity_bias
  if gain>0:rows.append((2*a,2*b if b>a else 2*a,(a,b),gain))
 rows.sort(key=lambda r:(r[1],r[0],r[2]));best=[(0.,())]
 import bisect
 ends=[r[1] for r in rows]
 for index,(a,b,s,gain) in enumerate(rows):
  prev=bisect.bisect_left(ends,a,0,index);candidate=(best[prev][0]+gain,best[prev][1]+(s,))
  best.append(candidate if candidate[0]>best[-1][0] else best[-1])
 return best[-1][1]
def evaluate(cases,site,pointer,ms,mp,biases):
 totals={b:collections.Counter()for b in biases}
 for i,(q,h,edits,gold,uid) in enumerate(cases):
  ss=list(sites(q,ms));v=score_model(site,[site_features(q,s)for s in ss])
  choices={b:choose_sites(ss,v,b)for b in biases};all_sites=sorted({s for seq in choices.values()for s in seq});sub={}
  if all_sites:
   ps=list(spans(h,mp))
   for s in all_sites:
    vv=score_model(pointer,[pointer_features(q,s,h,p)for p in ps]);turn,a,z=ps[int(np.argmax(vv))]
    sub[s]=()if turn<0 else tuple(t for t,_ in h[turn][a:z])
  for b,selected in choices.items():
   pred=list(q)
   for a,z in sorted(selected,reverse=True):pred[a:z]=sub[(a,z)]
   pred=tuple(pred);c=totals[b];c['questions']+=1;c['exact']+=pred==gold;c['identityExact']+=q==gold;c['editCount']+=len(selected);c['multiEditProposals']+=len(selected)>1
   pp=set(pred)-set(q);gg=set(gold)-set(q);c['tp']+=len(pp&gg);c['fp']+=len(pp-gg);c['fn']+=len(gg-pp)
  if i%100==0:print('original selection multi-edit cases',i,flush=True)
 reports={}
 for b,c in totals.items():
  precision=c['tp']/max(1,c['tp']+c['fp']);recall=c['tp']/max(1,c['tp']+c['fn'])
  reports[b]={**dict(c),'exactRate':c['exact']/c['questions'],'identityExactRate':c['identityExact']/c['questions'],'addedTermF1':2*precision*recall/max(1e-12,precision+recall)}
 return reports
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 tr=(a.source/'train.json').read_bytes();dv=(a.source/'dev.json').read_bytes();fit_rows=rows_of(tr);dev_rows=rows_of(dv);assert {r['QuAC_dialog_id']for r in fit_rows}.isdisjoint(r['QuAC_dialog_id']for r in dev_rows)
 fit_data,ms,mp=examples(fit_rows);print('full original fit',len(fit_data),'source-copy labels',sum(len(r[2])for r in fit_data),'observed extents',ms,mp,flush=True)
 site,pointer=fit(fit_data,ms,mp,a.out)
 selected=sorted(dev_rows,key=lambda row:sha((row['QuAC_dialog_id']+str(row['Question_no'])).encode()))[:512]
 cases,_,_=examples(selected);report=evaluate(cases,site,pointer,ms,mp,[-1.,0.,1.,2.,3.,4.]);chosen=max(report,key=lambda b:report[b]['exactRate']);print('frozen dev selection',chosen,report,flush=True)
 weights=np.concatenate([site.w,pointer.w]).astype('<f4');(a.out/'weights.f32').write_bytes(weights.tobytes())
 frozen={'schema':'asterion.control.owned-multi-source-edit/1','originalSourceSha256':sha(tr),'devSha256':sha(dv),'sourceFitQuestions':len(fit_data),'copyEditLabels':sum(len(r[2])for r in fit_data),'maxObservedRemovedSpan':ms,'maxObservedCopySpan':mp,'identityBias':chosen,'selectionCalibration':report,'weightsSha256':sha(weights.tobytes()),'externalModel':False,'heldOpened':False}
 (a.out/'selection-frozen.json').write_text(json.dumps(frozen,indent=2,sort_keys=True));print('original multi-edit selection frozen; held evaluation not yet started',flush=True)
if __name__=='__main__':main()
