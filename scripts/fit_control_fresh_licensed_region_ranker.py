#!/usr/bin/env python3
"""Train a native candidate region discriminator from fresh verified annotated
photo crops, using the existing owned convolutional representation and local
gradient/spatial chroma, not an external pretrained model. Fit/selection are
distinct whole original photographs; reserved source is inaccessible to fit.
One explicit frozen selection gate precedes any independently reserved photos.
Compare the existing validated prior ranker on the same incoming crops.
"""
import argparse,json,pathlib,hashlib,time,subprocess
import numpy as np
from numpy.lib.stride_tricks import sliding_window_view
from sklearn.linear_model import LogisticRegression
from sklearn.neural_network import MLPClassifier

def sha(b):return hashlib.sha256(b).hexdigest()
def write(p,v):p.write_text(json.dumps(v,indent=2,sort_keys=True))
def read(p):return json.loads(p.read_bytes())
def norm_rows(x):
    return x/np.maximum(np.linalg.norm(x.astype(np.float64),axis=1,keepdims=True),1e-12).astype(np.float32)
def load_representation(assets):
    m=read(assets/'original-narrative-encoder-runtime.json');raw=(assets/'original-narrative-encoder.f32').read_bytes();assert sha(raw)==m['packedModelSha256']
    def tensor(k):
        q=m['tensors'][k];data=raw[q['offsetBytes']:q['offsetBytes']+q['bytes']];assert sha(data)==q['sha256'];return np.frombuffer(data,dtype='<f4').reshape(q['shape']).copy()
    layers=[(tensor('w'+str(i)).reshape(-1,tensor('b'+str(i)).size),tensor('b'+str(i)),2 if i<3 else 1)for i in range(5)]
    prior=read(assets/'owned-supervised-scene-candidate.json');assessment=read(assets/'owned-supervised-scene-candidate-assessment.json')
    old=read(assets/'original-expanded-relation-region-pooled-assessment.json');old_raw=(assets/'original-expanded-relation-region-pooled.f32').read_bytes();assert sha(old_raw)==old['weightsSha256']
    w=np.frombuffer(old_raw,dtype='<f4');assert old['sourceClassIds']==prior['classIds'];k=len(prior['classIds']);return m,layers,prior,assessment,w[:288*k].reshape(288,k).copy(),w[288*k:].copy()
