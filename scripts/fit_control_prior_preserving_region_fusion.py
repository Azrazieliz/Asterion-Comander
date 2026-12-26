#!/usr/bin/env python3
"""Exactly one source-supervised fusion candidate. The original 40-class
prior NEVER changes. Refit an expanded discriminant on internal fit-train
photographs, learn a novelty gate on disjoint internal fit-gate photographs,
and calibrate its prior mixture on disjoint internal fit-calibration
photographs. No selection images/labels enter any fit or calibration step.
Freeze every parameter BEFORE reading selection descriptors. One selection
assessment applies the unchanged non-inferiority/novel extension gate.
Reserved original test photos remain unopened unless that gate is met.
"""
import argparse,json,pathlib,hashlib,time
import numpy as np
from sklearn.linear_model import LogisticRegression
from fit_control_fresh_licensed_region_ranker import (sha,read,write,load_representation,features,prior_probabilities,evaluate,qualified)
def normprob(logit):
    p=np.exp(logit-logit.max(axis=1,keepdims=True)).astype(np.float32);return p/p.sum(axis=1,keepdims=True,dtype=np.float32)
def rank_summary(p):
    rows=np.sort(p,axis=1);top=rows[:,-1];margin=top-rows[:,-2];entropy=-np.sum(p*np.log(np.maximum(p,1e-10)),axis=1);return top,margin,entropy
def gate_context(old_p,new_z,old_ids,new_ids):
    old_lookup={c:i for i,c in enumerate(old_ids)};common=np.asarray([c in old_lookup for c in new_ids]);novel=~common
    p=normprob(new_z);pc=normprob(new_z[:,common]);pn=normprob(new_z[:,novel])
    a,b,d=rank_summary(old_p);e,f,g=rank_summary(p);h,i,j=rank_summary(pc);k,l,m=rank_summary(pn)
    common_idx=[old_lookup[c]for c in new_ids if c in old_lookup];agreement=np.sum(pc*old_p[:,common_idx],axis=1);old_shared=old_p[:,common_idx].sum(axis=1)
    novelmass=p[:,novel].sum(axis=1);contrast=new_z[:,novel].max(axis=1)-new_z[:,common].max(axis=1)
    features=np.stack([a,b,d,e,f,g,h,i,j,k,l,m,agreement,old_shared,novelmass,contrast],axis=1).astype(np.float32)
    return features,pc,pn,common_idx
def fusion_scores(old_p,pc,pn,common_idx,gate_logit,alpha,shift,temp):
    # All original 40 prior classes stay in the output domain, including
    # those with no adequate fresh fit support. Fresh shared-class scores
    # can refine but not remove their original probability.
    expanded=np.zeros_like(old_p);expanded[:,common_idx]=pc
    common=(1.-alpha)*old_p+alpha*expanded
    gate=1./(1.+np.exp(-np.clip(gate_logit/temp+shift,-35,35)))
    return np.concatenate([common*(1.-gate[:,None]),pn*gate[:,None]],axis=1)
