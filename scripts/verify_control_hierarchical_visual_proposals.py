#!/usr/bin/env python3
"""Actual native hierarchy proposal ranking from original full pixels,
source-group fit/selection and independent new held localization."""
import argparse,pathlib,json,hashlib,subprocess,concurrent.futures,collections,csv,urllib.request
from PIL import Image
from verify_control_real_behavioral_compiler_repair import native,sha,write
p=argparse.ArgumentParser();p.add_argument("--phase",choices=["fit-selection","prepare-held","acquire-held","assess-held"],required=True)
for k in ("out","training","source","prior-metric","expanded-metric","box-held","scene-source","kernel"):p.add_argument("--"+k,type=pathlib.Path,required=True)
p.add_argument("--lanes",type=int,default=6);a=p.parse_args();a.out=a.out.resolve();a.out.mkdir(exist_ok=True,parents=True)
def read(p):return json.loads(p.read_text())
def iou(a,b):
 x=max(0,min(a[2],b[2])-max(a[0],b[0]));y=max(0,min(a[3],b[3])-max(a[1],b[1]));i=x*y
 return i/max(1e-12,(a[2]-a[0])*(a[3]-a[1])+(b[2]-b[0])*(b[3]-b[1])-i)
def assess(rows,images,profile=None):
 def lane(rows):
  output=[]
  with subprocess.Popen([str(a.kernel)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as proc:
   for idx,row in enumerate(rows):
    path=images/(row["id"]+".jpg");assert sha(path.read_bytes())==row["sourceSha256"]
    with Image.open(path)as im:
     im=im.convert("RGB");scale=384/max(im.size);dims=tuple(max(1,round(n*scale))for n in im.size);rgb=im.resize(dims,Image.Resampling.BILINEAR).tobytes()
    q={"operation":"cognition.vision.hierarchical_proposals","rgb":list(rgb),"width":dims[0],"height":dims[1],"regionLimit":48,"proposalWeight":0.75,"grant":{"memoryBytes":512<<20}}
    if profile:q["profile"]=profile
    proc.stdin.write(json.dumps(q,separators=(",",":"))+"\n");proc.stdin.flush();response=json.loads(proc.stdout.readline());assert response["ok"],response
    v=response["result"];assert v["originalRasterSha256"]==sha(rgb)and v["candidateLabelsSupplied"]is False
    def score(regions):
     overlaps=[iou(r["box"],row["box"])for r in regions]
     return {"bestIouAt24":max(overlaps[:24],default=0.),"bestIouAt48":max(overlaps[:48],default=0.)}
    output.append({"image":row["id"],"classId":row["classId"],"sourceSha256":row["sourceSha256"],"nativeSourceTiles":v["nativeSourceTiles"],"distinctGlobalCandidates":v["distinctGlobalCandidates"],"baseline":score(v["baselineGlobalRegions"]),"profiles":[{"profile":x["profile"],**score(x["regions"])}for x in v["profiles"]]})
    if(idx+1)%10==0:print("actual hierarchy photos",idx+1,"/",len(rows),flush=True)
  return output
 with concurrent.futures.ThreadPoolExecutor(max_workers=a.lanes)as e:actual=[r for group in e.map(lane,[rows[i::a.lanes]for i in range(a.lanes)])for r in group]
 actual.sort(key=lambda r:r["image"]);return actual
def aggregate(actual,profile=None):
 rows=actual if profile is None else [{"classId":r["classId"],**next(x for x in r["profiles"]if x["profile"]==profile)}for r in actual]
 if profile is None:rows=[{"classId":r["classId"],**r["baseline"]}for r in rows]
 classes=collections.defaultdict(list)
 for r in rows:classes[r["classId"]].append(r["bestIouAt48"]>=.5)
 return {"profile":profile,"actualPhotos":len(rows),"recallAt24":sum(r["bestIouAt24"]>=.5 for r in rows),"recallAt48":sum(r["bestIouAt48"]>=.5 for r in rows),"macroRecallAt48":sum(sum(v)/len(v)for v in classes.values())/len(classes),"meanBestIouAt48":sum(r["bestIouAt48"]for r in rows)/len(rows),"representedClasses":len(classes)}
def fit_selection():
 rows=read(a.training/"acquired.json");actual={}
 for key in ("fit","selection"):
  chosen=[r for r in rows if r["partition"]==key and "error"not in r];path=a.out/(key+"-actual.json")
  cached=read(path) if path.exists() else []
  pins={r["id"]:r["sourceSha256"]for r in chosen}
  if len(cached)==len(chosen) and all(pins.get(r["image"])==r["sourceSha256"] for r in cached):
   actual[key]=cached
  else:
   actual[key]=assess(chosen,a.training/"images");write(path,actual[key])
 profiles=[x["profile"]for x in actual["fit"][0]["profiles"]]
 q={"operation":"cognition.vision.hierarchical_select","fitGroups":[r["image"]for r in actual["fit"]],"selectionGroups":[r["image"]for r in actual["selection"]],"fit":[aggregate(actual["fit"],x)for x in profiles],"selection":[aggregate(actual["selection"],x)for x in profiles]}
 raw=subprocess.run([str(a.kernel)],input=json.dumps(q)+"\n",text=True,capture_output=True,check=True)
 response=json.loads(raw.stdout);assert response["ok"],response
 frozen=response["result"];assert frozen["schema"]=="asterion.control.native-hierarchical-localization-selection/1"
 write(a.out/"selection-frozen.json",frozen);write(a.out/"fit-selection-assessment.json",{"nativeSelected":frozen,"fitBaseline":aggregate(actual["fit"]),"selectionBaseline":aggregate(actual["selection"]),"actualProfileEvidence":q,"fitRowsSha256":sha((a.out/"fit-actual.json").read_bytes()),"selectionRowsSha256":sha((a.out/"selection-actual.json").read_bytes())});print(json.dumps(frozen),flush=True)
def prepare_held():
 frozen=read(a.out/"selection-frozen.json");assert frozen["heldOpened"]is False
 prior=set()
 for root in(a.prior_metric,a.expanded_metric,a.box_held):
  for key in("fit","selection","held"):
   path=root/(key+".json")
   if path.exists():prior.update(r["sourceGroup"]for r in read(path))
 for x in ("/tmp/control-joint-visual-held/original-images.json","/tmp/control-reserved-visual-graphs/original-image-attribution.json","/tmp/control-automatic-scene-fresh/original-images.json","/tmp/control-automatic-scene-fresh-second/original-images.json"):
  prior.update(read(pathlib.Path(x)))
 if (a.scene_source/"held-annotations.json").exists():prior.update(r["image"]for r in read(a.scene_source/"held-annotations.json"))
 classes=set(read(a.prior_metric/"manifest.json")["classIds"])
 path=a.box_held/"test-boxes.csv";meta={r["ImageID"]:r for r in csv.DictReader(open(a.source/"test-images-with-rotation.csv"))if r["ImageID"]not in prior and r["Rotation"]in("0","0.0")and r["License"].startswith(("https://creativecommons.org/licenses/by/","http://creativecommons.org/licenses/by/"))}
 buckets=collections.defaultdict(list)
 for r in csv.DictReader(open(path)):
  gid=r["ImageID"];label=r["LabelName"]
  if gid not in meta or label not in classes or any(r[k]!="0"for k in("IsGroupOf","IsDepiction","IsInside")):continue
  box=[float(r[k])for k in("XMin","YMin","XMax","YMax")]
  if min(box)<0 or max(box)>1 or box[0]>=box[2]or box[1]>=box[3]:continue
  buckets[label].append((sha(json.dumps(["new-native-hierarchy-held/1",gid,box]).encode()),gid,box))
 used=set(prior);selected=[]
 for label,rows in sorted(buckets.items(),key=lambda x:(len(x[1]),x[0])):
  n=0
  for _,gid,box in sorted(rows):
   if gid in used:continue
   r=meta[gid];selected.append({"id":gid,"classId":label,"box":box,"license":r["License"],"author":r["Author"],"authorProfileURL":r["AuthorProfileURL"],"originalLandingURL":r["OriginalLandingURL"],"imageURL":"https://open-images-dataset.s3.amazonaws.com/test/"+gid+".jpg"});used.add(gid);n+=1
   if n==5:break
 write(a.out/"held-selected.json",selected);write(a.out/"held-plan.json",{"freshSelected":len(selected),"originalAnnotationSha256":sha(path.read_bytes()),"frozenSelectionSha256":sha((a.out/"selection-frozen.json").read_bytes()),"excludedPriorGroups":len(prior),"freshSelectedSha256":sha((a.out/"held-selected.json").read_bytes()),"heldOpenedAfterSelectionFrozen":True})
def acquire_held():
 rows=read(a.out/"held-selected.json");images=a.out/"held-images";images.mkdir(exist_ok=True)
 def download(r):
  try:
   with urllib.request.urlopen(urllib.request.Request(r["imageURL"],headers={"User-Agent":"Asterion Original Source Research/1"}),timeout=45)as response:raw=response.read()
   path=images/(r["id"]+".jpg");path.write_bytes(raw)
   with Image.open(path)as im:im.verify()
   return {**r,"sourceSha256":sha(raw)}
  except Exception as e:return {**r,"error":str(e)}
 with concurrent.futures.ThreadPoolExecutor(max_workers=a.lanes)as e:actual=list(e.map(download,rows))
 write(a.out/"held-acquired.json",actual);print("actual held original photographs",sum("error"not in r for r in actual),flush=True)
def assess_held():
 plan=read(a.out/"held-plan.json");assert sha((a.out/"selection-frozen.json").read_bytes())==plan["frozenSelectionSha256"]
 selected=read(a.out/"selection-frozen.json")["selectedProfile"];rows=[r for r in read(a.out/"held-acquired.json")if "error"not in r]
 actual=assess(rows,a.out/"held-images",selected);write(a.out/"held-actual.json",actual)
 result={"schema":"asterion.control.native-hierarchical-localization-held-assessment/1","originalHeldPlan":plan,"nativeFrozenSelection":read(a.out/"selection-frozen.json"),"actualGlobalBaseline":aggregate(actual),"actualHierarchical":aggregate(actual,selected),"actualSourcePhotos":len(actual),"actualSourceRowsSha256":sha((a.out/"held-actual.json").read_bytes()),"annotationsNeverSentToProposalInference":True,"verifiedNegativeBackgroundEstablished":False,"objectDetectionEstablished":False,"candidateActivated":False,"externalModel":False}
 write(a.out/"assessment.json",result);print(json.dumps(result),flush=True)
if a.phase=="fit-selection":fit_selection()
elif a.phase=="prepare-held":prepare_held()
elif a.phase=="acquire-held":acquire_held()
else:assess_held()
