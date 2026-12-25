"""Actual original-source region learning, source-group separation and
independent-from-fit development selection. Selection was previously opened
for a different heuristic; this does not establish fresh held qualification.
No annotation is sent during feature extraction or inference."""
import concurrent.futures,hashlib,json,pathlib,subprocess,sys
from PIL import Image
kernel=pathlib.Path(sys.argv[1]).resolve(); source=pathlib.Path(sys.argv[2]).resolve();out=pathlib.Path(sys.argv[3]).resolve()
out.mkdir(exist_ok=True,parents=True);(out/'fit-features').mkdir(exist_ok=True);(out/'selection').mkdir(exist_ok=True)
sha=lambda p: hashlib.sha256(p).hexdigest()
def write(p,x):
 t=p.with_suffix(p.suffix+'.tmp');t.write_text(json.dumps(x,separators=(',',':')));t.replace(p)
def call(proc,q):
 proc.stdin.write(json.dumps(q,separators=(',',':'))+'\n');proc.stdin.flush()
 raw=json.loads(proc.stdout.readline());assert raw['ok'],raw;return raw['result']
def iou(a,b):
 x=max(0,min(a[2],b[2])-max(a[0],b[0]))*max(0,min(a[3],b[3])-max(a[1],b[1]))
 return x/max(1e-12,(a[2]-a[0])*(a[3]-a[1])+(b[2]-b[0])*(b[3]-b[1])-x)
rows=json.loads((source/'acquired.json').read_text());fit=[r for r in rows if r['partition']=='fit'];selection=[r for r in rows if r['partition']=='selection']
assert len(fit)==160 and len(selection)==80 and not set(r['id'] for r in fit)&set(r['id'] for r in selection)
def raster(r):
 p=source/'images'/(r['id']+'.jpg');assert sha(p.read_bytes())==r['sourceSha256']
 with Image.open(p)as im:
  im=im.convert('RGB');scale=384/max(im.size);dims=tuple(max(1,round(n*scale))for n in im.size);rgb=im.resize(dims,Image.Resampling.BILINEAR).tobytes()
 return {"rgb":list(rgb),"width":dims[0],"height":dims[1],"regionLimit":48,"proposalWeight":0.75,"grant":{"memoryBytes":512<<20}},sha(rgb)
def extract(group):
 with subprocess.Popen([str(kernel)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as proc:
  for i,r in enumerate(group):
   p=out/'fit-features'/(r['id']+'.json')
   if p.exists():continue
   q,h=raster(r);q['operation']='cognition.vision.localization.extract';v=call(proc,q)
   assert v['originalRasterSha256']==h and not v['targetAnnotationSupplied']
   write(p,{"originalRasterSha256":h,"annotatedTarget":r['box'],"featureRows":v["featureRows"],"sourceSha256":r["sourceSha256"]})
   if(i+1)%10==0:print("actual fit extraction",i+1,len(group),flush=True)
def score(group,model):
 with subprocess.Popen([str(kernel)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as proc:
  for i,r in enumerate(group):
   p=out/'selection'/(r['id']+'.json')
   if p.exists():continue
   q,h=raster(r);q.update(operation='cognition.vision.localization.infer',model=model);v=call(proc,q)
   assert v['originalRasterSha256']==h and not v['targetAnnotationSupplied']
   base=[iou(x['box'],r['box'])for x in v['baseline']]
   raw=[iou(x['originalBox'],r['box'])for x in v['regions']]
   refined=[iou(x['refinedBox'],r['box'])for x in v['regions']]
   write(p,{"source":r["id"],"sha256":r["sourceSha256"],"classId":r["classId"],"pool":v["actualProposalPool"],"baseline":base,"ranked":raw,"refined":refined})
   if(i+1)%10==0:print("actual source selection",i+1,len(group),flush=True)
workers=int(sys.argv[4]) if len(sys.argv)>4 else 2
if not (out/'model.json').exists():
 with concurrent.futures.ThreadPoolExecutor(max_workers=workers)as pool:list(pool.map(extract,[fit[i::workers]for i in range(workers)]))
 inputs=[json.loads((out/'fit-features'/(r['id']+'.json')).read_text())for r in fit]
 with subprocess.Popen([str(kernel)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as proc:
  result=call(proc,{"operation":"cognition.vision.localization.fit","sourceGroups":inputs,"grant":{"memoryBytes":2<<30}})
 write(out/'model.json',result)
 print("actual source localization fit",result['actualCandidateExamples'],result['actualGeometryExamples'],flush=True)
result=json.loads((out/'model.json').read_text());model=result['model']
with concurrent.futures.ThreadPoolExecutor(max_workers=workers)as pool:list(pool.map(lambda g:score(g,model),[selection[i::workers]for i in range(workers)]))
actual=[json.loads((out/'selection'/(r['id']+'.json')).read_text())for r in selection]
def aggregate(key):
 return {"recallAt24":sum(max(r[key][:24])>=.5 for r in actual),"recallAt48":sum(max(r[key])>=.5 for r in actual),"meanBestIouAt48":sum(max(r[key])for r in actual)/len(actual),"meanBestIouAt24":sum(max(r[key][:24])for r in actual)/len(actual)}
summary={"schema":"asterion.control.native-source-localization-development-assessment/1","originalFitPhotos":len(fit),"originalSelectionPhotos":len(actual),"actualCandidateExamples":result['actualCandidateExamples'],"actualGeometryExamples":result['actualGeometryExamples'],"fitSelectionGroupDisjoint":True,"selectionPreviouslyOpenedForDifferentCandidate":True,"freshHeldEvaluationEstablished":False,"modelSha256":sha((out/'model.json').read_bytes()),"baseline":aggregate('baseline'),"learnedRanking":aggregate('ranked'),"learnedRankingAndRefinement":aggregate('refined'),"candidateActivated":False,"objectDetectionEstablished":False,"externalModel":False}
write(out/'assessment.json',summary);print(json.dumps(summary),flush=True)
