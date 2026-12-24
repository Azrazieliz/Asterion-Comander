#!/usr/bin/env python3
"""Fine-tune an owned source-trained full-frame image encoder jointly with
a source-trained text projection. Original human narratives supervise
retrieval; independently held original images remain unopened until
selection is frozen. Durable per-epoch checkpoint permits exact resumption."""
import argparse,pathlib,json,math,hashlib,copy,numpy as np
import train_original_photo_detector as conv
from fit_original_visual_narrative_alignment import FEATURES,EMBED,source_rows,text_matrix,unit,softmax,candidate_sets,assess,quality,visual
RNG=np.random.default_rng(20261224)
def sha(b):return hashlib.sha256(b).hexdigest()
class Joint:
 def __init__(self,k,weights):
  self.net=conv.Net(k,np.ones((3,2),np.float32))
  for i,_ in enumerate(conv.CONFIG):
   self.net.params[f'w{i}']=weights[f'w{i}'].copy();self.net.params[f'b{i}']=weights[f'b{i}'].copy();self.net.params[f'g{i}'][:]=math.sqrt(1.0001);self.net.params[f'r{i}'][:]=0;self.net.bn[i][0][:]=0;self.net.bn[i][1][:]=1
  self.params={k:v for k,v in self.net.params.items()if k not in ('headW','headB')}
  c=conv.CONFIG[-1][1];self.params['imageW']=RNG.normal(0,.1,(6*c,EMBED)).astype(np.float32);self.params['textW']=RNG.normal(0,.1,(FEATURES,EMBED)).astype(np.float32)
  self.m={k:np.zeros_like(v)for k,v in self.params.items()};self.v={k:np.zeros_like(v)for k,v in self.params.items()};self.step=0
 def forward(self,x,t,training=False):
  cache=[]
  for i in range(len(conv.CONFIG)):x,z=self.net.conv(x,i,training);cache.append(z)
  n,h,w,c=x.shape;blocks=[(0,h,0,w),(0,h//2,0,w//2),(0,h//2,w//2,w),(h//2,h,0,w//2),(h//2,h,w//2,w)]
  pieces=[x[:,y0:y1,x0:x1].mean((1,2))for y0,y1,x0,x1 in blocks];flat=x.reshape(n,h*w,c);arg=flat.argmax(1);pieces.append(flat.max(1));pooled=np.concatenate(pieces,1)
  a,an=unit(pooled@self.params['imageW']);b,bn=unit(t@self.params['textW'])
  return a,b,(cache,x.shape,blocks,arg,pooled,an,bn)
 def train(self,x,t,lr):
  a,b,state=self.forward(x,t,True);logits=a@b.T/.10;n=len(x);eye=np.eye(n,dtype=np.float32);pa=softmax(logits);pb=softmax(logits.T)
  loss=-float((np.log(np.maximum(pa.diagonal(),1e-8)).sum()+np.log(np.maximum(pb.diagonal(),1e-8)).sum())/(2*n))
  delta=(pa-eye+pb.T-eye)/(2*n*.10);da=delta@b;db=delta.T@a;cache,shape,blocks,arg,pooled,an,bn=state
  da=(da-a*np.sum(da*a,axis=1,keepdims=True))/an;db=(db-b*np.sum(db*b,axis=1,keepdims=True))/bn
  grads={'imageW':pooled.T@da,'textW':t.T@db};dp=da@self.params['imageW'].T;n,h,w,c=shape;dx=np.zeros(shape,np.float32)
  for i,(y0,y1,x0,x1)in enumerate(blocks):dx[:,y0:y1,x0:x1]+=dp[:,None,None,i*c:(i+1)*c]/((y1-y0)*(x1-x0))
  flat=dx.reshape(n,h*w,c);np.add.at(flat,(np.arange(n)[:,None],arg,np.arange(c)[None,:]),dp[:,5*c:6*c])
  for i in reversed(range(len(conv.CONFIG))):
   shape,cols,mask,xh,inv=cache[i];du=dx*mask;ax=(0,1,2);grads[f'g{i}']=(du*xh).sum(ax);grads[f'r{i}']=du.sum(ax);dxh=du*self.params[f'g{i}'];m=float(np.prod(dxh.shape[:3]))
   dz=(inv/m)*(m*dxh-dxh.sum(ax)-xh*(dxh*xh).sum(ax));bn,oh,ow,oc=dz.shape;dz=dz.reshape(-1,oc);wgt=self.params[f'w{i}'];grads[f'w{i}']=(cols.T@dz).reshape(wgt.shape);grads[f'b{i}']=dz.sum(0)
   dc=(dz@wgt.reshape(-1,oc).T).reshape(bn,oh,ow,3,3,shape[3]);dxp=np.zeros((shape[0],shape[1]+2,shape[2]+2,shape[3]),np.float32);stride=conv.CONFIG[i][0]
   for ky in range(3):
    for kx in range(3):dxp[:,ky:ky+oh*stride:stride,kx:kx+ow*stride:stride,:]+=dc[:,:,:,ky,kx,:]
   dx=dxp[:,1:-1,1:-1,:]
  self.step+=1
  for k,g in grads.items():
   if len(self.params[k].shape)>1:g=g+1e-4*self.params[k]
   self.m[k]=.9*self.m[k]+.1*g;self.v[k]=.999*self.v[k]+.001*g*g
   rate=lr if k in ('imageW','textW')else lr*.35
   self.params[k]-=rate*(self.m[k]/(1-.9**self.step))/(np.sqrt(self.v[k]/(1-.999**self.step))+1e-7)
  return loss
 def snapshot(self):return ({k:v.copy()for k,v in self.params.items()},{k:[a.copy(),b.copy()]for k,(a,b)in self.net.bn.items()})
 def restore(self,state):
  self.params=state[0];self.net.params.update(self.params);self.net.bn=state[1]
 def predict(self,rows,t):
  a=[];b=[]
  for i in range(0,len(rows),32):
   x=np.stack([r[2]for r in rows[i:i+32]]).astype(np.float32)/127.5-1
   u,v,_=self.forward(x,t[i:i+32]);a.append(u);b.append(v)
  return np.concatenate(a),np.concatenate(b)
 def checkpoint(self,p,epoch,best,best_score,history,source_sha):
  arrays={}
  for k,v in self.params.items():arrays['p:'+k]=v;arrays['m:'+k]=self.m[k];arrays['v:'+k]=self.v[k]
  for i,(a,b)in self.net.bn.items():arrays[f'bn:{i}:a']=a;arrays[f'bn:{i}:b']=b
  for k,v in best[0].items():arrays['best:'+k]=v
  for i,(a,b)in best[1].items():arrays[f'bestbn:{i}:a']=a;arrays[f'bestbn:{i}:b']=b
  meta={'epoch':epoch,'step':self.step,'bestScore':best_score,'history':history,'sourceManifestSha256':source_sha,'rng':RNG.bit_generator.state}
  arrays['meta']=np.frombuffer(json.dumps(meta,sort_keys=True).encode(),dtype=np.uint8)
  temp=p.with_suffix('.tmp')
  with temp.open('wb')as f:np.savez_compressed(f,**arrays)
  temp.replace(p)
 def resume(self,p,source_sha):
  f=np.load(p,allow_pickle=False);meta=json.loads(f['meta'].tobytes());assert meta['sourceManifestSha256']==source_sha
  for k in self.params:self.params[k][...]=f['p:'+k];self.m[k][...]=f['m:'+k];self.v[k][...]=f['v:'+k]
  for i in self.net.bn:self.net.bn[i]=[f[f'bn:{i}:a'],f[f'bn:{i}:b']]
  best=({k:f['best:'+k]for k in self.params},{i:[f[f'bestbn:{i}:a'],f[f'bestbn:{i}:b']]for i in self.net.bn});self.step=meta['step'];RNG.bit_generator.state=meta['rng']
  return meta['epoch'],best,meta['bestScore'],meta['history']
 def artifact(self,out,idf):
  folded={}
  for i,_ in enumerate(conv.CONFIG):
   mean,var=self.net.bn[i];scale=self.params[f'g{i}']/np.sqrt(var+1e-4);folded[f'w{i}']=self.params[f'w{i}']*scale;folded[f'b{i}']=(self.params[f'b{i}']-mean)*scale+self.params[f'r{i}']
  folded.update(imageW=self.params['imageW'],textW=self.params['textW'],idf=idf);np.savez_compressed(out/'alignment-joint.npz',**folded)
def main():
 p=argparse.ArgumentParser();p.add_argument('source',type=pathlib.Path);p.add_argument('encoder',type=pathlib.Path);p.add_argument('prior_alignment',type=pathlib.Path);p.add_argument('validation',type=pathlib.Path);p.add_argument('test',type=pathlib.Path);p.add_argument('out',type=pathlib.Path);p.add_argument('--epochs',type=int,default=16);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 raw=(a.source/'manifest.json').read_bytes();source_sha=sha(raw);manifest=json.loads(raw);receipt=json.loads((a.encoder/'assessment.json').read_bytes());conv.CONFIG=[tuple(v)for v in receipt['architecture']];weights=np.load(a.encoder/'folded-presence.npz')
 def captions(path,parts):
  allowed={id for id,r in manifest['records'].items()if r['partition'] in parts};found={}
  for line in path.open():
   row=json.loads(line);id=str(row.get('image_id'));caption=row.get('caption')
   if id in allowed and isinstance(caption,str)and caption.strip()and id not in found:found[id]=caption
  return found
 vt=captions(a.validation,{'fit','selection'});data=source_rows(a.source,manifest,vt,{'fit','selection'});fit=[r for r in data if r[1]=='fit'];sel=[r for r in data if r[1]=='selection'];del data
 if len(fit)<1000 or len(sel)<100:raise ValueError('insufficient expanded source overlap')
 t,idf=text_matrix(fit);st,_=text_matrix(sel,idf);sets=candidate_sets(sel)
 old=np.load(a.prior_alignment/'alignment.npz');oldnet=Joint(len(receipt['sourceClassIds']),weights).net
 def baseline(rows,sets):
  x=visual(rows,oldnet);x=(x-old['mean'])/old['sd'];tt,_=text_matrix(rows,old['idf']);u,_=unit(x@old['imageW']);v,_=unit(tt@old['textW']);return assess(u,v,sets)
 baseline_selection=baseline(sel,sets);print('expanded fit',len(fit),'fresh selection',len(sel),'prior selection alignment',baseline_selection,flush=True)
 net=Joint(len(receipt['sourceClassIds']),weights);checkpoint=a.out/'checkpoint.npz';start=0;best=None;best_score=-1;history=[]
 if checkpoint.exists():start,best,best_score,history=net.resume(checkpoint,source_sha);print('resumed exact fit at epoch',start,flush=True)
 for epoch in range(start,a.epochs):
  order=RNG.permutation(len(fit));loss=[]
  for start in range(0,len(fit),48):
   ix=order[start:start+48];rows=[fit[i]for i in ix];x=np.stack([r[2]for r in rows]).astype(np.float32)/127.5-1;flip=RNG.random(len(x))<.5;x[flip]=x[flip,:,::-1,:]
   x=np.clip(x*RNG.uniform(.92,1.08,(len(x),1,1,1)).astype(np.float32)+RNG.uniform(-.05,.05,(len(x),1,1,1)).astype(np.float32),-1,1)
   loss.append(net.train(x,t[ix],.0009*max(.3,1-epoch/a.epochs)))
  candidate=assess(*net.predict(sel,st),sets);score=quality(candidate);history.append({'epoch':epoch+1,'fitLoss':float(np.mean(loss)),'selection':candidate})
  print(history[-1],flush=True)
  if score>best_score:best_score=score;best=net.snapshot()
  net.checkpoint(checkpoint,epoch+1,best,best_score,history,source_sha)
 net.restore(best);selection=assess(*net.predict(sel,st),sets);net.artifact(a.out,idf)
 frozen={'schema':'asterion.control.expanded-original-visual-narrative-alignment/1','originalSource':manifest['originalSource'],'sourceManifestSha256':source_sha,'fitImageEncoderSha256':receipt['modelSha256'],'validationCaptionSha256':sha(a.validation.read_bytes()),'fitPairs':len(fit),'selectionPairs':len(sel),'selectionBaseline':baseline_selection,'selection':selection,'candidateProfile':'actual paired original human narrative, nine disjoint source photo distractors prioritizing shared verified classes, deterministic hash order','externalModel':False,'groundedGeneralMeaningEstablished':False,'heldParametersUpdated':False,'history':history}
 (a.out/'selection-frozen.json').write_text(json.dumps(frozen,sort_keys=True,indent=2));print('selection frozen',selection,flush=True)
 held=source_rows(a.source,manifest,captions(a.test,{'held'}),{'held'});ht,_=text_matrix(held,idf);sets=candidate_sets(held);assert not ({r[0]for r in fit}|{r[0]for r in sel})&{r[0]for r in held}
 prior=baseline(held,sets);candidate=assess(*net.predict(held,ht),sets)
 qualified=all(candidate[d]['top1']>prior[d]['top1']and candidate[d]['top1']/candidate[d]['examples']>=.30 for d in candidate)
 result={**frozen,'testCaptionSha256':sha(a.test.read_bytes()),'heldPairs':len(held),'heldBaseline':prior,'held':candidate,'qualified':qualified,'modelSha256':sha((a.out/'alignment-joint.npz').read_bytes()),'heldOpenedAfterSelectionFrozen':True}
 (a.out/'assessment.json').write_text(json.dumps(result,sort_keys=True,indent=2));print(json.dumps(result),flush=True)
if __name__=='__main__':main()
