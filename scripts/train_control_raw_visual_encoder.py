#!/usr/bin/env python3
"""Train a new owned convolutional visual encoder end to end from exact
original source pixels. No pretrained weights, external model, or existing
pooled feature vectors. Independent source groups are opened after freeze.
"""
import argparse,hashlib,json,pathlib,time
import numpy as np
from PIL import Image
from numpy.lib.stride_tricks import sliding_window_view

def sha(x):return hashlib.sha256(x).hexdigest()
def read_rows(root,extent,partition,class_order=None):
    m=json.loads((root/'crop-metadata.json').read_bytes()); manifest=json.loads((root/'manifest.json').read_bytes()); class_ids=class_order or manifest['classIds']; data=np.memmap(root/'crops.bin',mode='r',dtype=np.uint8).reshape(-1,96,96,3)
    selected=[r for r in m if r.get('partition')==partition or (r.get('partition') is None and set(manifest['partitions'])=={partition})];assert selected
    x=[];y=[];groups=[]
    for r in selected:
        raw=data[r['cropIndex']];assert sha(raw.tobytes())==r['rasterSha256'];x.append(np.asarray(Image.fromarray(raw).resize((extent,extent),Image.Resampling.BILINEAR)));y.append(class_ids.index(r['classId']));groups.append(r['id'])
    assert len(set(groups))==len(groups)
    return np.asarray(x,dtype=np.uint8),np.asarray(y,dtype=np.int64),groups,class_ids

def conv(x,w,b):
    B,H,W,C=x.shape;p=np.pad(x,((0,0),(1,1),(1,1),(0,0)))
    tiles=sliding_window_view(p,(3,3),axis=(1,2))[:,::2,::2].transpose(0,1,2,4,5,3);oh,ow=tiles.shape[1:3];cols=np.ascontiguousarray(tiles).reshape(-1,9*C)
    z=(cols@w+b).reshape(B,oh,ow,-1);y=np.maximum(z,0);return y,(x.shape,cols,z)

def conv_back(d,cache,w):
    (B,H,W,C),cols,z=cache;oh,ow=z.shape[1:3];grad=(d*(z>0)).reshape(-1,w.shape[1]);dw=cols.T@grad;db=grad.sum(axis=0);dc=(grad@w.T).reshape(B,oh,ow,3,3,C);dp=np.zeros((B,H+2,W+2,C),dtype=np.float32)
    for ky in range(3):
        for kx in range(3):dp[:,ky:ky+2*oh:2,kx:kx+2*ow:2,:]+=dc[:,:,:,ky,kx,:]
    return dp[:,1:-1,1:-1,:],dw,db

