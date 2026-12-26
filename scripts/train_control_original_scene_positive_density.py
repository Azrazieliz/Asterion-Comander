#!/usr/bin/env python3
"""Learn scene-context discrimination from immutable original fit-photo embeddings.
Source labels are verified positives only. Unrecorded labels are NEVER treated as
negative. Estimate positive conditional density relative to the unlabeled
original photo mixture; ranking is neither class probability nor crop identity.
Validation is grouped by whole original photo before fitting this new head.
This is internal transfer within the earlier encoder's fit bank, not a new
independent qualification of the underlying visual encoder.
"""
import argparse, hashlib, json, pathlib
import numpy as np
from collections import Counter

def sha(b): return hashlib.sha256(b).hexdigest()
def digest(s): return int(sha(('original-positive-density-v1:'+s).encode())[:8],16)
def norm(x): return x / np.maximum(np.linalg.norm(x,axis=1,keepdims=True),1e-8)
def report(scores, labels):
    order=np.argsort(-scores,axis=1,kind='stable')
    known=labels.sum(axis=1)>0; labels=labels[known]; order=order[known]
    positive=np.take_along_axis(labels,order,axis=1)
    return {'eligiblePhotos':len(labels),'knownPositiveClassCount':int(labels.sum()),
            'knownPositiveRecallAt5':float((positive[:,:5].sum()/max(1,labels.sum()))),
            'photosWithKnownPositiveAt5':float(positive[:,:5].any(axis=1).mean()),
            'knownPositiveMeanReciprocalRank':float((1/(1+positive.argmax(axis=1))).mean())}

