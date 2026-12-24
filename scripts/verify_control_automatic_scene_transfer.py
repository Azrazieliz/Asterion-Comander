#!/usr/bin/env python3
"""Fresh original photographic scene transfer. Source annotations never
enter automatic native pixels, proposals, class hypotheses or relations."""
import argparse,pathlib,json,csv,hashlib,collections,urllib.request,concurrent.futures,subprocess
from PIL import Image
def sha(x):return hashlib.sha256(x).hexdigest()
def read(p):return json.loads(p.read_text())
def write(p,x):p.write_text(json.dumps(x,indent=2,sort_keys=True)+"\n")
def prepare(source,metric,out,prior_run=None):
 fit=read(metric/"fit-frozen.json");select=read(metric/"selection-frozen.json")
 assert fit["modelDigest"]==select["modelDigest"]
 prior=set()
 for p in (metric/"fit.json",metric/"selection.json",metric/"held.json"):
  prior.update(x["sourceGroup"]for x in read(p))
 for p in (pathlib.Path("/tmp/control-joint-visual-held/original-images.json"),pathlib.Path("/tmp/control-reserved-visual-graphs/original-image-attribution.json")):
  prior.update(read(p))
 if prior_run:
  prior.update(r["image"]for r in read(prior_run/"held-annotations.json"))
 classes=set(fit["model"]["classIds"]);relation=json.loads(pathlib.Path("native/control-intelligence/assets/visual/original-visual-relation-model.json").read_text())["global"];annotations=collections.defaultdict(list)
 meta={}
 for row in csv.DictReader(open(source/"test-images-with-rotation.csv")):
  if row["ImageID"]not in prior and row["Rotation"]in ("0","0.0")and row["License"].startswith("https://creativecommons.org/licenses/by/"):
   meta[row["ImageID"]]=row
 for r in csv.DictReader(open(source/"test-annotations-vrd.csv")):
  id=r["ImageID"]
  if id not in meta or r["LabelName1"]not in classes or r["LabelName2"]not in classes or r["RelationshipLabel"]not in relation:continue
  box=lambda k:[float(r[x+str(k)])for x in ("XMin","YMin","XMax","YMax")]
  a,b=box(1),box(2)
  if min(a+b)<0 or max(a+b)>1 or a[0]>=a[2]or a[1]>=a[3]or b[0]>=b[2]or b[1]>=b[3]:continue
  annotations[id].append({"subject":r["LabelName1"],"object":r["LabelName2"],"subjectBox":a,"objectBox":b,"relation":r["RelationshipLabel"]})
 eligible=[id for id,v in annotations.items()if len(v)>=2]
 ordered=sorted(eligible,key=lambda x:sha((("asterion-fresh-automatic-scene-original/2:" if prior_run else "asterion-fresh-automatic-scene-original/1:")+x).encode()))[:64]
 assert len(ordered)==64
 rows=[{"image":id,"originalRelations":annotations[id],"license":meta[id]["License"],"author":meta[id]["Author"],"authorProfileURL":meta[id]["AuthorProfileURL"],"originalLandingURL":meta[id]["OriginalLandingURL"],"imageURL":"https://open-images-dataset.s3.amazonaws.com/test/"+id+".jpg"}for id in ordered]
 write(out/"held-annotations.json",rows)
 plan={"schema":"asterion.control.fresh-automatic-native-scene-transfer-plan/1","originalSource":"https://storage.googleapis.com/openimages/web/download_v7.html","originalSourceAnnotationSha256":sha((source/"test-annotations-vrd.csv").read_bytes()),"originalSourceImageMetadataSha256":sha((source/"test-images-with-rotation.csv").read_bytes()),"metricModelSha256":sha((metric/"fit-frozen.json").read_bytes()),"metricFrozenSelectionSha256":sha((metric/"selection-frozen.json").read_bytes()),"metricModelDigest":fit["modelDigest"],"excludedPreviouslyUsedSourceImageGroups":len(prior),"freshEligibleOriginalPhotos":len(eligible),"freshSelectedPhotos":len(rows),"originalAnnotatedRelations":sum(len(r["originalRelations"])for r in rows),"annotationPlanSha256":sha((out/"held-annotations.json").read_bytes()),"sourceSelection":"frozen deterministic SHA order among previously unseen original official test CC BY photographs with enrolled annotated endpoints and at least two relation rows","originalFullRasterSize":384,"proposalWeight":0.75,"regionPresentationBudget":24,"classPresentationChoices":3,"edgePresentationBudget":512,"edgeEvaluationBudgets":[64,256,512],"annotationLabelsSentToNative":False,"heldParametersUpdated":False,"rawSourceRedistributed":False,"externalModel":False}
 if prior_run:
  plan.update({"sourceRasterProfile":"aspect-preserving-longest-side","regionPresentationBudget":48,"priorHeldAnnotationSha256":sha((prior_run/"held-annotations.json").read_bytes()),"nativeCropPreprocessing":"aspect-preserving neutral-128 letterbox"})
 write(out/"manifest.json",plan);print(json.dumps(plan))
