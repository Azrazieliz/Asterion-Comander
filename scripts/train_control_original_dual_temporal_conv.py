"""Numerical fitting of the owned acoustic TCN on exact native fit-only
original human features. No external weights, held evaluation or calibration.
Independent native Rust inference implements the same parameter layout.
Recovered from the pre-reset source mechanism; model weights are not restored.
"""
import argparse,hashlib,json,os,pathlib
import numpy as np
D,H=99,96
DILATIONS=(1,2,4,8)
OFFSETS=(-2,-1,0,1)
def sha(path):
 with open(path,'rb')as f:return hashlib.file_digest(f,'sha256').hexdigest()
def fail(msg):raise ValueError(msg)
def atomic(path,data):
 tmp=path.with_suffix(path.suffix+'.tmp')
 with open(tmp,'wb')as f:f.write(data);f.flush();os.fsync(f.fileno())
 if path.exists():fail('checkpoint path already exists')
 os.replace(tmp,path)
def logsum(x):
 mx=x.max(axis=1,keepdims=True)
 return x-mx-np.log(np.exp(x-mx).sum(axis=1,keepdims=True))
def ctc(logits,ids,boundary=None):
 n,c=logits.shape;ids=np.asarray(ids,dtype=np.int32)
 if not len(ids)or n<len(ids)+np.sum(ids[1:]==ids[:-1]):fail('source lacks sufficient observed CTC frames')
 lp=logsum(logits.astype(np.float64));s=np.zeros(2*len(ids)+1,np.int32);s[1::2]=ids
 m=len(s);a=np.full((n,m),-np.inf);a[0,:2]=lp[0,s[:2]]
 skip=np.zeros(m,bool);skip[2:]=(s[2:]!=0)&(s[2:]!=s[:-2])
 for t in range(1,n):
  prev=a[t-1];one=np.r_[-np.inf,prev[:-1]];two=np.r_[-np.inf,-np.inf,prev[:-2]]
  a[t]=lp[t,s]+np.logaddexp(np.logaddexp(prev,one),np.where(skip,two,-np.inf))
 z=np.logaddexp(a[-1,-1],a[-1,-2]);b=np.full((n,m),-np.inf);b[-1,-2:]=0
 for t in range(n-2,-1,-1):
  future=b[t+1]+lp[t+1,s];one=np.r_[future[1:],-np.inf];two=np.r_[future[2:],-np.inf,-np.inf]
  b[t]=np.logaddexp(np.logaddexp(future,one),np.where(np.r_[skip[2:],False,False],two,-np.inf))
 if not np.isfinite(z):fail('invalid source CTC partition')
 post=np.exp(a+b-z)
 if np.max(np.abs(post.sum(axis=1)-1))>1e-5:fail('CTC posterior does not reconcile')
 grad=np.exp(lp);np.add.at(grad,(np.arange(n)[:,None],s[None,:]),-post)
 boundary_rows=post[:,1::2][:,ids==boundary].copy() if boundary is not None else np.zeros((n,0))
 return -z/len(ids),(grad/len(ids)).astype(np.float32),boundary_rows
def agreement(lc,lp,cb,pb,ci,pi):
 # Match the SAME original word-boundary ordinal in grapheme and phone labels.
 # CTC posterior occupancy is inferred from real frames, not supplied timings.
 # A disagreement yields no target; overlap is a source-specific soft witness.
 gc=np.zeros_like(lc);gp=np.zeros_like(lp)
 if cb.shape!=pb.shape or cb.shape[1]==0:return 0.,gc,gp,0
 char_log=logsum(lc.astype(np.float64));phone_log=logsum(lp.astype(np.float64))
 char_prob=np.exp(char_log);phone_prob=np.exp(phone_log);loss=0.;used=0
 for a,b in zip(cb.T,pb.T):
  if a.sum()<1e-8 or b.sum()<1e-8:continue
  a=a/a.sum();b=b/b.sum()
  consensus=np.sqrt(a*b);overlap=consensus.sum()
  if overlap<.25:continue
  # The magnitude is evidence-dependent: independent uncertain paths exert a
  # smaller correction, and entirely incompatible timing paths are retained.
  w=consensus*(overlap/max(cb.shape[1],1))
  gc+=((char_prob*w[:,None])).astype(np.float32);gc[:,ci]-=w.astype(np.float32)
  gp+=((phone_prob*w[:,None])).astype(np.float32);gp[:,pi]-=w.astype(np.float32)
  loss-=float((w*(char_log[:,ci]+phone_log[:,pi])).sum());used+=1
 return loss,gc,gp,used
