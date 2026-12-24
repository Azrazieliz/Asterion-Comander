#!/usr/bin/env python3
"""Learn owned image-text alignment from original human localized narratives.
Frozen image representation trained only on original fit photos; the text and
image projections are independently learned from original paired descriptions.
Evaluate actual held caption-photo retrieval with source-matched distractors,
not object truth or general scene understanding."""
import argparse,pathlib,json,math,hashlib,collections,re,numpy as np
import train_original_photo_detector as conv
FEATURES=2048;EMBED=96;RNG=np.random.default_rng(20261224)
def token_ids(text):
 words=re.findall(r"[a-z0-9]+",text.lower())
 return [int.from_bytes(hashlib.sha256(w.encode()).digest()[:4],'big')%FEATURES for w in words]
def source_rows(source,manifest,captions,parts):
 result=[]
 for id,r in sorted(manifest['records'].items()):
  if r['partition'] not in parts or id not in captions:continue
  path=source/'images'/(id+'.npy');raw=path.read_bytes()
  if hashlib.sha256(raw).hexdigest()!=r['imageSource']['rasterSha256']:raise ValueError('original raster changed')
  x=np.load(path,allow_pickle=False);lab={k for k,v in r['labels'].items()if v==1}
  result.append((id,r['partition'],x,captions[id],lab))
 return result
