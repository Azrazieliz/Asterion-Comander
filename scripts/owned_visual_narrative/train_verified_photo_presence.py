#!/usr/bin/env python3
"""An owned visual presence classifier trained directly on full photos
and explicit original human yes/no labels. Unknown labels never enter loss.
No pretrained weights or external model; held official test unopened
until fit-only training and frozen selection calibration complete."""
import argparse,pathlib,json,math,hashlib,collections,gzip,struct,numpy as np
import train_original_photo_detector as conv
conv.CONFIG=[(2,12),(2,20),(2,32),(1,48),(1,48)]
CONFIG=conv.CONFIG;SIZE=96;RNG=np.random.default_rng(20261224)
def sigmoid(x):return conv.sigmoid(x)
def load(source,manifest,parts,labels):
 index={k:i for i,k in enumerate(labels)};data=collections.defaultdict(list)
 for id,r in sorted(manifest['records'].items()):
  if r['partition'] not in parts:continue
  path=source/'images'/(id+'.npy');raw=path.read_bytes()
  if hashlib.sha256(raw).hexdigest()!=r['imageSource']['rasterSha256']:raise ValueError('original raster changed')
  x=np.load(path,allow_pickle=False)
  if x.shape!=(SIZE,SIZE,3) or x.dtype!=np.uint8:raise ValueError('raster extent')
  y=np.full(len(labels),-1,np.int8)
  for cls,v in r['labels'].items():
   if cls in index:y[index[cls]]=v
  data[r['partition']].append((id,x,y))
 return data