def pool(x):
    B,H,W,C=x.shape;blocks=[(0,H,0,W),(0,H//2,0,W//2),(0,H//2,W//2,W),(H//2,H,0,W//2),(H//2,H,W//2,W)];means=[x[:,y0:y1,x0:x1,:].mean(axis=(1,2))for y0,y1,x0,x1 in blocks];flat=x.reshape(B,H*W,C);idx=flat.argmax(axis=1);maximum=np.take_along_axis(flat,idx[:,None,:],axis=1)[:,0,:];return np.concatenate(means+[maximum],axis=1),(x.shape,blocks,idx)

def pool_back(d,cache):
    (B,H,W,C),blocks,idx=cache;out=np.zeros((B,H,W,C),dtype=np.float32)
    for i,(y0,y1,x0,x1)in enumerate(blocks):out[:,y0:y1,x0:x1,:]+=d[:,None,None,i*C:(i+1)*C]/((y1-y0)*(x1-x0))
    flat=out.reshape(B,H*W,C);np.add.at(flat,(np.arange(B)[:,None],idx,np.arange(C)[None,:]),d[:,5*C:6*C]);return out

def forward(x,t):
    a,c0=conv(x,t['w0'],t['b0']);a,c1=conv(a,t['w1'],t['b1']);a,c2=conv(a,t['w2'],t['b2']);p,cp=pool(a);z=p@t['hiddenW']+t['hiddenB'];h=np.maximum(z,0);logits=h@t['classW']+t['classB'];return logits,(c0,c1,c2,cp,p,z,h)

def gradients(d,cache,t):
    c0,c1,c2,cp,p,z,h=cache;g={};g['classW']=h.T@d;g['classB']=d.sum(axis=0);dh=(d@t['classW'].T)*(z>0);g['hiddenW']=p.T@dh;g['hiddenB']=dh.sum(axis=0);da=pool_back(dh@t['hiddenW'].T,cp);da,g['w2'],g['b2']=conv_back(da,c2,t['w2']);da,g['w1'],g['b1']=conv_back(da,c1,t['w1']);_,g['w0'],g['b0']=conv_back(da,c0,t['w0']);return g

def metric(x,y,t,batch):
    top1=top5=0
    for i in range(0,len(y),batch):
        raw=x[i:i+batch].astype(np.float32)/127.5-1;score,_=forward(raw,t);order=np.argsort(-score,axis=1);actual=y[i:i+batch];top1+=int((order[:,0]==actual).sum());top5+=int((order[:,:5]==actual[:,None]).any(axis=1).sum())
    return {'rows':len(y),'top1':top1,'top5':top5}

def assess_frozen(a):
    manifest=json.loads((a.out/'frozen-manifest.json').read_bytes());raw=(a.out/'weights.f32').read_bytes();assert sha(raw)==manifest['packedSha256'] and manifest['heldOpened']is False
    t={}
    for key,v in manifest['tensors'].items():
        data=raw[v['offsetBytes']:v['offsetBytes']+v['bytes']];assert sha(data)==v['sha256'];t[key]=np.frombuffer(data,dtype='<f4').reshape(v['shape'])
    groups=manifest['originalFitGroups'];classes=manifest['classIds'];extent=manifest['inputExtent'];selection_source=a.selection or a.source;selection_data=None
    if 'selection' in json.loads((selection_source/'manifest.json').read_bytes())['partitions']:
        selection,sy,sg,sc=read_rows(selection_source,extent,'selection',classes);assert set(groups).isdisjoint(sg);selection_data=metric(selection,sy,t,a.batch)
    else:sg=[]
    held,hy,hg,hc=read_rows(a.held,extent,'held',classes);assert set(groups).isdisjoint(hg)and set(sg).isdisjoint(hg)
    result={'frozenModelSha256':manifest['packedSha256'],'actualOriginalFitRows':len(groups),'selection':selection_data,'held':metric(held,hy,t,a.batch),'heldParametersUpdated':False,'candidateActivated':False,'objectDetectionEstablished':False,'sceneMeaningEstablished':False,'externalModel':False};(a.out/'assessment.json').write_text(json.dumps(result,indent=2));print(json.dumps(result),flush=True)

def main():
    p=argparse.ArgumentParser();p.add_argument('--source',type=pathlib.Path,required=True);p.add_argument('--held',type=pathlib.Path,required=True);p.add_argument('--out',type=pathlib.Path,required=True);p.add_argument('--epochs',type=int,default=24);p.add_argument('--batch',type=int,default=48);p.add_argument('--assess-frozen',action='store_true');p.add_argument('--extra-fit',type=pathlib.Path);p.add_argument('--selection',type=pathlib.Path);p.add_argument('--fit-only',action='store_true');p.add_argument('--widths',default='16,32,48');p.add_argument('--hidden',type=int,default=128);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True);
    if a.assess_frozen:return assess_frozen(a)
    rng=np.random.default_rng(20261224);extent=48
    x,y,groups,classes=read_rows(a.source,extent,'fit');fit_sources=[{'metadataSha256':sha((a.source/'crop-metadata.json').read_bytes()),'rasterBytesSha256':sha((a.source/'crops.bin').read_bytes()),'rows':len(y)}]
    if a.extra_fit:
        xx,yy,gg,_=read_rows(a.extra_fit,extent,'fit',classes);assert set(groups).isdisjoint(gg);x=np.concatenate([x,xx]);y=np.concatenate([y,yy]);groups+=gg;fit_sources.append({'metadataSha256':sha((a.extra_fit/'crop-metadata.json').read_bytes()),'rasterBytesSha256':sha((a.extra_fit/'crops.bin').read_bytes()),'rows':len(yy)})
    widths=[int(v)for v in a.widths.split(',')];assert len(widths)==3 and min(widths)>0 and a.hidden>0;t={}
    for i,(in_c,out_c) in enumerate(zip([3]+widths[:-1],widths)):t['w'+str(i)]=(rng.standard_normal((9*in_c,out_c))*np.sqrt(2/(9*in_c))).astype(np.float32);t['b'+str(i)]=np.zeros(out_c,np.float32)
    t['hiddenW']=(rng.standard_normal((6*widths[-1],a.hidden))*np.sqrt(2/(6*widths[-1]))).astype(np.float32);t['hiddenB']=np.zeros(a.hidden,np.float32);t['classW']=(rng.standard_normal((a.hidden,len(classes)))*np.sqrt(2/a.hidden)).astype(np.float32);t['classB']=np.zeros(len(classes),np.float32)
    first={k:np.zeros_like(v)for k,v in t.items()};second={k:np.zeros_like(v)for k,v in t.items()};step=0;progress=[]
    print('actual original fit raw crops',len(y),'classes',len(classes),'trainable parameters',sum(v.size for v in t.values()),flush=True)
    for e in range(a.epochs):
        start=time.monotonic();correct=0;loss=0.;indices=rng.permutation(len(y))
        for i in range(0,len(y),a.batch):
            idx=indices[i:i+a.batch];raw=x[idx].astype(np.float32)/127.5-1.;flip=rng.random(len(idx))<.5;raw[flip]=raw[flip,:,::-1,:];labels=y[idx];score,cache=forward(raw,t);prob=np.exp(score-score.max(axis=1,keepdims=True));prob/=prob.sum(axis=1,keepdims=True);correct+=int((score.argmax(axis=1)==labels).sum());loss-=float(np.log(prob[np.arange(len(idx)),labels].clip(1e-10)).sum());prob[np.arange(len(idx)),labels]-=1;g=gradients(prob/len(idx),cache,t);step+=1
            for name in t:
                dw=g[name]+np.float32(0.0001)*t[name];first[name]=.9*first[name]+.1*dw;second[name]=.999*second[name]+.001*dw*dw;t[name]-=np.float32(.0015)*(first[name]/(1-.9**step))/(np.sqrt(second[name]/(1-.999**step))+1e-8)
        row={'epoch':e+1,'actualOnlineFitCorrect':correct,'actualFitRows':len(y),'meanLoss':loss/len(y),'seconds':round(time.monotonic()-start,2)};progress.append(row);print(json.dumps(row),flush=True)
    # Freeze all source-trained floating point weights before opening either
    # independent evaluation source. The raw tensors support native replay.
    raw=bytearray();tensors={}
    for name,value in t.items():
        value=np.ascontiguousarray(value,dtype='<f4');data=value.tobytes();tensors[name]={'shape':list(value.shape),'offsetBytes':len(raw),'bytes':len(data),'sha256':sha(data)};raw.extend(data)
    (a.out/'weights.f32').write_bytes(raw);manifest={'schema':'asterion.control.owned-raw-visual-encoder/1','inputExtent':extent,'classIds':classes,'tensors':tensors,'packedSha256':sha(raw),'originalFitGroups':groups,'architecture':{'channels':widths,'hiddenWidth':a.hidden},'originalFitSources':fit_sources,'fitMetadataSha256':sha((a.source/'crop-metadata.json').read_bytes()),'fitRasterBytesSha256':sha((a.source/'crops.bin').read_bytes()),'trainingEpochs':a.epochs,'externalModel':False,'heldOpened':False};(a.out/'frozen-manifest.json').write_text(json.dumps(manifest,indent=2));(a.out/'fit-progress.json').write_text(json.dumps(progress));print('owned raw visual encoder frozen',manifest['packedSha256'],flush=True)
    if not a.fit_only:assess_frozen(a)
if __name__=='__main__':main()
