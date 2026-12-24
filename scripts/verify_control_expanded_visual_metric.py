#!/usr/bin/env python3
"""Acquire original source crops, derive native descriptors and fit expanded
class bank without opening fresh evaluation labels before selection."""
import argparse,pathlib,json,hashlib,io,urllib.request,concurrent.futures,collections,sys
from PIL import Image
import numpy as np
p=argparse.ArgumentParser()
p.add_argument("--phase",choices=["acquire","extract","fit"],required=True)
p.add_argument("--out",type=pathlib.Path,required=True)
p.add_argument("--old",type=pathlib.Path,required=True)
p.add_argument("--scripts",type=pathlib.Path,required=True)
p.add_argument("--kernel",type=pathlib.Path,required=True)
p.add_argument("--lanes",type=int,default=6)
p.add_argument("--memory",type=int,default=2560<<20)
a=p.parse_args();a.out.mkdir(exist_ok=True,parents=True);sys.path.insert(0,str(a.scripts.resolve()))
from verify_control_automatic_visual_region_classes import crop
from verify_control_visual_metric_learning import extract,source_rows,invoke,read,write,sha
SIZE=96*96*3
def acquire():
 source=read(a.out/"selected.json");receipt=read(a.out/"source-receipt.json")
 assert sha((a.out/"selected.json").read_bytes())==receipt["selectedSha256"]
 def one(r):
  try:
   with urllib.request.urlopen(urllib.request.Request(r["imageURL"],headers={"User-Agent":"Asterion Original Source Research/1"}),timeout=45)as response:raw=response.read()
   with Image.open(io.BytesIO(raw))as im:rgb=crop(im.convert("RGB"),r["box"])
   assert len(rgb)==SIZE
   return r,{"sourceSha256":sha(raw),"sourceBytes":len(raw),"rasterSha256":sha(rgb)},rgb
  except Exception as e:return r,{"error":str(e)},None
 metadata=[];fail=[];groups=set()
 with open(a.out/"crops.bin","wb")as f,concurrent.futures.ThreadPoolExecutor(max_workers=a.lanes)as ex:
  for i,(r,receipt,rgb)in enumerate(ex.map(one,source)):
   if rgb is None:fail.append({**r,**receipt})
   else:
    assert r["id"]not in groups;groups.add(r["id"])
    f.write(rgb);metadata.append({**r,**receipt,"cropIndex":len(metadata)})
   if(i+1)%100==0:print("actual raw photos",i+1,"successful",len(metadata),flush=True)
 write(a.out/"crop-metadata.json",metadata);write(a.out/"failed-photos.json",fail)
 old=read(a.old/"manifest.json");parts={}
 for key in ("fit","selection"):
  rows=[{"rowId":"train-original:"+str(r["cropIndex"]),"sourceGroup":r["id"],"classId":r["classId"],"rasterSha256":r["rasterSha256"],"cropIndex":r["cropIndex"]}for r in metadata if r["partition"]==key]
  dest=a.out/(key+".json");write(dest,rows);parts[key]={"rows":len(rows),"imageGroups":len(rows),"sha256":sha(dest.read_bytes())}
 manifest={"schema":"asterion.control.expanded-original-photo-source/1","originalFitMetadataSha256":sha((a.out/"crop-metadata.json").read_bytes()),"originalFitRasterBytesSha256":sha((a.out/"crops.bin").read_bytes()),"originalBaselineHeadSha256":old["originalBaselineHeadSha256"],"classIds":old["classIds"],"partitions":parts,"sourcePhotoFailures":len(fail),"originalSourceReceiptSha256":sha((a.out/"source-receipt.json").read_bytes()),"oldSourceManifestSha256":sha((a.old/"manifest.json").read_bytes()),"externalModel":False}
 write(a.out/"manifest.json",manifest);print(json.dumps(parts),flush=True)
def fit():
 m=read(a.out/"manifest.json");old=read(a.old/"manifest.json")
 # All original groups must remain disjoint across the combined partitions.
 combined={}
 for key in ("fit","selection"):
  combined[key]=source_rows(a.old,key)+source_rows(a.out,key)
 assert not({r["sourceGroup"]for r in combined["fit"]}&{r["sourceGroup"]for r in combined["selection"]})
 grid=[{"prototypes":k,"localWeight":w}for k in (1,4,8,16)for w in (0.,.25,.5,.75,1.)]
 source=sha((m["originalFitMetadataSha256"]+old["originalFitMetadataSha256"]).encode())
 q={"operation":"cognition.vision.metric_fit","sourceRoot":source,"classIds":m["classIds"],"rows":combined["fit"],"prototypeCounts":[1,4,8,16],"grant":{"memoryBytes":a.memory}}
 model=invoke(a.kernel,q);write(a.out/"fit-frozen.json",model)
 selection=invoke(a.kernel,{"operation":"cognition.vision.metric_assess","model":model["model"],"modelDigest":model["modelDigest"],"rows":combined["selection"],"profiles":grid,"grant":{"memoryBytes":a.memory}})
 write(a.out/"selection-assessment.json",selection)
 chosen=max(selection["profiles"],key=lambda p:(p["macroTop1"],p["top1"],p["top5"],-p["prototypes"],-p["localWeight"]))
 write(a.out/"selection-frozen.json",{"modelDigest":model["modelDigest"],"modelSha256":sha((a.out/"fit-frozen.json").read_bytes()),"selectionSha256":sha((a.out/"selection-assessment.json").read_bytes()),"selectedProfile":{k:chosen[k]for k in ("prototypes","localWeight")},"fitRows":len(combined["fit"]),"selectionRows":len(combined["selection"]),"fitGroupsDisjointFromSelection":True,"freshHeldOpened":False,"heldParametersUpdated":False,"candidateActivated":False})
 print(json.dumps({"fitRows":len(combined["fit"]),"selectionRows":len(combined["selection"]),"chosen":chosen,"baseline":selection["baseline"]}),flush=True)
if a.phase=="acquire":acquire()
elif a.phase=="extract":
 for key in ("fit","selection"):extract(a.kernel,a.out,a.out,key,a.lanes)
else:fit()
