#!/usr/bin/env python3
"""Learn source-observed object/concept hypotheses on the frozen owned
narrative visual encoder. Explicit human-verified 0/1 labels only; unknown
labels are not negatives. Fit/selection are disjoint from original held.
The held photos were previously used for a different retrieval objective."""
import argparse,pathlib,json,csv,hashlib,collections,io,numpy as np
from sklearn.linear_model import LogisticRegression
from sklearn.metrics import roc_auc_score,average_precision_score
import train_original_photo_detector as conv
from fit_original_visual_narrative_alignment import unit,text_matrix
def sha(x):return hashlib.sha256(x).hexdigest()
def features(root,manifest,parts,ids,weights,net,out):
 rows=sorted((id,r)for id,r in manifest['records'].items()if r['partition'] in parts)
 names=[];pools=[];embs=[];ys=[]
 for start in range(0,len(rows),32):
  group=rows[start:start+32];x=[]
  for id,r in group:
   raw=(root/'images'/(id+'.npy')).read_bytes();assert sha(raw)==r['imageSource']['rasterSha256'];v=np.load(io.BytesIO(raw),allow_pickle=False);assert v.shape==(96,96,3)
   names.append(id);x.append(v);ys.append([r['labels'].get(k,-1)for k in ids])
  a=np.stack(x).astype(np.float32)/127.5-1
  for l in range(5):a,_=net.conv(a,l,False)
  n,h,w,c=a.shape
  pieces=[a[:,y0:y1,x0:x1].mean((1,2))for y0,y1,x0,x1 in [(0,h,0,w),(0,h//2,0,w//2),(0,h//2,w//2,w),(h//2,h,0,w//2),(h//2,h,w//2,w)]]
  pieces.append(a.reshape(n,h*w,c).max(1));pool=np.concatenate(pieces,1);pools.append(pool);embs.append(unit(pool@weights['imageW'])[0])
  if start%1024==0:print('original image features',parts,start,'of',len(rows),flush=True)
 x=np.concatenate(pools);z=np.concatenate(embs);y=np.asarray(ys,np.int8);np.savez_compressed(out,pool=x,embedding=z,labels=y,ids=np.asarray(names));return x,z,y,names
def measure(scores,y):
 reports=[]
 for i in range(y.shape[1]):
  known=y[:,i]>=0;truth=y[known,i];s=scores[known,i]
  if len(set(truth.tolist()))<2:reports.append(None);continue
  reports.append({'verifiedPositive':int(np.sum(truth==1)),'verifiedNegative':int(np.sum(truth==0)),'rocAuc':float(roc_auc_score(truth,s)),'averagePrecision':float(average_precision_score(truth,s)),'constantPriorAveragePrecision':float(truth.mean())})
 valid=[r for r in reports if r]
 return {'macroRocAuc':float(np.mean([r['rocAuc']for r in valid])),'macroAveragePrecision':float(np.mean([r['averagePrecision']for r in valid])),'macroConstantPriorAveragePrecision':float(np.mean([r['constantPriorAveragePrecision']for r in valid])),'verifiedClasses':len(valid),'verifiedLabelPairs':int((y>=0).sum()),'classes':reports}
def fit_head(x,y,C):
 mean=x.mean(0);sd=np.maximum(x.std(0),.02);x=(x-mean)/sd;w=[];b=[]
 for i in range(y.shape[1]):
  mask=y[:,i]>=0;model=LogisticRegression(C=C,solver='liblinear',max_iter=1000,random_state=20261224)
  model.fit(x[mask],y[mask,i]);w.append(model.coef_[0]/sd);b.append(model.intercept_[0]-np.dot(model.coef_[0]/sd,mean))
 return np.asarray(w,np.float32).T,np.asarray(b,np.float32)
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 root=a.source/'narrative-expanded-source';raw=(root/'manifest.json').read_bytes();manifest=json.loads(raw);model=a.source/'narrative-joint-fitted';original=json.loads((model/'assessment.json').read_text());assert original['sourceManifestSha256']==sha(raw)
 names=dict(csv.reader((a.source/'class-descriptions-boxable.csv').open()));pos=collections.Counter();neg=collections.Counter()
 for r in manifest['records'].values():
  if r['partition']=='fit':
   for k,v in r['labels'].items():(pos if v==1 else neg)[k]+=1
 ids=sorted(k for k in pos if k in names and pos[k]>=40 and neg[k]>=40)
 weights=np.load(model/'alignment-joint.npz');conv.CONFIG=[(2,12),(2,20),(2,32),(1,48),(1,48)];net=conv.Net(1,np.ones((3,2),np.float32))
 for i,_ in enumerate(conv.CONFIG):
  net.params[f'w{i}']=weights[f'w{i}'];net.params[f'b{i}']=weights[f'b{i}'];net.params[f'g{i}'][:]=np.sqrt(1.0001);net.params[f'r{i}'][:]=0;net.bn[i][0][:]=0;net.bn[i][1][:]=1
 print('fit-supported original concept labels',len(ids),flush=True)
 fit=features(root,manifest,{'fit'},ids,weights,net,a.out/'fit-features.npz')
 sel=features(root,manifest,{'selection'},ids,weights,net,a.out/'selection-features.npz')
 assert set(fit[3]).isdisjoint(sel[3])
 choices=[];best=None
 for mode in ('pool','embedding'):
  idx=0 if mode=='pool'else 1
  for C in (.01,.1,1.,10.):
   w,b=fit_head(fit[idx],fit[2],C);r=measure(sel[idx]@w+b,sel[2]);choice={'mode':mode,'C':C,'macroRocAuc':r['macroRocAuc'],'macroAveragePrecision':r['macroAveragePrecision']};choices.append(choice);print('original selection',choice,flush=True)
   if best is None or r['macroAveragePrecision']>best[0]:best=(r['macroAveragePrecision'],mode,C,w,b,r)
 _,mode,C,w,b,selection=best;pack=np.concatenate([w.ravel(),b]).astype('<f4');(a.out/'weights.f32').write_bytes(pack.tobytes())
 # Record the exact original selection before any held features/labels.
 frozen={'schema':'asterion.control.owned-visual-concept-head/1','originalSourceManifestSha256':sha(raw),'originalFittedEncoderSha256':original['modelSha256'],'sourceFitImages':len(fit[3]),'sourceSelectionImages':len(sel[3]),'sourceClassIds':ids,'sourceClassNames':[names[k]for k in ids],'fitPositive':[pos[k]for k in ids],'fitNegative':[neg[k]for k in ids],'minimumFitSupportEach':40,'mode':mode,'featureCount':w.shape[0],'regularizationC':C,'selectionChoices':choices,'selection':selection,'weightsSha256':sha(pack.tobytes()),'unknownLabelIgnored':True,'externalModel':False,'heldPreviouslyAssessedForDifferentNarrativeRetrieval':True}
 (a.out/'selection-frozen.json').write_text(json.dumps(frozen,indent=2,sort_keys=True));print('original concept head selection frozen',flush=True)
 held=features(root,manifest,{'held'},ids,weights,net,a.out/'held-features.npz');assert set(held[3]).isdisjoint(fit[3])and set(held[3]).isdisjoint(sel[3])
 idx=0 if mode=='pool'else 1;logits=held[idx]@w+b;actual=measure(logits,held[2])
 # Existing owned semantic text-image cosine is an exact original head-free baseline.
 dummy=[(k,'query',None,names[k],set())for k in ids];t,_=text_matrix(dummy,weights['idf']);text=unit(t@weights['textW'])[0];baseline=measure(held[1]@text.T,held[2])
 final={**frozen,'heldOpenedAfterSelectionFrozen':True,'heldParametersUpdated':False,'heldImages':len(held[3]),'held':actual,'originalNarrativeClassNameSimilarityBaseline':baseline,'qualifiedVisualConceptRanking':actual['macroAveragePrecision']>baseline['macroAveragePrecision'] and actual['macroRocAuc']>baseline['macroRocAuc'],'verifiedSceneTruthEstablished':False,'generalVisualQualified':False}
 (a.out/'assessment.json').write_text(json.dumps(final,indent=2,sort_keys=True));np.savez_compressed(a.out/'held-scores.npz',ids=np.asarray(held[3]),logits=logits)
 print(json.dumps({k:final[k]for k in ('heldImages','qualifiedVisualConceptRanking')},sort_keys=True),actual['macroRocAuc'],actual['macroAveragePrecision'],baseline['macroRocAuc'],baseline['macroAveragePrecision'],flush=True)
if __name__=='__main__':main()