def prepare_corrected(prior,out):
 plan=read(prior/"manifest.json")
 assert sha((prior/"held-annotations.json").read_bytes())==plan["annotationPlanSha256"]
 for name in ("held-annotations.json","original-images.json"):
  (out/name).write_bytes((prior/name).read_bytes())
 (out/"images").symlink_to((prior/"images").resolve(),target_is_directory=True)
 plan.update({"sourceRasterProfile":"aspect-preserving-longest-side","historicalRegression":True,"freshHeld":False,"originalRegressionAssessmentSha256":sha((prior/"assessment.json").read_bytes()),"nativeCropPreprocessing":"aspect-preserving neutral-128 letterbox"})
 write(out/"manifest.json",plan);print(json.dumps(plan))
def acquire(out,lanes):
 plan=read(out/"manifest.json");assert sha((out/"held-annotations.json").read_bytes())==plan["annotationPlanSha256"];rows=read(out/"held-annotations.json");images=out/"images";images.mkdir(exist_ok=True)
 def download(r):
  name=r["image"];path=images/(name+".jpg")
  try:
   if not path.exists():
    with urllib.request.urlopen(urllib.request.Request(r["imageURL"],headers={"User-Agent":"Asterion Original Source Research/1"}),timeout=45)as response:raw=response.read()
    path.write_bytes(raw)
   raw=path.read_bytes()
   with Image.open(path)as im:im.verify()
   return name,{"sha256":sha(raw),"bytes":len(raw),"license":r["license"],"author":r["author"],"authorProfileURL":r["authorProfileURL"],"originalLandingURL":r["originalLandingURL"],"imageURL":r["imageURL"]}
  except Exception as e:return name,{"error":str(e)}
 with concurrent.futures.ThreadPoolExecutor(max_workers=lanes)as ex:result=dict(ex.map(download,rows))
 write(out/"original-images.json",result);print(json.dumps({"actualAcquiredImages":sum("sha256"in v for v in result.values()),"failed":sum("error"in v for v in result.values())}))
def iou(a,b):
 x=max(0,min(a[2],b[2])-max(a[0],b[0]));y=max(0,min(a[3],b[3])-max(a[1],b[1]));i=x*y
 return i/max(1e-12,(a[2]-a[0])*(a[3]-a[1])+(b[2]-b[0])*(b[3]-b[1])-i)