def offset_slices(n,off):
 if abs(off)>=n:return slice(0,0),slice(0,0)
 return (slice(0,n-off),slice(off,n)) if off>=0 else (slice(-off,n),slice(0,n+off))
class Network:
 def __init__(self,c,p,seed):
  rng=np.random.default_rng(seed)
  def weights(n,m):return rng.uniform(-np.sqrt(6/(n+m)),np.sqrt(6/(n+m)),(n,m)).astype(np.float32)
  self.p=[weights(D,H),np.zeros(H,np.float32)]
  for _ in DILATIONS:self.p += [rng.uniform(-.25,.25,(4,H)).astype(np.float32),weights(H,H),np.zeros(H,np.float32)]
  self.p += [weights(H,c),np.zeros(c,np.float32),weights(H,p),np.zeros(p,np.float32)]
  self.p[-3][0]=-.5;self.p[-1][0]=-.5
  self.m=[np.zeros_like(p)for p in self.p];self.v=[np.zeros_like(p)for p in self.p];self.step=0
 def forward(self,x,mask):
  h=np.tanh(x@self.p[0]+self.p[1])*mask;cache=[h];n=h.shape[1];bidx=2
  for d in DILATIONS:
   dw,w,b=self.p[bidx:bidx+3];dep=np.zeros_like(h)
   for k,o in enumerate(OFFSETS):
    dst,src=offset_slices(n,o*d);dep[:,dst]+=h[:,src]*dw[k]
   r=np.tanh(dep@w+b)*mask;cache.append((h,dep,r))
   h=(h+.5*r)*mask;bidx+=3
  return h@self.p[-4]+self.p[-3],h@self.p[-2]+self.p[-1],h,cache
 def back(self,x,h,cache,mask,gc,gp):
  g=[np.zeros_like(p)for p in self.p];flat=lambda a:a.reshape(-1,a.shape[-1]);gc=gc*mask;gp=gp*mask
  g[-4]=flat(h).T@flat(gc);g[-3]=flat(gc).sum(axis=0);g[-2]=flat(h).T@flat(gp);g[-1]=flat(gp).sum(axis=0)
  dh=gc@self.p[-4].T+gp@self.p[-2].T;n=x.shape[1]
  for i in reversed(range(len(DILATIONS))):
   prev,dep,r=cache[i+1];idx=2+3*i;dw,w,b=self.p[idx:idx+3]
   dr=.5*dh*(1-r*r)*mask;g[idx+1]=flat(dep).T@flat(dr);g[idx+2]=flat(dr).sum(axis=0);dd=dr@w.T;back=dh.copy()*mask
   for k,o in enumerate(OFFSETS):
    dst,src=offset_slices(n,o*DILATIONS[i]);g[idx][k]=np.sum(dd[:,dst]*prev[:,src],axis=(0,1));back[:,src]+=dd[:,dst]*dw[k]
   dh=back*mask
  dh=dh*(1-cache[0]*cache[0])*mask;g[0]=flat(x).T@flat(dh);g[1]=flat(dh).sum(axis=0);return g
 def update(self,g,lr):
  self.step+=1
  norm=np.sqrt(sum(float(np.sum(x.astype(np.float64)**2))for x in g))
  if not np.isfinite(norm):fail('nonfinite native numerical optimizer gradient')
  clip=min(1.,5/max(norm,1e-12))
  for i,v in enumerate(g):
   v=v*clip;self.m[i]=.9*self.m[i]+.1*v;self.v[i]=.999*self.v[i]+.001*v*v
   self.p[i]-=lr*(self.m[i]/(1-.9**self.step))/(np.sqrt(self.v[i]/(1-.999**self.step))+1e-8)
  return norm
