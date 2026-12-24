#!/usr/bin/env python3
"""Actual native expanded region and relation assessment on frozen original
held source annotations. The selected candidate profile was fixed before
official held crop processing. All enrolled triples are scored per pair.
"""
import argparse,collections,concurrent.futures,hashlib,json,pathlib,subprocess
import numpy as np
def sha(x):return hashlib.sha256(x).hexdigest()
def native_call(p,q):
 p.stdin.write(json.dumps(q,separators=(',',':'))+"\n");p.stdin.flush();r=json.loads(p.stdout.readline())
 if r.get("ok")is False:raise RuntimeError(r)
 return r.get("result",r)
def triple(row):return [row["subjectSourceClass"],row["objectSourceClass"],row["relation"]]
def main():
 p=argparse.ArgumentParser();p.add_argument("--repo",type=pathlib.Path,required=True);p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--held",type=pathlib.Path,required=True);p.add_argument("--native-fit",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--revision",required=True);a=p.parse_args()
 a.out.mkdir(parents=True,exist_ok=True)
 comparison=json.loads((a.native_fit/"selection-comparison-frozen.json").read_text());profile="expanded-relation-native"if comparison["selectedForResearchComparisonBeforeHeld"]=="native-original-embedding"else"expanded-relation-pooled"
 data=json.loads((a.held/"crop-metadata.json").read_text());all_pairs=json.loads((a.held/"held-pairs.json").read_text())["pairs"];rows={};by_class=collections.defaultdict(list)
 rgb=np.memmap(a.held/"crops.bin",dtype=np.uint8,mode="r",shape=(len(data),96*96*3))
 for i,r in enumerate(data):
  rows[(r["id"],tuple(r["box"]))]=i;by_class[r["classId"]].append(i)
 assets=a.repo/"native/control-intelligence/assets/visual";f=np.load(a.held/"features.npy")
 native_embed=np.load(a.native_fit/"held-categorical.npz")["embedding"]
 parity=[]
 # At least one real source crop per enrolled observed class, plus a
 # distinct second if available. Compare actual compiled source head logits.
 for kind,feature,width in (("expanded-relation-pooled",f,288),("expanded-relation-native",native_embed,96)):
  short=kind.rsplit('-',1)[1];receipt=json.loads((assets/f"original-expanded-relation-region-{short}-assessment.json").read_text())
  ids=receipt["sourceClassIds"];k=len(ids);w=np.frombuffer((assets/f"original-expanded-relation-region-{short}.f32").read_bytes(),dtype="<f4");w,b=w[:width*k].reshape(width,k),w[width*k:]
  indexes=[i for label,group in sorted(by_class.items())for i in group[:2]]
  proc=subprocess.Popen([str(a.kernel)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
  differences=[];exact_top=0
  try:
   for i in indexes:
    r=native_call(proc,{"operation":"cognition.vision.region_hypotheses","regionProfile":kind,"rgb96":rgb[i].tolist(),"grant":{"memoryBytes":64<<20}})
    assert r["regionProfile"]==kind and r["allEnrolledRegionClasses"]==k and r["headSha256"]==receipt["weightsSha256"] and not r["objectDetectionEstablished"] and not r["verifiedSceneTruthEstablished"]
    scores=feature[i]@w+b;actual=np.empty(k,np.float64)
    for row in r["rankedRegionHypotheses"]:actual[row["classIndex"]]=row["visualLogit"]
    differences.append(float(np.max(np.abs(actual-scores))))
    exact_top+=int(r["rankedRegionHypotheses"][0]["classIndex"]==int(np.argmax(scores)))
    assert r["rasterSha256"]==data[i]["rasterSha256"]
   parity.append({"profile":kind,"actualSourceCrops":len(indexes),"actualSourceClassCount":k,"exactTopClass":exact_top,"maxAbsoluteLogitDifference":max(differences),"nativeHeadSha256":receipt["weightsSha256"]})
  finally:proc.stdin.close();proc.wait()
 groups=collections.defaultdict(list)
 for r in all_pairs:
  if (r["id"],tuple(r["box1"]))in rows and (r["id"],tuple(r["box2"]))in rows:groups[r["id"]].append(r)
 batches=[[]for _ in range(6)]
 for i,chunk in enumerate(sorted(groups.items())):batches[i%6].append(chunk)
 def lane(batch):
  records=[];proc=subprocess.Popen([str(a.kernel)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
  try:
   for uid,items in batch:
    for row in items:
     i,j=rows[(uid,tuple(row["box1"]))],rows[(uid,tuple(row["box2"]))]
     r=native_call(proc,{"operation":"cognition.vision.joint_region_relationships","regionProfile":profile,"subjectRgb96":rgb[i].tolist(),"objectRgb96":rgb[j].tolist(),"subjectBox":row["box1"],"objectBox":row["box2"],"rankLimit":10,"grant":{"memoryBytes":64<<20}})
     assert r["regionProfile"]==profile and r["classPairsScored"]==1600 and r["tripleCandidatesScored"]==41600 and r["fullCandidateSpaceScored"] and abs(r["totalEnrolledRelativeMass"]-1)<1e-8
     assert not r["relationshipExistsEstablished"]and not r["verifiedSceneTruthEstablished"]
     records.append({**row,"baseline":triple(r["independentTopClassThenRelationBaseline"]),"jointTop10":[triple(t)for t in r["rankedTripleHypotheses"]],"subjectRasterSha256":r["subjectRegionEvidence"]["rasterSha256"],"objectRasterSha256":r["objectRegionEvidence"]["rasterSha256"]})
     if len(records)%50==0:print("native lane",len(records),flush=True)
  finally:proc.stdin.close();proc.wait()
  return records
 with concurrent.futures.ThreadPoolExecutor(max_workers=6)as ex:result=[r for group in ex.map(lane,batches)for r in group]
 def metrics(xs):
  return {"rows":len(xs),"separateTop1":sum(r["baseline"]==r["truth"]for r in xs),"jointTop1":sum(r["jointTop10"][0]==r["truth"]for r in xs),"jointTop3":sum(r["truth"]in r["jointTop10"][:3]for r in xs),"jointTop10":sum(r["truth"]in r["jointTop10"]for r in xs)}
 by=collections.defaultdict(list)
 for r in result:by["|".join(r["truth"])].append(r)
 summary={"schema":"asterion.control.owned-expanded-original-native-visual-assessment/1","sourceRevision":a.revision,"selectedProfileBeforeIndependentHeld":profile,"selectionComparisonFrozenSha256":sha((a.native_fit/"selection-comparison-frozen.json").read_bytes()),"originalHeldSamplingSha256":sha((a.held/"held-pairs.json").read_bytes()),"actualNativeRegionParity":parity,"actualNativeJointMetrics":metrics(result),"sourceTripleMetrics":{k:metrics(v)for k,v in sorted(by.items())},"actualOriginalPhotos":len(groups),"plannedOriginalPairs":len(all_pairs),"actualOriginalTripleGroups":len(by),"all41600HypothesesScoredPerPair":True,"regionBoxesSuppliedBySourceAnnotations":True,"objectDetectionEstablished":False,"relationshipExistsEstablished":False,"generalVisualQualified":False,"androidDeviceExecuted":False,"externalModel":False}
 (a.out/"actual-rows.json").write_text(json.dumps(result,sort_keys=True));summary["actualRowsSha256"]=sha((a.out/"actual-rows.json").read_bytes())
 (a.out/"assessment.json").write_text(json.dumps(summary,indent=2,sort_keys=True)+"\n")
 print(json.dumps({k:v for k,v in summary.items()if k!="sourceTripleMetrics"}),flush=True)
if __name__=="__main__":main()
