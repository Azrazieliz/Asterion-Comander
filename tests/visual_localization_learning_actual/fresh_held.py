"""One frozen independent original photograph selection after model acquisition.
No annotations enter native inference. Actual recall only, not detection."""
import pathlib,json,csv,hashlib,sys,collections,urllib.request,concurrent.futures,subprocess,re
from PIL import Image
kernel=pathlib.Path(sys.argv[1]).resolve(); model_path=pathlib.Path(sys.argv[2]).resolve();meta=pathlib.Path(sys.argv[3]).resolve();boxes=pathlib.Path(sys.argv[4]).resolve();workspace=pathlib.Path(sys.argv[5]).resolve();out=pathlib.Path(sys.argv[6]).resolve();out.mkdir(exist_ok=True,parents=True);(out/'images').mkdir(exist_ok=True);(out/'results').mkdir(exist_ok=True)
sha=lambda b:hashlib.sha256(b).hexdigest()
model=json.loads(model_path.read_text())['model'];model_sha=sha(model_path.read_bytes())
def write(p,x):
 t=p.with_suffix(p.suffix+'.tmp');t.write_text(json.dumps(x,separators=(',',':')));t.replace(p)
def iou(a,b):
 x=max(0,min(a[2],b[2])-max(a[0],b[0]))*max(0,min(a[3],b[3])-max(a[1],b[1]))
 return x/max(1e-12,(a[2]-a[0])*(a[3]-a[1])+(b[2]-b[0])*(b[3]-b[1])-x)
plan=out/'sealed-plan.json'
if not plan.exists():
 prior=set()
 # Exclude original groups already acquired or selected by earlier visual
 # work, including exact durable selection artifacts even when pixels gone.
 for base in [workspace,pathlib.Path('/tmp')]:
  for root in base.glob('*visual*'):
   if not root.is_dir() or root==out:continue
   for p in root.rglob('*'):
    if p.is_file()and re.fullmatch('[a-f0-9]{16}',p.stem):prior.add(p.stem)
    if p.is_file()and p.suffix=='.json'and p.stat().st_size<20<<20 and any(k in p.name for k in ('selected','acquired','held','fit','manifest','original-image','selection','plan')):
     prior.update(re.findall(r'(?<![a-f0-9])[a-f0-9]{16}(?![a-f0-9])',p.read_text(errors='ignore')))
 classes=set(r['classId']for r in json.loads((workspace/'control-hierarchical-visual-proposals/acquired.json').read_text()))
 md={r['ImageID']:r for r in csv.DictReader(open(meta))if r['ImageID']not in prior and r['Rotation']in('0','0.0')and r['License'].startswith(('https://creativecommons.org/licenses/by/','http://creativecommons.org/licenses/by/'))}
 buckets=collections.defaultdict(list)
 for r in csv.DictReader(open(boxes)):
  gid=r['ImageID'];label=r['LabelName']
  if gid not in md or label not in classes or any(r[k]!='0'for k in('IsGroupOf','IsDepiction','IsInside')):continue
  b=[float(r[k])for k in('XMin','YMin','XMax','YMax')]
  if not(0<=b[0]<b[2]<=1 and 0<=b[1]<b[3]<=1):continue
  buckets[label].append((sha(json.dumps(['native-source-localization-learned-fresh-held/1',gid,b]).encode()),gid,b))
 selected=[];used=set(prior)
 for label,rows in sorted(buckets.items(),key=lambda x:(len(x[1]),x[0])):
  n=0
  for _,gid,b in sorted(rows):
   if gid in used:continue
   r=md[gid];selected.append({'id':gid,'classId':label,'box':b,'license':r['License'],'author':r['Author'],'authorProfileURL':r['AuthorProfileURL'],'originalLandingURL':r['OriginalLandingURL'],'imageURL':'https://open-images-dataset.s3.amazonaws.com/test/'+gid+'.jpg'});used.add(gid);n+=1
   if n==4:break
 write(plan,{'frozenModelSha256':model_sha,'priorGroupsExcluded':len(prior),'originalAnnotationSha256':sha(boxes.read_bytes()),'originalMetadataSha256':sha(meta.read_bytes()),'selected':selected})
