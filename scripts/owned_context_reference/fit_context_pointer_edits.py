#!/usr/bin/env python3
"""Learn a source-copy question edit transducer from original human rewrites.
Only the original fit split supplies site/pointer labels; selection fixes
identity-vs-edit preference. Held original questions are a repeated separate
benchmark (earlier term recovery was assessed); no held labels enter fitting.
The initial mechanism covers one contiguous insertion/replacement/deletion,
not general question generation."""
import argparse,collections,hashlib,json,math,pathlib,numpy as np
from scipy.sparse import csr_matrix
from sklearn.linear_model import SGDClassifier
from fit_context_reference_model import tokenize,index,role,bucket,sha,DIM
RNG=np.random.default_rng(20261224)
def norm(text):return tuple(t for t,_ in tokenize(text))
def rows_of(raw):
 result=json.loads(raw)
 for r in result:r['History']=['','']+r['History'][2:]
 return result
def exact_edit(q,r):
 if q==r:return (-1,-1,())
 prefix=0
 while prefix<min(len(q),len(r)) and q[prefix]==r[prefix]:prefix+=1
 tail=0
 while tail<min(len(q)-prefix,len(r)-prefix) and q[-tail-1]==r[-tail-1]:tail+=1
 return prefix,len(q)-tail,r[prefix:len(r)-tail]
def history_tokens(row):return [tokenize(t)for t in row['History']]
def occurrences(history,span):
 if not span:return [(-1,-1,-1)]
 return [(i,j,j+len(span))for i,turn in enumerate(history)for j in range(len(turn)-len(span)+1)if tuple(x[0]for x in turn[j:j+len(span)])==span]
def feature_dict(values):
 out=collections.defaultdict(float)
 for feature in values:out[index(feature)]+=1
 return out
def site_features(q,site):
 start,end=site;features=['site:bias','questionFirst:'+(q[0]if q else ''),'qLength:'+str(bucket(len(q),[4,7,10,15]))]
 if start<0:return feature_dict(features+['identity'])
 removed=q[start:end];before=q[start-1]if start else '<begin>';after=q[end]if end<len(q)else'<end>'
 pos=bucket(start/max(1,len(q)),[.2,.4,.6,.8]);length=end-start
 features += ['edit','removedLength:'+str(length),'position:'+str(pos),'before:'+before,'after:'+after,'removed:'+' '.join(removed),
   'neighbor:'+before+':'+after,'removedBefore:'+' '.join(removed)+':'+before,'removedAfter:'+' '.join(removed)+':'+after,
   'firstRemoved:'+(removed[0]if removed else'<insert>'),'lastRemoved:'+(removed[-1]if removed else'<insert>')]
 for term in removed:features+=['removedTerm:'+term,'removedTermQuestion:'+term+':'+(q[0]if q else '')]
 if start==0:features.append('start')
 if end==len(q):features.append('end')
 return feature_dict(features)
def pointer_features(q,site,history,span):
 i,start,end=span;removed=q[site[0]:site[1]];surface=' '.join(removed)
 features=['pointer:bias','site:'+surface,'siteLength:'+str(len(removed)),'qFirst:'+(q[0]if q else '')]
 if i<0:return feature_dict(features+['delete','deleteSite:'+surface])
 turn=history[i];terms=[t for t,_ in turn[start:end]];original=[raw for _,raw in turn[start:end]]
 origin=role(i);distance=len(history)-1-i;length=end-start;qset=set(q)
 features+=['copy','copyLength:'+str(length),'origin:'+origin,'distance:'+str(bucket(distance,[1,2,4,8,16])),'siteRole:'+surface+':'+origin,
  'siteSpanLength:'+surface+':'+str(length),'siteDistance:'+surface+':'+str(bucket(distance,[1,2,4,8,16])),
  'spanOverlap:'+str(bucket(len(set(terms)&qset)/max(1,length),[.25,.5,.75,1.])),
  'sourcePosition:'+str(bucket(start/max(1,len(turn)),[.25,.5,.75])),
  'capital:'+str(any(x[0].isupper()for x in original)).lower(),
  'allCapital:'+str(all(x[0].isupper()for x in original)).lower()]
 overlap=len({t for t,_ in turn}&qset)/max(1,len(qset));features+=['turnOverlap:'+str(bucket(overlap,[.1,.25,.5,.75])),'siteTurnOverlap:'+surface+':'+str(bucket(overlap,[.1,.25,.5,.75]))]
 features+=['pointerPhrase:'+' '.join(terms),'pointerFirst:'+terms[0],'pointerLast:'+terms[-1]]
 for term in terms:
  features+=['pointerTerm:'+term,'termRole:'+term+':'+origin,'siteTerm:'+surface+':'+term]
  for word in qset:features.append('queryTerm:'+word+':'+term)
 return feature_dict(features)
