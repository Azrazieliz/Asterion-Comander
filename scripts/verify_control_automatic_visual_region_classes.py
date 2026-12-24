#!/usr/bin/env python3
"""Native proposal plus native region classifier on original held photos.
No annotated boxes, labels or pair identities enter either inference stage.
This measures annotated-region recall only, not negative-background precision."""
import argparse,pathlib,json,hashlib,subprocess,collections,concurrent.futures,math
from PIL import Image
from verify_control_visual_region_proposals import iou,read,write,sha
PROFILE="expanded-relation-pooled"
BUDGETS=[32,64]
def prepare(source,localization,model,out):
 f=read(source/"frozen.json");held=read(localization/"held.json");freeze=read(localization/"selection-frozen.json");receipt=read(model);ids=set(receipt["sourceClassIds"])
 allowed={r["image"]:r for r in held};targets=collections.defaultdict(set)
 for row in f["rows"]:
  if row["image"] not in allowed:continue
  for key,idx in [("b1",0),("b2",1)]:
   if row["truth"][idx]in ids:targets[row["image"]].add((tuple(row[key]),row["truth"][idx]))
 rows=[{"image":name,"sourceSha256":row["sourceSha256"],"targets":[{"box":b,"classId":c}for b,c in sorted(targets[name])]}for name,row in sorted(allowed.items())];write(out/"held.json",rows)
 manifest={"schema":"asterion.control.automatic-region-class-held-plan/1","heldImageCount":len(rows),"annotatedEnrolledTargets":sum(len(r["targets"])for r in rows),"heldTargetsSha256":sha((out/"held.json").read_bytes()),"originalSourceAnnotationSha256":f["originalAnnotationSha256"],"localizationSelectionSha256":sha((localization/"selection-frozen.json").read_bytes()),"proposalWeight":freeze["selectedWeight"],"classificationProfile":PROFILE,"classifierAssessmentSha256":sha(model.read_bytes()),"classifierWeightsSha256":receipt["weightsSha256"],"sourceClasses":receipt["sourceClassIds"],"presentationBudgets":BUDGETS,"allOriginalSourceClassesScored":True,"annotationTargetsNeverSentToNative":True,"alreadyAssessedForDifferentSuppliedCropRanking":True,"noParametersUpdated":True,"externalModel":False}
 write(out/"manifest.json",manifest);print(json.dumps({"heldImages":len(rows),"targets":manifest["annotatedEnrolledTargets"]}))