p=json.loads(plan.read_text());assert p['frozenModelSha256']==model_sha
print('FROZEN fresh source plan',len(p['selected']),p['priorGroupsExcluded'],sha(plan.read_bytes()),flush=True)
def download(r):
 try:
  path=out/'images'/(r['id']+'.jpg')
  if not path.exists():
   req=urllib.request.Request(r['imageURL'],headers={'User-Agent':'Asterion Original Source Research/1'})
   with urllib.request.urlopen(req,timeout=30)as response:raw=response.read()
   path.write_bytes(raw)
  with Image.open(path)as im:im.verify()
  return {**r,'sourceSha256':sha(path.read_bytes())}
 except Exception as e:return {**r,'error':str(e)}
with concurrent.futures.ThreadPoolExecutor(max_workers=5)as pool:acquired=list(pool.map(download,p['selected']))
write(out/'acquired.json',acquired);ok=[r for r in acquired if 'error'not in r];print('fresh original source photos acquired',len(ok),flush=True)
def lane(rows):
 with subprocess.Popen([str(kernel)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as proc:
  for i,r in enumerate(rows):
   output=out/'results'/(r['id']+'.json')
   if output.exists():continue
   path=out/'images'/(r['id']+'.jpg');assert sha(path.read_bytes())==r['sourceSha256']
   with Image.open(path)as im:
    im=im.convert('RGB');scale=384/max(im.size);dims=tuple(max(1,round(n*scale))for n in im.size);rgb=im.resize(dims,Image.Resampling.BILINEAR).tobytes()
   q={'operation':'cognition.vision.localization.infer','model':model,'rgb':list(rgb),'width':dims[0],'height':dims[1],'regionLimit':48,'proposalWeight':.75,'grant':{'memoryBytes':512<<20}}
   proc.stdin.write(json.dumps(q,separators=(',',':'))+'\n');proc.stdin.flush();resp=json.loads(proc.stdout.readline());assert resp['ok'],resp
   v=resp['result'];assert v['originalRasterSha256']==sha(rgb)and not v['targetAnnotationSupplied']
   write(output,{'source':r['id'],'sourceSha256':r['sourceSha256'],'classId':r['classId'],'baseline':[iou(x['box'],r['box'])for x in v['baseline']],'ranked':[iou(x['originalBox'],r['box'])for x in v['regions']],'refined':[iou(x['refinedBox'],r['box'])for x in v['regions']]})
   if(i+1)%10==0:print('actual independently held originals',i+1,len(rows),flush=True)
with concurrent.futures.ThreadPoolExecutor(max_workers=2)as pool:list(pool.map(lane,[ok[i::2]for i in range(2)]))
rows=[json.loads((out/'results'/(r['id']+'.json')).read_text())for r in ok]
def metric(k):
 return {'recallAt24':sum(max(r[k][:24])>=.5 for r in rows),'recallAt48':sum(max(r[k])>=.5 for r in rows),'meanBestIouAt48':sum(max(r[k])for r in rows)/len(rows),'meanBestIouAt24':sum(max(r[k][:24])for r in rows)/len(rows)}
summary={'schema':'asterion.control.native-source-localization-fresh-held/1','sealedPlanSha256':sha(plan.read_bytes()),'frozenModelSha256':model_sha,'sourceGroupsExcluded':p['priorGroupsExcluded'],'selectedOriginalPhotos':len(p['selected']),'actualFreshOriginalPhotos':len(rows),'acquisitionFailures':len(acquired)-len(ok),'baseline':metric('baseline'),'learnedRanking':metric('ranked'),'learnedRankingAndRefinement':metric('refined'),'fitChangedAfterSealing':False,'targetAnnotationsNeverSentInference':True,'objectDetectionEstablished':False,'candidateActivated':False}
write(out/'assessment.json',summary);print(json.dumps(summary),flush=True)
