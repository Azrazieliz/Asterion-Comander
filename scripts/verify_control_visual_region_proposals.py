#!/usr/bin/env python3
"""Actual native automatic localization over original licensed photo bytes.
Annotation boxes are used only by the independent evaluator. No image
labels or boxes are passed to the native region proposal operation."""
import argparse,pathlib,json,hashlib,subprocess,collections
from PIL import Image
PROFILES=[0.,.25,.5,.75,1.]
BUDGETS=[32,64,128]
def sha(b):return hashlib.sha256(b).hexdigest()
def write(p,v):p.write_text(json.dumps(v,indent=2,sort_keys=True)+"\n")
def read(p):return json.loads(p.read_text())
def prepare(source,out):
 f=read(source/"frozen.json");attribution=read(source/"original-images.json");boxes=collections.defaultdict(set)
 for r in f["rows"]:
  boxes[r["image"]].update(tuple(r[k])for k in ("b1","b2"))
 lanes={"selection":[],"held":[]}
 for image,targets in sorted(boxes.items()):
  path=source/"images"/(image+".jpg");image_sha=sha(path.read_bytes());assert image_sha==attribution[image]["sha256"]
  lane="selection"if int(sha(("control-region-proposal-split-v1:"+image).encode())[:8],16)%100<55 else"held"
  lanes[lane].append({"image":image,"sourceSha256":image_sha,"boxes":sorted(targets)})
 assert all(lanes.values()) and not({r["image"]for r in lanes["selection"]}&{r["image"]for r in lanes["held"]})
 for k,rows in lanes.items():write(out/(k+".json"),rows)
 manifest={"schema":"asterion.control.original-photo-region-proposal-split/1","originalAnnotationSha256":f["originalAnnotationSha256"],"priorOriginalPhotoReceiptSha256":sha((source/"frozen.json").read_bytes()),"originalAttributionSha256":sha((source/"original-images.json").read_bytes()),"sourceImageCount":len(boxes),"uniqueAnnotatedBoxes":sum(len(b)for b in boxes.values()),"partitions":{k:{"images":len(v),"uniqueBoxes":sum(len(r["boxes"])for r in v),"sha256":sha((out/(k+".json")).read_bytes())}for k,v in lanes.items()},"profileGrid":PROFILES,"presentationBudgets":BUDGETS,"originalImagesDisjoint":True,"previouslyUsedPhotoLabelsForDifferentRankingTask":True,"proposalAlgorithmNeverTunedOnHeldBoxes":True,"sourceRasterDecode":"PIL RGB bilinear resize 96x96","externalModel":False}
 write(out/"manifest.json",manifest);print(json.dumps(manifest["partitions"]))
def iou(a,b):
 overlap=max(0,min(a[2],b[2])-max(a[0],b[0]))*max(0,min(a[3],b[3])-max(a[1],b[1]))
 return overlap/((a[2]-a[0])*(a[3]-a[1])+(b[2]-b[0])*(b[3]-b[1])-overlap) if overlap else 0.
