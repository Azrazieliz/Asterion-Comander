#!/usr/bin/env python3
"""Learn original annotated-region category ranking on the owned visual encoder.
Held boxes are supplied by original human annotation, not detected by model;
no arbitrary image-region localization qualified."""
import argparse,pathlib,json,hashlib,io,math,numpy as np
from PIL import Image,ImageOps
from sklearn.linear_model import LogisticRegression
from sklearn.metrics import recall_score
import train_original_photo_detector as conv
from fit_original_visual_narrative_alignment import unit,text_matrix
def sha(x):return hashlib.sha256(x).hexdigest()
def letterbox(crop):
 w,h=crop.size;scale=96/max(w,h);nw,nh=max(1,round(w*scale)),max(1,round(h*scale))
 im=Image.new('RGB',(96,96),(128,128,128));im.paste(crop.resize((nw,nh),Image.Resampling.BILINEAR),((96-nw)//2,(96-nh)//2));return np.asarray(im,dtype=np.uint8)
def forward(x,weights,net):
 a=np.stack(x).astype(np.float32)/127.5-1
 for l in range(5):a,_=net.conv(a,l,False)
 n,h,w,c=a.shape;pieces=[a[:,y0:y1,x0:x1].mean((1,2))for y0,y1,x0,x1 in [(0,h,0,w),(0,h//2,0,w//2),(0,h//2,w//2,w),(h//2,h,0,w//2),(h//2,h,w//2,w)]]
 pieces.append(a.reshape(n,h*w,c).max(1));pool=np.concatenate(pieces,1);return pool,unit(pool@weights['imageW'])[0]
def extract(root,manifest,part,ids,weights,net,out,keep_raster=False):
 pools=[];embs=[];labels=[];metadata=[];pending=[];files=0;names={k:i for i,k in enumerate(ids)}
 raster=(out/(part+'-original-crops.bin')).open('wb')if keep_raster else None
 try:
  for uid,r in sorted(manifest['records'].items()):
   if r['partition']!=part:continue
   source=[a for a in r['annotations']if a['label']in names]
   if not source:continue
   path=root/'images'/(uid+'.jpg');raw=path.read_bytes();assert sha(raw)==r['imageSource']['sha256']
   with Image.open(io.BytesIO(raw))as im:
    im=ImageOps.exif_transpose(im).convert('RGB');w,h=im.size
    for a in source:
     x0,y0,x1,y1=a['box'];left=max(0,min(w-1,math.floor(x0*w)));top=max(0,min(h-1,math.floor(y0*h)));right=max(left+1,min(w,math.ceil(x1*w)));bottom=max(top+1,min(h,math.ceil(y1*h)))
     rgb=letterbox(im.crop((left,top,right,bottom)));pending.append(rgb);labels.append(names[a['label']]);metadata.append({'imageId':uid,'box':a['box'],'sourceLabel':a['label'],'rasterSha256':sha(rgb.tobytes())})
     if raster:raster.write(rgb.tobytes())
     if len(pending)>=32:
      p,e=forward(pending,weights,net);pools.append(p);embs.append(e);pending=[]
   files+=1
   if files%300==0:print('original annotated crops',part,files,'images',len(labels),'boxes',flush=True)
  if pending:p,e=forward(pending,weights,net);pools.append(p);embs.append(e)
 finally:
  if raster:raster.close()
 p=np.concatenate(pools);e=np.concatenate(embs);y=np.asarray(labels,np.int64);np.savez_compressed(out/(part+'-features.npz'),pool=p,embedding=e,labels=y)
 (out/(part+'-box-metadata.json')).write_text(json.dumps(metadata));return p,e,y,metadata
def score(logits,y,k):
 ranked=np.argsort(-logits,axis=1,kind='stable');top=ranked[:,0];return {'boxes':len(y),'top1':int((top==y).sum()),'top3':int(np.sum((ranked[:,:3]==y[:,None]).any(1))),'macroTop1':float(np.mean([(top[y==i]==i).mean()for i in range(k)if (y==i).any()]))}
def fit(x,y,C):
 mean=x.mean(0);sd=np.maximum(x.std(0),.02);m=LogisticRegression(C=C,solver='lbfgs',class_weight='balanced',max_iter=600,random_state=20261224);m.fit((x-mean)/sd,y)
 w=(m.coef_/sd).astype(np.float32);b=(m.intercept_-w@mean).astype(np.float32);return w.T,b
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 root=a.source/'expanded-selected';raw=(root/'manifest.json').read_bytes();manifest=json.loads(raw);ids=sorted(manifest['classes']);names=[manifest['classes'][k]for k in ids];K=len(ids)
 base=a.source/'narrative-joint-fitted';original=json.loads((base/'assessment.json').read_text());source_manifest=json.loads((a.source/'narrative-expanded-source/manifest.json').read_text());enc_fit={uid for uid,r in source_manifest['records'].items()if r['partition']in ('fit','selection')};held_ids={uid for uid,r in manifest['records'].items()if r['partition']=='held'}
 assert enc_fit.isdisjoint(held_ids)
 weights=np.load(base/'alignment-joint.npz');conv.CONFIG=[(2,12),(2,20),(2,32),(1,48),(1,48)];net=conv.Net(1,np.ones((3,2),np.float32))
 for i,_ in enumerate(conv.CONFIG):
  net.params[f'w{i}']=weights[f'w{i}'];net.params[f'b{i}']=weights[f'b{i}'];net.params[f'g{i}'][:]=np.sqrt(1.0001);net.params[f'r{i}'][:]=0;net.bn[i][0][:]=0;net.bn[i][1][:]=1
 fitdata=extract(root,manifest,'fit',ids,weights,net,a.out);sel=extract(root,manifest,'selection',ids,weights,net,a.out)
 assert {r['imageId']for r in fitdata[3]}.isdisjoint(r['imageId']for r in sel[3])
 choices=[];best=None
 for mode in ('pool','embedding'):
  idx=0 if mode=='pool'else 1
  for C in (.01,.1,1.,10.):
   w,b=fit(fitdata[idx],fitdata[2],C);r=score(sel[idx]@w+b,sel[2],K);choices.append({'mode':mode,'C':C,'selection':r});print('annotated region selection',choices[-1],flush=True)
   if best is None or r['macroTop1']>best[0]:best=(r['macroTop1'],mode,C,w,b,r)
 _,mode,C,w,b,selection=best;pack=np.concatenate([w.ravel(),b]).astype('<f4');(a.out/'weights.f32').write_bytes(pack.tobytes())
 frozen={'schema':'asterion.control.owned-visual-annotated-region-head/1','originalSourceManifestSha256':sha(raw),'originalFittedEncoderSha256':original['modelSha256'],'sourceFitBoxes':len(fitdata[2]),'sourceSelectionBoxes':len(sel[2]),'heldImagesDisjointFromOriginalEncoderFitAndSelection':True,'sourceClassIds':ids,'sourceClassNames':names,'mode':mode,'featureCount':w.shape[0],'regularizationC':C,'selectionChoices':choices,'selection':selection,'weightsSha256':sha(pack.tobytes()),'externalModel':False,'originalHumanAnnotatedBoxesSupplied':True,'originalHeldPreviouslyAssessedForDifferentRegionDetectorObjective':True}
 (a.out/'selection-frozen.json').write_text(json.dumps(frozen,indent=2,sort_keys=True));print('original region head selection frozen',flush=True)
 held=extract(root,manifest,'held',ids,weights,net,a.out,True);assert set(held_ids).isdisjoint(r['imageId']for r in fitdata[3])and set(held_ids).isdisjoint(r['imageId']for r in sel[3])
 idx=0 if mode=='pool'else 1;logits=held[idx]@w+b;actual=score(logits,held[2],K)
 dummy=[(k,'query',None,n,set())for k,n in zip(ids,names)];t,_=text_matrix(dummy,weights['idf']);text=unit(t@weights['textW'])[0];baseline=score(held[1]@text.T,held[2],K)
 counts=np.bincount(fitdata[2],minlength=K);constant=score(np.tile(counts,(len(held[2]),1)),held[2],K)
 final={**frozen,'heldOpenedAfterSelectionFrozen':True,'heldParametersUpdated':False,'held':actual,'originalNarrativeClassNameSimilarityBaseline':baseline,'originalFitClassFrequencyBaseline':constant,'qualifiedAnnotatedRegionRanking':actual['macroTop1']>baseline['macroTop1']and actual['macroTop1']>constant['macroTop1'],'objectDetectionEstablished':False,'generalVisualQualified':False}
 (a.out/'assessment.json').write_text(json.dumps(final,indent=2,sort_keys=True));np.savez_compressed(a.out/'held-scores.npz',logits=logits,labels=held[2])
 print(json.dumps({'qualified':final['qualifiedAnnotatedRegionRanking'],'held':actual,'textBaseline':baseline,'frequencyBaseline':constant}),flush=True)
if __name__=='__main__':main()