class Model:
 def __init__(self,k):
  self.net=conv.Net(k,np.ones((3,2),np.float32));self.params={k:v for k,v in self.net.params.items()if k not in ('headW','headB')};c=CONFIG[-1][1]
  self.params['presenceW']=RNG.normal(0,math.sqrt(2/(6*c)),(6*c,k)).astype(np.float32);self.params['presenceB']=np.zeros(k,np.float32)
  self.m={k:np.zeros_like(v)for k,v in self.params.items()};self.v={k:np.zeros_like(v)for k,v in self.params.items()};self.step=0
 def forward(self,x,training=False):
  cache=[]
  for i in range(len(CONFIG)):x,z=self.net.conv(x,i,training);cache.append(z)
  n,h,w,c=x.shape;blocks=[(0,h,0,w),(0,h//2,0,w//2),(0,h//2,w//2,w),(h//2,h,0,w//2),(h//2,h,w//2,w)]
  pieces=[x[:,y0:y1,x0:x1].mean((1,2))for y0,y1,x0,x1 in blocks];flat=x.reshape(n,h*w,c);arg=flat.argmax(1);pieces.append(flat.max(1))
  pooled=np.concatenate(pieces,1);out=pooled@self.params['presenceW']+self.params['presenceB']
  return out,(cache,x.shape,blocks,arg,pooled)
 def train(self,x,y,pw,nw,lr):
  logits,state=self.forward(x,True);p=sigmoid(logits);known=y>=0;truth=y==1;weight=np.where(truth,pw,nw)*known;denom=max(1.,float(weight.sum()))
  loss=-float((weight*(truth*np.log(np.maximum(p,1e-8))+(1-truth)*np.log(np.maximum(1-p,1e-8)))).sum()/denom)
  delta=(p-truth)*weight/denom;cache,shape,blocks,arg,pooled=state;n,h,w,c=shape;dp=delta@self.params['presenceW'].T;dx=np.zeros(shape,np.float32)
  for i,(y0,y1,x0,x1)in enumerate(blocks):dx[:,y0:y1,x0:x1]+=dp[:,None,None,i*c:(i+1)*c]/((y1-y0)*(x1-x0))
  flat=dx.reshape(n,h*w,c)
  np.add.at(flat,(np.arange(n)[:,None],arg,np.arange(c)[None,:]),dp[:,5*c:6*c])
  grads={'presenceW':pooled.T@delta,'presenceB':delta.sum(0)}
  for i in reversed(range(len(CONFIG))):
   shape,cols,mask,xh,inv=cache[i];du=dx*mask;ax=(0,1,2);grads[f'g{i}']=(du*xh).sum(ax);grads[f'r{i}']=du.sum(ax);dxh=du*self.params[f'g{i}'];m=float(np.prod(dxh.shape[:3]))
   dz=(inv/m)*(m*dxh-dxh.sum(ax)-xh*(dxh*xh).sum(ax));bn,oh,ow,oc=dz.shape;dz=dz.reshape(-1,oc);wgt=self.params[f'w{i}']
   grads[f'w{i}']=(cols.T@dz).reshape(wgt.shape);grads[f'b{i}']=dz.sum(0)
   dc=(dz@wgt.reshape(-1,oc).T).reshape(bn,oh,ow,3,3,shape[3]);dxp=np.zeros((shape[0],shape[1]+2,shape[2]+2,shape[3]),np.float32);stride=CONFIG[i][0]
   for ky in range(3):
    for kx in range(3):dxp[:,ky:ky+oh*stride:stride,kx:kx+ow*stride:stride,:]+=dc[:,:,:,ky,kx,:]
   dx=dxp[:,1:-1,1:-1,:]
  self.step+=1
  for k,g in grads.items():
   if len(self.params[k].shape)>1:g=g+1e-4*self.params[k]
   self.m[k]=.9*self.m[k]+.1*g;self.v[k]=.999*self.v[k]+.001*g*g
   self.params[k]-=lr*(self.m[k]/(1-.9**self.step))/(np.sqrt(self.v[k]/(1-.999**self.step))+1e-7)
  return loss
 def snapshot(self):return ({k:v.copy()for k,v in self.params.items()},{k:[a.copy(),b.copy()]for k,(a,b)in self.net.bn.items()})
 def restore(self,state):
  self.params=state[0];self.net.params.update(self.params);self.net.bn=state[1]
 def predict(self,rows):
  predictions=[];truth=[]
  for i in range(0,len(rows),32):
   group=rows[i:i+32];x=np.stack([r[1]for r in group]).astype(np.float32)/127.5-1
   out,_=self.forward(x);predictions.append(sigmoid(out));truth.append(np.stack([r[2]for r in group]))
  return np.concatenate(predictions),np.concatenate(truth)
 def save(self,out):
  folded={}
  for i,_ in enumerate(CONFIG):
   mean,var=self.net.bn[i];scale=self.params[f'g{i}']/np.sqrt(var+1e-4)
   folded[f'w{i}']=self.params[f'w{i}']*scale;folded[f'b{i}']=(self.params[f'b{i}']-mean)*scale+self.params[f'r{i}']
  folded['headW']=self.params['presenceW'];folded['headB']=self.params['presenceB'];np.savez_compressed(out/'folded-presence.npz',**folded)
  with gzip.open(out/'verified-photo-presence.bin.gz','wb')as f:
   f.write(b'ACP1');f.write(struct.pack('>HHH',SIZE,self.params['presenceB'].size,len(CONFIG)))
   for i,(stride,outc)in enumerate(CONFIG):
    f.write(struct.pack('>HH',stride,outc))
    for k in [f'w{i}',f'b{i}']:
     v=folded[k].astype('>f4');f.write(struct.pack('>I',v.size));f.write(v.tobytes())
   for k in ['headW','headB']:
    v=folded[k].astype('>f4');f.write(struct.pack('>I',v.size));f.write(v.tobytes())
def score(q,y,threshold):
 known=y>=0;pred=q>=threshold;tp=int(np.sum(pred&(y==1)));fp=int(np.sum(pred&(y==0)));unknown=int(np.sum(pred&~known));positive=int(np.sum(y==1));negative=int(np.sum(y==0));p=tp/max(1,tp+fp);r=tp/max(1,positive)
 return dict(threshold=float(threshold),verifiedPositive=positive,verifiedNegative=negative,admittedVerified=tp+fp,admittedUnknown=unknown,correct=tp,wrong=fp,precision=p,recall=r,f1=2*p*r/max(1e-8,p+r))
def choose(q,y):
 results=[]
 for i in range(q.shape[1]):
  options=[score(q[:,i],y[:,i],t)for t in np.linspace(.05,.99,95)]
  valid=[r for r in options if r['precision']>=.8 and r['correct']>=15 and r['verifiedNegative']>=15]
  results.append(max(valid,key=lambda r:r['correct'])if valid else None)
 return results
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);p.add_argument('--epochs',type=int,default=24);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 raw=(a.source/'manifest.json').read_bytes();manifest=json.loads(raw);labels=sorted(manifest['classes']);k=len(labels)
 d=load(a.source,manifest,{'fit','selection'},labels);fit,sel=d['fit'],d['selection'];assert not {r[0]for r in fit}&{r[0]for r in sel}
 y=np.stack([r[2]for r in fit]);pos=np.sum(y==1,axis=0);neg=np.sum(y==0,axis=0);tot=np.maximum(pos+neg,1);pw=np.clip(tot/(2*np.maximum(pos,1)),.5,4).astype(np.float32);nw=np.clip(tot/(2*np.maximum(neg,1)),.5,4).astype(np.float32)
 print('source fit images',len(fit),'selection',len(sel),'explicit positive',pos.tolist(),'explicit negative',neg.tolist(),flush=True)
 net=Model(k);best=None;best_score=-1;history=[]
 for epoch in range(a.epochs):
  order=RNG.permutation(len(fit));loss=[]
  for start in range(0,len(fit),24):
   group=[fit[i]for i in order[start:start+24]];x=np.stack([r[1]for r in group]).astype(np.float32)/127.5-1;y=np.stack([r[2]for r in group]);flip=RNG.random(len(x))<.5;x[flip]=x[flip,:,::-1,:]
   x=np.clip(x*RNG.uniform(.90,1.10,(len(x),1,1,1)).astype(np.float32)+RNG.uniform(-.08,.08,(len(x),1,1,1)).astype(np.float32),-1,1)
   loss.append(net.train(x,y,pw,nw,.0012*max(.25,1-epoch/a.epochs)))
  if epoch%2==0 or epoch+1==a.epochs:
   q,y=net.predict(sel);c=choose(q,y);macro=np.mean([score(q[:,i],y[:,i],.5)['f1']for i in range(k)]);qualified=sum(x is not None for x in c);criterion=qualified+float(macro)/2
   history.append({'epoch':epoch+1,'fitLoss':float(np.mean(loss)),'selectionQualifiedClasses':qualified,'selectionMacroF1AtHalf':float(macro)})
   print(history[-1],flush=True)
   if criterion>best_score:best_score=criterion;best=net.snapshot()
  else:print('epoch',epoch+1,'fitLoss',float(np.mean(loss)),flush=True)
 net.restore(best);q,y=net.predict(sel);chosen=choose(q,y);selected={labels[i]:v for i,v in enumerate(chosen)if v is not None};net.save(a.out)
 receipt={'schema':'asterion.control.original-verified-photo-presence-assessment/1','originalSource':manifest['originalSource'],'sourceManifestSha256':hashlib.sha256(raw).hexdigest(),'originalAnnotationSha256':manifest['originalAnnotationSha256'],'sourceClassIds':labels,'classLabels':[manifest['classes'][k]for k in labels],'architecture':CONFIG,'fitImages':len(fit),'selectionImages':len(sel),'selection':selected,'history':history,'unknownLabelsUsedAsNegative':False,'heldParametersUpdated':False,'externalModel':False,'localizationEstablished':False,'generalVisualQualified':False,'modelSha256':hashlib.sha256((a.out/'verified-photo-presence.bin.gz').read_bytes()).hexdigest()}
 (a.out/'selection-frozen.json').write_text(json.dumps(receipt,sort_keys=True,indent=2));print('selection frozen',selected,flush=True)
 if not selected:print('No classes qualified on selection; held remains unopened.',flush=True);return
 held=load(a.source,manifest,{'held'},labels)['held'];assert not ({r[0]for r in held}&({r[0]for r in fit}|{r[0]for r in sel}))
 q,y=net.predict(held);assessment={}
 for i,label in enumerate(labels):
  if label not in selected:continue
  r=score(q[:,i],y[:,i],selected[label]['threshold']);assessment[label]={'held':r,'qualified':r['precision']>=.8 and r['correct']>=15 and r['verifiedNegative']>=15}
 receipt.update(held=assessment,heldImages=len(held),selectionFrozenBeforeHeldRead=True);(a.out/'assessment.json').write_text(json.dumps(receipt,sort_keys=True,indent=2));print(json.dumps(receipt),flush=True)
if __name__=='__main__':main()