def assess(source,kernel,out,lane,weights):
 manifest=read(out/"manifest.json");p=out/(lane+".json");assert sha(p.read_bytes())==manifest["partitions"][lane]["sha256"]
 rows=read(p);metrics={w:{b:{"targets":0,"iouSum":0.,"recall30":0,"recall50":0,"recall70":0}for b in BUDGETS}for w in weights};detail=[];source_pins=[]
 with subprocess.Popen([str(kernel)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as proc:
  for i,row in enumerate(rows):
   path=source/"images"/(row["image"]+".jpg");assert sha(path.read_bytes())==row["sourceSha256"]
   with Image.open(path)as im:rgb=im.convert("RGB").resize((96,96),Image.Resampling.BILINEAR).tobytes()
   request={"operation":"cognition.vision.propose_regions","rgb96":list(rgb),"weights":weights,"limit":max(BUDGETS),"grant":{"memoryBytes":64<<20}}
   proc.stdin.write(json.dumps(request)+"\n");proc.stdin.flush();res=json.loads(proc.stdout.readline())
   if not res["ok"]:raise RuntimeError(res["error"])
   result=res["result"];assert result["rasterSha256"]==sha(rgb) and result["objectDetectionEstablished"]==False
   assert len(result["profiles"])==len(weights)
   record={"image":row["image"],"sourceSha256":row["sourceSha256"],"rasterSha256":result["rasterSha256"],"allGridCandidates":result["allGridCandidates"],"allImageCandidates":result["allImageCandidates"],"profiles":[]}
   for profile,w in zip(result["profiles"],weights):
    assert profile["weight"]==w
    proposals=[q["box"]for q in profile["regions"]];assert len(proposals)>=max(BUDGETS)
    ranked=[]
    for budget in BUDGETS:
     overlaps=[max(iou(box,p)for p in proposals[:budget])for box in row["boxes"]];m=metrics[w][budget]
     m["targets"]+=len(overlaps);m["iouSum"]+=sum(overlaps)
     for label,th in (("recall30",.3),("recall50",.5),("recall70",.7)):m[label]+=sum(x>=th for x in overlaps)
     ranked.append({"budget":budget,"actualBestIou":overlaps})
    record["profiles"].append({"weight":w,"metrics":ranked,"proposalDigest":sha(json.dumps(proposals,separators=(",",":")).encode())})
   detail.append(record)
   if (i+1)%25==0:print(json.dumps({"partition":lane,"images":i+1,"total":len(rows)}),flush=True)
  proc.stdin.close()
 summary=[]
 for w,v in metrics.items():
  summary.append({"weight":w,"budgets":[{"budget":b,"targets":m["targets"],"meanBestIou":m["iouSum"]/m["targets"],"recall30":m["recall30"],"recall50":m["recall50"],"recall70":m["recall70"]}for b,m in v.items()]})
 write(out/(lane+"-assessment.json"),{"partition":lane,"actualNativeAllImages":len(rows),"profiles":summary,"actualImageDetails":detail});print(json.dumps({"partition":lane,"profiles":summary}),flush=True)
 return summary
def select(source,kernel,out):
 profiles=assess(source,kernel,out,"selection",PROFILES)
 chosen=max(profiles,key=lambda p:(sum(b["recall50"]+b["recall70"]for b in p["budgets"]),sum(b["meanBestIou"]for b in p["budgets"]),-p["weight"]))
 freeze={"selectedWeight":chosen["weight"],"selectionCriteria":"sum of box recall counts at IoU .50 and .70 across fixed presentation budgets; mean best IoU tie; smaller visual weight final tie","selectionAssessmentSha256":sha((out/"selection-assessment.json").read_bytes()),"heldParametersUpdated":False}
 write(out/"selection-frozen.json",freeze);print(json.dumps(freeze))
def held(source,kernel,out):
 freeze=read(out/"selection-frozen.json");assert sha((out/"selection-assessment.json").read_bytes())==freeze["selectionAssessmentSha256"]
 weights=[0.]if freeze["selectedWeight"]==0 else[0.,freeze["selectedWeight"]]
 profiles=assess(source,kernel,out,"held",weights)
 write(out/"assessment.json",{"schema":"asterion.control.original-photo-region-proposal-assessment/1","manifest":read(out/"manifest.json"),"selectionFrozen":freeze,"actualHeldProfiles":profiles,"actualHeldEvidenceSha256":sha((out/"held-assessment.json").read_bytes()),"annotationBoxesNotProvidedToNative":True,"objectClassRecognitionEvaluated":False,"generalVisualQualified":False,"androidDeviceExecuted":False,"externalModel":False})
def main():
 p=argparse.ArgumentParser();p.add_argument("--phase",required=True,choices=["prepare","selection","held"]);p.add_argument("--source",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--kernel",type=pathlib.Path);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 if a.phase=="prepare":prepare(a.source,a.out)
 elif a.phase=="selection":select(a.source,a.kernel,a.out)
 else:held(a.source,a.kernel,a.out)
if __name__=="__main__":main()
