#!/usr/bin/env python3
"""Acquire original CC-BY Open Images photo samples by disjoint image groups.
Images remain local; original annotation and attribution pins are retained.
"""
import argparse,collections,concurrent.futures,csv,hashlib,json,pathlib,time,urllib.request
from PIL import Image
CLASSES=["Person","Car","Dog","Cat","Bird","Bicycle","Chair","Table","Bottle","Flower","Tree","Horse","Motorcycle","Boat","Building"]
COUNTS={"fit":220,"selection":20,"held":40}
def sha(b):return hashlib.sha256(b).hexdigest()
def partition(image):
 n=int(sha(("control-original-photo-image-partition/1:"+image).encode())[:8],16)%100
 return "fit" if n<70 else "selection" if n<85 else "held"
def main():
 p=argparse.ArgumentParser();p.add_argument("source",type=pathlib.Path);p.add_argument("out",type=pathlib.Path);a=p.parse_args()
 a.out.mkdir(parents=True,exist_ok=True);images=a.out/"images";images.mkdir(exist_ok=True)
 files=["class-descriptions-boxable.csv","validation-annotations-bbox.csv","validation-images-with-rotation.csv","validation-annotations-vrd.csv"]
 pins={name:sha((a.source/name).read_bytes())for name in files}
 classes={r["DisplayName"]:r["LabelName"] for r in csv.DictReader(open(a.source/files[0]))}
 labels={classes[name]:name for name in CLASSES}
 meta={r["ImageID"]:r for r in csv.DictReader(open(a.source/files[2])) if r["License"].startswith("https://creativecommons.org/licenses/by/") and r["Rotation"] in ("0","0.0")}
 rows=collections.defaultdict(list);eligible=collections.defaultdict(set)
 for r in csv.DictReader(open(a.source/files[1])):
  id=r["ImageID"]
  if id not in meta or r["Confidence"]!="1" or r["IsGroupOf"]!="0" or r["IsDepiction"]!="0":continue
  box=[float(r[k])for k in ["XMin","YMin","XMax","YMax"]]
  if not (0<=box[0]<box[2]<=1 and 0<=box[1]<box[3]<=1):continue
  arow={"label":r["LabelName"],"box":box,"source":r["Source"],"occluded":r["IsOccluded"],"truncated":r["IsTruncated"]}
  rows[id].append(arow)
  if r["LabelName"] in labels and (box[2]-box[0])*(box[3]-box[1])>=.02:eligible[(r["LabelName"],partition(id))].add(id)
 chosen=set();coverage={}
 for label in sorted(labels):
  for part,count in COUNTS.items():
   source=sorted(eligible[(label,part)],key=lambda id:sha(("control-original-photo-candidate-order/1:"+label+":"+id).encode()))
   selected=source[:count];chosen.update(selected);coverage[f"{labels[label]}:{part}"]=len(selected)
 def download(id):
  path=images/(id+".jpg")
  url=f"https://open-images-dataset.s3.amazonaws.com/validation/{id}.jpg"
  for attempt in range(3):
   try:
    if not path.exists():
     with urllib.request.urlopen(urllib.request.Request(url,headers={"User-Agent":"Asterion Original Source Research/1"}),timeout=25) as resp:
      data=resp.read(15<<20)
     if not data:raise ValueError("empty source")
     tmp=path.with_suffix(".tmp");tmp.write_bytes(data);tmp.replace(path)
    data=path.read_bytes()
    with Image.open(path) as im:im.verify()
    return id,{"source":url,"sha256":sha(data),"bytes":len(data)}
   except Exception as e:
    if attempt==2:return id,{"error":str(e)}
    if path.exists():path.unlink()
    time.sleep(.2*(attempt+1))
 records={};errors={}
 ordered=sorted(chosen)
 with concurrent.futures.ThreadPoolExecutor(max_workers=6) as pool:
  for i,(id,source) in enumerate(pool.map(download,ordered)):
   if "error" in source:errors[id]=source["error"]
   else:
    row=meta[id];records[id]={"partition":partition(id),"imageSource":source,"imageId":id,"originalLandingURL":row["OriginalLandingURL"],"author":row["Author"],"authorProfileURL":row["AuthorProfileURL"],"license":row["License"],"originalMd5":row["OriginalMD5"],"annotations":rows[id]}
   if (i+1)%100==0:print(f"{i+1}/{len(ordered)} original images: {len(records)} downloaded, {len(errors)} failed",flush=True)
 counts=collections.Counter()
 for id,row in records.items():counts[row["partition"]+":images"]+=1
 manifest={"schema":"asterion.control.original-photo-source-groups/1","originalSource":"https://storage.googleapis.com/openimages/web/download_v7.html","annotationLicense":"CC BY 4.0","imageLicense":"original CC BY metadata, separate attribution retained; no raw images redistributed",
 "originalAnnotationSha256":pins,"classes":labels,"partitionCounts":counts,"selectionCoverage":coverage,"partitionBy":"whole source image ID; deterministic SHA split before choosing classes","records":records,"failedOriginalImages":errors,"externalModel":False}
 (a.out/"manifest.json").write_text(json.dumps(manifest,ensure_ascii=False,sort_keys=True,separators=(',',':')))
 print(json.dumps({"selectedImages":len(chosen),"downloadedImages":len(records),"failedImages":len(errors),"counts":counts,"coverage":coverage}))
if __name__=="__main__":main()
