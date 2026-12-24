#!/usr/bin/env python3
"""Train an owned full-image detector solely on original photo annotations.
No pretrained weights or external inference. A dedicated objectness/local-
ization branch replaces failed crop-only sliding-window recognition.
"""
import argparse,collections,hashlib,json,math,os,pathlib,struct,gzip
os.environ.setdefault("OPENBLAS_NUM_THREADS","4")
import numpy as np
from PIL import Image
SIZE=96;GRID=12;ANCHORS=3
CONFIG=[(2,8),(2,16),(2,24),(1,32),(1,32)]
RNG=np.random.default_rng(20261224)
def sha(b):return hashlib.sha256(b).hexdigest()
def sigmoid(x):return 1/(1+np.exp(-np.clip(x,-24,24)))
def letterbox(arr):
 h,w=arr.shape[:2];scale=min(SIZE/w,SIZE/h);nw=max(1,int(round(w*scale)));nh=max(1,int(round(h*scale)));left=(SIZE-nw)//2;top=(SIZE-nh)//2
 xs=np.clip((np.arange(nw,dtype=np.float32)+.5)*w/nw-.5,0,w-1);ys=np.clip((np.arange(nh,dtype=np.float32)+.5)*h/nh-.5,0,h-1)
 x0=xs.astype(np.int32);y0=ys.astype(np.int32);x1=np.minimum(x0+1,w-1);y1=np.minimum(y0+1,h-1);dx=(xs-x0).astype(np.float32)[None,:,None];dy=(ys-y0).astype(np.float32)[:,None,None]
 a=arr[y0[:,None],x0[None,:]].astype(np.float32);b=arr[y0[:,None],x1[None,:]].astype(np.float32);c=arr[y1[:,None],x0[None,:]].astype(np.float32);d=arr[y1[:,None],x1[None,:]].astype(np.float32)
 resized=((a*(1-dx)+b*dx)*(1-dy)+(c*(1-dx)+d*dx)*dy)/127.5-1
 x=np.zeros((SIZE,SIZE,3),np.float32);x[top:top+nh,left:left+nw]=resized
 return x,(nw,nh,left,top)
def to_frame(box,transform):
 w,h,l,t=transform;return np.array([(l+box[0]*w)/SIZE,(t+box[1]*h)/SIZE,(l+box[2]*w)/SIZE,(t+box[3]*h)/SIZE],np.float32)
def from_frame(box,transform):
 w,h,l,t=transform;return np.clip([(box[0]*SIZE-l)/w,(box[1]*SIZE-t)/h,(box[2]*SIZE-l)/w,(box[3]*SIZE-t)/h],0,1)
def iou(a,b):
 x=max(0,min(a[2],b[2])-max(a[0],b[0]));y=max(0,min(a[3],b[3])-max(a[1],b[1]));it=x*y;aa=(a[2]-a[0])*(a[3]-a[1]);bb=(b[2]-b[0])*(b[3]-b[1]);return it/max(1e-8,aa+bb-it)
def load(source,manifest,labels,allowed):
 index={name:i for i,name in enumerate(labels)};data=collections.defaultdict(list)
 for i,(id,r)in enumerate(sorted(manifest["records"].items())):
  if r["partition"] not in allowed:continue
  arr=np.asarray(Image.open(source/"images"/(id+".jpg")).convert("RGB"));x,transform=letterbox(arr);truth=[];train=[]
  for a in r["annotations"]:
   if a["label"] not in index:continue
   b=to_frame(a["box"],transform);label=index[a["label"]]
   truth.append((label,a["box"]))
   if min(b[2]-b[0],b[3]-b[1])*SIZE>=1.5:train.append((label,b))
  data[r["partition"]].append((id,x,transform,truth,train))
  if (i+1)%300==0:print("prepared full source images",i+1,flush=True)
 return data
