"""Actual original-source temporal region and relative episode qualification.
Only exact initial mask enters native; later masks are opened after inference.
No physical distance, target identity, generalized detection or handset claim."""
from pathlib import Path
import os,json,sys,hashlib,subprocess,time,numpy as np
from PIL import Image
D=Path(os.environ['CONTROL_DAVIS_WORK']).resolve();sha=lambda b:hashlib.sha256(b).hexdigest();src=json.loads((Path(sys.argv[2]) if len(sys.argv)>2 else D/'acquisition.json').read_text());W=426
def region_box(a,label):
 y,x=np.where(a==label)
 if not len(x):return None
 return np.array([x.min()/a.shape[1],y.min()/a.shape[0],(x.max()+1)/a.shape[1],(y.max()+1)/a.shape[0]])
def center(b):return (b[:2]+b[2:])/2
def iou(a,b):
 z=np.maximum(0,np.minimum(a[2:],b[2:])-np.maximum(a[:2],b[:2]));s=np.prod(z);return s/(np.prod(np.maximum(a[2:]-a[:2],0))+np.prod(b[2:]-b[:2])-s+1e-10)
def pair_order(a,b):
 d=center(b)-center(a);return ('first-left' if d[0]>.012 else 'first-right' if d[0]<-.012 else 'horizontal-order-uncertain','first-above' if d[1]>.012 else 'first-below' if d[1]<-.012 else 'vertical-order-uncertain',float(np.linalg.norm(d)))