def pooled_forward(rgb,layers):
    x=rgb.astype(np.float32)/np.float32(127.5)-np.float32(1.)
    for w,b,stride in layers:
        p=np.pad(x,((0,0),(1,1),(1,1),(0,0)))
        v=sliding_window_view(p,(3,3),axis=(1,2))[:,::stride,::stride].transpose(0,1,2,4,5,3);oh,ow=v.shape[1:3]
        cols=np.ascontiguousarray(v).reshape(-1,w.shape[0]);x=np.maximum((cols@w+b).reshape(len(rgb),oh,ow,-1),0)
    _,h,w,c=x.shape
    blocks=[(0,h,0,w),(0,h//2,0,w//2),(0,h//2,w//2,w),(h//2,h,0,w//2),(h//2,h,w//2,w)]
    return np.concatenate([x[:,a:b,d:e,:].mean(axis=(1,2),dtype=np.float32)for a,b,d,e in blocks]+[x.max(axis=(1,2))],axis=1)
def local_gradient_colour(rgb):
    x=rgb.astype(np.float64)/255.;gray=(x[:,:,0]*.299+x[:,:,1]*.587+x[:,:,2]*.114)
    dx=gray[1:-1,2:]-gray[1:-1,:-2];dy=gray[2:,1:-1]-gray[:-2,1:-1];strength=np.hypot(dx,dy)
    direction=np.mod(np.arctan2(dy,dx),np.pi)*9./np.pi;bin0=np.floor(direction).astype(np.int32)%9;frac=direction-np.floor(direction)
    yy,xx=np.mgrid[1:95,1:95];cell=(yy//16*6+xx//16)*9
    hog=np.zeros(324,np.float32);np.add.at(hog,cell.ravel()+bin0.ravel(),(strength*(1-frac)).astype(np.float32).ravel());np.add.at(hog,cell.ravel()+((bin0+1)%9).ravel(),(strength*frac).astype(np.float32).ravel())
    hog=norm_rows(hog.reshape(36,9)).reshape(1,-1);hog=norm_rows(hog).ravel()
    edge=np.zeros((96,96),np.float64);edge[1:-1,1:-1]=strength
    col=[]
    for y in range(4):
        for z in range(4):
            a=x[y*24:(y+1)*24,z*24:(z+1)*24,:];mean=a.mean(axis=(0,1));var=np.maximum(0,(a*a).mean(axis=(0,1))-mean*mean)
            col.extend(mean);col.extend(np.sqrt(var));col.append((a.max(axis=2)-a.min(axis=2)).mean());col.append(edge[y*24:(y+1)*24,z*24:(z+1)*24].mean())
    col=norm_rows(np.asarray(col,np.float32).reshape(1,-1)).ravel()
    return norm_rows(np.concatenate([hog,col])[None,:]).ravel()
def features(source,assets,representation,only=None):
    meta=read(source/'crop-metadata.json');manifest=read(source/'manifest.json');data=np.memmap(source/'crops.bin',mode='r',dtype=np.uint8).reshape(-1,96,96,3);assert sha((source/'crops.bin').read_bytes())==manifest['rasterBytesSha256'];assert sha((source/'crop-metadata.json').read_bytes())==manifest['metadataSha256']
    assert len(meta)==len({r['id']for r in meta});meta=[r for r in meta if only is None or r['partition']==only];assert meta;out=[];old=[]
    m,layers,prior,assessment,old_w,old_b=representation
    for i in range(0,len(meta),12):
        rows=meta[i:i+12];batch=np.asarray([data[r['cropIndex']]for r in rows],dtype=np.uint8)
        for r,v in zip(rows,batch):assert r['rasterSha256']==sha(v.tobytes())
        pooled=pooled_forward(batch,layers);baseline=pooled@old_w+old_b
        local=np.asarray([local_gradient_colour(im)for im in batch],np.float32);normalized=norm_rows(pooled);x=np.concatenate([normalized,local],axis=1);out.append(x)
        old.append(prior_logits(x,baseline,prior))
        if (i+12)%120==0 or i+12>=len(meta):print('actual source-region descriptors',min(i+12,len(meta)),'/',len(meta),flush=True)
    return meta,np.concatenate(out),np.concatenate(old)
def prior_logits(x,base,prior):
    decode=lambda k:np.asarray(prior[k],np.uint32).view(np.float32)
    width=prior['width'];hidden=prior['hidden'];raw=np.concatenate([x,base],axis=1)[:,:width]
    a=(raw-decode('meanBits'))*decode('inverseStdBits');w=decode('weightBits');p=hidden*width
    h=np.maximum(a@w[:p].reshape(hidden,width).T+w[p:p+hidden],0)
    start=p+hidden;last=start+hidden*len(prior['classIds']);return h@w[start:last].reshape(len(prior['classIds']),hidden).T+w[last:]
def prior_probabilities(logits):
    p=np.exp(logits-logits.max(axis=1,keepdims=True)).astype(np.float32);return p/p.sum(axis=1,keepdims=True,dtype=np.float32)
def metrics(scores,labels,classes):
    # Positive target annotation ranking only. This does not establish that
    # every other enrolled class is absent from the source crop.
    keys={c:i for i,c in enumerate(classes)};ids=np.asarray([keys.get(x,-1)for x in labels]);order=np.argsort(-scores,axis=1,kind='stable')
    rank=(order==ids[:,None]);one=int(rank[:,0].sum());five=int(rank[:,:5].any(axis=1).sum());n=len(labels)
    return {'rows':n,'enrolledTargetRows':int((ids>=0).sum()),'top1':one,'top5':five,'top1Rate':one/max(n,1),'top5Rate':five/max(n,1)}
def evaluate(scores,prior,labels,classes,old):
    common=np.asarray([v in old for v in labels]);novel=~common;y=np.asarray(labels)
    out={'allCandidate':metrics(scores,labels,classes),'allPrior':metrics(prior,labels,old)}
    out.update({'commonCandidate':metrics(scores[common],y[common],classes),'commonPrior':metrics(prior[common],y[common],old),'novelCandidate':metrics(scores[novel],y[novel],classes),'novelPrior':metrics(prior[novel],y[novel],old)})
    return out
def qualified(m):
    # Preserve validated shared class ranking; extension must make an actual
    # meaningful contribution on separately labelled new region classes.
    a,b,n=m['commonCandidate'],m['commonPrior'],m['novelCandidate']
    return a['rows']>=24 and n['rows']>=24 and a['top1Rate']>=b['top1Rate'] and a['top5Rate']>=b['top5Rate'] and n['top1Rate']>=.08 and n['top5Rate']>=.28
def parity(kernel,source,meta,x,prior,classes,assets):
    if not kernel:return None
    data=np.memmap(source/'crops.bin',mode='r',dtype=np.uint8).reshape(-1,96,96,3);ids=[0,len(meta)//2,len(meta)-1];rows=[];prior_src=read(assets/'owned-supervised-scene-candidate.json')
    with subprocess.Popen([str(kernel),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as proc:
        for i in ids:
            r=meta[i];rgb=data[r['cropIndex']].tobytes();request={'operation':'cognition.vision.metric_descriptor','rgb96':list(rgb),'grant':{'memoryBytes':128<<20}}
            proc.stdin.write(json.dumps(request,separators=(',',':'))+'\n');proc.stdin.flush();res=json.loads(proc.stdout.readline());assert res['ok'];d=res['result'];assert d['rasterSha256']==r['rasterSha256'];native=np.asarray(d['pooled']+d['local'],np.float32);pn=prior_logits(native[None,:],np.asarray(d['baselineLogits'],np.float32)[None,:],prior_src)[0]
            rows.append({'actualOriginalSourceGroup':r['id'],'actualSourceCropSha256':r['rasterSha256'],'maximumDescriptorAbsoluteDifference':float(np.max(np.abs(native-x[i]))),'descriptorCosineAgreement':float(np.dot(native,x[i])/(np.linalg.norm(native)*np.linalg.norm(x[i]))),'priorTop1Agreement':bool(np.argmax(pn)==np.argmax(prior[i]))})
    return {'nativeKernelSha256':sha(kernel.read_bytes()),'sourceFitSelectionOnlyParityRows':rows,'compatible':all(v['maximumDescriptorAbsoluteDifference']<.01 and v['descriptorCosineAgreement']>.999 and v['priorTop1Agreement']for v in rows)}
def fit(args):
    m,layers,prior,assessment,old_w,old_b=rep=load_representation(args.assets);meta,x,old=features(args.source,args.assets,rep);classes=read(args.source/'manifest.json')['classIds'];old_classes=prior['classIds'];fit=np.asarray([r['partition']=='fit'for r in meta]);select=~fit;ids=np.asarray([r['classId']for r in meta]);assert all(r['partition']in ('fit','selection')for r in meta)
    fit_ids={r['id']for r,f in zip(meta,fit)if f};select_ids={r['id']for r,f in zip(meta,select)if f};assert fit_ids.isdisjoint(select_ids)
    classes=[c for c in classes if sum((ids==c)&fit)>=6 and sum((ids==c)&select)>=3]
    assert len(classes)>=20
    admitted=np.isin(ids,classes);fit&=admitted;select&=admitted
    y=np.asarray([classes.index(c)if c in classes else -1 for c in ids]);trials=[]
    # A frozen prior score vector is evidence, not an external label. The
    # source-supervised head may learn to retain inherited class strength
    # while correcting recurring confusions and discriminating new classes.
    # The original parameters never update. Select between independent new
    # descriptor-only and prior-context discrimination on fresh validation.
    for stacked in [False,True]:
        raw=np.concatenate([x,prior_probabilities(old)],axis=1)if stacked else x
        mean=raw[fit].mean(axis=0).astype(np.float32);inv=(1./np.maximum(raw[fit].std(axis=0),.005)).astype(np.float32);z=(raw-mean)*inv
        for C in [.008,.04,.2]:
            start=time.monotonic();model=LogisticRegression(C=C,max_iter=180,class_weight='balanced',solver='lbfgs',random_state=20261226).fit(z[fit],y[fit]);w=model.coef_.T.astype(np.float32);b=model.intercept_.astype(np.float32);scores=z[select]@w+b;res=evaluate(scores,old[select],ids[select],classes,old_classes);trials.append((res,'linear',C,[w,b],mean,inv,stacked));print('selection',stacked,C,res,'seconds',round(time.monotonic()-start,1),flush=True)
        if stacked:
            start=time.monotonic();mlp=MLPClassifier(hidden_layer_sizes=(96,),activation='relu',solver='adam',alpha=.05,max_iter=100,batch_size=64,learning_rate_init=.001,random_state=20261226,shuffle=True).fit(z[fit],y[fit])
            w1,w2=[v.astype(np.float32)for v in mlp.coefs_];b1,b2=[v.astype(np.float32)for v in mlp.intercepts_];scores=np.maximum(z[select]@w1+b1,0)@w2+b2;res=evaluate(scores,old[select],ids[select],classes,old_classes);trials.append((res,'hidden96',.05,[w1,b1,w2,b2],mean,inv,stacked));print('selection nonlinear',res,'seconds',round(time.monotonic()-start,1),flush=True)
    def score(entry):
        v=entry[0];return (qualified(v),v['commonCandidate']['top1Rate']+v['commonCandidate']['top5Rate']+v['novelCandidate']['top1Rate']+v['novelCandidate']['top5Rate'])
    trials.sort(key=score,reverse=True);selected,profile,regularization,weights,mean,inv,stacked=trials[0]
    parity_receipt=parity(args.kernel,args.source,meta,x,old,classes,args.assets)
    packed=bytearray();tensors={}
    names=['mean','inverseStd']+(['classW','classB']if profile=='linear'else['hiddenW','hiddenB','classW','classB'])
    for k,v in zip(names,[mean,inv]+weights):
        v=np.ascontiguousarray(v,dtype='<f4');data=v.tobytes();tensors[k]={'shape':list(v.shape),'offsetBytes':len(packed),'bytes':len(data),'sha256':sha(data)};packed.extend(data)
    assets=args.assets;meta_pin=sha((args.source/'crop-metadata.json').read_bytes());raster_pin=sha((args.source/'crops.bin').read_bytes());manifest={'schema':'asterion.control.fresh-licensed-original-region-discriminator/1','originalEncoderSha256':m['packedModelSha256'],'existingPriorModelSha256':assessment['nativeModelDigest'],'classIds':classes,'classNames':[next(r['className']for r in meta if r['classId']==c)for c in classes],'featureWidth':len(mean),'priorContextStacked':stacked,'profile':profile,'regularization':regularization,'tensors':tensors,'packedSha256':sha(packed),'fitSourceOriginalMetadataSha256':meta_pin,'fitSourceRasterBytesSha256':raster_pin,'fitGroups':sorted(r['id']for r,f in zip(meta,fit)if f),'selectionGroups':sorted(r['id']for r,f in zip(meta,select)if f),'originalFitCount':int(fit.sum()),'originalSelectionCount':int(select.sum()),'selection':selected,'selectionChoices':[{'profile':p,'regularization':c,'priorContextStacked':stacked,'metrics':v}for v,p,c,_,_,_,stacked in trials],'predeclaredSelectionGate':'common top1/top5 at least prior; novel top1>=.08 top5>=.28; >=24 common/novel; compatible native descriptor parity','nativeFitSelectionDescriptorParity':parity_receipt,'selectionQualified':bool(qualified(selected)and parity_receipt is not None and parity_receipt['compatible']),'heldOpened':False,'originalUnknownClassAbsenceNotEstablished':True,'objectDetectionEstablished':False,'generalVisualQualified':False,'externalModel':False}
    args.out.mkdir(parents=True,exist_ok=True);(args.out/'weights.f32').write_bytes(packed);write(args.out/'frozen-manifest.json',manifest);print(json.dumps({k:manifest[k]for k in ['profile','originalFitCount','originalSelectionCount','selection','nativeFitSelectionDescriptorParity','selectionQualified','packedSha256']},indent=2),flush=True)
def assess(args):
    manifest=read(args.out/'frozen-manifest.json');assert manifest['selectionQualified'] and manifest['heldOpened']is False,'Reserved originals not authorized without selection qualification'
    raw=(args.out/'weights.f32').read_bytes();assert sha(raw)==manifest['packedSha256'];t={}
    for k,v in manifest['tensors'].items():
        data=raw[v['offsetBytes']:v['offsetBytes']+v['bytes']];assert sha(data)==v['sha256'];t[k]=np.frombuffer(data,dtype='<f4').reshape(v['shape'])
    rep=load_representation(args.assets);meta,x,old=features(args.source,args.assets,rep);assert all(r['partition']=='held'for r in meta);g={r['id']for r in meta};assert g.isdisjoint(manifest['fitGroups'])and g.isdisjoint(manifest['selectionGroups'])
    raw=np.concatenate([x,prior_probabilities(old)],axis=1)if manifest['priorContextStacked']else x;z=(raw-t['mean'])*t['inverseStd'];h=z if manifest['profile']=='linear'else np.maximum(z@t['hiddenW']+t['hiddenB'],0);scores=h@t['classW']+t['classB'];ids=np.asarray([r['classId']for r in meta]);valid=np.isin(ids,manifest['classIds']);res=evaluate(scores[valid],old[valid],ids[valid],manifest['classIds'],rep[2]['classIds']);q=qualified(res)
    report={'schema':'asterion.control.fresh-original-held-region-discriminator-assessment/1','frozenCandidateSha256':manifest['packedSha256'],'actualHeldOriginalSourceMetadataSha256':sha((args.source/'crop-metadata.json').read_bytes()),'actualHeldOriginalRasterBytesSha256':sha((args.source/'crops.bin').read_bytes()),'actualHeldSourceGroups':len(g),'actualHeldEnrolledCrops':int(valid.sum()),'heldGroupDisjointFromFitAndSelection':True,'heldParametersUpdated':False,'actualHeldComparativeMetrics':res,'qualifiedAnnotatedRegionCandidateRanking':q,'automaticActivationAuthorized':False,'objectDetectionEstablished':False,'generalVisualQualified':False,'externalModel':False};write(args.out/'assessment.json',report);print(json.dumps(report,indent=2),flush=True)
def main():
    p=argparse.ArgumentParser();p.add_argument('--assets',type=pathlib.Path,required=True);p.add_argument('--source',type=pathlib.Path,required=True);p.add_argument('--out',type=pathlib.Path,required=True);p.add_argument('--kernel',type=pathlib.Path);p.add_argument('--assess-frozen',action='store_true');a=p.parse_args()
    return assess(a)if a.assess_frozen else fit(a)
if __name__=='__main__':main()