def anchors_fit(fit):
 sizes=np.array([[b[2]-b[0],b[3]-b[1]]for row in fit for _,b in row[4]],np.float32)
 logs=np.log(np.maximum(sizes,1e-4));order=np.argsort(logs.sum(1));centers=logs[order[[len(order)//6,len(order)//2,len(order)*5//6]]].copy()
 for _ in range(50):
  assign=((logs[:,None,:]-centers[None,:,:])**2).sum(2).argmin(1)
  new=np.stack([logs[assign==i].mean(0) if np.any(assign==i)else centers[i]for i in range(ANCHORS)])
  if np.max(np.abs(new-centers))<1e-6:break
  centers=new
 return np.exp(centers)
def targets(rows,anchors,flip):
 n=len(rows);obj=np.zeros((n,GRID,GRID,ANCHORS),np.float32);cls=np.zeros_like(obj,dtype=np.int32);box=np.zeros((*obj.shape,4),np.float32)
 collisions=0
 for i,row in enumerate(rows):
  items=sorted(row[4],key=lambda q:float((q[1][2]-q[1][0])*(q[1][3]-q[1][1])),reverse=True)
  for label,stored in items:
   b=stored.copy()
   if flip[i]:b[0],b[2]=1-stored[2],1-stored[0]
   w,h=b[2]-b[0],b[3]-b[1];cx,cy=(b[0]+b[2])*.5,(b[1]+b[3])*.5
   dx,dy=min(GRID-1,int(cx*GRID)),min(GRID-1,int(cy*GRID))
   order=np.argsort(((np.log(anchors)-np.log([w,h]))**2).sum(1));slot=next((k for k in order if not obj[i,dy,dx,k]),None)
   if slot is None:collisions+=1;continue
   obj[i,dy,dx,slot]=1;cls[i,dy,dx,slot]=label;box[i,dy,dx,slot]=[cx*GRID-dx,cy*GRID-dy,math.log(w/anchors[slot,0]),math.log(h/anchors[slot,1])]
 return obj,cls,box,collisions
class Net:
 def __init__(self,k,anchors):
  self.k=k;self.anchors=anchors;self.params={};self.bn={};inc=3
  for i,(stride,outc)in enumerate(CONFIG):
   self.params[f"w{i}"]=RNG.standard_normal((3,3,inc,outc)).astype(np.float32)*np.float32(math.sqrt(2/(9*inc)))
   self.params[f"b{i}"]=np.zeros(outc,np.float32);self.params[f"g{i}"]=np.ones(outc,np.float32);self.params[f"r{i}"]=np.zeros(outc,np.float32)
   self.bn[i]=[np.zeros(outc,np.float32),np.ones(outc,np.float32)];inc=outc
  self.params["headW"]=RNG.standard_normal((inc,ANCHORS*(1+k+4))).astype(np.float32)*np.float32(.08)
  self.params["headB"]=np.zeros(ANCHORS*(1+k+4),np.float32)
  for a in range(ANCHORS):self.params["headB"][a*(1+k+4)]=-2.2
  self.m={k:np.zeros_like(v)for k,v in self.params.items()};self.v={k:np.zeros_like(v)for k,v in self.params.items()};self.step=0
 def conv(self,x,i,training):
  stride,outc=CONFIG[i];n,h,w,c=x.shape;xp=np.pad(x,((0,0),(1,1),(1,1),(0,0)))
  view=np.lib.stride_tricks.sliding_window_view(xp,(3,3),axis=(1,2))[:,::stride,::stride].transpose(0,1,2,4,5,3)
  oh,ow=view.shape[1:3];cols=np.ascontiguousarray(view).reshape(n*oh*ow,9*c);weight=self.params[f"w{i}"].reshape(9*c,-1);z=(cols@weight+self.params[f"b{i}"]).reshape(n,oh,ow,outc)
  if training:
   mu=z.mean((0,1,2));var=z.var((0,1,2));self.bn[i][0]=.9*self.bn[i][0]+.1*mu;self.bn[i][1]=.9*self.bn[i][1]+.1*var
  else:mu,var=self.bn[i]
  inv=1/np.sqrt(var+1e-4);xh=(z-mu)*inv;u=xh*self.params[f"g{i}"]+self.params[f"r{i}"];mask=u>0
  return np.maximum(u,0),(x.shape,cols,mask,xh,inv)
 def forward(self,x,training=False):
  cache=[]
  for i in range(len(CONFIG)):x,c=self.conv(x,i,training);cache.append(c)
  spatial=x.shape;flat=x.reshape(-1,x.shape[-1]);out=(flat@self.params["headW"]+self.params["headB"]).reshape(x.shape[0],GRID,GRID,ANCHORS,1+self.k+4)
  return out,(cache,spatial,flat)
 def train(self,x,obj,cls,box,class_weights,lr):
  out,state=self.forward(x,True);n=max(1,float(obj.sum()));neg=max(1.,float(obj.size-n));weight=np.where(obj>0,1.0,min(.3,3*n/neg)).astype(np.float32)
  p=sigmoid(out[...,0]);loss=-float((weight*(obj*np.log(np.maximum(p,1e-8))+(1-obj)*np.log(np.maximum(1-p,1e-8)))).sum()/n)
  grad=np.zeros_like(out);grad[...,0]=(p-obj)*weight/n
  positive=obj>0
  if np.any(positive):
   logits=out[...,1:1+self.k][positive];logits=logits-logits.max(1,keepdims=True);probs=np.exp(logits);probs/=probs.sum(1,keepdims=True)
   labels=cls[positive];cw=class_weights[labels];loss-=float((np.log(np.maximum(probs[np.arange(len(labels)),labels],1e-8))*cw).sum()/n)
   probs[np.arange(len(labels)),labels]-=1;grad[...,1:1+self.k][positive]=probs*cw[:,None]/n
   raw=out[...,1+self.k:][positive];xy=sigmoid(raw[:,:2]);delta=np.concatenate([xy,raw[:,2:]],1)-box[positive];loss+=float((delta*delta).sum()/n)
   gd=2*delta/n;gd[:,:2]*=xy*(1-xy);grad[...,1+self.k:][positive]=gd
  cache,shape,flat=state;grads={};dy=grad.reshape(-1,self.params["headB"].size);grads["headW"]=flat.T@dy;grads["headB"]=dy.sum(0);dx=(dy@self.params["headW"].T).reshape(shape)
  for i in reversed(range(len(CONFIG))):
   shape,cols,mask,xh,inv=cache[i];du=dx*mask;ax=(0,1,2);grads[f"g{i}"]=(du*xh).sum(ax);grads[f"r{i}"]=du.sum(ax);dxh=du*self.params[f"g{i}"];m=float(np.prod(dxh.shape[:3]))
   dz=(inv/m)*(m*dxh-dxh.sum(ax)-xh*(dxh*xh).sum(ax));bn,oh,ow,oc=dz.shape;dz=dz.reshape(-1,oc);w=self.params[f"w{i}"]
   grads[f"w{i}"]=(cols.T@dz).reshape(w.shape);grads[f"b{i}"]=dz.sum(0);dc=(dz@w.reshape(-1,oc).T).reshape(bn,oh,ow,3,3,shape[3])
   dxp=np.zeros((shape[0],shape[1]+2,shape[2]+2,shape[3]),np.float32);stride=CONFIG[i][0]
   for ky in range(3):
    for kx in range(3):dxp[:,ky:ky+oh*stride:stride,kx:kx+ow*stride:stride,:]+=dc[:,:,:,ky,kx,:]
   dx=dxp[:,1:-1,1:-1,:]
  self.step+=1
  for k,g in grads.items():
   if k.startswith("w")or k=="headW":g=g+5e-5*self.params[k]
   self.m[k]=.9*self.m[k]+.1*g;self.v[k]=.999*self.v[k]+.001*(g*g);self.params[k]-=lr*(self.m[k]/(1-.9**self.step))/(np.sqrt(self.v[k]/(1-.999**self.step))+1e-7)
  return loss
 def candidates(self,row,raw):
  obj=sigmoid(raw[...,0]);cls=raw[...,1:1+self.k];cls=np.exp(cls-cls.max(-1,keepdims=True));cls/=cls.sum(-1,keepdims=True);labels=cls.argmax(-1);scores=obj*cls.max(-1);box=raw[...,1+self.k:];pred=[]
  for y,x,a in np.argwhere(scores>=.015):
   off=sigmoid(box[y,x,a,:2]);wh=self.anchors[a]*np.exp(np.clip(box[y,x,a,2:],-3,3));cx=(x+off[0])/GRID;cy=(y+off[1])/GRID
   b=from_frame([cx-wh[0]/2,cy-wh[1]/2,cx+wh[0]/2,cy+wh[1]/2],row[2])
   if b[2]<=b[0]or b[3]<=b[1]:continue
   pred.append((int(labels[y,x,a]),float(scores[y,x,a]),b))
  retained=[]
  for p in sorted(pred,key=lambda q:-q[1]):
   if not any(r[0]==p[0]and iou(p[2],r[2])>.45 for r in retained):retained.append(p)
  return retained
 def predict_rows(self,rows,batch=24):
  result=[]
  for i in range(0,len(rows),batch):
   group=rows[i:i+batch];raw,_=self.forward(np.stack([r[1]for r in group]))
   result.extend((r[0],r[3],self.candidates(r,o))for r,o in zip(group,raw))
  return result
def score(rows,threshold):
 admitted=0;good=0;truth_count=0;images=0
 for _,truth,pred in rows:
  truth_count+=len(truth);used=set()
  for label,confidence,b in pred:
   if confidence<threshold:continue
   admitted+=1;options=[(iou(b,tb),i)for i,(tl,tb)in enumerate(truth)if label==tl and i not in used]
   if options and max(options)[0]>=.5:used.add(max(options)[1]);good+=1
  if used:images+=1
 precision=good/admitted if admitted else 0;recall=good/truth_count if truth_count else 0;f1=2*precision*recall/max(1e-8,precision+recall)
 return {"threshold":float(threshold),"images":len(rows),"admitted":admitted,"annotatedMatches":good,"annotatedTargetBoxes":truth_count,"annotatedMatchPrecision":precision,"annotatedRecall":recall,"f1":f1,"imagesWithMatch":images}
def main():
 p=argparse.ArgumentParser();p.add_argument("source",type=pathlib.Path);p.add_argument("out",type=pathlib.Path);p.add_argument("--epochs",type=int,default=30);p.add_argument("--prior-held-manifest",type=pathlib.Path);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 raw=(a.source/"manifest.json").read_bytes();manifest=json.loads(raw);labels=sorted(manifest["classes"]);data=load(a.source,manifest,labels,{"fit","selection"});fit,sel=(data[k]for k in ["fit","selection"])
 assert not set(x[0]for x in fit)&set(x[0]for x in sel)
 anchors=anchors_fit(fit);counts=collections.Counter(k for row in fit for k,b in row[4]);cw=np.array([math.sqrt(sum(counts.values())/(len(labels)*max(1,counts[i])))for i in range(len(labels))],np.float32);cw=np.clip(cw,.5,3)
 net=Net(len(labels),anchors);best=-1;weights=None;running=None;history=[]
 print("source images",[(k,len(v))for k,v in data.items()],"fit boxes",counts,"anchors",anchors.tolist(),flush=True)
 for epoch in range(a.epochs):
  order=RNG.permutation(len(fit));losses=[]
  for start in range(0,len(order),24):
   group=[fit[i]for i in order[start:start+24]];x=np.stack([r[1]for r in group]);flip=RNG.random(len(x))<.5;x[flip]=x[flip,:,::-1,:]
   x=np.clip(x*RNG.uniform(.85,1.15,(len(x),1,1,1)).astype(np.float32)+RNG.uniform(-.12,.12,(len(x),1,1,1)).astype(np.float32),-1,1)
   obj,cls,box,_=targets(group,anchors,flip);losses.append(net.train(x,obj,cls,box,cw,np.float32(.0015*max(.25,1-epoch/a.epochs))))
  if epoch%2==0 or epoch+1==a.epochs:
   predictions=net.predict_rows(sel);choices=[score(predictions,t)for t in [.03,.05,.08,.12,.18,.25,.35,.5,.65,.8]];choice=max(choices,key=lambda r:r["f1"])
   history.append({"epoch":epoch+1,"fitLoss":float(np.mean(losses)),"selection":choice});print("epoch",epoch+1,"loss",round(float(np.mean(losses)),3),"selection",choice,flush=True)
   if choice["f1"]>best:best=choice["f1"];weights={k:v.copy()for k,v in net.params.items()};running={k:[a.copy(),b.copy()]for k,(a,b)in net.bn.items()}
  else:print("epoch",epoch+1,"loss",round(float(np.mean(losses)),3),flush=True)
 net.params=weights;net.bn=running;pred=net.predict_rows(sel);choices=[score(pred,float(t))for t in np.linspace(.02,.95,94)]
 calibrated=[r for r in choices if r["annotatedMatchPrecision"]>=.7 and r["annotatedMatches"]>=20];selection=max(calibrated,key=lambda r:r["annotatedMatches"])if calibrated else max(choices,key=lambda r:r["f1"])
 threshold=selection["threshold"];print("selection frozen",selection,flush=True)
 # Held photos stay entirely unopened by the fitting/selection loops above.
 held=load(a.source,manifest,labels,{"held"})["held"];assert not set(x[0]for x in fit)&set(x[0]for x in held) and not set(x[0]for x in sel)&set(x[0]for x in held);held_pred=net.predict_rows(held);held_result=score(held_pred,threshold);fresh=None
 if a.prior_held_manifest:
  old=json.loads(a.prior_held_manifest.read_bytes());old_ids={id for id,r in old["records"].items()if r["partition"]=="held"}
  fresh=score([row for row in held_pred if row[0]not in old_ids],threshold)
 folded={}
 for i,(stride,outc)in enumerate(CONFIG):
  mu,var=net.bn[i];scale=net.params[f"g{i}"]/np.sqrt(var+1e-4);folded[f"w{i}"]=net.params[f"w{i}"]*scale;folded[f"b{i}"]=(net.params[f"b{i}"]-mu)*scale+net.params[f"r{i}"]
 folded["headW"]=net.params["headW"];folded["headB"]=net.params["headB"]
 with gzip.open(a.out/"original-photo-detector.bin.gz","wb")as f:
  f.write(b"ACD1");f.write(struct.pack(">HHHH",SIZE,GRID,ANCHORS,len(labels)));f.write(struct.pack(">H",len(CONFIG)))
  for v in anchors.astype(">f4").flat:f.write(struct.pack(">f",float(v)))
  for i,(stride,outc)in enumerate(CONFIG):
   f.write(struct.pack(">HH",stride,outc))
   for key in [f"w{i}",f"b{i}"]:
    v=folded[key].astype(">f4");f.write(struct.pack(">I",v.size));f.write(v.tobytes())
  for key in ["headW","headB"]:
   v=folded[key].astype(">f4");f.write(struct.pack(">I",v.size));f.write(v.tobytes())
 qualified=selection["annotatedMatchPrecision"]>=.7 and held_result["annotatedMatchPrecision"]>=.7 and held_result["annotatedMatches"]>=20
 receipt={"schema":"asterion.control.original-photo-detector-assessment/1","originalSource":manifest["originalSource"],"originalAnnotationSha256":manifest["originalAnnotationSha256"],"sourceManifestSha256":sha(raw),
 "fitImages":len(fit),"selectionImages":len(sel),"heldImages":len(held),"fitOriginalTargetBoxes":sum(counts.values()),"sourceClassIds":labels,"classLabels":[manifest["classes"][x]for x in labels],
 "selection":selection,"held":held_result,"freshHeld":fresh,"history":history,"wholeSceneCandidateQualified":qualified,"heldParametersUpdated":False,"heldBoxesUsedToProposeWindows":False,"originalAnnotationsMayBeIncomplete":True,"externalModel":False,"generalVisualQualified":False,
 "weightSha256":sha((a.out/"original-photo-detector.bin.gz").read_bytes()),"weightBytes":(a.out/"original-photo-detector.bin.gz").stat().st_size,"anchors":anchors.tolist(),"architecture":CONFIG}
 (a.out/"assessment.json").write_text(json.dumps(receipt,sort_keys=True,indent=2));np.savez_compressed(a.out/"folded-weights.npz",**folded);print(json.dumps({k:receipt[k]for k in ["fitImages","selection","held","freshHeld","wholeSceneCandidateQualified"]}),flush=True)
if __name__=="__main__":main()
