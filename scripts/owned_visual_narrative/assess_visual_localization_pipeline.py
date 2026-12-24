#!/usr/bin/env python3
"""Actual candidate region geometry + owned crop category model end-to-end
evaluation on original annotations. Match precision is only annotated-match
precision; unannotated detections are not verified negatives."""
import argparse,pathlib,json,hashlib,io,numpy as np
from PIL import Image,ImageOps
import train_original_photo_detector as conv
from fit_visual_region_head import letterbox,forward
from fit_visual_region_proposals import geom,visual,iou,sha
def sigmoid(s):return 1/(1+np.exp(-np.clip(s,-50,50)))
def softmax(s):
 s=s-s.max(1,keepdims=True);e=np.exp(s);return e/e.sum(1,keepdims=True)
def extract(root,manifest,part,anchors,proposal,weights,net,head,ids,out,limit=64):
 if out.exists():
  z=np.load(out,allow_pickle=False);return z['ids'],z['boxes'],z['proposalScores'],z['logits']
 G=geom(anchors);meta=[];allbox=[];alls=[];alllog=[]
 for uid,r in sorted(manifest['records'].items()):
  if r['partition']!=part:continue
  raw=(root/'images'/(uid+'.jpg')).read_bytes();assert sha(raw)==r['imageSource']['sha256']
  with Image.open(io.BytesIO(raw))as im:
   im=ImageOps.exif_transpose(im).convert('RGB');w,h=im.size
   plane=np.asarray(im.resize((96,96),Image.Resampling.BILINEAR),np.float32)/255
   V=np.concatenate([G,visual(anchors,plane)],1);score=V@proposal[0]+proposal[1]
   order=np.argsort(-score,kind='stable')[:limit];p=anchors[order];crops=[]
   for x0,y0,x1,y1 in p:
    left=max(0,min(w-1,int(np.floor(x0*w))));top=max(0,min(h-1,int(np.floor(y0*h))));right=max(left+1,min(w,int(np.ceil(x1*w))));bottom=max(top+1,min(h,int(np.ceil(y1*h))))
    crops.append(letterbox(im.crop((left,top,right,bottom))))
   logits=[]
   for start in range(0,len(crops),32):
    pooled,_=forward(crops[start:start+32],weights,net);logits.append(pooled@head[0]+head[1])
  meta.append(uid);allbox.append(p);alls.append(score[order]);alllog.append(np.concatenate(logits))
  if len(meta)%30==0:print('actual independently proposed crop classification',part,len(meta),flush=True)
 result=(np.asarray(meta),np.stack(allbox),np.stack(alls),np.stack(alllog));np.savez_compressed(out,ids=result[0],boxes=result[1],proposalScores=result[2],logits=result[3]);return result
def predict(boxes,ps,logits,alpha,k):
 probabilities=softmax(logits);classes=np.argsort(-probabilities,axis=1,kind='stable')[:,:k];row=np.repeat(np.arange(len(boxes)),k);cls=classes.ravel()
 scores=(probabilities[row,cls])*sigmoid(ps[row])**alpha;order=np.argsort(-scores,kind='stable');keep=[];by={}
 for i in order:
  r=int(row[i]);label=int(cls[i]);prev=by.get(label,[])
  if prev and iou(boxes[r:r+1],boxes[prev]).max()>=.5:continue
  keep.append((float(scores[i]),r,label));by.setdefault(label,[]).append(r)
 return keep
def count_matches(data,manifest,ids,alpha,k):
 names={k:i for i,k in enumerate(ids)};rows=[];total=0
 for n,uid in enumerate(data[0]):
  r=manifest['records'][str(uid)];gt=[a for a in r['annotations']if a['label']in names];total+=len(gt);g=np.asarray([a['box']for a in gt],np.float32).reshape(-1,4);labels=np.asarray([names[a['label']]for a in gt])
  b=data[1][n];p=data[2][n];l=data[3][n];ov=iou(b,g);used=set()
  for score,at,cls in predict(b,p,l,alpha,k):
   matches=[j for j in range(len(gt))if j not in used and labels[j]==cls and ov[at,j]>=.5];match=False
   if matches:best=max(matches,key=lambda j:ov[at,j]);used.add(best);match=True
   rows.append((score,match))
 return rows,total
