"""Source proposal qualification through integrated host entry; no object masks/labels
supplied. After inference, independent mask annotations measure original
proposal box coverage and real coherent source-motion support membership.
The proposed extents/labels do not establish physical-world identity."""
import argparse,pathlib,json,sys,hashlib,subprocess,time,numpy as np
from PIL import Image
p=argparse.ArgumentParser();p.add_argument('native',type=pathlib.Path);p.add_argument('work',type=pathlib.Path);args=p.parse_args();D=args.work.resolve();acq=json.loads((D/'acquisition.json').read_text());W=320;sha=lambda b:hashlib.sha256(b).hexdigest();report=[]
def box(a,id):
 y,x=np.where(a==id);return np.array([x.min()/a.shape[1],y.min()/a.shape[0],(x.max()+1)/a.shape[1],(y.max()+1)/a.shape[0]])if len(x)else None
def iou(a,b):
 z=np.prod(np.maximum(0,np.minimum(a[2:],b[2:])-np.maximum(a[:2],b[:2])));return float(z/(np.prod(np.maximum(a[2:]-a[:2],0))+np.prod(b[2:]-b[:2])-z+1e-10))
for seq in acq['sequences']:
 name=seq['sequence'];path=D/'samples'/name;fs=[]
 for z in seq['frames']:
  f=path/f"{z['ordinal']:05d}.jpg";assert sha(f.read_bytes())==z['originalFrame']['sha256'];im=Image.open(f).convert('RGB');H=round(im.height*W/im.width);rgb=im.resize((W,H),Image.Resampling.BICUBIC).tobytes();fs.append({'ordinal':z['ordinal'],'rgb':rgb.hex(),'rgbSha256':sha(rgb)})
 q={'operation':'cognition.vision.original_motion_boundary_proposals','sourceId':'https://davischallenge.org/davis2017/code.html#'+name,'width':W,'height':H,'frames':fs,'grant':{'memoryBytes':240<<20,'patchEvaluations':2200000000}}
 start=time.perf_counter();v=json.loads(subprocess.check_output([args.native.resolve(),'--host-continuation'],input=json.dumps(q).encode()+b'\n',timeout=200));assert v['ok'],v.get('error');r=v['result'];(path/'actual-motion-boundary-proposals.json').write_text(json.dumps(r));wall=time.perf_counter()-start
 # Oracle first mask is deliberately loaded only after native finished.
 first=seq['frames'][0];p=path/f"{first['ordinal']:05d}.png";assert sha(p.read_bytes())==first['independentAnnotation']['sha256'];mask=np.array(Image.open(p).resize((W,H),Image.Resampling.NEAREST),dtype=np.uint8);ids=sorted(set(np.unique(mask).tolist())-{0,255});truth={i:box(mask,i)for i in ids}
 motion=r['motion']['motionRegionCandidates'];boundary=r['hierarchy']['sourceCandidateRegions'];evidence=[]
 for m in motion:
  b=np.array(m['originalRegionBox']);z=max(ids,key=lambda i:iou(b,truth[i]));hits=[]
  for v in m['initialPixelSupportWitnesses']:
   x,y=map(lambda z:int(round(z)),v['firstSourcePixelCenter']);y=max(0,min(H-1,y));x=max(0,min(W-1,x));hits.append(int(mask[y,x]))
  row={'motionCandidateId':m['proposalId'],'bestDistinctOriginalMaskRegion':z,'initialBoxIoU':round(iou(b,truth[z]),4),'actualSourceSupportCellsInSameOracleRegionFraction':round(sum(v==z for v in hits)/len(hits),4),'actualSourceSupportCellsInAnyOracleRegionFraction':round(sum(v in ids for v in hits)/len(hits),4),'nativeOriginalMotionSupportCellCount':len(hits)}
  ext=[v for v in boundary if(v.get('motionWitnessExtension')or{}).get('actualMotionProposalId')==m['proposalId']]
  row['boundaryExtentAlternatives']=[{'proposalId':v['regionProposalId'],'sameRegionBoxIoU':round(iou(np.array(v['box']),truth[z]),4),'sourceSupportCoverage':v['motionWitnessExtension']['exactSourceMotionPointsInside']/max(1,v['motionWitnessExtension']['allMotionProposalPoints'])}for v in ext]
  evidence.append(row)
 stat={'sourceSequence':name,'actualSourceSampleCount':len(fs),'independentOriginalObjectRegionCount':len(ids),'nativeMotionRegionCandidateCount':len(motion),'motionCandidateCoverageAtIoU30':len(set(x['bestDistinctOriginalMaskRegion']for x in evidence if x['initialBoxIoU']>=.30)),'motionPlusBoundaryAnyAlternativeCoverageAtIoU30':len(set(x['bestDistinctOriginalMaskRegion']for x in evidence if x['initialBoxIoU']>=.30 or any(y['sameRegionBoxIoU']>=.30 for y in x['boundaryExtentAlternatives']))),'actualSourceMotionModelStates':[x['status']for x in r['motion']['actualComparedImageMotionModels']],'sourceStaticBoundaryProposalCount':sum(x['motionWitnessExtension']is None for x in boundary),'staticBoundaryProposalCoverageIoU30':sum(any(iou(np.array(v['box']),truth[id])>=.30 for v in boundary if v['motionWitnessExtension'] is None)for id in ids),'staticBoundaryProposalCoverageIoU50':sum(any(iou(np.array(v['box']),truth[id])>=.50 for v in boundary if v['motionWitnessExtension'] is None)for id in ids),'candidateEvidence':evidence,'nativeSeconds':round(wall,2)};report.append(stat);print({k:v for k,v in stat.items()if k!='candidateEvidence'},flush=True)
(D/'integrated-autonomous-proposal-assessment.json').write_text(json.dumps({'actualNativeOriginalPixelsOnly':True,'independentSourceMasksUsedAfterInference':True,'integratedHostEntryExercised':True,'assessments':report},indent=2))