def crop(im,b):
 w,h=im.size;left=max(0,min(w-1,math.floor(b[0]*w)));top=max(0,min(h-1,math.floor(b[1]*h)));right=max(left+1,min(w,math.ceil(b[2]*w)));bottom=max(top+1,min(h,math.ceil(b[3]*h)))
 image=im.crop((left,top,right,bottom));w,h=image.size;s=96/max(w,h);nw,nh=max(1,round(w*s)),max(1,round(h*s))
 out=Image.new("RGB",(96,96),(128,128,128));out.paste(image.resize((nw,nh),Image.Resampling.BILINEAR),((96-nw)//2,(96-nh)//2));return out.tobytes()
def native(proc,request):
 proc.stdin.write(json.dumps(request,separators=(",",":"))+"\n");proc.stdin.flush();r=json.loads(proc.stdout.readline())
 if not r["ok"]:raise RuntimeError(r["error"])
 return r["result"]
def lane(source,kernel,rows,manifest,index):
 result=[]
 with subprocess.Popen([str(kernel)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as proc:
  for i,row in enumerate(rows):
   path=source/"images"/(row["image"]+".jpg");assert sha(path.read_bytes())==row["sourceSha256"]
   with Image.open(path)as im:
    im=im.convert("RGB");rgb=im.resize((96,96),Image.Resampling.BILINEAR).tobytes()
    proposed=native(proc,{"operation":"cognition.vision.propose_regions","rgb96":list(rgb),"weights":[manifest["proposalWeight"]],"limit":max(BUDGETS),"grant":{"memoryBytes":64<<20}})
    assert proposed["rasterSha256"]==sha(rgb) and proposed["objectDetectionEstablished"]==False
    predictions=[]
    for proposal in proposed["profiles"][0]["regions"]:
     pixels=crop(im,proposal["box"])
     classified=native(proc,{"operation":"cognition.vision.region_hypotheses","rgb96":list(pixels),"regionProfile":PROFILE,"grant":{"memoryBytes":64<<20}})
     assert classified["rasterSha256"]==sha(pixels) and classified["allEnrolledRegionClasses"]==len(manifest["sourceClasses"]) and classified["headSha256"]==manifest["classifierWeightsSha256"]
     assert classified["objectDetectionEstablished"]==False
     predictions.append({"box":proposal["box"],"candidateClasses":[x["sourceClassId"]for x in classified["rankedRegionHypotheses"][:5]],"rasterSha256":classified["rasterSha256"]})
   detail=[]
   for budget in BUDGETS:
    targets=[]
    for truth in row["targets"]:
     overlaps=[p for p in predictions[:budget]if iou(truth["box"],p["box"])>=.5]
     targets.append({"localized":bool(overlaps),"classTop1":any(p["candidateClasses"][0]==truth["classId"]for p in overlaps),"classTop5":any(truth["classId"]in p["candidateClasses"]for p in overlaps)})
    detail.append({"budget":budget,"targets":len(targets),"localized":sum(x["localized"]for x in targets),"localizedClassTop1":sum(x["classTop1"]for x in targets),"localizedClassTop5":sum(x["classTop5"]for x in targets)})
   result.append({"image":row["image"],"sourceSha256":row["sourceSha256"],"metrics":detail,"proposalsClassified":len(predictions),"allClassRows":len(predictions)*len(manifest["sourceClasses"]),"nativePredictionSha256":sha(json.dumps(predictions,separators=(",",":")).encode())})
   if (i+1)%5==0:print(json.dumps({"lane":index,"completedImages":i+1,"total":len(rows)}),flush=True)
  proc.stdin.close()
 return result
def assess(source,kernel,out,lanes):
 manifest=read(out/"manifest.json");p=out/"held.json";assert sha(p.read_bytes())==manifest["heldTargetsSha256"]
 rows=read(p);groups=[rows[i::lanes]for i in range(lanes)]
 with concurrent.futures.ThreadPoolExecutor(max_workers=lanes)as ex:result=[r for group in ex.map(lambda x:lane(source,kernel,x[1],manifest,x[0]),enumerate(groups))for r in group]
 result.sort(key=lambda r:r["image"]);metrics=[]
 for budget in BUDGETS:
  rs=[m for r in result for m in r["metrics"]if m["budget"]==budget]
  metrics.append({"budget":budget,**{k:sum(r[k]for r in rs)for k in ["targets","localized","localizedClassTop1","localizedClassTop5"]}})
 write(out/"actual-rows.json",result)
 summary={"schema":"asterion.control.automatic-region-class-held-assessment/1","manifest":manifest,"actualNativeImages":len(result),"actualNativeProposalsClassified":sum(r["proposalsClassified"]for r in result),"allNativeClassScores":sum(r["allClassRows"]for r in result),"actualIndependentAnnotatedRecall":metrics,"actualRowsSha256":sha((out/"actual-rows.json").read_bytes()),"verifiedNegativeBackgroundEstablished":False,"objectDetectionEstablished":False,"relationMeaningEstablished":False,"generalVisualQualified":False,"androidDeviceExecuted":False,"externalModel":False}
 write(out/"assessment.json",summary);print(json.dumps({k:v for k,v in summary.items()if k!="manifest"}),flush=True)
def main():
 p=argparse.ArgumentParser();p.add_argument("--phase",required=True,choices=["prepare","held"]);p.add_argument("--source",type=pathlib.Path,required=True);p.add_argument("--localization",type=pathlib.Path);p.add_argument("--model",type=pathlib.Path);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--kernel",type=pathlib.Path);p.add_argument("--lanes",type=int,default=3);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 if a.phase=="prepare":prepare(a.source,a.localization,a.model,a.out)
 else:assess(a.source,a.kernel,a.out,a.lanes)
if __name__=="__main__":main()