def matrix(features):
 indices=[];data=[];ptr=[0]
 for f in features:
  for i,val in sorted(f.items()):indices.append(i);data.append(val)
  ptr.append(len(indices))
 return csr_matrix((np.asarray(data,np.float32),np.asarray(indices,np.int32),np.asarray(ptr,np.int32)),shape=(len(features),DIM))
def sites(q,max_removed):
 yield (-1,-1)
 for start in range(len(q)+1):
  for end in range(start,min(len(q),start+max_removed)+1):yield(start,end)
def spans(history,max_insert):
 yield(-1,-1,-1)
 for i,turn in enumerate(history):
  for start in range(len(turn)):
   for end in range(start+1,min(len(turn),start+max_insert)+1):yield(i,start,end)
def sample_negatives(candidates,pos,limit):
 neg=[x for x in candidates if x not in pos]
 if len(neg)<=limit:return neg
 return [neg[i]for i in RNG.choice(len(neg),limit,replace=False)]
def score_model(model,features):return model.decision_function(matrix(features))
class Packed:
 def __init__(self,w):self.w=w
 def decision_function(self,X):return X@self.w
def eval_models(rows,site,pointer,max_removed,max_insert,identity_bias):
 exact=identity_exact=copyable=copyable_exact=identity_total=edits=0;token_tp=token_fp=token_fn=0;outputs=[]
 for row in rows:
  q=norm(row['Question']);gold=norm(row['Rewrite']);history=history_tokens(row);edit=exact_edit(q,gold);start,end,replaced=edit
  source_copyable=start>=0 and bool(occurrences(history,replaced))
  if source_copyable:copyable+=1
  if q==gold:identity_exact+=1;identity_total+=1
  candidates=list(sites(q,max_removed));scores=score_model(site,[site_features(q,s)for s in candidates]);scores[0]+=identity_bias
  choice=candidates[int(np.argmax(scores))]
  if choice[0]<0:pred=q
  else:
   alternatives=list(spans(history,max_insert));values=score_model(pointer,[pointer_features(q,choice,history,s)for s in alternatives])
   i,a,b=alternatives[int(np.argmax(values))];replacement=()if i<0 else tuple(t for t,_ in history[i][a:b])
   pred=q[:choice[0]]+replacement+q[choice[1]:];edits+=1
  match=pred==gold;exact+=match
  if source_copyable:copyable_exact+=match
  # Added contextual terms, not original question tokens.
  p=set(pred)-set(q);g=set(gold)-set(q);token_tp+=len(p&g);token_fp+=len(p-g);token_fn+=len(g-p)
  outputs.append({'id':row['QuAC_dialog_id']+':'+str(row['Question_no']),'predicted':list(pred),'gold':list(gold)})
 precision=token_tp/max(1,token_tp+token_fp);recall=token_tp/max(1,token_tp+token_fn)
 return {'questions':len(rows),'normalizedExactRewrite':exact,'normalizedExactRate':exact/len(rows),'identityBaselineExact':identity_exact,'identityBaselineRate':identity_exact/len(rows),'sourceCopyableSingleEdits':copyable,'exactAmongSourceCopyableEdits':copyable_exact,'predictedEdits':edits,'addedTermPrecision':precision,'addedTermRecall':recall,'addedTermF1':2*precision*recall/max(1e-12,precision+recall)},outputs
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);p.add_argument('--epochs',type=int,default=1);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 tr=(a.source/'train.json').read_bytes();dv=(a.source/'dev.json').read_bytes();fit=rows_of(tr);dev=rows_of(dv);assert {r['QuAC_dialog_id']for r in fit}.isdisjoint(r['QuAC_dialog_id']for r in dev)
 max_removed=max_insert=0;eligible=[]
 for row in fit:
  q=norm(row['Question']);gold=norm(row['Rewrite']);edit=exact_edit(q,gold);history=history_tokens(row)
  if edit[0]<0:eligible.append((q,history,edit,[]));continue
  pos=occurrences(history,edit[2])
  if pos:eligible.append((q,history,edit,pos));max_removed=max(max_removed,edit[1]-edit[0]);max_insert=max(max_insert,len(edit[2]))
 print('source-copy single edit training',len(eligible),'of',len(fit),'max original removed/source-copy span',max_removed,max_insert,flush=True)
 site=SGDClassifier(loss='log_loss',alpha=.0001,fit_intercept=False,average=True,random_state=20261224)
 pointer=SGDClassifier(loss='log_loss',alpha=.0001,fit_intercept=False,average=True,random_state=20261225)
 for epoch in range(a.epochs):
  order=RNG.permutation(len(eligible))
  for at in range(0,len(order),128):
   sf=[];sy=[];pf=[];py=[]
   for ix in order[at:at+128]:
    q,history,edit,pos=eligible[ix];correct=edit[:2];sf.append(site_features(q,correct));sy.append(1)
    for negative in sample_negatives(list(sites(q,max_removed)),{correct},12):sf.append(site_features(q,negative));sy.append(0)
    if correct[0]<0:continue
    for positive in pos:pf.append(pointer_features(q,correct,history,positive));py.append(1)
    # Source span negatives sampled from original context, not fabricated.
    for negative in sample_negatives(list(spans(history,max_insert)),set(pos),16):pf.append(pointer_features(q,correct,history,negative));py.append(0)
   site.partial_fit(matrix(sf),np.asarray(sy),classes=np.array([0,1]),sample_weight=np.where(np.asarray(sy)==1,3.,1.))
   if py:pointer.partial_fit(matrix(pf),np.asarray(py),classes=np.array([0,1]),sample_weight=np.where(np.asarray(py)==1,4.,1.))
   if at%4096==0:print('fit epoch',epoch+1,'eligible original questions',at,flush=True)
  np.savez_compressed(a.out/f'epoch-{epoch+1}-checkpoint.npz',site=site.coef_[0].astype('<f4'),pointer=pointer.coef_[0].astype('<f4'))
 # Calibrate edit preference on dev subset selected by exact source identity,
 # independently of model outcomes. Full dev/held remain separate evidence.
 s=Packed(site.coef_[0].astype('<f4'));pnt=Packed(pointer.coef_[0].astype('<f4'))
 # Source candidate lattice may be large; sample 512 disjoint dev rows by
 # identity purely for the initial calibration profile, not a held test cap.
 selected=sorted(dev,key=lambda row:sha((row['QuAC_dialog_id']+str(row['Question_no'])).encode()))[:512]
 candidates=[]
 for bias in [-1.,0.,1.,2.,3.]:
  report,_=eval_models(selected,s,pnt,max_removed,max_insert,bias);candidates.append((report['normalizedExactRate'],bias,report));print('dev calibration',bias,report,flush=True)
 _,bias,selection=max(candidates,key=lambda x:x[0])
 weights=np.concatenate([s.w,pnt.w]).astype('<f4');(a.out/'weights.f32').write_bytes(weights.tobytes())
 frozen={'schema':'asterion.control.owned-context-copy-edit/1','originalSource':'https://doi.org/10.13016/zcop-ns5d','trainSha256':sha(tr),'devSha256':sha(dv),'sourceFitQuestions':len(fit),'eligibleFitQuestions':len(eligible),'maxObservedRemovedSpan':max_removed,'maxObservedCopySpan':max_insert,'selectionCalibrationQuestions':len(selected),'identityBias':bias,'selection':selection,'weightsSha256':sha(weights.tobytes()),'externalModel':False,'ordinaryDialogueNoArticleTitle':True,'singleContiguousSourceCopyEditProfile':True,'heldPreviouslyAssessedForDifferentTermRecoveryObjective':True}
 (a.out/'selection-frozen.json').write_text(json.dumps(frozen,sort_keys=True,indent=2));print('exact edit profile selection frozen',flush=True)
 # Full original held input, not a favorable handpicked test. Evaluation can
 # take sustained local computation; no held labels enter fitting.
 te=(a.source/'test.json').read_bytes();test=rows_of(te);assert {r['QuAC_dialog_id']for r in fit+dev}.isdisjoint(r['QuAC_dialog_id']for r in test)
 report,results=eval_models(test,s,pnt,max_removed,max_insert,bias)
 final={**frozen,'testSha256':sha(te),'held':report,'heldParametersUpdated':False,'heldOpenedAfterSelectionFrozen':True,'generalComprehensionQualified':False,'qualifiedSingleCopyEditRecovery':report['normalizedExactRate']>report['identityBaselineRate']}
 (a.out/'assessment.json').write_text(json.dumps(final,sort_keys=True,indent=2));(a.out/'held-local-rewrites.json').write_text(json.dumps(results,ensure_ascii=False));print(json.dumps(final),flush=True)
if __name__=='__main__':main()
