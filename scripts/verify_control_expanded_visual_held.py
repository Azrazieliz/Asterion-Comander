#!/usr/bin/env python3
"""Independent official test box evaluation after both candidates frozen.
No fresh annotation or crop enters either preselected metric bank."""
import argparse,pathlib,json,hashlib,csv,urllib.request,concurrent.futures,collections,io,sys
from PIL import Image
p=argparse.ArgumentParser();p.add_argument("--phase",choices=["prepare","acquire","extract","assess"],required=True)
for k in ("out","old","expanded","source","scripts","kernel"):p.add_argument("--"+k,type=pathlib.Path,required=True)
p.add_argument("--supervised-fit",type=pathlib.Path,required=True);p.add_argument("--lanes",type=int,default=6);p.add_argument("--memory",type=int,default=2560<<20);a=p.parse_args();a.out.mkdir(exist_ok=True,parents=True);sys.path.insert(0,str(a.scripts.resolve()))
from verify_control_automatic_visual_region_classes import crop
from verify_control_visual_metric_learning import extract,source_rows,invoke,read,write,sha
URL="https://storage.googleapis.com/openimages/v5/test-annotations-bbox.csv"
def frozen():
 models={}
 for name,root in [("prior",a.old),("expanded",a.expanded)]:
  f=read(root/"fit-frozen.json");s=read(root/"selection-frozen.json");assert f["modelDigest"]==s["modelDigest"] and sha((root/"fit-frozen.json").read_bytes())==s["modelSha256"]
  models[name]={"modelSha256":s["modelSha256"],"modelDigest":f["modelDigest"],"selectionSha256":sha((root/"selection-frozen.json").read_bytes()),"selectedProfile":s["selectedProfile"]}
 return models
def prepare():
 models=frozen();supervised=read(a.supervised_fit);assert supervised["heldOpened"] is False;supervised_pin=sha(a.supervised_fit.read_bytes());old=read(a.old/"manifest.json");classes=set(old["classIds"])
 prior=set()
 for root in (a.old,a.expanded):
  for key in ("fit","selection","held"):
   path=root/(key+".json")
   if path.exists():prior.update(r["sourceGroup"]for r in read(path))
 for x in ("/tmp/control-joint-visual-held/original-images.json","/tmp/control-reserved-visual-graphs/original-image-attribution.json","/tmp/control-automatic-scene-fresh/original-images.json","/tmp/control-automatic-scene-fresh-second/original-images.json"):
  prior.update(read(pathlib.Path(x)))
 plan={"schema":"asterion.control.expanded-visual-independent-box-transfer-plan/1","frozenModels":models,"supervisedFitSha256":supervised_pin,"priorGroupCount":len(prior),"priorGroupSha256":sha("\n".join(sorted(prior)).encode()),"originalSource":URL,"originalMetadataSha256":sha((a.source/"test-images-with-rotation.csv").read_bytes()),"quotaPerEnrolledClass":20,"sourceSelection":"deterministic SHA among original CC BY test photographs; exclude all prior groups; one distinct group globally; no group, depiction, inside boxes","heldParametersUpdated":False,"externalModel":False}
 write(a.out/"plan.json",plan)
 dest=a.out/"test-boxes.csv"
 if not dest.exists():
  with urllib.request.urlopen(URL,timeout=120)as r,open(dest,"wb")as f:
   while chunk:=r.read(1<<20):f.write(chunk)
 meta={r["ImageID"]:r for r in csv.DictReader(open(a.source/"test-images-with-rotation.csv"))if r["ImageID"]not in prior and r["Rotation"]in ("0","0.0")and r["License"].startswith(("https://creativecommons.org/licenses/by/","http://creativecommons.org/licenses/by/"))}
 buckets=collections.defaultdict(list);count=0
 for r in csv.DictReader(open(dest)):
  count+=1;gid=r["ImageID"];label=r["LabelName"]
  if gid not in meta or label not in classes or any(r[k]!="0"for k in ("IsGroupOf","IsDepiction","IsInside")):continue
  box=[float(r[k])for k in ("XMin","YMin","XMax","YMax")]
  if min(box)<0 or max(box)>1 or box[0]>=box[2]or box[1]>=box[3]:continue
  buckets[label].append((sha(json.dumps(["asterion-fresh-expanded-original-box/1",gid,box]).encode()),gid,box))
 selected=[];used=set(prior)
 for label,rows in sorted(buckets.items(),key=lambda x:(len(x[1]),x[0])):
  n=0
  for _,gid,box in sorted(rows):
   if gid in used:continue
   r=meta[gid];selected.append({"id":gid,"classId":label,"box":box,"license":r["License"],"author":r["Author"],"authorProfileURL":r["AuthorProfileURL"],"originalLandingURL":r["OriginalLandingURL"],"imageURL":"https://open-images-dataset.s3.amazonaws.com/test/"+gid+".jpg"});used.add(gid);n+=1
   if n==20:break
 write(a.out/"selected.json",selected);write(a.out/"source-receipt.json",{"originalBoxSha256":sha(dest.read_bytes()),"originalBoxRows":count,"selectedRows":len(selected),"selectedSha256":sha((a.out/"selected.json").read_bytes()),"selectedByClass":dict(collections.Counter(r["classId"]for r in selected))})