def checkpoint(output,model,manifest_pin,epoch,cursor,seen,loss,alignment):
 path=output/f'epoch-{epoch:03}-batch-{cursor:05}-step-{model.step:08}.npz';tmp=path.with_suffix('.tmp')
 with open(tmp,'wb')as f:
  np.savez(f,**{f'p{i}':v for i,v in enumerate(model.p)},**{f'm{i}':v for i,v in enumerate(model.m)},**{f'v{i}':v for i,v in enumerate(model.v)},metadata=np.array(json.dumps(dict(featureManifestSha256=manifest_pin,epoch=epoch,cursor=cursor,step=model.step,seen=seen,loss=loss,alignment=alignment))))
  f.flush();os.fsync(f.fileno())
 if path.exists():fail('checkpoint already exists')
 os.replace(tmp,path)
 receipt=dict(schema='asterion.control.dual-temporal-conv-fit-checkpoint/1',checkpoint=path.name,sha256=sha(path),featureManifestSha256=manifest_pin,epoch=epoch,batchCursor=cursor,optimizerUpdates=model.step,actualSourceVisits=seen,actualSummedLoss=loss,sourceAlignment=alignment,recognitionAcquired=False)
 atomic(path.with_suffix('.json'),json.dumps(receipt).encode());print(json.dumps(receipt),flush=True)
