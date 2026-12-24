#!/usr/bin/env python3
"""Frozen expanded region head: evaluate previously unused official test
photos stratified by original visual relationship source triples.
Original source labels never enter candidate prediction, only held assessment.
"""
import argparse,collections,csv,hashlib,json,pathlib,sys
import numpy as np
from fit_control_expanded_relation_regions import decoder,download_features,metrics,sha
def main():
 p=argparse.ArgumentParser();p.add_argument("--source",type=pathlib.Path,required=True);p.add_argument("--repo",type=pathlib.Path,required=True);p.add_argument("--fit",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--previous-images",type=pathlib.Path,required=True);a=p.parse_args()
 a.out.mkdir(parents=True,exist_ok=True)
 frozen_raw=(a.fit/"selection-frozen.json").read_bytes();frozen=json.loads(frozen_raw);weights=(a.fit/"weights.f32").read_bytes()
 assert sha(weights)==frozen["weightsSha256"] and not frozen["heldOpenedAfterSelectionFrozen"] and not frozen["heldParametersUpdated"]
 ids=frozen["sourceClassIds"];lookup={x:i for i,x in enumerate(ids)}
 original_model=json.loads((a.repo/"native/control-intelligence/assets/visual/original-visual-relation-model.json").read_text());relations=set(original_model["global"])
 excluded=set(json.loads(a.previous_images.read_text()))
 meta={r["ImageID"]:r for r in csv.DictReader(open(a.source/"test-images-with-rotation.csv"))if r["License"].startswith("https://creativecommons.org/licenses/by/") and r["Rotation"]in ("0","0.0") and r["ImageID"]not in excluded}
 grouped=collections.defaultdict(dict)
 for row in csv.DictReader(open(a.source/"test-annotations-vrd.csv")):
  uid=row["ImageID"];triple=(row["LabelName1"],row["LabelName2"],row["RelationshipLabel"])
  if uid not in meta or triple[0]not in lookup or triple[1]not in lookup or triple[2]not in relations:continue
  b1=[float(row[k+"1"])for k in ("XMin","YMin","XMax","YMax")];b2=[float(row[k+"2"])for k in ("XMin","YMin","XMax","YMax")]
  if b1==b2 or not all(0<=b[0]<b[2]<=1 and 0<=b[1]<b[3]<=1 for b in (b1,b2)):continue
  r={"id":uid,"truth":list(triple),"box1":b1,"box2":b2}
  grouped[triple][json.dumps(r,sort_keys=True)]=r
 pairs=[];coverage={}
 for triple,rows in sorted(grouped.items()):
  ordered=sorted(rows.items(),key=lambda x:sha(("control-expanded-original-held-triple/1:"+x[0]).encode()))
  unique=[];repeat=[];images=set()
  for _,row in ordered:
   if row["id"]in images:repeat.append(row)
   else:images.add(row["id"]);unique.append(row)
  selected=(unique+repeat)[:30];pairs.extend(selected);coverage["|".join(triple)]={"eligible":len(rows),"sampled":len(selected)}
 all_crops={}
 for r in pairs:
  for i,key in enumerate(("box1","box2")):
   crop={"id":r["id"],"box":r[key],"classId":r["truth"][i],"partition":"held"}
   all_crops[json.dumps(crop,sort_keys=True)]=crop
 sample={"schema":"asterion.control.expanded-original-relation-region-held-sampling/1","selectionFrozenSha256":sha(frozen_raw),"heldSourceAnnotations":{name:sha((a.source/name).read_bytes())for name in ("test-annotations-vrd.csv","test-images-with-rotation.csv")},"priorTestImageManifestSha256":sha(a.previous_images.read_bytes()),"previouslyEvaluatedOriginalTestImagesExcluded":len(excluded),"maxPairsPerSourceTriple":30,"stratification":"whole original test image diversity first, deterministic source-triple stratified sample; no fit or parameter adaptation","sourceTripleCoverage":coverage,"pairs":pairs}
 (a.out/"held-pairs.json").write_text(json.dumps(sample,sort_keys=True))
 print(json.dumps({"candidateClasses":len(ids),"eligibleTripleGroups":len(coverage),"heldPairs":len(pairs),"heldCrops":len(all_crops),"images":len({r["id"]for r in pairs})}),flush=True)
 _,pooled=decoder(a.repo);download_features(a,sorted(all_crops.values(),key=lambda x:(x["id"],x["classId"],x["box"])),meta,"test",pooled,a.out)
 data=json.loads((a.out/"crop-metadata.json").read_text());f=np.load(a.out/"features.npy");y=np.array([lookup[r["classId"]]for r in data])
 w=np.frombuffer(weights,dtype="<f4");k=len(ids);w,b=w[:288*k].reshape(288,k),w[288*k:]
 logits=f@w+b;r=metrics(logits,y,k)
 majority=np.bincount(y,minlength=k)
 # Source fit class-frequency baseline, not held majority selection.
 fit_rows=json.loads((a.fit/"fit-selection/crop-metadata.json").read_text());freq=np.bincount([lookup[x["classId"]]for x in fit_rows if x["partition"]=="fit"],minlength=k)
 baseline=metrics(np.tile(freq,(len(y),1)),y,k)
 old_asset=a.repo/"native/control-intelligence/assets/visual";old_assessment=json.loads((old_asset/"original-visual-region-head-assessment.json").read_text());old_ids=old_assessment["sourceClassIds"];old_k=len(old_ids)
 old_weights=np.frombuffer((old_asset/"original-visual-region-head.f32").read_bytes(),dtype="<f4")
 old_logit=f@old_weights[:288*old_k].reshape(288,old_k)+old_weights[288*old_k:]
 old_index={x:i for i,x in enumerate(old_ids)};common=np.array([x["classId"]in old_index for x in data])
 common_metrics=None
 if common.any():
  old_y=np.array([old_index[x["classId"]]for x in data if x["classId"]in old_index])
  common_metrics={"oldHead":metrics(old_logit[common],old_y,old_k),"expandedHead":metrics(logits[common],y[common],k)}
 np.savez_compressed(a.out/"held-native-reference.npz",logits=logits,labels=y)
 summary={**frozen,"heldOpenedAfterSelectionFrozen":True,"heldParametersUpdated":False,"held":r,"originalFitFrequencyBaseline":baseline,"oldHeadCommonClassComparison":common_metrics,"oldHeadClassCoverage":int(common.sum()),"heldClassSupport":{ids[i]:int(n)for i,n in enumerate(majority)},"heldSamplingSha256":sha((a.out/"held-pairs.json").read_bytes()),"heldAttributionSha256":sha((a.out/"original-image-attribution.json").read_bytes()),"heldOriginalAnnotationSha256":sample["heldSourceAnnotations"],"heldPhotosDisjointFromPriorJointPhotoTest":True,"heldAllObservedCropAnnotations":len(data),"priorJointTestPhotoCountExcluded":len(excluded),"qualifiedAnnotatedExpandedRegionRanking":r["macroTop1"]>baseline["macroTop1"],"actualNativeParityEstablished":False,"objectDetectionEstablished":False,"generalVisualQualified":False}
 (a.out/"assessment.json").write_text(json.dumps(summary,indent=2,sort_keys=True)+"\n")
 print(json.dumps(summary),flush=True)
if __name__=="__main__":main()