def main():
    p=argparse.ArgumentParser();p.add_argument('--assets',type=pathlib.Path,required=True);a=p.parse_args()
    base=a.assets; meta=(base/'original-narrative-prototypes.json').read_bytes(); raw=(base/'original-narrative-prototypes.i8').read_bytes()
    receipt=json.loads((base/'original-narrative-prototype-assessment.json').read_bytes());rows=json.loads(meta)
    assert receipt['fitOnly'] and not receipt['externalModel'] and receipt['prototypeMetadataSha256']==sha(meta) and receipt['packedVectorsSha256']==sha(raw)
    ids=[r['sourceImageId'] for r in rows];assert len(ids)==len(set(ids));x=norm(np.frombuffer(raw,dtype=np.int8).astype(np.float64).reshape(-1,96)/127)
    split=np.asarray([digest(i)%10 for i in ids]); fit=split<7; select=(split>=7)&(split<9); reserved=split==9
    counts=Counter(c for r,f in zip(rows,fit) if f for c in set(r['sourcePositiveClassIds']))
    names=json.loads((base/'original-visual-relation-source.json').read_bytes())['originalLabels']
    classes=sorted(c for c,n in counts.items() if n>=12 and c in names)
    y=np.asarray([[c in r['sourcePositiveClassIds'] for c in classes] for r in rows],dtype=bool)
    xf=x[fit]; yf=y[fit]; centre=xf.mean(axis=0); cov=(xf-centre).T@(xf-centre)/len(xf)
    prior=yf.mean(axis=0); con=(yf.T.astype(float)@xf)/yf.sum(axis=0)[:,None]-centre
    # Positive conditional density ratio versus the unlabelled source mixture.
    # This learns a population-level discriminant and regularizes uncertainty
    # in sparse classes. No unknown labels enter a supervised negative loss.
    def candidate(shrink,prior_strength):
        inv=np.linalg.inv(cov+np.eye(96)*np.trace(cov)/96*shrink)
        w=(inv@con.T)
        b=-centre@w-.5*np.sum(con.T*w,axis=0)+prior_strength*np.log(prior)
        return w,b
    # Prior baseline and immutable source analogue ranking using only fit bank.
    def analog(query):
        sim=query@xf.T; ix=np.argsort(-sim,axis=1,kind='stable')[:,:12]
        v=np.take_along_axis(sim,ix,axis=1);v=np.exp((v-v[:,0:1])*12)
        return (yf[ix]*v[:,:,None]).sum(axis=1)/v.sum(axis=1,keepdims=True)
    bs=report(analog(x[select]),y[select]);cs=[]
    for shrink in [0.2,0.6,1.8]:
        for prior_strength in [0.,0.35,0.7]:
            w,b=candidate(shrink,prior_strength);m=report(x[select]@w+b,y[select])
            cs.append((m['knownPositiveRecallAt5']+m['knownPositiveMeanReciprocalRank'],shrink,prior_strength,m,w,b))
    cs.sort(key=lambda t:(-t[0],t[1],t[2]));_,s,p,m,w,b=cs[0]
    # Freeze choice and all weights BEFORE assessing reserved source IDs.
    packed=np.concatenate([w.ravel(),b]).astype('<f4').tobytes();frozen=sha(packed)
    held=report(x[reserved]@w+b,y[reserved]);base_held=report(analog(x[reserved]),y[reserved]);prior_held=report(np.broadcast_to(prior,(int(reserved.sum()),len(classes))),y[reserved])
    qualified=(m['knownPositiveRecallAt5']>bs['knownPositiveRecallAt5'] and held['knownPositiveRecallAt5']>base_held['knownPositiveRecallAt5'] and held['knownPositiveMeanReciprocalRank']>=base_held['knownPositiveMeanReciprocalRank'])
    assessment={'schema':'asterion.control.owned-original-photo-positive-density-head/1','originalPrototypeMetadataSha256':sha(meta),'originalPrototypeVectorsSha256':sha(raw),'originalFittedEncoderSha256':receipt['fittedModelSha256'],'originalSourceManifestSha256':receipt['sourceManifestSha256'],'weightsSha256':frozen,'sourceClassIds':classes,'sourceClassNames':[names[c] for c in classes],'fitPositiveSupport':[int(n) for n in yf.sum(axis=0)],'featureWidth':96,'fitPhotoCount':int(fit.sum()),'selectionPhotoCount':int(select.sum()),'reservedPhotoCount':int(reserved.sum()),'fitGroupDigest':sha('\n'.join(sorted(i for i,f in zip(ids,fit) if f)).encode()),'selectionGroupDigest':sha('\n'.join(sorted(i for i,f in zip(ids,select) if f)).encode()),'reservedGroupDigest':sha('\n'.join(sorted(i for i,f in zip(ids,reserved) if f)).encode()),'groupSplitRule':'sha256 original-positive-density-v1 sourceImageId mod 10: fit 0-6, selection 7-8, reserved 9','selectionKnownPositiveBaseline':bs,'selection':m,'reserved':held,'reservedAnalogueBaseline':base_held,'reservedFrequencyBaseline':prior_held,'selectionShrinkage':s,'selectionPriorStrength':p,'selectionCandidates':[{'shrinkage':r[1],'priorStrength':r[2],'knownPositiveMetrics':r[3]} for r in cs],'selectedHeadFrozenBeforeReservedAssessment':True,'unknownLabelsUsedAsVerifiedNegatives':False,'originalEncoderPreviouslyFitUsingBankPhotos':True,'independentUnderlyingEncoderQualification':False,'qualifiedWithinOriginalFitBankPhotoDisjointTransfer':bool(qualified),'wholePhotoContextOnly':True,'physicalSceneTruthEstablished':False,'externalModel':False}
    (base/'original-photo-positive-density-head.f32').write_bytes(packed);(base/'original-photo-positive-density-head-assessment.json').write_text(json.dumps(assessment,indent=2))
    print(json.dumps({k:assessment[k] for k in ['fitPhotoCount','selectionPhotoCount','reservedPhotoCount','selection','selectionKnownPositiveBaseline','reserved','reservedAnalogueBaseline','reservedFrequencyBaseline','qualifiedWithinOriginalFitBankPhotoDisjointTransfer','weightsSha256']},indent=2))
if __name__=='__main__':main()