def held(out,metric,ranker,lanes):
 plan=read(out/"manifest.json");assert sha((metric/"fit-frozen.json").read_bytes())==plan["metricModelSha256"] and sha((metric/"selection-frozen.json").read_bytes())==plan["metricFrozenSelectionSha256"] and sha((out/"held-annotations.json").read_bytes())==plan["annotationPlanSha256"]
 raw=read(out/"original-images.json");source=[r for r in read(out/"held-annotations.json")if "sha256"in raw[r["image"]]]
 def lane(index,rows):
  results=[]
  with subprocess.Popen([str(ranker),str(metric/"fit-frozen.json"),str(metric/"selection-frozen.json"),"536870912"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as p:
   for i,row in enumerate(rows):
    path=out/"images"/(row["image"]+".jpg");assert sha(path.read_bytes())==raw[row["image"]]["sha256"]
    with Image.open(path)as im:
     size=plan["originalFullRasterSize"]
     if plan.get("sourceRasterProfile")=="aspect-preserving-longest-side":
      scale=size/max(im.size);dimensions=tuple(max(1,round(n*scale))for n in im.size)
     else:dimensions=(size,size)
     rgb=im.convert("RGB").resize(dimensions,Image.Resampling.BILINEAR).tobytes()
    q={"rgb":list(rgb),"width":dimensions[0],"height":dimensions[1],"proposalWeight":plan["proposalWeight"],"regionLimit":plan["regionPresentationBudget"],"classChoices":plan["classPresentationChoices"],"edgeLimit":plan["edgePresentationBudget"]}
    p.stdin.write(json.dumps(q,separators=(",",":"))+"\n");p.stdin.flush();r=json.loads(p.stdout.readline());assert r["ok"],r;scene=r["result"]
    assert scene["originalRasterSha256"]==sha(rgb)and scene["modelDigest"]==plan["metricModelDigest"]and scene["candidatePairIdentitiesSupplied"]is False and scene["objectDetectionEstablished"]is False
    regions=scene["regions"];facts=[]
    for truth in row["originalRelations"]:
     a=[p for p in regions if iou(p["box"],truth["subjectBox"])>=.5];b=[p for p in regions if iou(p["box"],truth["objectBox"])>=.5]
     pairs=[(x,y)for x in a for y in b if x["regionOrdinal"]!=y["regionOrdinal"]and iou(x["box"],y["box"])<.85]
     fact={"pairLocalized":bool(pairs),"baselineEndpointTop1":any(x["separateBaselineClass"]==truth["subject"]and y["separateBaselineClass"]==truth["object"]for x,y in pairs),"metricEndpointTop1":any(x["classCandidates"][0]==truth["subject"]and y["classCandidates"][0]==truth["object"]for x,y in pairs),"metricEndpointTop3":any(truth["subject"]in x["classCandidates"]and truth["object"]in y["classCandidates"]for x,y in pairs)}
     for budget in plan["edgeEvaluationBudgets"]:
      for mode,key in [("joint","rankedJointTripleHypotheses"),("metricSeparate","rankedSeparateMetricTripleHypotheses"),("baseline","rankedSeparateBaselineTripleHypotheses")]:
       fact[f"{mode}Top{budget}"]=any(t["subjectSourceClass"]==truth["subject"]and t["objectSourceClass"]==truth["object"]and t["relation"]==truth["relation"]and iou(regions[t["subjectRegion"]]["box"],truth["subjectBox"])>=.5 and iou(regions[t["objectRegion"]]["box"],truth["objectBox"])>=.5 for t in scene[key][:budget])
     facts.append(fact)
    metrics={k:sum(f[k]for f in facts)for k in facts[0]};results.append({"image":row["image"],"sourceSha256":raw[row["image"]]["sha256"],"originalAnnotatedRelations":len(facts),"metrics":metrics,"nativeClassScores":scene["nativeClassScores"],"nativeDirectedRegionPairs":scene["nativeDirectedRegionPairs"],"nativeConditionalTripleScores":scene["nativeConditionalTripleScores"],"nativeBaselineRelationScores":scene["nativeBaselineRelationScores"],"nativeOutputSha256":sha(json.dumps(scene,separators=(",",":")).encode())})
    if(i+1)%4==0:print(json.dumps({"lane":index,"completedPhotos":i+1,"total":len(rows)}),flush=True)
  return results
 groups=[source[i::lanes]for i in range(lanes)]
 with concurrent.futures.ThreadPoolExecutor(max_workers=lanes)as ex:rows=[r for group in ex.map(lambda x:lane(x[0],x[1]),enumerate(groups))for r in group]
 rows.sort(key=lambda r:r["image"]);write(out/"actual-rows.json",rows)
 summary={"schema":"asterion.control.fresh-automatic-native-scene-transfer-assessment/1","manifest":plan,"actualFreshPhotographs":0 if plan.get("historicalRegression") else len(rows),"actualAssessedPhotographs":len(rows),"actualAnnotatedRelations":sum(r["originalAnnotatedRelations"]for r in rows),"originalSourceFailedPhotos":len(raw)-len(rows),"metrics":{k:sum(r["metrics"][k]for r in rows)for k in rows[0]["metrics"]},"actualNativeClassScores":sum(r["nativeClassScores"]for r in rows),"actualNativeDirectedRegionPairs":sum(r["nativeDirectedRegionPairs"]for r in rows),"actualNativeConditionalTripleScores":sum(r["nativeConditionalTripleScores"]for r in rows),"actualNativeBaselineRelationScores":sum(r["nativeBaselineRelationScores"]for r in rows),"actualRowsSha256":sha((out/"actual-rows.json").read_bytes()),"annotationTargetsNeverSentToNative":True,"heldParametersUpdated":False,"verifiedNegativeBackgroundEstablished":False,"objectDetectionEstablished":False,"relationshipExistsEstablished":False,"complexVisualMeaningEstablished":False,"externalModel":False,"candidateActivated":False}
 write(out/"assessment.json",summary);print(json.dumps({k:v for k,v in summary.items()if k!="manifest"}),flush=True)
def main():
 p=argparse.ArgumentParser();p.add_argument("--phase",required=True,choices=["prepare","prepare-corrected","acquire","held"]);p.add_argument("--source",type=pathlib.Path,required=True);p.add_argument("--metric",type=pathlib.Path,required=True);p.add_argument("--ranker",type=pathlib.Path);p.add_argument("--prior-run",type=pathlib.Path);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--lanes",type=int,default=3);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 if a.phase=="prepare":prepare(a.source,a.metric,a.out,a.prior_run)
 elif a.phase=="prepare-corrected":prepare_corrected(a.prior_run,a.out)
 elif a.phase=="acquire":acquire(a.out,a.lanes)
 else:held(a.out,a.metric,a.ranker,a.lanes)
if __name__=="__main__":main()