def main():
 ap=argparse.ArgumentParser();ap.add_argument('manifest',type=pathlib.Path);ap.add_argument('manifest_pin');ap.add_argument('features',type=pathlib.Path);ap.add_argument('output',type=pathlib.Path);ap.add_argument('--epochs',type=int,default=5);ap.add_argument('--batch',type=int,default=6);ap.add_argument('--resume',type=pathlib.Path);ap.add_argument('--resume-pin');ap.add_argument('--alignment-weight',type=float,default=.15);a=ap.parse_args()
 if sha(a.manifest)!=a.manifest_pin:fail('changed native fit manifest')
 m=json.loads(a.manifest.read_text())
 if m['schema']!='asterion.control.original-dual-temporal-conv-fit-export/1'or m['heldEvaluationOpened']or m['heldCalibrationOpened']or m['featureContract']['width']!=D or m['featureContract']['fitOnly']is not True:fail('no exact fit-only native source evidence')
 if sha(a.features)!=m['featureSha256']or a.features.stat().st_size!=m['featureBytes']:fail('changed native fit feature bytes')
 rows=m['rows'];raw=np.memmap(a.features,dtype=np.int8,mode='r');off=0;seen_ids=set()
 if len(rows)!=m['actualOriginalSourceRows']or len(rows)<100:fail('incomplete original cohort')
 chars=['']+sorted(set(''.join(r['text']for r in rows)));phones=['']+sorted(set(''.join(r['phoneLabels']for r in rows)))
 if not(2<=len(chars)<=96 and 2<=len(phones)<=96):fail('unbounded acoustic inventory')
 cidx={v:i for i,v in enumerate(chars)};pidx={v:i for i,v in enumerate(phones)}
 for r in rows:
  if r['id']in seen_ids or r['offset']!=off or hashlib.sha256(r['text'].encode()).hexdigest()!=r['transcriptSha256']:fail('changed original-source row')
  seen_ids.add(r['id']);cnt=r['frames']*D
  if hashlib.sha256(raw[off:off+cnt].tobytes()).hexdigest()!=r['featureSha256']:fail('changed exact original native features')
  off+=cnt;r['cids']=[cidx[ch]for ch in r['text']];r['pids']=[pidx[ch]for ch in r['phoneLabels']]
  for ids in (r['cids'],r['pids']):
   if not ids or r['frames']<len(ids)+sum(x==y for x,y in zip(ids,ids[1:])):fail('insufficient observed frame label extent; no silent drop')
 if off!=len(raw):fail('unaccounted native fit bytes')
 if not 1<=a.epochs<=40 or not 1<=a.batch<=12 or not 0<=a.alignment_weight<=.5:fail('bounded acquisition grant')
 alignment={'schema':'asterion.control.same-original-word-boundary-agreement/1','weight':a.alignment_weight,'observedAlignedBoundaryVisits':0}
 output=a.output;output.mkdir(parents=True,exist_ok=True);model=Network(len(chars),len(phones),20261225);epoch0=0;cursor0=0;visits=0;loss=0.
 if a.resume:
  if not a.resume_pin or sha(a.resume)!=a.resume_pin:fail('changed optimizer checkpoint')
  with np.load(a.resume,allow_pickle=False)as data:
   meta=json.loads(str(data['metadata']));epoch0=meta['epoch'];cursor0=meta['cursor'];visits=meta['seen'];loss=meta['loss'];model.step=meta['step']
   if meta['featureManifestSha256']!=a.manifest_pin:fail('changed fit corpus during resume')
   old_alignment=meta.get('alignment',{});
   if old_alignment.get('schema')!=alignment['schema'] or old_alignment.get('weight')!=a.alignment_weight:fail('optimizer objective changed during resume')
   alignment=old_alignment
   for i,p in enumerate(model.p):
    for n,where in [('p',model.p),('m',model.m),('v',model.v)]:
     src=data[f'{n}{i}']
     if src.shape!=p.shape or not np.isfinite(src).all():fail('changed optimizer shape')
     where[i]=src.copy()
 for epoch in range(epoch0,a.epochs):
  order=sorted(range(len(rows)),key=lambda i:rows[i]['frames'])
  batches=[order[i:i+a.batch]for i in range(0,len(order),a.batch)];batches=[batches[i]for i in np.random.default_rng(20261225+epoch).permutation(len(batches))]
  start=cursor0 if epoch==epoch0 else 0
  if visits!=epoch*len(rows)+sum(len(b)for b in batches[:start]):fail('optimizer cursor disagrees with complete original row visits')
  for bi in range(start,len(batches)):
   rr=[rows[i]for i in batches[bi]];n=max(r['frames']for r in rr);x=np.zeros((len(rr),n,D),np.float32);mask=np.zeros((len(rr),n,1),np.float32)
   for j,r in enumerate(rr):
    m0=r['frames'];x[j,:m0]=raw[r['offset']:r['offset']+m0*D].reshape(m0,D).astype(np.float32)/32;mask[j,:m0]=1
   lc,lp,h,cache=model.forward(x,mask);gc=np.zeros_like(lc);gp=np.zeros_like(lp)
   for j,r in enumerate(rr):
    n0=r['frames'];ci=cidx.get(' ');pi=pidx.get('\ue0ff')
    cl,cg,cb=ctc(lc[j,:n0],r['cids'],ci);pl,pg,pb=ctc(lp[j,:n0],r['pids'],pi)
    if ci is not None and pi is not None and epoch>0 and a.alignment_weight>0:
     common,agc,agp,used=agreement(lc[j,:n0],lp[j,:n0],cb,pb,ci,pi)
     cg=cg+a.alignment_weight*agc;pg=pg+(a.alignment_weight/.35)*agp
     loss+=a.alignment_weight*common;alignment['observedAlignedBoundaryVisits']+=used
    gc[j,:n0]=cg/len(rr);gp[j,:n0]=.35*pg/len(rr);loss+=cl+.35*pl
   grad=model.back(x,h,cache,mask,gc,gp);model.update(grad,.0015/(1+.08*epoch));visits+=len(rr)
   if(bi+1)%64==0:checkpoint(output,model,a.manifest_pin,epoch,bi+1,visits,loss,alignment)
  print(json.dumps({'completedEpoch':epoch+1,'actualSourceVisits':visits,'optimizerUpdates':model.step,'meanJointOriginalCTCLoss':loss/visits,'sourceAlignment':alignment}),flush=True)
  checkpoint(output,model,a.manifest_pin,epoch+1,0,visits,loss,alignment)
 candidate=dict(schema='asterion.control.original-dual-temporal-conv/1',fit_plan_sha256=m['fitPlanSha256'],feature_manifest_sha256=a.manifest_pin,actual_source_rows=len(rows),actual_source_visits=visits,optimizer_updates=model.step,completed_epochs=a.epochs,source_alignment_objective=alignment,char_vocabulary=chars,phone_vocabulary=phones,parameters=np.concatenate([p.ravel()for p in model.p]).astype(float).tolist())
 if visits!=len(rows)*a.epochs:fail('candidate incomplete')
 dest=output/'candidate-model.json';atomic(dest,json.dumps(candidate,separators=(',',':'),ensure_ascii=False).encode())
 print(json.dumps({'state':'candidate_fitted','sha256':sha(dest),'actualSourceVisits':visits,'recognitionAcquired':False,'activationAuthorized':False}),flush=True)
if __name__=='__main__':main()
