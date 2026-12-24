"""Fixed active-perception policy assessment on source-disjoint original
photos. Known target concept is supplied; annotation box never enters native.
Previously collected original photos are fresh to this fixed policy, not
asserted unused by every earlier visual proposal experiment."""
import collections,concurrent.futures,hashlib,json,pathlib,subprocess,sys,threading,time
from PIL import Image,ImageOps
kernel=pathlib.Path(sys.argv[1]).resolve();source=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve();out.mkdir(exist_ok=True,parents=True);excluded={str(x) for x in json.loads(pathlib.Path(sys.argv[4]).read_text())}
local=threading.local();workers=[];lock=threading.Lock()
def call(q):
 p=getattr(local,'p',None)
 if p is None or p.poll() is not None:
  p=subprocess.Popen([kernel,'--host-continuation'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);local.p=p
  with lock:workers.append(p)
 p.stdin.write(json.dumps(q,separators=(',',':'))+'\n');p.stdin.flush();res=json.loads(p.stdout.readline());assert res['ok'],res.get('error');return res['result']
def iou(a,b):
 n=max(0,min(a[2],b[2])-max(a[0],b[0]))*max(0,min(a[3],b[3])-max(a[1],b[1]))
 return n/max(1e-12,(a[2]-a[0])*(a[3]-a[1])+(b[2]-b[0])*(b[3]-b[1])-n)
def one(row):
 p=source/'held-images'/f'{row["id"]}.jpg';im=ImageOps.exif_transpose(Image.open(p)).convert('RGB');im.thumbnail((384,384),Image.Resampling.BOX);data=im.tobytes()
 q={'operation':'cognition.vision.active_perception','width':im.width,'height':im.height,'rgb':list(data),'sourceClassId':row['classId'],'objective':'Locate the enrolled original concept in this photograph.','coarseRegions':16,'grant':{'memoryBytes':512<<20,'regionObservations':64,'refinementRounds':2}}
 v=call(q);assert v['state']=='ranked' and v['originalRasterSha256']==hashlib.sha256(data).hexdigest() and not v['annotationSupplied'] and not v['objectDetectionEstablished']
 rank=v['targetCandidates'][0];assert rank['sourceClassId']==row['classId'] and v['actualReobservations']>0
 initial=[iou(x['box'],row['box']) for x in rank['initialClassRank']];active=[iou(x['box'],row['box']) for x in rank['activeClassRank']]
 return {'sourceGroup':row['id'],'classId':row['classId'],'originalAuthor':row['author'],'originalLicense':row['license'],'originalLandingURL':row['originalLandingURL'],'originalSourceSha256':row.get('sourceSha256'),'originalAnnotatedBox':row['box'],'initialRecall':[int(max(initial[:k],default=0)>=.5) for k in (1,5,10)],'activeRecall':[int(max(active[:k],default=0)>=.5) for k in (1,5,10)],'initialBestIoU':max(initial,default=0),'activeBestIoU':max(active,default=0),'nativeReceipt':v}
try:
 rows=json.loads((source/'held-acquired.json').read_text());groups=collections.defaultdict(list)
 for r in rows:
  if r['id'] not in excluded:groups[r['classId']].append(r)
 chosen=[min(samples,key=lambda r:hashlib.sha256(('fixed-active-perception/'+r['id']).encode()).hexdigest()) for _,samples in sorted(groups.items())]
 assert len(chosen)>=30 and len({r['id'] for r in chosen})==len(chosen)
 (out/'fixed-source-selection.json').write_text(json.dumps(chosen,indent=2))
 result=[];start=time.monotonic()
 with concurrent.futures.ThreadPoolExecutor(max_workers=2) as pool:
  for i,v in enumerate(pool.map(one,chosen)):
   result.append(v);(out/f'{v["sourceGroup"]}.json').write_text(json.dumps(v,indent=2))
   if (i+1)%5==0 or i+1==len(chosen):print('actual source photos',i+1,'/',len(chosen),round(time.monotonic()-start),'sec',flush=True)
 n=len(result);r={'actualSourcePhotos':n,'actualOriginalClasses':len({v['classId'] for v in result}),'actualReobservations':sum(v['nativeReceipt']['actualReobservations'] for v in result),'initialRecallAt1_5_10':[sum(v['initialRecall'][i] for v in result)/n for i in range(3)],'activeRecallAt1_5_10':[sum(v['activeRecall'][i] for v in result)/n for i in range(3)],'initialMeanBestIoU':sum(v['initialBestIoU'] for v in result)/n,'activeMeanBestIoU':sum(v['activeBestIoU'] for v in result)/n,'annotationSuppliedToNative':False,'candidateActivated':False,'externalModel':False,'qualifiedScope':'Enrolled concept conditioned original region hypothesis ranking. Fixed predefined policy assessed against original annotation offline. Original images previously available to proposal research but disjoint from recorded prior concept-grounding fit/selection/held and relationship candidate groups.'}
 (out/'assessment.json').write_text(json.dumps(r,indent=2));print(json.dumps(r),flush=True)
finally:
 for p in workers:
  if p.poll() is None:p.stdin.close();p.wait(timeout=10)