report=[]
for seq in src['sequences']:
 folder=D/'samples'/seq['sequence'];obs=[];ordered=[]
 for f in seq['frames']:
  n=f['ordinal'];raw=(folder/f'{n:05d}.jpg').read_bytes();assert sha(raw)==f['originalFrame']['sha256'];im=Image.open(folder/f'{n:05d}.jpg').convert('RGB');H=round(im.height*W/im.width);pixels=im.resize((W,H),Image.Resampling.BICUBIC).tobytes();obs.append({'ordinal':n,'rgb':pixels.hex(),'rgbSha256':sha(pixels)});ordered.append(n)
 anno=folder/f'{ordered[0]:05d}.png';assert sha(anno.read_bytes())==seq['frames'][0]['independentAnnotation']['sha256'];seed=np.array(Image.open(anno).resize((W,H),Image.Resampling.NEAREST),dtype=np.uint8);ids=sorted(set(np.unique(seed).tolist())-{0,255})
 q={'operation':'cognition.vision.original_scene_motion','sourceId':'https://davischallenge.org/davis2017/code.html#'+seq['sequence'],'width':W,'height':H,'frames':obs,'firstReviewedMask':seed.tobytes().hex(),'firstMaskSha256':sha(seed.tobytes()),'reviewedFrameSha256':obs[0]['rgbSha256'],'regions':[{'id':i,'label':f'region {i}'}for i in ids],'grant':{'memoryBytes':240<<20,'patchEvaluations':2200000000}}
 start=time.monotonic();exe=Path(sys.argv[1]).resolve();raw=subprocess.check_output([exe,'--host-continuation'],input=json.dumps(q).encode()+b'\n',timeout=200);v=json.loads(raw);assert v['ok'],v.get('error');r=v['result'];(folder/'actual.json').write_text(json.dumps(r));after=time.monotonic();truth={};assess=[];pairs=[];recovered=[]
 for f in seq['frames'][1:]:
  n=f['ordinal'];p=folder/f'{n:05d}.png';assert sha(p.read_bytes())==f['independentAnnotation']['sha256'];arr=np.array(Image.open(p).resize((W,H),Image.Resampling.NEAREST),dtype=np.uint8);truth[n]={i:region_box(arr,i)for i in ids}
 initial={i:region_box(seed,i)for i in ids}
 for n,fr in enumerate(r['actualConsecutiveSampleRelations']):
  step=fr['ordinal'];assert fr['actualCurrentRasterSha256']==obs[n+1]['rgbSha256']
  for m in fr['currentRegionHypotheses']:
   i=m['regionId'];b=truth[step][i]
   if b is None:continue
   p=m.get('estimatedOriginalRegionBox');baseline_iou=float(iou(initial[i],b))
   if p is None:assess.append({'id':i,'ordinal':step,'supported':False,'firstMaskFrozenBoxIoU':round(baseline_iou,4)});continue
   b0=np.array(p);err=float(np.linalg.norm(center(b0)-center(b)));assess.append({'id':i,'ordinal':step,'supported':True,'nativeBoxIoU':round(float(iou(b0,b)),4),'normalizedCenterError':round(err,4),'firstMaskFrozenBoxIoU':round(baseline_iou,4),'inliers':m['inlierCount']})
  for p in fr['pairGeometry']:
   a,b=truth[step][p['a']],truth[step][p['b']]
   if a is None or b is None:continue
   x,y,d=pair_order(a,b);pairs.append({'ordinal':step,'a':p['a'],'b':p['b'],'horizontalClaimed':not p['horizontal'].endswith('uncertain'),'verticalClaimed':not p['vertical'].endswith('uncertain'),'actualHorizontalProjectionCorrect':x==p['horizontal'],'actualVerticalProjectionCorrect':y==p['vertical'],'oracleSeparationInsideEstimatedGuardInterval':p['estimatedSeparationGuardInterval'][0]<=d<=p['estimatedSeparationGuardInterval'][1],'exactNormalizedDistanceError':round(abs(p['imagePlaneSeparation']-d),4)})
 for e in r['relativeVisualEpisodes']:
  permitted=[f['ordinal']for f in e['sourceWitnesses']];a=e['firstRegion'];b=e['secondRegion'];valid=[(n,pair_order(truth[n][a],truth[n][b]))for n in permitted if truth[n][a] is not None and truth[n][b] is not None]
  if len(valid)!=len(permitted):continue
  gt=min(valid,key=lambda row:row[1][2])[0];m=e['closestProjectedSourceSample']['ordinal'];x0,y0,d0=valid[0][1];x1,y1,d1=valid[-1][1];es=[]
  for a in e['eventHypotheses']:
   if a['kind']=='relative-projected-order-changed':p=(x0,x1)if a['axis']=='horizontal'else(y0,y1);correct=(a['first'],a['last'])==p
   else:correct=((d1>d0)==(a['direction']=='increased')) and abs(d1-d0)>.01
   es.append({'kind':a['kind'],'directionCorrectUnderOriginalAnnotation':bool(correct)})
  recovered.append({'firstRegion':e['firstRegion'],'secondRegion':e['secondRegion'],'supportedSamples':len(valid),'nearestPointEstimateOrdinalError':abs(m-gt),'actualOracleClosestIncludedAmongGuardAlternatives':gt in [v['ordinal']for v in e['competingClosestSourceSamples']],'closestUniquelyClaimed':e['closestSampleUniquelySupported'],'uniqueClosestCorrect':e['closestSampleUniquelySupported'] and gt==next(v['ordinal']for v in e['competingClosestSourceSamples']),'events':es})
 admitted=[x for x in assess if x['supported']];a={'sourceSequence':seq['sequence'],'sampleCount':len(obs),'initialReviewedRegionCount':len(ids),'nativeSeededCount':len(ids)-len(r['unseededInitialReviewedRegions']),'nativeClaimedRegionObservations':len(admitted),'originalMaskRegionObservations':len(ids)*(len(obs)-1),'actualNativeBBoxIoUMean':round(float(np.mean([x['nativeBoxIoU']for x in admitted])),4) if admitted else None,'sameSampleFrozenFirstMaskBaselineIoUMean':round(float(np.mean([x['firstMaskFrozenBoxIoU']for x in admitted])),4) if admitted else None,'actualMedianNormalizedCenterError':round(float(np.median([x['normalizedCenterError']for x in admitted])),4)if admitted else None,'actualPairComparisons':pairs,'episodeQualification':recovered,'withheldLaterMasksNeverSentToNative':True,'sourceTrackGeometryNotFullSegmentation':True,'nativeWallSeconds':round(after-start,2),'actualNativePatchEvaluations':r['actualPatchSearchEvaluations']};report.append(a);(folder/'assessment.json').write_text(json.dumps(a|{'regionObservations':assess},indent=2));print({k:v for k,v in a.items()if k not in ('actualPairComparisons','episodeQualification')},'pairs',len(pairs),'episodes',recovered,flush=True)
(D/'assessment.json').write_text(json.dumps({'officialOriginalSource':'https://davischallenge.org/davis2017/code.html','actualRunKernelSha256':sha(Path(sys.argv[1]).read_bytes()),'actualOriginalUnmodifiedPhotoSequenceCount':len(report),'originalFrameSampleCount':sum(x['sampleCount']for x in report),'independentEvaluationOriginalMaskAnnotations':True,'sourceMaterialsNotRepublished':True,'assessments':report},indent=2))
