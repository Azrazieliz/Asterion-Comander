#!/usr/bin/env python3
"""Materially new original-pixel representation learning, not another scoring
layer on the earlier failed cohort. A new small convolutional encoder starts
from random parameters and acquires a discriminative latent representation
from new licensed source crop labels using cross-entropy + supervised
contrastive gradients. Original prior remains frozen. Joint source
discriminant and novelty gate are learned only on disjoint internal fresh
fit groups; a third internal fit group calibrates fusion. Freeze every
candidate parameter and diagnostic comparator before any fresh selection
descriptors open, then assess selection once. New/old reserves untouched
unless this candidate meets the unchanged common/novel gate and actual
new-representation contribution criterion.
"""
import argparse,json,pathlib,math,time,subprocess
import numpy as np
from sklearn.linear_model import LogisticRegression
from train_control_raw_visual_encoder import forward, conv_back, pool_back
from fit_control_fresh_licensed_region_ranker import sha,read,write,load_representation,features,prior_probabilities,norm_rows,evaluate,qualified
from fit_control_prior_preserving_region_fusion import gate_context,fusion_scores,score_gate

def input48(source,meta):
    data=np.memmap(source/'crops.bin',mode='r',dtype=np.uint8).reshape(-1,96,96,3);out=[]
    for r in meta:
        rgb=data[r['cropIndex']];assert sha(rgb.tobytes())==r['rasterSha256']
        # Exact positive integer area reduction of the 96x96 original
        # letterboxed crop. This can be reproduced without PIL in native.
        p=((rgb.astype(np.uint16).reshape(48,2,48,2,3).sum(axis=(1,3))+2)//4).astype(np.uint8);out.append(p)
    return np.asarray(out)
def internal_partition(meta,classes):
    by={c:[]for c in classes}
    for i,r in enumerate(meta):
        if r['classId']in by:by[r['classId']].append(i)
    train=[];gate=[];cal=[]
    for c,rows in by.items():
        rows.sort(key=lambda i:sha(('broader-raw-internal-photo-v1:'+meta[i]['id']).encode()))
        if len(rows)<20:continue
        n=max(3,round(len(rows)*.15));gate+=rows[:n];cal+=rows[n:2*n];train+=rows[2*n:]
    groups=[{meta[i]['id']for i in g}for g in [train,gate,cal]];assert all(groups)and all(groups[i].isdisjoint(groups[j])for i in range(3)for j in range(i+1,3))
    return np.asarray(train),np.asarray(gate),np.asarray(cal),groups
def initialize(rng,widths,hidden,classes):
    t={}
    for i,(inc,outc)in enumerate(zip([3]+widths[:-1],widths)):
        t['w'+str(i)]=(rng.standard_normal((9*inc,outc))*np.sqrt(2/(9*inc))).astype(np.float32);t['b'+str(i)]=np.zeros(outc,np.float32)
    t['hiddenW']=(rng.standard_normal((6*widths[-1],hidden))*np.sqrt(2/(6*widths[-1]))).astype(np.float32);t['hiddenB']=np.zeros(hidden,np.float32)
    t['classW']=(rng.standard_normal((hidden,classes))*np.sqrt(2/hidden)).astype(np.float32);t['classB']=np.zeros(classes,np.float32)
    return t
def augment(rgb,rng):
    # Actual original crops only; no new semantic object/label synthesized.
    x=rgb.astype(np.float32)/127.5-1.;out=np.empty_like(x)
    for i in range(len(x)):
        v=x[i,:,::-1,:]if rng.random()<.5 else x[i];dy=int(rng.integers(-2,3));dx=int(rng.integers(-2,3));shift=np.zeros_like(v)
        sy0=max(0,-dy);sy1=min(48,48-dy);sx0=max(0,-dx);sx1=min(48,48-dx);shift[sy0+dy:sy1+dy,sx0+dx:sx1+dx]=v[sy0:sy1,sx0:sx1]
        contrast=float(rng.uniform(.90,1.10));brightness=float(rng.uniform(-.06,.06));out[i]=np.clip(shift*contrast+brightness,-1.,1.)
    return out
def original_hierarchy_relations(source,classes):
    # Source class hierarchy is official annotation metadata, not a model.
    # Only Subcategory edges establish taxonomy; Part is not an is-a edge.
    # The exact annotation target retains full metric supervision.
    path=source.parent/'original-annotation-class-hierarchy.json';relation=np.eye(len(classes),dtype=np.float32)
    if not path.exists():return relation,{'sourceHierarchyAvailable':False,'exactClassPositiveOnly':True}
    raw=path.read_bytes();doc=json.loads(raw);parents={}
    def walk(node,anc):
        label=node.get('LabelName');assert isinstance(label,str)
        parents.setdefault(label,set()).update(anc)
        for child in node.get('Subcategory',[]):walk(child,anc|{label})
        for part in node.get('Part',[]):walk(part,set())
    walk(doc,set());relations=[]
    for i,a in enumerate(classes):
        for j,b in enumerate(classes):
            if i!=j and (a in parents.get(b,set())or b in parents.get(a,set())):relation[i,j]=.25;relations.append([a,b])
    return relation,{'sourceHierarchyAvailable':True,'officialSourceUrl':'https://storage.googleapis.com/openimages/2018_04/bbox_labels_600_hierarchy.json','exactOriginalHierarchySha256':sha(raw),'originalHierarchyBytes':len(raw),'actualSourceAncestorClassPairCount':len(relations),'sourceAncestorPositiveWeight':.25,'partRelationshipNotTreatedAsAncestry':True,'classTargetCrossEntropyUnchanged':True}
def metric_gradient(h,labels,relation,temp=.16):
    # Supervised contrastive positive pairs require different source crops
    # sharing a verified target class. Unknown *other* annotations are not
    # claims of class absence. This learns the source region representation.
    n=len(h);norm=np.maximum(np.linalg.norm(h.astype(np.float64),axis=1,keepdims=True),1e-6).astype(np.float32);u=h/norm
    sim=(u@u.T)/np.float32(temp);positive=relation[labels[:,None],labels[None,:]].copy();np.fill_diagonal(positive,0.);mask=~np.eye(n,dtype=bool);valid=positive.sum(axis=1)>0
    if not valid.any():return 0.,np.zeros_like(h)
    sim[~mask]=-1e9;score=sim-sim.max(axis=1,keepdims=True);p=np.exp(score);p[~mask]=0.;p/=np.maximum(p.sum(axis=1,keepdims=True),1e-12)
    target=positive/np.maximum(positive.sum(axis=1,keepdims=True),1e-8);loss=-float(np.sum(target[valid]*np.log(np.maximum(p[valid],1e-12)))/valid.sum())
    ds=(p-target)/np.float32(valid.sum());ds[~valid]=0.;ds[~mask]=0.
    du=((ds+ds.T)@u)/np.float32(temp);dh=(du-u*np.sum(du*u,axis=1,keepdims=True))/norm
    return loss,dh.astype(np.float32)
def backward(d,extra,cache,t):
    c0,c1,c2,cp,p,z,h=cache;g={};g['classW']=h.T@d;g['classB']=d.sum(axis=0)
    dh=(d@t['classW'].T+extra)*(z>0);g['hiddenW']=p.T@dh;g['hiddenB']=dh.sum(axis=0)
    da=pool_back(dh@t['hiddenW'].T,cp);da,g['w2'],g['b2']=conv_back(da,c2,t['w2']);da,g['w1'],g['b1']=conv_back(da,c1,t['w1']);_,g['w0'],g['b0']=conv_back(da,c0,t['w0']);return g
def train_raw(inputs,y,train,classes,epochs,widths,hidden,seed,out,identity,relation):
    rng=np.random.default_rng(seed);t=initialize(rng,widths,hidden,len(classes));first={k:np.zeros_like(v)for k,v in t.items()};second={k:np.zeros_like(v)for k,v in t.items()}
    bins={i:train[y[train]==i]for i in range(len(classes))};assert min(map(len,bins.values()))>=4;step=0;progress=[];seen=set();start_epoch=0
    checkpoint=out/'raw-training-resume.npz'
    if checkpoint.exists():
        with np.load(checkpoint,allow_pickle=False)as q:
            state=json.loads(bytes(q['state']).decode());assert state['identity']==identity and state['epochs']==epochs and state['widths']==widths and state['hidden']==hidden and state['classes']==classes
            for k in t:
                assert q['parameter_'+k].shape==t[k].shape and q['moment1_'+k].shape==t[k].shape and q['moment2_'+k].shape==t[k].shape
                t[k]=q['parameter_'+k].copy();first[k]=q['moment1_'+k].copy();second[k]=q['moment2_'+k].copy()
            step=state['step'];start_epoch=state['completedEpochs'];rng.bit_generator.state=state['rng'];seen=set(state['visitedActualFitIndices']);progress=state['progress']
        assert 0<start_epoch<=epochs and seen.issubset(set(map(int,train)));print('resumed exact raw source training',start_epoch,'epochs',step,'updates',flush=True)

    # Four distinct source regions per class in each batch, enabling actual
    # positive supervised metric gradients. No class-specific templates.
    nclasses=min(12,len(classes));batch=nclasses*4;steps=math.ceil(len(train)/batch)
    print('new raw source parameters',sum(v.size for v in t.values()),'actual training groups',len(train),'epochs',epochs,'batch',batch,flush=True)
    for e in range(start_epoch,epochs):
        start=time.monotonic();correct=total=0;loss=metricloss=0.;class_order=rng.permutation(len(classes));off=0
        for _ in range(steps):
            if off+nclasses>len(class_order):class_order=rng.permutation(len(classes));off=0
            selected=class_order[off:off+nclasses];off+=nclasses
            ix=np.concatenate([rng.choice(bins[c],4,replace=False)for c in selected]);seen.update(map(int,ix));labels=y[ix];sample=augment(inputs[ix],rng)
            logits,cache=forward(sample,t);p=np.exp(logits-logits.max(axis=1,keepdims=True));p/=p.sum(axis=1,keepdims=True);correct+=int((logits.argmax(axis=1)==labels).sum());total+=len(ix);loss-=float(np.log(np.maximum(p[np.arange(len(ix)),labels],1e-12)).sum());cl,dh=metric_gradient(cache[-1],labels,relation);metricloss+=cl
            p[np.arange(len(ix)),labels]-=1.;g=backward(p/len(ix),np.float32(.10)*dh,cache,t);step+=1
            gnorm=np.sqrt(sum(float(np.sum(v.astype(np.float64)**2))for v in g.values()));scale=min(1.,5/max(gnorm,1e-9));lr=np.float32(.0013*(.35+.65*.5*(1+math.cos(math.pi*e/max(1,epochs-1)))))
            for k in t:
                dw=g[k]*np.float32(scale)+np.float32(.00015)*t[k];first[k]=.9*first[k]+.1*dw;second[k]=.999*second[k]+.001*dw*dw;t[k]-=lr*(first[k]/(1-.9**step))/(np.sqrt(second[k]/(1-.999**step))+1e-8)
        row={'epoch':e+1,'actualOnlineCorrect':correct,'actualSeenAugmentedCropRows':total,'uniqueActualTrainingPhotoGroupsVisited':len(seen),'meanCrossEntropy':loss/max(1,total),'meanSupervisedContrastiveLoss':metricloss/max(1,steps),'seconds':round(time.monotonic()-start,2)};progress.append(row)
        # Exact restart point includes trainable weights, optimizer moments,
        # source identity and random state. No selection descriptors are open.
        state={'identity':identity,'epochs':epochs,'widths':widths,'hidden':hidden,'classes':classes,'completedEpochs':e+1,'step':step,'rng':rng.bit_generator.state,'visitedActualFitIndices':sorted(seen),'progress':progress}
        arrays={'state':np.frombuffer(json.dumps(state,separators=(',',':'),sort_keys=True).encode(),dtype=np.uint8)}
        for k in t:arrays['parameter_'+k]=t[k];arrays['moment1_'+k]=first[k];arrays['moment2_'+k]=second[k]
        temp=out/'raw-training-resume.tmp.npz';np.savez(temp,**arrays);temp.replace(checkpoint);write(out/'raw-fit-progress.json',progress);print(json.dumps(row),flush=True)
    return t,seen
def raw_features(inputs,t):
    logits=[];hidden=[]
    for i in range(0,len(inputs),32):
        raw=inputs[i:i+32].astype(np.float32)/127.5-1.;z,c=forward(raw,t);logits.append(z);hidden.append(c[-1])
    return np.concatenate(logits),norm_rows(np.concatenate(hidden))
def pack(t,out):
    raw=bytearray();tensors={}
    for k,v in t.items():
        v=np.ascontiguousarray(v,dtype='<f4');data=v.tobytes();tensors[k]={'shape':list(v.shape),'offsetBytes':len(raw),'bytes':len(data),'sha256':sha(data)};raw.extend(data)
    (out/'weights.f32').write_bytes(raw);return tensors,sha(raw)
def load_tensors(manifest,out):
    raw=(out/'weights.f32').read_bytes();assert sha(raw)==manifest['packedSha256'];t={}
    for k,v in manifest['tensors'].items():
        data=raw[v['offsetBytes']:v['offsetBytes']+v['bytes']];assert sha(data)==v['sha256'];t[k]=np.frombuffer(data,dtype='<f4').reshape(v['shape'])
    return t
def raw_native_parity(kernel,inputs,meta,train,t,manifest,raw_out):
    if not kernel:return None
    ids=[train[0],train[len(train)//2],train[-1]];bits=np.frombuffer((raw_out/'weights.f32').read_bytes(),dtype='<u4').tolist();rows=[]
    with subprocess.Popen([str(kernel),'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as proc:
        for i in ids:
            rgb=inputs[i].tobytes();p={'operation':'cognition.vision.raw_region_candidate','manifest':manifest,'weightBits':bits,'rgb48':list(rgb),'grant':{'memoryBytes':192<<20}}
            proc.stdin.write(json.dumps(p,separators=(',',':'))+'\n');proc.stdin.flush();r=json.loads(proc.stdout.readline());assert r['ok'];o=r['result'];assert o['originalRasterSha256']==sha(rgb);native=np.asarray(o['logits'],np.float32);python=forward(inputs[i:i+1].astype(np.float32)/127.5-1.,t)[0][0]
            rows.append({'actualOriginalFitGroup':meta[i]['id'],'actualSourceCrop48Sha256':sha(rgb),'actualMaximumNativeLogitDeviation':float(np.max(np.abs(native-python))),'actualNativeTop1Agreement':bool(np.argmax(native)==np.argmax(python))})
    return {'nativeKernelSha256':sha(kernel.read_bytes()),'actualRawEncoderFitOnlyParityRows':rows,'compatible':all(v['actualMaximumNativeLogitDeviation']<.02 and v['actualNativeTop1Agreement']for v in rows)}
def train_linear(x,y,train,classes,reg=.012):
    m=x[train].mean(axis=0).astype(np.float32);inv=(1./np.maximum(x[train].std(axis=0),.005)).astype(np.float32);z=(x-m)*inv
    clf=LogisticRegression(C=reg,max_iter=180,class_weight='balanced',solver='lbfgs',random_state=20261226).fit(z[train],y[train]);assert list(clf.classes_)==list(range(classes));return {'mean':m,'inverseStd':inv,'w':clf.coef_.T.astype(np.float32),'b':clf.intercept_.astype(np.float32)}
def linear_score(x,t):return ((x-t['mean'])*t['inverseStd'])@t['w']+t['b']
def combine_features(old_x,old_logits,raw_logits,raw_hidden):
    return np.concatenate([old_x,prior_probabilities(old_logits),raw_hidden,prior_probabilities(raw_logits)],axis=1)
def prior_only_features(old_x,old_logits):return np.concatenate([old_x,prior_probabilities(old_logits)],axis=1)
def gate_fit(old,base,labels,gate,cal,old_classes,new_classes,union):
    op=prior_probabilities(old);context,pc,pn,idx=gate_context(op,base,old_classes,new_classes);gm=context[gate].mean(axis=0).astype(np.float32);gi=(1./np.maximum(context[gate].std(axis=0),.01)).astype(np.float32);z=(context-gm)*gi;target=np.asarray([int(c not in old_classes)for c in labels])
    novelty=LogisticRegression(C=.25,max_iter=150,class_weight='balanced',solver='lbfgs',random_state=20261226).fit(z[gate],target[gate]);t={'gateMean':gm,'gateInverseStd':gi,'gateW':novelty.coef_.T.astype(np.float32),'gateB':novelty.intercept_.astype(np.float32)};g=(z@t['gateW']+t['gateB']).ravel()
    variants=[]
    for alpha in [0.,.20,.40,.60]:
        for shift in [-2.0,-1.2,-.6,0.,.5]:
            for temp in [.65,1.,1.4]:
                scores=fusion_scores(op[cal],pc[cal],pn[cal],idx,g[cal],alpha,shift,temp);variants.append((evaluate(scores,old[cal],labels[cal],union,old_classes),alpha,shift,temp))
    def score(entry):
        v=entry[0];c=v['commonCandidate'];p=v['commonPrior'];n=v['novelCandidate'];return (qualified(v),2.*min(0.,c['top5Rate']-p['top5Rate'])+min(0.,c['top1Rate']-p['top1Rate'])+c['top1Rate']+c['top5Rate']+n['top1Rate']+n['top5Rate'])
    variants.sort(key=score,reverse=True);return t,variants[0],len(variants)
def fusion_eval(old,base,labels,gate,old_classes,new_classes,union,alpha,shift,temp):
    op=prior_probabilities(old);gl,pc,pn,idx=score_gate(op,base,gate,old_classes,new_classes);scores=fusion_scores(op,pc,pn,idx,gl,alpha,shift,temp);return evaluate(scores,old,labels,union,old_classes)
def representation_contributes(hybrid,oldonly):
    a=hybrid['allCandidate'];b=oldonly['allCandidate'];return (a['top1']>b['top1'] and a['top5']>=b['top5'])or(a['top5']>b['top5']and a['top1']>=b['top1'])
def fit(a):
    a.out.mkdir(parents=True,exist_ok=True)
    if (a.out/'preselection-frozen-manifest.json').exists():return assess_selection(a)
    source_plan=read(a.source.parent/'plan.json');assert source_plan['excludedCompleteEarlierCohortPlans'] and source_plan['noHeldPhotoOpened']
    rep=load_representation(a.assets);meta,ox,old=features(a.source,a.assets,rep,only='fit');assert all(r['partition']=='fit'for r in meta);classes=read(a.source/'manifest.json')['classIds'];classes=[c for c in classes if sum(r['classId']==c for r in meta)>=20];assert len(classes)>=32
    train,gate,cal,groups=internal_partition(meta,classes);labels=np.asarray([r['classId']for r in meta]);y=np.asarray([classes.index(c)if c in classes else -1 for c in labels]);assert (y[train]>=0).all()
    inputs=input48(a.source,meta);widths=[24,40,64];hidden=128;relation,hierarchy=original_hierarchy_relations(a.source,classes);training_identity=sha(json.dumps({'actualCropManifestSha256':sha((a.source/'manifest.json').read_bytes()),'actualSourceFitTrainGroups':sorted(groups[0]),'inputTransform':'integer area 96 to48','representationProfile':'raw-supervised-contrastive-v1','actualOriginalAnnotationHierarchy':hierarchy},sort_keys=True).encode());raw,seen=train_raw(inputs,y,train,classes,a.epochs,widths,hidden,20261226,a.out,training_identity,relation);raw_out=a.out/'raw-encoder';raw_out.mkdir(exist_ok=True);tensors,raw_pin=pack(raw,raw_out)
    raw_manifest={'schema':'asterion.control.owned-raw-visual-encoder/1','inputExtent':48,'classIds':classes,'tensors':tensors,'packedSha256':raw_pin,'originalFitGroups':sorted(meta[i]['id']for i in seen),'architecture':{'channels':widths,'hiddenWidth':hidden},'originalFitSources':[{'metadataSha256':sha((a.source/'crop-metadata.json').read_bytes()),'rasterBytesSha256':sha((a.source/'crops.bin').read_bytes()),'rows':len(train)}],'trainingEpochs':a.epochs,'sourceRepresentationLearnedFromRandomRawPixelWeights':True,'supervisedContrastiveObjectiveWeight':.10,'originalAnnotationHierarchyMetricSupervision':hierarchy,'exactInputCropDownsample':'integer area 96x96 to 48x48 (sum+2)//4','externalModel':False,'heldOpened':False};write(raw_out/'frozen-manifest.json',raw_manifest)
    parity=raw_native_parity(a.kernel,inputs,meta,train,raw,raw_manifest,raw_out);print('actual raw numerical native parity',json.dumps(parity),flush=True)
    rz,rh=raw_features(inputs,raw);old_classes=rep[2]['classIds'];novel=[v for v in classes if v not in old_classes];union=old_classes+novel
    joint=combine_features(ox,old,rz,rh);oldonly=prior_only_features(ox,old);hybrid=train_linear(joint,y,train,len(classes));old_diag=train_linear(oldonly,y,train,len(classes));base=linear_score(joint,hybrid)
    gt,choice,nvariants=gate_fit(old,base,labels,gate,cal,old_classes,classes,union);internal,alpha,shift,temp=choice
    packed={};packed.update({'hybrid'+k[0].upper()+k[1:]:v for k,v in hybrid.items()});packed.update({'descriptorOnly'+k[0].upper()+k[1:]:v for k,v in old_diag.items()});packed.update(gt);tensors,model_pin=pack(packed,a.out)
    frozen={'schema':'asterion.control.broader-original-raw-representation-fusion/1','originalEncoderSha256':rep[0]['packedModelSha256'],'existingPriorModelSha256':rep[3]['nativeModelDigest'],'newSourceRawEncoderSha256':raw_pin,'newSourceRawEncoderManifestSha256':sha((raw_out/'frozen-manifest.json').read_bytes()),'newSourceRawEncoderNativeFitParity':parity,'classIds':union,'oldPriorClassIds':old_classes,'freshDiscriminantClassIds':classes,'novelClassIds':novel,'newLearnedRawEmbeddingWidth':hidden,'hybridFeatureWidth':joint.shape[1],'gateFeatureWidth':16,'tensors':tensors,'packedSha256':model_pin,'internalDiscriminantFitGroups':sorted(groups[0]),'internalNoveltyGateFitGroups':sorted(groups[1]),'internalFusionCalibrationGroups':sorted(groups[2]),'internalPhotoGroupsMutuallyDisjoint':True,'fitGroups':sorted(set.union(*groups)),'originalFitCount':len(set.union(*groups)),'actualRawModelTrainingGroupsVisited':len(seen),'actualInternalCalibrationMetrics':internal,'actualInternalCalibrationVariants':nvariants,'fusionCommonMix':alpha,'fusionGateShift':shift,'fusionGateTemperature':temp,'fitSourceOriginalMetadataSha256':sha((a.source/'crop-metadata.json').read_bytes()),'fitSourceRasterBytesSha256':sha((a.source/'crops.bin').read_bytes()),'sourcePlanSha256':sha((a.source.parent/'plan.json').read_bytes()),'excludedCompleteEarlierCohorts':source_plan['excludedCompleteEarlierCohortPlans'],'predeclaredSelectionGate':'unchanged common top1/top5 at least prior; novel top1>=.08 top5>=.28; >=24 common/novel; compatible native raw parity; separately require hybrid source learned representation adds top1 or top5 without losing the other vs descriptor-only same-fit comparator','selectionOpened':False,'internalCalibrationUsedSelectionLabels':False,'heldOpened':False,'selectionQualified':False,'existingPriorUnchanged':True,'originalUnknownClassAbsenceNotEstablished':True,'objectDetectionEstablished':False,'generalVisualQualified':False,'externalModel':False}
    write(a.out/'preselection-frozen-manifest.json',frozen);freeze_pin=sha((a.out/'preselection-frozen-manifest.json').read_bytes());print(json.dumps({'actualInternalFitGroups':[len(g)for g in groups],'rawEncoderSha256':raw_pin,'fusionSha256':model_pin,'preselectionFrozenManifestSha256':freeze_pin,'actualInternalFusionCalibration':internal},indent=2),flush=True)
    return assess_selection(a)
def _linear_tensors(t,prefix):
    n=len(prefix);return {k[n].lower()+k[n+1:]:v for k,v in t.items()if k.startswith(prefix)}
def assess_selection(a):
    # A resumed host may finish this exact frozen evaluation, but it can
    # never return to learning or choose a replacement candidate after any
    # selection descriptors open.
    if (a.out/'frozen-manifest.json').exists():
        m=read(a.out/'frozen-manifest.json');assert m['selectionAssessmentCount']==1;print(json.dumps({'selectionAlreadySettled':True,'selectionQualified':m['selectionQualified'],'packedSha256':m['packedSha256']},indent=2),flush=True);return
    f=a.out/'preselection-frozen-manifest.json';frozen=read(f);freeze_pin=sha(f.read_bytes());assert frozen['selectionOpened']is False and frozen['internalCalibrationUsedSelectionLabels']is False
    t=load_tensors(frozen,a.out);raw_out=a.out/'raw-encoder';rm=read(raw_out/'frozen-manifest.json');assert sha((raw_out/'frozen-manifest.json').read_bytes())==frozen['newSourceRawEncoderManifestSha256'];raw=load_tensors(rm,raw_out);rep=load_representation(a.assets)
    marker=a.out/'selection-frozen-assessment-in-progress.json';resumed=marker.exists()
    if resumed:assert read(marker)['preselectionFrozenManifestSha256']==freeze_pin
    else:write(marker,{'preselectionFrozenManifestSha256':freeze_pin,'singleExactFrozenSelectionEvaluation':True,'parametersCannotUpdate':True})
    hybrid=_linear_tensors(t,'hybrid');old_diag=_linear_tensors(t,'descriptorOnly');gt={k:v for k,v in t.items()if k.startswith('gate')}
    classes=frozen['freshDiscriminantClassIds'];old_classes=frozen['oldPriorClassIds'];union=frozen['classIds'];alpha=frozen['fusionCommonMix'];shift=frozen['fusionGateShift'];temp=frozen['fusionGateTemperature'];parity=frozen['newSourceRawEncoderNativeFitParity']
    # First actual fresh selection descriptor extraction, strictly after
    # every raw, hybrid, prior-fusion and diagnostic parameter froze.
    sm,sx,so=features(a.source,a.assets,rep,only='selection');sg={r['id']for r in sm};assert sg.isdisjoint(frozen['fitGroups']);sy=np.asarray([r['classId']for r in sm]);sin=input48(a.source,sm);sz,sh=raw_features(sin,raw);hb=linear_score(combine_features(sx,so,sz,sh),hybrid);db=linear_score(prior_only_features(sx,so),old_diag)
    final=fusion_eval(so,hb,sy,gt,old_classes,classes,union,alpha,shift,temp);raw_diag=evaluate(sz,so,sy,classes,old_classes);hybrid_diag=evaluate(hb,so,sy,classes,old_classes);descriptor_diag=evaluate(db,so,sy,classes,old_classes);contribution=representation_contributes(hybrid_diag,descriptor_diag)
    passed=bool(qualified(final)and parity is not None and parity['compatible']and contribution)
    m=dict(frozen);m.update({'preselectionFrozenManifestSha256':freeze_pin,'selectionOpenedAfterWeightsFrozen':True,'selectionGroups':sorted(sg),'originalSelectionCount':len(sg),'selection':final,'actualRawRepresentationDiagnostic':raw_diag,'actualHybridDiscriminantDiagnostic':hybrid_diag,'actualDescriptorOnlySameFitDiagnostic':descriptor_diag,'actualNewRepresentationContributionQualified':contribution,'selectionQualified':passed,'selectionAssessmentCount':1,'resumedSameFrozenSelectionAssessment':resumed})
    write(a.out/'frozen-manifest.json',m);marker.unlink();print(json.dumps({k:m[k]for k in ('selectionQualified','selection','actualRawRepresentationDiagnostic','actualHybridDiscriminantDiagnostic','actualDescriptorOnlySameFitDiagnostic','actualNewRepresentationContributionQualified','packedSha256','newSourceRawEncoderSha256')},indent=2),flush=True)

def assess(a):
    m=read(a.out/'frozen-manifest.json');assert m['selectionQualified']and m['heldOpened']is False and m['selectionAssessmentCount']==1;assert not (a.out/'assessment.json').exists();assert sha((a.out/'preselection-frozen-manifest.json').read_bytes())==m['preselectionFrozenManifestSha256']
    raw_out=a.out/'raw-encoder';rm=read(raw_out/'frozen-manifest.json');assert sha((raw_out/'frozen-manifest.json').read_bytes())==m['newSourceRawEncoderManifestSha256'];raw=load_tensors(rm,raw_out);t=load_tensors(m,a.out);rep=load_representation(a.assets)
    meta,x,old=features(a.source,a.assets,rep,only='held');groups={r['id']for r in meta};assert groups.isdisjoint(m['fitGroups'])and groups.isdisjoint(m['selectionGroups']);inputs=input48(a.source,meta);rz,rh=raw_features(inputs,raw);hy=_linear_tensors(t,'hybrid');dg=_linear_tensors(t,'descriptorOnly');gt={k:v for k,v in t.items()if k.startswith('gate')}
    labels=[r['classId']for r in meta];hb=linear_score(combine_features(x,old,rz,rh),hy);db=linear_score(prior_only_features(x,old),dg);final=fusion_eval(old,hb,labels,gt,m['oldPriorClassIds'],m['freshDiscriminantClassIds'],m['classIds'],m['fusionCommonMix'],m['fusionGateShift'],m['fusionGateTemperature']);raw_diag=evaluate(rz,old,labels,m['freshDiscriminantClassIds'],m['oldPriorClassIds']);hy_diag=evaluate(hb,old,labels,m['freshDiscriminantClassIds'],m['oldPriorClassIds']);old_diag=evaluate(db,old,labels,m['freshDiscriminantClassIds'],m['oldPriorClassIds']);contribution=representation_contributes(hy_diag,old_diag)
    report={'schema':'asterion.control.broader-raw-region-representation-held-assessment/1','frozenCandidateSha256':m['packedSha256'],'frozenRawEncoderSha256':rm['packedSha256'],'actualHeldOriginalSourceMetadataSha256':sha((a.source/'crop-metadata.json').read_bytes()),'actualHeldOriginalRasterBytesSha256':sha((a.source/'crops.bin').read_bytes()),'actualHeldSourceGroups':len(groups),'heldGroupDisjointFromFitAndSelection':True,'heldParametersUpdated':False,'actualHeldComparativeMetrics':final,'actualRawRepresentationDiagnostic':raw_diag,'actualHybridRepresentationDiagnostic':hy_diag,'actualDescriptorOnlySameFitDiagnostic':old_diag,'actualNewRepresentationContributionQualified':contribution,'qualifiedAnnotatedRegionCandidateRanking':qualified(final)and contribution,'automaticActivationAuthorized':False,'objectDetectionEstablished':False,'generalVisualQualified':False,'externalModel':False};write(a.out/'assessment.json',report);print(json.dumps(report,indent=2),flush=True)
def main():
    p=argparse.ArgumentParser();p.add_argument('--assets',type=pathlib.Path,required=True);p.add_argument('--source',type=pathlib.Path,required=True);p.add_argument('--out',type=pathlib.Path,required=True);p.add_argument('--kernel',type=pathlib.Path);p.add_argument('--epochs',type=int,default=18);p.add_argument('--assess-frozen',action='store_true');a=p.parse_args();return assess(a)if a.assess_frozen else fit(a)
if __name__=='__main__':main()
