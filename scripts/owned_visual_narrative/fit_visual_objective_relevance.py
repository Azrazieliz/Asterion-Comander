#!/usr/bin/env python3
"""Learn joint visual/text ranking of explicit original human narrative
concept mentions among source-verified photo categories. This measures
mention relevance, not arbitrary semantic truth or omission as irrelevance."""
import argparse,pathlib,json,re,hashlib,numpy as np
from sklearn.linear_model import LogisticRegression
from sklearn.metrics import average_precision_score
from fit_original_visual_narrative_alignment import text_matrix,unit
def sha(x):return hashlib.sha256(x).hexdigest()
def norm(text):return tuple(re.findall('[a-z0-9]+',text.lower()))
def occurs(name,caption):return bool(name)and any(caption[i:i+len(name)]==name for i in range(len(caption)-len(name)+1))
def caption_map(path,ids):
 result={}
 for line in path.open():
  row=json.loads(line);uid=str(row.get('image_id'));v=row.get('caption')
  if uid in ids and uid not in result and isinstance(v,str)and v.strip():result[uid]=v
 return result
def features(path,caption_path,encoder,names,headw,headb,classes):
 data=np.load(path,allow_pickle=False);ids=list(data['ids']);captions=caption_map(caption_path,set(ids));assert len(captions)==len(ids)
 visual=data['embedding']@headw+headb;l=np.asarray(data['labels']);semantic=[];mentions=np.zeros(l.shape,np.int8)
 names_norm=[norm(n)for n in names]
 for begin in range(0,len(ids),128):
  group=ids[begin:begin+128];rows=[(uid,'caption',None,captions[uid],set())for uid in group]
  t,_=text_matrix(rows,encoder['idf']);semantic.append(unit(t@encoder['textW'])[0]@classes.T)
  for off,uid in enumerate(group):
   words=norm(captions[uid]);i=begin+off
   for j,name in enumerate(names_norm):
    if l[i,j]==1 and occurs(name,words):mentions[i,j]=1
 similarity=np.concatenate(semantic);positive=1/(1+np.exp(-np.clip(visual,-50,50)))
 f=np.stack([visual,similarity,positive,positive*similarity,visual*similarity,similarity**2],axis=2).astype(np.float32)
 print('original narrative mention pairs',path.name,'known',int((l>=0).sum()),'positive explicit',int(mentions.sum()),flush=True)
 return f,mentions,l>=0,ids
def assessment(scores,y,known):
 rows=[];top=0
 for i in range(len(y)):
  truth=y[i,known[i]];s=scores[i,known[i]]
  if truth.sum()==0 or len(truth)==truth.sum():continue
  top+=int(truth[int(np.argmax(s))]);rows.append(average_precision_score(truth,s))
 return {'meanPerPhotoAveragePrecision':float(np.mean(rows)),'photosWithExplicitMentionAndContrast':len(rows),'top1ExplicitMention':top,'pooledAveragePrecision':float(average_precision_score(y[known],scores[known])),'knownPairs':int(known.sum()),'explicitVerifiedMentions':int(y[known].sum())}
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 root=a.source;head=root/'visual-concept-head';h=json.loads((head/'assessment.json').read_text());encoder=np.load(root/'narrative-joint-fitted/alignment-joint.npz');names=h['sourceClassNames'];dim=h['featureCount'];K=len(names);w=np.fromfile(head/'weights.f32',dtype='<f4');assert h['mode']=='embedding'and sha(w.tobytes())==h['weightsSha256'];headw=w[:dim*K].reshape(dim,K);headb=w[dim*K:]
 t,_=text_matrix([(str(i),'class',None,n,set())for i,n in enumerate(names)],encoder['idf']);class_emb=unit(t@encoder['textW'])[0]
 val=root/'validation-localized-narrative-captions.jsonl'
 fit=features(head/'fit-features.npz',val,encoder,names,headw,headb,class_emb);sel=features(head/'selection-features.npz',val,encoder,names,headw,headb,class_emb)
 assert set(fit[3]).isdisjoint(sel[3]);x=fit[0][fit[2]];y=fit[1][fit[2]];mean=x.mean(0);sd=np.maximum(x.std(0),.02);x=(x-mean)/sd;choices=[];best=None
 for C in (.01,.1,1.,10.):
  model=LogisticRegression(C=C,solver='liblinear',max_iter=1000,random_state=20261224);model.fit(x,y)
  coef=(model.coef_[0]/sd).astype(np.float32);bias=float(model.intercept_[0]-np.dot(coef,mean));score=sel[0]@coef+bias;r=assessment(score,sel[1],sel[2]);choices.append({'C':C,'selection':r});print('original relevance selection',choices[-1],flush=True)
  if best is None or r['meanPerPhotoAveragePrecision']>best[0]:best=(r['meanPerPhotoAveragePrecision'],C,coef,bias,r)
 _,C,w,bias,s=best;pack=np.asarray(list(w)+[bias],dtype='<f4');(a.out/'weights.f32').write_bytes(pack.tobytes())
 frozen={'schema':'asterion.control.owned-visual-objective-mention-ranker/1','originalConceptHeadSha256':h['weightsSha256'],'originalSourceManifestSha256':h['originalSourceManifestSha256'],'originalEncoderSha256':h['originalFittedEncoderSha256'],'originalFitCaptionSha256':sha(val.read_bytes()),'fitKnownPairs':int(fit[2].sum()),'fitVerifiedMentionPairs':int(fit[1].sum()),'selectedC':C,'selectionChoices':choices,'selection':s,'weightsSha256':sha(pack.tobytes()),'features':['visualLogit','objectiveTextCosine','visualSigmoid','visualSigmoidTimesObjectiveTextCosine','visualLogitTimesObjectiveTextCosine','objectiveTextCosineSquared'],'objectiveTarget':'explicit exact human narrative class-name mention among human-verified source labels; omission is not proof of irrelevance','externalModel':False,'heldPreviouslyAssessedForDifferentVisualObjectives':True}
 (a.out/'selection-frozen.json').write_text(json.dumps(frozen,indent=2,sort_keys=True));print('original mention relevance selection frozen',flush=True)
 test=root/'test-localized-narrative-captions.jsonl';held=features(head/'held-features.npz',test,encoder,names,headw,headb,class_emb);assert set(held[3]).isdisjoint(fit[3])and set(held[3]).isdisjoint(sel[3])
 joint=assessment(held[0]@w+bias,held[1],held[2]);visual=assessment(held[0][:,:,0],held[1],held[2]);language=assessment(held[0][:,:,1],held[1],held[2])
 final={**frozen,'heldOpenedAfterSelectionFrozen':True,'heldParametersUpdated':False,'originalHeldCaptionSha256':sha(test.read_bytes()),'heldJointRanking':joint,'heldVisualOnly':visual,'heldTextOnly':language,'qualifiedExplicitMentionRanking':joint['meanPerPhotoAveragePrecision']>max(visual['meanPerPhotoAveragePrecision'],language['meanPerPhotoAveragePrecision']),'verifiedSemanticRelevanceEstablished':False,'generalVisualQualified':False}
 (a.out/'assessment.json').write_text(json.dumps(final,indent=2,sort_keys=True));print(json.dumps({'qualified':final['qualifiedExplicitMentionRanking'],'joint':joint,'visual':visual,'text':language}),flush=True)
if __name__=='__main__':main()