def visual(rows,net):
 result=[]
 for i in range(0,len(rows),32):
  group=rows[i:i+32];x=np.stack([r[2]for r in group]).astype(np.float32)/127.5-1;pieces=[]
  for l in range(len(conv.CONFIG)):
   x,_=net.conv(x,l,False);h,w=x.shape[1:3];pieces.extend([x.mean((1,2)),x.max((1,2))])
   if l>=2:
    for y in range(2):
     for b in range(2):pieces.append(x[:,y*h//2:(y+1)*h//2,b*w//2:(b+1)*w//2].mean((1,2)))
  result.append(np.concatenate(pieces,1))
 return np.concatenate(result)
def text_matrix(rows,idf=None):
 raw=np.zeros((len(rows),FEATURES),np.float32)
 for i,r in enumerate(rows):
  ids=token_ids(r[3])
  for term,count in collections.Counter(ids).items():raw[i,term]=1+math.log(count)
 if idf is None:idf=np.log((len(rows)+1)/(np.sum(raw>0,axis=0)+1)).astype(np.float32)
 raw*=idf;raw/=np.maximum(1e-8,np.linalg.norm(raw,axis=1,keepdims=True));return raw,idf
def unit(x):
 norm=np.maximum(1e-6,np.linalg.norm(x,axis=1,keepdims=True));return x/norm,norm
def softmax(x):
 z=np.exp(x-x.max(1,keepdims=True));return z/z.sum(1,keepdims=True)
def candidate_sets(rows):
 result=[];labels=[r[4]for r in rows];ids=[r[0]for r in rows]
 for i in range(len(rows)):
  # Same human-verified visual class where possible, then hash-stable
  # other original images. Never inspect a learned model to choose held rivals.
  other=[j for j in range(len(rows))if j!=i]
  other.sort(key=lambda j:(0 if labels[i]&labels[j]else 1,hashlib.sha256((ids[i]+':'+ids[j]).encode()).digest()))
  result.append([i]+other[:9])
 return np.asarray(result,np.int32)
def assess(image,text,sets):
 result={}
 for direction,x,y in [('captionToPhoto',text,image),('photoToCaption',image,text)]:
  scores=np.einsum('nd,nkd->nk',x,y[sets]);target=scores[:,0];rank=1+(scores[:,1:]>target[:,None]).sum(1)
  result[direction]={'examples':len(rank),'top1':int((rank==1).sum()),'top3':int((rank<=3).sum()),'mrr':float((1/rank).mean()),'candidateCount':sets.shape[1]}
 return result
def quality(r):return sum(v['top1']/v['examples'] for v in r.values())/len(r)
def score_mode(x,t,w,z):
 a,_=unit(x@w);b,_=unit(t@z);return a,b
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('encoder',type=pathlib.Path);p.add_argument('validation',type=pathlib.Path);p.add_argument('test',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 raw=(a.source/'manifest.json').read_bytes();manifest=json.loads(raw);receipt=json.loads((a.encoder/'assessment.json').read_bytes());conv.CONFIG=[tuple(v)for v in receipt['architecture']]
 net=conv.Net(len(receipt['sourceClassIds']),np.ones((3,2),np.float32));weights=np.load(a.encoder/'folded-presence.npz')
 for i,_ in enumerate(conv.CONFIG):
  net.params[f'w{i}']=weights[f'w{i}'];net.params[f'b{i}']=weights[f'b{i}'];net.params[f'g{i}'][:]=math.sqrt(1.0001);net.params[f'r{i}'][:]=0;net.bn[i][0][:]=0;net.bn[i][1][:]=1
 def captions(path,parts):
  allowed={id for id,r in manifest['records'].items()if r['partition'] in parts};found={}
  for line in path.open():
   row=json.loads(line);id=str(row.get('image_id'));caption=row.get('caption')
   if id in allowed and isinstance(caption,str)and caption.strip()and id not in found:found[id]=caption
  return found
 # The official held narrative file is not opened until selection freezes.
 vt=captions(a.validation,{'fit','selection'});data=source_rows(a.source,manifest,vt,{'fit','selection'})
 fit=[r for r in data if r[1]=='fit'];sel=[r for r in data if r[1]=='selection'];del data
 if len(fit)<100 or len(sel)<30:raise ValueError('insufficient original image-narrative overlap')
 x=visual(fit,net);sx=visual(sel,net);t,idf=text_matrix(fit);st,_=text_matrix(sel,idf)
 mean=x.mean(0);sd=np.maximum(x.std(0),.02);x=(x-mean)/sd;sx=(sx-mean)/sd;sets=candidate_sets(sel)
 # Independently fitted linear ridge baseline, no external model.
 ridge=np.linalg.solve(x.T@x+15*np.eye(x.shape[1]),x.T@t);r_img,_=unit(sx@ridge);r_text,_=unit(st);baseline=assess(r_img,r_text,sets)
 print('fit paired originals',len(fit),'selection',len(sel),'baseline',baseline,flush=True)
 w=RNG.normal(0,.1,(x.shape[1],EMBED)).astype(np.float32);z=RNG.normal(0,.1,(FEATURES,EMBED)).astype(np.float32)
 m=[np.zeros_like(w),np.zeros_like(z)];v=[np.zeros_like(w),np.zeros_like(z)];step=0;best=None;best_score=-1;temperature=.10
 for epoch in range(60):
  order=RNG.permutation(len(x))
  for start in range(0,len(order),128):
   ix=order[start:start+128];xx=x[ix];tt=t[ix];a1,an=unit(xx@w);b1,bn=unit(tt@z);logits=a1@b1.T/temperature;n=len(ix);eye=np.eye(n,dtype=np.float32)
   d=(softmax(logits)-eye+softmax(logits.T).T-eye)/(2*n*temperature)
   da=d@b1;db=d.T@a1;da=(da-a1*np.sum(da*a1,axis=1,keepdims=True))/an;db=(db-b1*np.sum(db*b1,axis=1,keepdims=True))/bn
   grads=[xx.T@da+1e-4*w,tt.T@db+1e-4*z];step+=1
   for i,parameter in enumerate([w,z]):
    g=grads[i];m[i]=.9*m[i]+.1*g;v[i]=.999*v[i]+.001*g*g;parameter-=.001*(m[i]/(1-.9**step))/(np.sqrt(v[i]/(1-.999**step))+1e-8)
  if epoch%5==0 or epoch==59:
   result=assess(*score_mode(sx,st,w,z),sets);value=quality(result);print('epoch',epoch+1,result,flush=True)
   if value>best_score:best_score=value;best=(w.copy(),z.copy(),result)
 w,z,selection=best
 frozen={'schema':'asterion.control.original-visual-narrative-alignment/1','originalSource':'https://google.github.io/localized-narratives/index.html','sourceManifestSha256':hashlib.sha256(raw).hexdigest(),'fitImageEncoderSha256':receipt['modelSha256'],'validationCaptionSha256':hashlib.sha256(a.validation.read_bytes()).hexdigest(),'fitPairs':len(fit),'selectionPairs':len(sel),'selectionBaseline':baseline,'selection':selection,'candidateProfile':'actual paired original human narrative, nine disjoint source photo distractors prioritizing shared verified classes, deterministic hash order','externalModel':False,'groundedGeneralMeaningEstablished':False,'heldParametersUpdated':False}
 (a.out/'selection-frozen.json').write_text(json.dumps(frozen,sort_keys=True,indent=2));np.savez_compressed(a.out/'alignment.npz',mean=mean,sd=sd,idf=idf,imageW=w,textW=z)
 source=captions(a.test,{'held'});held=source_rows(a.source,manifest,source,{'held'});hx=(visual(held,net)-mean)/sd;ht,_=text_matrix(held,idf);sets=candidate_sets(held)
 assert not ({r[0]for r in fit}|{r[0]for r in sel})&{r[0]for r in held}
 ri,_=unit(hx@ridge);rt,_=unit(ht);hb=assess(ri,rt,sets);candidate=assess(*score_mode(hx,ht,w,z),sets)
 # Only claim superiority as retrieval of original paired evidence.
 qualified=all(candidate[d]['top1']>hb[d]['top1'] and candidate[d]['top1']/candidate[d]['examples']>=.25 for d in candidate)
 result={**frozen,'testCaptionSha256':hashlib.sha256(a.test.read_bytes()).hexdigest(),'heldPairs':len(held),'heldBaseline':hb,'held':candidate,'qualified':qualified,'modelSha256':hashlib.sha256((a.out/'alignment.npz').read_bytes()).hexdigest(),'heldOpenedAfterSelectionFrozen':True}
 (a.out/'assessment.json').write_text(json.dumps(result,sort_keys=True,indent=2));print(json.dumps(result),flush=True)
if __name__=='__main__':main()