def evaluate(rows,total,threshold):
 admitted=[match for score,match in rows if score>=threshold];tp=sum(admitted);p=tp/max(1,len(admitted));recall=tp/max(1,total)
 return {'threshold':float(threshold),'annotatedTargetBoxes':total,'admitted':len(admitted),'annotatedMatches':int(tp),'annotatedMatchPrecision':p,'annotatedRecall':recall,'f1':2*p*recall/max(1e-12,p+recall)}
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 base=a.source;root=base/'expanded-selected';raw=(root/'manifest.json').read_bytes();m=json.loads(raw);propdir=base/'visual-region-proposals';regiondir=base/'visual-region-head';pa=json.loads((propdir/'assessment.json').read_text());ra=json.loads((regiondir/'assessment.json').read_text());assert pa['originalSourceManifestSha256']==ra['originalSourceManifestSha256']==sha(raw) and ra['mode']=='pool'
 p=np.load(propdir/'models.npz');anchors=p['anchors'];proposal=(p['visualW'],p['visualB']);ids=ra['sourceClassIds'];w=np.fromfile(regiondir/'weights.f32',dtype='<f4');assert sha(w.tobytes())==ra['weightsSha256'];K=len(ids);head=(w[:288*K].reshape(288,K),w[288*K:])
 weights=np.load(base/'narrative-joint-fitted/alignment-joint.npz');conv.CONFIG=[(2,12),(2,20),(2,32),(1,48),(1,48)];net=conv.Net(1,np.ones((3,2),np.float32))
 for i,_ in enumerate(conv.CONFIG):net.params[f'w{i}']=weights[f'w{i}'];net.params[f'b{i}']=weights[f'b{i}'];net.params[f'g{i}'][:]=np.sqrt(1.0001);net.params[f'r{i}'][:]=0;net.bn[i][0][:]=0;net.bn[i][1][:]=1
 selection=extract(root,m,'selection',anchors,proposal,weights,net,head,ids,a.out/'selection-candidate-features.npz')
 choices=[];best=None
 for alpha in (0.,.5,1.,2.):
  for k in (1,3):
   rows,total=count_matches(selection,m,ids,alpha,k)
   values=[evaluate(rows,total,t)for t in np.linspace(.005,.8,100)];choice=max(values,key=lambda v:v['f1']);entry={'proposalExponent':alpha,'classCandidatesPerRegion':k,'selection':choice};choices.append(entry);print('actual original selection localization',entry,flush=True)
   if best is None or choice['f1']>best[0]:best=(choice['f1'],alpha,k,choice)
 _,alpha,k,choice=best;frozen={'schema':'asterion.control.owned-visual-region-localization-candidate/1','originalSourceManifestSha256':sha(raw),'originalProposalModelSha256':pa['weightsSha256'],'originalRegionHeadSha256':ra['weightsSha256'],'evaluationProposalBudgetPerImage':64,'sourceClasses':ids,'selectionChoices':choices,'proposalExponent':alpha,'classCandidatesPerRegion':k,'selection':choice,'heldPreviouslyAssessedForDifferentDetectorAndProposalObjectives':True,'externalModel':False}
 (a.out/'selection-frozen.json').write_text(json.dumps(frozen,indent=2));print('original proposal+region joint selection frozen',flush=True)
 held=extract(root,m,'held',anchors,proposal,weights,net,head,ids,a.out/'held-candidate-features.npz');rows,total=count_matches(held,m,ids,alpha,k);actual=evaluate(rows,total,choice['threshold'])
 baseline=json.loads((base/'detector-fitted/assessment.json').read_text())['held'];assert baseline['annotatedTargetBoxes']==total
 result={**frozen,'heldOpenedAfterSelectionFrozen':True,'heldParametersUpdated':False,'held':actual,'previousOwnedDenseDetectorHeld':baseline,'qualifiedAnnotatedLocalizationRanking':actual['f1']>baseline['f1'],'verifiedBackgroundEstablished':False,'generalVisualQualified':False}
 (a.out/'assessment.json').write_text(json.dumps(result,indent=2));print(json.dumps(result),flush=True)
if __name__=='__main__':main()