def acquire():
 plan=read(a.out/"plan.json");assert frozen()==plan["frozenModels"] and sha(a.supervised_fit.read_bytes())==plan["supervisedFitSha256"]
 source=read(a.out/"selected.json");assert sha((a.out/"selected.json").read_bytes())==read(a.out/"source-receipt.json")["selectedSha256"]
 def one(r):
  try:
   with urllib.request.urlopen(urllib.request.Request(r["imageURL"],headers={"User-Agent":"Asterion Original Source Research/1"}),timeout=45)as response:raw=response.read()
   with Image.open(io.BytesIO(raw))as im:rgb=crop(im.convert("RGB"),r["box"])
   return r,{"sourceSha256":sha(raw),"sourceBytes":len(raw),"rasterSha256":sha(rgb)},rgb
  except Exception as e:return r,{"error":str(e)},None
 metadata=[];fail=[]
 with open(a.out/"crops.bin","wb")as f,concurrent.futures.ThreadPoolExecutor(max_workers=a.lanes)as ex:
  for i,(r,receipt,rgb)in enumerate(ex.map(one,source)):
   if rgb is None:fail.append({**r,**receipt})
   else:f.write(rgb);metadata.append({**r,**receipt,"cropIndex":len(metadata)})
   if(i+1)%100==0:print("actual independent photographs",i+1,"successful",len(metadata),flush=True)
 write(a.out/"crop-metadata.json",metadata);write(a.out/"failed-photos.json",fail)
 rows=[{"rowId":"fresh-test-box:"+str(r["cropIndex"]),"sourceGroup":r["id"],"classId":r["classId"],"rasterSha256":r["rasterSha256"],"cropIndex":r["cropIndex"]}for r in metadata]
 write(a.out/"held.json",rows);old=read(a.old/"manifest.json")
 write(a.out/"manifest.json",{"originalBaselineHeadSha256":old["originalBaselineHeadSha256"],"classIds":old["classIds"],"partitions":{"held":{"rows":len(rows),"imageGroups":len(rows),"sha256":sha((a.out/"held.json").read_bytes())}},"originalPhotoMetadataSha256":sha((a.out/"crop-metadata.json").read_bytes()),"failedPhotos":len(fail)})
def assess():
 plan=read(a.out/"plan.json");assert frozen()==plan["frozenModels"] and sha(a.supervised_fit.read_bytes())==plan["supervisedFitSha256"]
 held=source_rows(a.out,"held");actual={}
 for name,root in [("prior",a.old),("expanded",a.expanded)]:
  f=read(root/"fit-frozen.json");s=read(root/"selection-frozen.json")
  actual[name]=invoke(a.kernel,{"operation":"cognition.vision.metric_assess","model":f["model"],"modelDigest":f["modelDigest"],"rows":held,"profiles":[s["selectedProfile"]],"grant":{"memoryBytes":a.memory}})
 report={"schema":"asterion.control.expanded-visual-independent-box-transfer-assessment/1","plan":read(a.out/"plan.json"),"originalSource":read(a.out/"source-receipt.json"),"manifest":read(a.out/"manifest.json"),"nativeActual":actual,"suppliedOriginalCropLabelsOnlyForIndependentAssessment":True,"objectDetectionEstablished":False,"complexVisualMeaningEstablished":False,"candidateActivated":False,"externalModel":False}
 write(a.out/"assessment.json",report);print(json.dumps(actual),flush=True)
if a.phase=="prepare":prepare()
elif a.phase=="acquire":acquire()
elif a.phase=="extract":extract(a.kernel,a.out,a.out,"held",a.lanes)
else:assess()
