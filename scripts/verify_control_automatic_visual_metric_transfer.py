#!/usr/bin/env python3
"""Actual native learned source-region metric on automatic raw-photo proposals.
Same previously frozen localization experiment, with no transfer tuning or
annotation labels passed to either native inference process."""
import argparse,pathlib,json,subprocess,concurrent.futures
from PIL import Image
from verify_control_automatic_visual_region_classes import crop,native
from verify_control_visual_region_proposals import iou,read,write,sha
def prepare(source,metric,out):
 previous=read(source/"assessment.json");plan=read(source/"manifest.json");freeze=read(metric/"selection-frozen.json");fit=read(metric/"fit-frozen.json")
 assert freeze["modelSha256"]==sha((metric/"fit-frozen.json").read_bytes()) and freeze["selectionSha256"]==sha((metric/"selection-assessment.json").read_bytes())
 manifest={"schema":"asterion.control.automatic-native-metric-transfer-plan/1","originalAutomaticPlanSha256":sha((source/"manifest.json").read_bytes()),"originalAutomaticHeldTargetsSha256":plan["heldTargetsSha256"],"previousActualAutomaticAssessmentSha256":sha((source/"assessment.json").read_bytes()),"previousActualAutomaticBaseline":previous["actualIndependentAnnotatedRecall"],"frozenMetricModelSha256":freeze["modelSha256"],"frozenMetricModelDigest":fit["modelDigest"],"frozenMetricSelectionSha256":sha((metric/"selection-frozen.json").read_bytes()),"selectedProfile":freeze["selectedProfile"],"proposalWeight":plan["proposalWeight"],"presentationBudgets":plan["presentationBudgets"],"heldParametersUpdated":False,"annotationTargetsNeverSentToNative":True,"externalModel":False}
 write(out/"manifest.json",manifest)
def lane(images,kernel,ranker,model,profile,rows,manifest,index):
 result=[]
 with subprocess.Popen([str(kernel)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as p,subprocess.Popen([str(ranker),str(model),str(profile),"268435456"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as r:
  for i,row in enumerate(rows):
   path=images/"images"/(row["image"]+".jpg");assert sha(path.read_bytes())==row["sourceSha256"]
   with Image.open(path)as im:
    im=im.convert("RGB");rgb=im.resize((96,96),Image.Resampling.BILINEAR).tobytes()
    proposed=native(p,{"operation":"cognition.vision.propose_regions","rgb96":list(rgb),"weights":[manifest["proposalWeight"]],"limit":max(manifest["presentationBudgets"]),"grant":{"memoryBytes":64<<20}})
    predictions=[]
    for proposal in proposed["profiles"][0]["regions"]:
     pixels=crop(im,proposal["box"]);ranked=native(r,{"rgb96":list(pixels)})
     assert ranked["rasterSha256"]==sha(pixels) and ranked["allEnrolledClassesScored"]==40 and ranked["candidateActivated"]==False and ranked["modelDigest"]==manifest["frozenMetricModelDigest"]
     predictions.append({"box":proposal["box"],"baseline":ranked["baselineRankedSourceClasses"][:5],"candidate":[v["sourceClassId"]for v in ranked["rankedRegionHypotheses"][:5]]})
   detail=[]
   for budget in manifest["presentationBudgets"]:
    targets=[]
    for truth in row["targets"]:
     overlaps=[p for p in predictions[:budget]if iou(truth["box"],p["box"])>=.5]
     targets.append({"localized":bool(overlaps),**{f"{mode}Top{k}":any(truth["classId"]in p[mode][:k]for p in overlaps)for mode in ("baseline","candidate")for k in (1,5)}})
    detail.append({"budget":budget,"targets":len(targets),**{k:sum(t[k]for t in targets)for k in ("localized","baselineTop1","baselineTop5","candidateTop1","candidateTop5")}})
   result.append({"image":row["image"],"sourceSha256":row["sourceSha256"],"metrics":detail,"proposalsRanked":len(predictions),"allClassScores":len(predictions)*40,"actualPredictionsSha256":sha(json.dumps(predictions,separators=(",",":")).encode())})
   if(i+1)%5==0:print(json.dumps({"lane":index,"completedImages":i+1,"total":len(rows)}),flush=True)
  p.stdin.close();r.stdin.close()
 return result
def held(images,source,metric,kernel,ranker,out,lanes):
 manifest=read(out/"manifest.json");assert sha((source/"held.json").read_bytes())==manifest["originalAutomaticHeldTargetsSha256"] and sha((metric/"fit-frozen.json").read_bytes())==manifest["frozenMetricModelSha256"] and sha((metric/"selection-frozen.json").read_bytes())==manifest["frozenMetricSelectionSha256"]
 rows=read(source/"held.json");groups=[rows[i::lanes]for i in range(lanes)]
 with concurrent.futures.ThreadPoolExecutor(max_workers=lanes)as ex:result=[r for group in ex.map(lambda x:lane(images,kernel,ranker,metric/"fit-frozen.json",metric/"selection-frozen.json",x[1],manifest,x[0]),enumerate(groups))for r in group]
 result.sort(key=lambda r:r["image"]);metrics=[]
 for budget in manifest["presentationBudgets"]:
  rs=[m for r in result for m in r["metrics"]if m["budget"]==budget]
  metrics.append({"budget":budget,**{k:sum(r[k]for r in rs)for k in ["targets","localized","baselineTop1","baselineTop5","candidateTop1","candidateTop5"]}})
 parity=all(a["targets"]==b["targets"] and a["localized"]==b["localized"] and a["baselineTop1"]==b["localizedClassTop1"] and a["baselineTop5"]==b["localizedClassTop5"]for a,b in zip(metrics,manifest["previousActualAutomaticBaseline"]))
 write(out/"actual-rows.json",result);summary={"schema":"asterion.control.automatic-native-visual-metric-transfer-assessment/1","manifest":manifest,"actualNativeImages":len(result),"actualNativeProposalsRanked":sum(r["proposalsRanked"]for r in result),"allNativeClassScores":sum(r["allClassScores"]for r in result),"actualIndependentAnnotatedRecall":metrics,"priorAutomaticBaselineExactParity":parity,"actualRowsSha256":sha((out/"actual-rows.json").read_bytes()),"verifiedNegativeBackgroundEstablished":False,"objectDetectionEstablished":False,"relationMeaningEstablished":False,"candidateActivated":False,"generalVisualQualified":False,"externalModel":False}
 write(out/"assessment.json",summary);print(json.dumps({k:v for k,v in summary.items()if k!="manifest"}),flush=True)
 if not parity:raise SystemExit(1)
def main():
 p=argparse.ArgumentParser();p.add_argument("--phase",required=True,choices=["prepare","held"]);p.add_argument("--source",type=pathlib.Path,required=True);p.add_argument("--metric",type=pathlib.Path,required=True);p.add_argument("--images",type=pathlib.Path);p.add_argument("--kernel",type=pathlib.Path);p.add_argument("--ranker",type=pathlib.Path);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--lanes",type=int,default=5);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 if a.phase=="prepare":prepare(a.source,a.metric,a.out)
 else:held(a.images,a.source,a.metric,a.kernel,a.ranker,a.out,a.lanes)
if __name__=="__main__":main()
