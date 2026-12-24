#!/usr/bin/env python3
"""Evaluate exact saved original source copy-edit coefficients with cached
candidate inference per original row. Avoid recomputing the same candidate
lattice for each dev identity-bias choice. Fit parameters remain frozen."""
import argparse,pathlib,json,numpy as np
from fit_context_pointer_edits import rows_of,norm,history_tokens,exact_edit,occurrences,sites,spans,site_features,pointer_features,score_model,Packed,sha
def predictions(rows,site,pointer,max_removed,max_insert):
 out=[]
 for at,row in enumerate(rows):
  q=norm(row['Question']);gold=norm(row['Rewrite']);history=history_tokens(row);edit=exact_edit(q,gold)
  copyable=edit[0]>=0 and bool(occurrences(history,edit[2]))
  candidates=list(sites(q,max_removed));scores=score_model(site,[site_features(q,s)for s in candidates])
  best=1+int(np.argmax(scores[1:])) if len(scores)>1 else 0
  if best:
   choice=candidates[best];alts=list(spans(history,max_insert));values=score_model(pointer,[pointer_features(q,choice,history,s)for s in alts])
   i,a,b=alts[int(np.argmax(values))];replacement=()if i<0 else tuple(t for t,_ in history[i][a:b])
   pred=q[:choice[0]]+replacement+q[choice[1]:]
  else:pred=q
  out.append((q,gold,pred,float(scores[0]),float(scores[best]),copyable,row['QuAC_dialog_id']+':'+str(row['Question_no'])))
  if at%250==0:print('prepared original candidate lattice',at,flush=True)
 return out
def metric(rows,bias):
 exact=identity=eligible=eligible_exact=edits=tp=fp=fn=0;outputs=[]
 for q,gold,pred,si,se,cop,uid in rows:
  if si+bias>=se:chosen=q
  else:chosen=pred;edits+=1
  match=chosen==gold;exact+=match;identity+=q==gold;eligible+=cop;eligible_exact+=bool(cop and match)
  a=set(chosen)-set(q);b=set(gold)-set(q);tp+=len(a&b);fp+=len(a-b);fn+=len(b-a)
  outputs.append({'id':uid,'predicted':list(chosen),'gold':list(gold)})
 pr=tp/max(1,tp+fp);re=tp/max(1,tp+fn)
 return {'questions':len(rows),'normalizedExactRewrite':exact,'normalizedExactRate':exact/len(rows),'identityBaselineExact':identity,'identityBaselineRate':identity/len(rows),'sourceCopyableSingleEdits':eligible,'exactAmongSourceCopyableEdits':eligible_exact,'predictedEdits':edits,'addedTermPrecision':pr,'addedTermRecall':re,'addedTermF1':2*pr*re/max(1e-12,pr+re)},outputs
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('checkpoint',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 tr=(a.source/'train.json').read_bytes();dv=(a.source/'dev.json').read_bytes();fit=rows_of(tr);dev=rows_of(dv);assert {r['QuAC_dialog_id']for r in fit}.isdisjoint(r['QuAC_dialog_id']for r in dev)
 max_removed=max_insert=eligible=0
 for row in fit:
  q=norm(row['Question']);gold=norm(row['Rewrite']);edit=exact_edit(q,gold)
  if edit[0]<0:eligible+=1;continue
  if occurrences(history_tokens(row),edit[2]):eligible+=1;max_removed=max(max_removed,edit[1]-edit[0]);max_insert=max(max_insert,len(edit[2]))
 packed=np.load(a.checkpoint,allow_pickle=False);site=Packed(packed['site']);pointer=Packed(packed['pointer'])
 selected=sorted(dev,key=lambda row:sha((row['QuAC_dialog_id']+str(row['Question_no'])).encode()))[:512]
 candidates=predictions(selected,site,pointer,max_removed,max_insert)
 choices=[(metric(candidates,bias)[0]['normalizedExactRate'],bias,metric(candidates,bias)[0])for bias in [-1.,0.,1.,2.,3.]]
 _,bias,selection=max(choices,key=lambda x:x[0]);print('dev calibration',choices,flush=True)
 weights=np.concatenate([site.w,pointer.w]).astype('<f4');(a.out/'weights.f32').write_bytes(weights.tobytes())
 frozen={'schema':'asterion.control.owned-context-copy-edit/1','originalSource':'https://doi.org/10.13016/zcop-ns5d','trainSha256':sha(tr),'devSha256':sha(dv),'sourceFitQuestions':len(fit),'eligibleFitQuestions':eligible,'maxObservedRemovedSpan':max_removed,'maxObservedCopySpan':max_insert,'selectionCalibrationQuestions':len(selected),'identityBias':bias,'selection':selection,'weightsSha256':sha(weights.tobytes()),'exactSavedFitCoefficientsReused':True,'checkpointSha256':sha(a.checkpoint.read_bytes()),'externalModel':False,'ordinaryDialogueNoArticleTitle':True,'singleContiguousSourceCopyEditProfile':True,'heldPreviouslyAssessedForDifferentTermRecoveryObjective':True}
 (a.out/'selection-frozen.json').write_text(json.dumps(frozen,sort_keys=True,indent=2));print('exact saved edit profile selection frozen',flush=True)
 te=(a.source/'test.json').read_bytes();test=rows_of(te);assert {r['QuAC_dialog_id']for r in fit+dev}.isdisjoint(r['QuAC_dialog_id']for r in test)
 cases=predictions(test,site,pointer,max_removed,max_insert);report,outputs=metric(cases,bias)
 final={**frozen,'testSha256':sha(te),'held':report,'heldParametersUpdated':False,'heldOpenedAfterSelectionFrozen':True,'generalComprehensionQualified':False,'qualifiedSingleCopyEditRecovery':report['normalizedExactRate']>report['identityBaselineRate']}
 (a.out/'assessment.json').write_text(json.dumps(final,sort_keys=True,indent=2));(a.out/'held-local-rewrites.json').write_text(json.dumps(outputs,ensure_ascii=False));print(json.dumps(final),flush=True)
if __name__=='__main__':main()