def partition_internal(meta,classes):
    by={c:[]for c in classes}
    for i,r in enumerate(meta):
        if r['classId']in by:by[r['classId']].append(i)
    train=[];gate=[];cal=[]
    for c,rows in by.items():
        rows.sort(key=lambda i:sha(('fresh-fusion-internal-whole-photo-v1:'+meta[i]['id']).encode()))
        if len(rows)<8:continue
        n=max(2,len(rows)//5);gate+=rows[:n];cal+=rows[n:2*n];train+=rows[2*n:]
    groups=[{meta[i]['id']for i in g}for g in [train,gate,cal]];assert all(groups)and all(groups[i].isdisjoint(groups[j])for i in range(3)for j in range(i+1,3))
    return np.asarray(train),np.asarray(gate),np.asarray(cal),groups
def features_for_base(x,old):
    return np.concatenate([x,prior_probabilities(old)],axis=1)
def score_base(x,t):return ((x-t['baseMean'])*t['baseInverseStd'])@t['baseW']+t['baseB']
def score_gate(old_p,base,t,old_classes,new_classes):
    context,pc,pn,idx=gate_context(old_p,base,old_classes,new_classes);logit=((context-t['gateMean'])*t['gateInverseStd'])@t['gateW']+t['gateB'];return logit.ravel(),pc,pn,idx
def run(a):
    oldfit=read(a.failed/'frozen-manifest.json');assert oldfit['selectionQualified']is False and sha((a.failed/'weights.f32').read_bytes())==oldfit['packedSha256']
    rep=load_representation(a.assets);meta,x,old=features(a.source,a.assets,rep,only='fit');assert all(r['partition']=='fit'for r in meta)
    old_classes=rep[2]['classIds'];classes=read(a.source/'manifest.json')['classIds'];classes=[c for c in classes if sum(r['classId']==c for r in meta)>=8];novel=[c for c in classes if c not in old_classes];union=old_classes+novel;assert len(novel)>=8
    train,gate,cal,groups=partition_internal(meta,classes);labels=np.asarray([r['classId']for r in meta]);y=np.asarray([classes.index(c)if c in classes else -1 for c in labels])
    base_input=features_for_base(x,old);bm=base_input[train].mean(axis=0).astype(np.float32);bi=(1./np.maximum(base_input[train].std(axis=0),.005)).astype(np.float32);base_z=(base_input-bm)*bi
    # One fixed regularization declared before the internal calibration
    # split; the earlier failed selection's chosen hyperparameter is not used.
    base=LogisticRegression(C=.018,max_iter=180,class_weight='balanced',solver='lbfgs',random_state=20261226).fit(base_z[train],y[train]);assert list(base.classes_)==list(range(len(classes)))
    t={'baseMean':bm,'baseInverseStd':bi,'baseW':base.coef_.T.astype(np.float32),'baseB':base.intercept_.astype(np.float32)}
    bz=score_base(base_input,t);op=prior_probabilities(old);context,pc,pn,idx=gate_context(op,bz,old_classes,classes)
    gm=context[gate].mean(axis=0).astype(np.float32);gi=(1./np.maximum(context[gate].std(axis=0),.01)).astype(np.float32);gz=(context-gm)*gi;target=np.asarray([int(c not in old_classes)for c in labels])
    novelty=LogisticRegression(C=.25,max_iter=150,class_weight='balanced',solver='lbfgs',random_state=20261226).fit(gz[gate],target[gate]);t.update({'gateMean':gm,'gateInverseStd':gi,'gateW':novelty.coef_.T.astype(np.float32),'gateB':novelty.intercept_.astype(np.float32)})
    gl=gz@t['gateW']+t['gateB'];gl=gl.ravel()
    variants=[]
    # This small deterministic arithmetic grid sees ONLY the third internal
    # fit partition. It does not fit against the actual selection labels.
    for alpha in [0.,.20,.40,.60]:
        for shift in [-2.0,-1.2,-.6,0.,.5]:
            for temp in [.65,1.,1.4]:
                scores=fusion_scores(op[cal],pc[cal],pn[cal],idx,gl[cal],alpha,shift,temp)
                v=evaluate(scores,old[cal],labels[cal],union,old_classes);variants.append((v,alpha,shift,temp))
    def score(entry):
        v=entry[0];c=v['commonCandidate'];p=v['commonPrior'];n=v['novelCandidate'];return (qualified(v),2.*min(0.,c['top5Rate']-p['top5Rate'])+min(0.,c['top1Rate']-p['top1Rate'])+c['top1Rate']+c['top5Rate']+n['top1Rate']+n['top5Rate'])
    variants.sort(key=score,reverse=True);internal,alpha,shift,temp=variants[0]
    packed=bytearray();tensors={}
    for k,v in t.items():
        v=np.ascontiguousarray(v,dtype='<f4');data=v.tobytes();tensors[k]={'shape':list(v.shape),'offsetBytes':len(packed),'bytes':len(data),'sha256':sha(data)};packed.extend(data)
    a.out.mkdir(parents=True,exist_ok=True);name_by={r['classId']:r['className']for r in meta};alllabels=read(a.assets/'original-visual-relation-source.json')['originalLabels']
    frozen={'schema':'asterion.control.fresh-original-prior-preserving-region-fusion/1','originalEncoderSha256':rep[0]['packedModelSha256'],'existingPriorModelSha256':rep[3]['nativeModelDigest'],'earlierFailedUnactivatedCandidateSha256':oldfit['packedSha256'],'classIds':union,'classNames':[alllabels.get(c,name_by.get(c,c))for c in union],'oldPriorClassIds':old_classes,'freshDiscriminantClassIds':classes,'novelClassIds':novel,'featureWidth':780,'gateFeatureWidth':16,'profile':'prior-preserving-calibrated-source-fusion','baseRegularization':.018,'gateRegularization':.25,'fusionCommonMix':alpha,'fusionGateShift':shift,'fusionGateTemperature':temp,'tensors':tensors,'packedSha256':sha(packed),'fitSourceOriginalMetadataSha256':sha((a.source/'crop-metadata.json').read_bytes()),'fitSourceRasterBytesSha256':sha((a.source/'crops.bin').read_bytes()),'internalDiscriminantFitGroups':sorted(groups[0]),'internalNoveltyGateFitGroups':sorted(groups[1]),'internalFusionCalibrationGroups':sorted(groups[2]),'internalPhotoGroupsMutuallyDisjoint':True,'fitGroups':sorted(set.union(*groups)),'originalFitCount':len(set.union(*groups)),'actualInternalCalibrationMetrics':internal,'actualInternalCalibrationVariants':len(variants),'internalCalibrationUsedSelectionLabels':False,'selectionOpened':False,'heldOpened':False,'selectionQualified':False,'predeclaredSelectionGate':oldfit['predeclaredSelectionGate'],'nativeFitSelectionDescriptorParity':oldfit['nativeFitSelectionDescriptorParity'],'existingPriorUnchanged':True,'originalUnknownClassAbsenceNotEstablished':True,'objectDetectionEstablished':False,'generalVisualQualified':False,'externalModel':False}
    write(a.out/'preselection-frozen-manifest.json',frozen);(a.out/'weights.f32').write_bytes(packed);freeze_pin=sha((a.out/'preselection-frozen-manifest.json').read_bytes());print(json.dumps({'actualInternalFitGroups':[len(g)for g in groups],'frozenWeightsSha256':frozen['packedSha256'],'internalFusionCalibration':internal,'selectedFusion':[alpha,shift,temp],'preselectionFrozenManifestSha256':freeze_pin},indent=2),flush=True)
    # First access to fresh selection source descriptors, AFTER the exact
    # new discriminant, gate, calibration and output class domain froze.
    sm,sx,so=features(a.source,a.assets,rep,only='selection');sg={r['id']for r in sm};assert sg.isdisjoint(set.union(*groups));sy=np.asarray([r['classId']for r in sm])
    # Selection metrics use identical admitted 310 photos; no selection
    # hyperparameter search, post-hoc adjustment or fit rerun.
    sop=prior_probabilities(so);sz=score_base(features_for_base(sx,so),t);gate_logit,spc,spn,sidx=score_gate(sop,sz,t,old_classes,classes);scores=fusion_scores(sop,spc,spn,sidx,gate_logit,alpha,shift,temp)
    selection=evaluate(scores,so,sy,union,old_classes);passed=bool(qualified(selection)and oldfit['nativeFitSelectionDescriptorParity']['compatible'])
    final=dict(frozen);final.update({'preselectionFrozenManifestSha256':freeze_pin,'selectionOpenedAfterWeightsFrozen':True,'selectionGroups':sorted(sg),'originalSelectionCount':len(sg),'selection':selection,'selectionQualified':passed,'selectionAssessmentCount':1,'failedEarlierCandidateNotModified':True})
    write(a.out/'frozen-manifest.json',final);print(json.dumps({'selectionQualified':passed,'selection':selection,'frozenWeightsSha256':final['packedSha256']},indent=2),flush=True)
def assess(a):
    m=read(a.out/'frozen-manifest.json');assert m['selectionQualified']and m['heldOpened']is False and m['selectionAssessmentCount']==1
    assert sha((a.out/'preselection-frozen-manifest.json').read_bytes())==m['preselectionFrozenManifestSha256'];raw=(a.out/'weights.f32').read_bytes();assert sha(raw)==m['packedSha256'];t={}
    for k,v in m['tensors'].items():
        data=raw[v['offsetBytes']:v['offsetBytes']+v['bytes']];assert sha(data)==v['sha256'];t[k]=np.frombuffer(data,dtype='<f4').reshape(v['shape'])
    assert not (a.out/'assessment.json').exists(),'Independent reserved original source assessment may run only once'
    rep=load_representation(a.assets);meta,x,old=features(a.source,a.assets,rep,only='held');g={r['id']for r in meta};assert g.isdisjoint(m['fitGroups'])and g.isdisjoint(m['selectionGroups'])
    op=prior_probabilities(old);bz=score_base(features_for_base(x,old),t);gl,pc,pn,idx=score_gate(op,bz,t,m['oldPriorClassIds'],m['freshDiscriminantClassIds']);scores=fusion_scores(op,pc,pn,idx,gl,m['fusionCommonMix'],m['fusionGateShift'],m['fusionGateTemperature']);labels=[r['classId']for r in meta];res=evaluate(scores,old,labels,m['classIds'],m['oldPriorClassIds'])
    report={'schema':'asterion.control.fresh-original-held-region-fusion-assessment/1','frozenCandidateSha256':m['packedSha256'],'actualHeldOriginalSourceMetadataSha256':sha((a.source/'crop-metadata.json').read_bytes()),'actualHeldOriginalRasterBytesSha256':sha((a.source/'crops.bin').read_bytes()),'actualHeldSourceGroups':len(g),'heldGroupDisjointFromFitAndSelection':True,'heldParametersUpdated':False,'actualHeldComparativeMetrics':res,'qualifiedAnnotatedRegionCandidateRanking':qualified(res),'automaticActivationAuthorized':False,'objectDetectionEstablished':False,'generalVisualQualified':False,'externalModel':False}
    write(a.out/'assessment.json',report);print(json.dumps(report,indent=2),flush=True)
def main():
    p=argparse.ArgumentParser();p.add_argument('--assets',type=pathlib.Path,required=True);p.add_argument('--source',type=pathlib.Path,required=True);p.add_argument('--failed',type=pathlib.Path,required=True);p.add_argument('--out',type=pathlib.Path,required=True);p.add_argument('--assess-frozen',action='store_true');a=p.parse_args()
    return assess(a)if a.assess_frozen else run(a)
if __name__=='__main__':main()
