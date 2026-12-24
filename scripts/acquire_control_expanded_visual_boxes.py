#!/usr/bin/env python3
"""Stream official source rows without storing the large original CSV on disk."""
import argparse, csv, hashlib, heapq, io, json, pathlib, urllib.request, collections
p=argparse.ArgumentParser()
p.add_argument("--out",type=pathlib.Path,required=True)
p.add_argument("--metric",type=pathlib.Path,required=True)
a=p.parse_args();a.out.mkdir(exist_ok=True,parents=True)
def write(name,obj):(a.out/name).write_text(json.dumps(obj,sort_keys=True,indent=2)+"\n")
def sha(b):return hashlib.sha256(b).hexdigest()
prior=set()
for k in ("fit","selection","held"):
 prior.update(r["sourceGroup"]for r in json.loads((a.metric/(k+".json")).read_text()))
for x in ("/tmp/control-joint-visual-held/original-images.json","/tmp/control-reserved-visual-graphs/original-image-attribution.json","/tmp/control-automatic-scene-fresh/original-images.json","/tmp/control-automatic-scene-fresh-second/original-images.json"):
 prior.update(json.loads(pathlib.Path(x).read_text()))
classes=json.loads((a.metric/"fit-frozen.json").read_text())["model"]["classIds"]
urls={"boxes":"https://storage.googleapis.com/openimages/v6/oidv6-train-annotations-bbox.csv","metadata":"https://storage.googleapis.com/openimages/2018_04/train/train-images-boxable-with-rotation.csv"}
plan={"schema":"asterion.control.original-expanded-photograph-crop-fit-plan/1","originalSourceURLs":urls,"enrolledClassIds":classes,"groupsExcluded":len(prior),"excludedGroupsSha256":sha("\n".join(sorted(prior)).encode()),"fitQuotaPerClass":60,"selectionQuotaPerClass":20,"candidatePoolPerClassPartition":700,"partitionRule":"original image id sha256 first eight bytes mod 5 (0 selection, otherwise fit)","selectionOrder":"deterministic source image and box SHA-256, one new group globally","license":"CC BY original photo metadata; original rotation zero","excludedBoxes":"group-of, depiction, inside, invalid geometry","externalModel":False,"heldSourceOpened":False}
write("plan.json",plan)
class Raw(io.RawIOBase):
 def __init__(self,url):self.r=urllib.request.urlopen(urllib.request.Request(url,headers={"User-Agent":"Asterion Original Source Research/1"}),timeout=120);self.h=hashlib.sha256();self.n=0
 def readable(self):return True
 def readinto(self,b):
  data=self.r.read(len(b));n=len(data);b[:n]=data;self.h.update(data);self.n+=n;return n
 def close(self):
  self.r.close();super().close()
def csv_rows(url):
 raw=Raw(url);wrapper=io.TextIOWrapper(io.BufferedReader(raw,buffer_size=1<<20),encoding="utf-8",newline="")
 return raw,wrapper,csv.DictReader(wrapper)
heaps=collections.defaultdict(list);count=0
raw,f,rows=csv_rows(urls["boxes"])
for r in rows:
 count+=1
 if count%2_000_000==0:print("box source rows",count,"bytes",raw.n,flush=True)
 label=r["LabelName"];gid=r["ImageID"]
 if label not in classes or gid in prior or any(r[k]!="0"for k in ("IsGroupOf","IsDepiction","IsInside")):continue
 b=[float(r[k])for k in ("XMin","YMin","XMax","YMax")]
 if min(b)<0 or max(b)>1 or b[0]>=b[2]or b[1]>=b[3]:continue
 key=(label,"selection"if int(sha(gid.encode())[:16],16)%5==0 else "fit")
 line=json.dumps([gid,b],separators=(",",":"));rank=int(sha(("asterion-expand-original-box/1:"+line).encode()),16)
 h=heaps[key]
 if len(h)<700:heapq.heappush(h,(-rank,line))
 elif -rank>h[0][0]:heapq.heapreplace(h,(-rank,line))
box_receipt={"source":urls["boxes"],"sha256":raw.h.hexdigest(),"bytes":raw.n,"rows":count};f.close()
candidates=collections.defaultdict(list);wanted=set()
for (label,partition),h in heaps.items():
 for _,line in sorted(h,reverse=True):
  gid,b=json.loads(line);wanted.add(gid);candidates[(label,partition)].append((gid,b))
metadata={};count=0
raw,f,rows=csv_rows(urls["metadata"])
for r in rows:
 count+=1
 if count%1_000_000==0:print("metadata source rows",count,"bytes",raw.n,flush=True)
 gid=r["ImageID"]
 if gid in wanted and r["Rotation"]in ("0","0.0")and r["License"].startswith(("https://creativecommons.org/licenses/by/","http://creativecommons.org/licenses/by/")):metadata[gid]=r
metadata_receipt={"source":urls["metadata"],"sha256":raw.h.hexdigest(),"bytes":raw.n,"rows":count};f.close()
selected=[];used=set(prior)
for (label,part),rows in sorted(candidates.items(),key=lambda x:(sum(g in metadata for g,_ in x[1]),x[0])):
 quota=plan["fitQuotaPerClass"]if part=="fit"else plan["selectionQuotaPerClass"];n=0
 for gid,b in rows:
  if gid not in metadata or gid in used:continue
  r=metadata[gid];selected.append({"id":gid,"classId":label,"partition":part,"box":b,"license":r["License"],"author":r["Author"],"authorProfileURL":r["AuthorProfileURL"],"originalLandingURL":r["OriginalLandingURL"],"imageURL":"https://open-images-dataset.s3.amazonaws.com/train/"+gid+".jpg"});used.add(gid);n+=1
  if n==quota:break
write("selected.json",selected);write("source-receipt.json",{"boxes":box_receipt,"metadata":metadata_receipt,"actualSelected":len(selected),"eligibleLicenseGroups":len(metadata),"selectedSha256":sha((a.out/"selected.json").read_bytes()),"counts":{k:dict(collections.Counter(r["classId"]for r in selected if r["partition"]==k))for k in ("fit","selection")}})
print("complete",len(selected),flush=True)
