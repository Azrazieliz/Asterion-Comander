#!/usr/bin/env python3
"""Exact native supervised runtime parity and fresh complete-scene transfer
after original model and independent original box assessment are frozen."""
import argparse,pathlib,json,hashlib,subprocess,concurrent.futures,sys
import numpy as np
from verify_control_automatic_scene_transfer import prepare,acquire,held,sha,read,write
p=argparse.ArgumentParser();p.add_argument("--phase",choices=["parity","prepare","acquire","held"],required=True)
for k in ("out","supervised","prior","expanded","box-held","source","prior-scene","second-scene","supervised-ranker","metric-ranker"):
 p.add_argument("--"+k,type=pathlib.Path,required=True)
p.add_argument("--lanes",type=int,default=6);a=p.parse_args();a.out=a.out.resolve();a.out.mkdir(exist_ok=True,parents=True)
adapter=a.out/"supervised-adapter";adapter.mkdir(exist_ok=True)
def setup():
 original=a.supervised/"fit-frozen.json";fit=read(original);assert fit["actualNativeFit"] and fit["heldOpened"] is False
 r=subprocess.run([str(a.supervised_ranker),str(original),"--inspect"],capture_output=True,text=True,check=True);identity=json.loads(r.stdout);pin=identity["modelDigest"]
 result={"schema":"asterion.control.supervised-scene-source-adapter/1","modelDigest":pin,"model":fit["model"],"originalFittedModelFileSha256":sha(original.read_bytes())}
 write(adapter/"fit-frozen.json",result);write(adapter/"selection-frozen.json",{"modelDigest":pin,"modelSha256":sha((adapter/"fit-frozen.json").read_bytes()),"selectionSha256":sha(original.read_bytes()),"selectedProfile":{"kind":"original-supervised-source-projection"},"heldParametersUpdated":False})
 for key in ("fit","selection"):
  write(adapter/(key+".json"),read(a.prior/(key+".json"))+read(a.expanded/(key+".json")))
 excluded=read(a.prior/"held.json")+read(a.box_held/"held.json")
 for scene in (a.prior_scene,a.second_scene):excluded.extend({"sourceGroup":r["image"]}for r in read(scene/"held-annotations.json"))
 write(adapter/"held.json",excluded)
 return identity
def parity():
 identity=setup();source=a.box_held/"held-features.npz";arrays=np.load(source);rows=read(a.box_held/"held-descriptors.json");standalone=read(a.supervised/"held-score-bits.json")
 expected={r["rowId"]:r["sourceOrderScoreBits"]for r in standalone["rows"]};assert len(expected)==len(rows)
 def lane(indices):
  out=[]
  with subprocess.Popen([str(a.supervised_ranker),str(adapter/"fit-frozen.json"),str(adapter/"selection-frozen.json"),"268435456"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as proc:
   for i in indices:
    r=rows[i];q={"pooled":arrays["pooled"][i].tolist(),"local":arrays["local"][i].tolist(),"baselineLogits":arrays["baselineLogits"][i].tolist(),"classIds":r["baselineClassIds"],"rasterSha256":r["rasterSha256"],"baselineHeadSha256":r["baselineHeadSha256"]}
    proc.stdin.write(json.dumps(q,separators=(",",":"))+"\n");proc.stdin.flush();v=json.loads(proc.stdout.readline());assert v["ok"],v;n=v["result"]
    assert n["rasterSha256"]==r["rasterSha256"]and n["modelDigest"]==identity["modelDigest"];bits=n["sourceOrderScoreBits"];truth=expected[r["rowId"]]
    out.append({"rowId":r["rowId"],"exactScoreBitsMatched":sum(x==y for x,y in zip(bits,truth)),"scoreWidth":len(bits),"exactTopRank":n["rankedRegionHypotheses"][0]["sourceClassId"]==r["classId"],"top5":r["classId"]in[v["sourceClassId"]for v in n["rankedRegionHypotheses"][:5]]})
  return out
 with concurrent.futures.ThreadPoolExecutor(max_workers=a.lanes)as ex:result=[r for group in ex.map(lane,[range(i,len(rows),a.lanes)for i in range(a.lanes)])for r in group]
 result.sort(key=lambda r:r["rowId"]);write(a.out/"runtime-parity-rows.json",result)
 summary={"schema":"asterion.control.native-supervised-visual-runtime-parity/1","originalFittedModelFileSha256":sha((a.supervised/"fit-frozen.json").read_bytes()),"nativeModelDigest":identity["modelDigest"],"actualOriginalRows":len(result),"actualScoreBitsMatched":sum(r["exactScoreBitsMatched"]for r in result),"allScoreBits":sum(r["scoreWidth"]for r in result),"actualRuntimeTop1":sum(r["exactTopRank"]for r in result),"actualRuntimeTop5":sum(r["top5"]for r in result),"runtimeRowsSha256":sha((a.out/"runtime-parity-rows.json").read_bytes()),"candidateActivated":False,"externalModel":False}
 write(a.out/"runtime-parity.json",summary);print(json.dumps(summary),flush=True);assert summary["actualScoreBitsMatched"]==summary["allScoreBits"]
def prep():
 assert (a.out/"runtime-parity.json").is_file()
 dest=a.out/"supervised";dest.mkdir(exist_ok=True);prepare(a.source,adapter,dest,a.second_scene)
 plan=read(dest/"manifest.json");assert plan["regionPresentationBudget"]==48
 for name,metric in [("prior",a.prior),("expanded",a.expanded)]:
  target=a.out/name;target.mkdir(exist_ok=True)
  (target/"held-annotations.json").write_bytes((dest/"held-annotations.json").read_bytes())
  new={**plan,"metricModelSha256":sha((metric/"fit-frozen.json").read_bytes()),"metricFrozenSelectionSha256":sha((metric/"selection-frozen.json").read_bytes()),"metricModelDigest":read(metric/"fit-frozen.json")["modelDigest"],"sharedOriginalScenePlanSha256":sha((dest/"manifest.json").read_bytes())}
  write(target/"manifest.json",new)
def acquire_all():
 dest=a.out/"supervised";acquire(dest,a.lanes)
 for name in ("prior","expanded"):
  target=a.out/name;(target/"original-images.json").write_bytes((dest/"original-images.json").read_bytes());(target/"images").symlink_to((dest/"images").resolve(),target_is_directory=True)
def held_all():
 candidates=[("prior",a.prior,a.metric_ranker),("expanded",a.expanded,a.metric_ranker),("supervised",adapter,a.supervised_ranker)]
 def one(row):
  name,metric,ranker=row;held(a.out/name,metric,ranker,max(1,a.lanes//3));return read(a.out/name/"assessment.json")
 with concurrent.futures.ThreadPoolExecutor(max_workers=3)as ex:results=dict(zip([r[0]for r in candidates],ex.map(one,candidates)))
 r={"schema":"asterion.control.native-supervised-complete-scene-comparison/1","nativeRuntimeParity":read(a.out/"runtime-parity.json"),"actualFreshOriginalSceneComparisons":results,"actualSharedScenePhotos":results["supervised"]["actualFreshPhotographs"],"sameRawSourceAcrossCandidates":all(x["manifest"]["annotationPlanSha256"]==results["supervised"]["manifest"]["annotationPlanSha256"]for x in results.values()),"candidateActivated":False,"complexVisualMeaningEstablished":False,"objectDetectionEstablished":False,"externalModel":False}
 write(a.out/"assessment.json",r);print(json.dumps({k:v["metrics"]for k,v in results.items()}),flush=True)
if a.phase=="parity":parity()
elif a.phase=="prepare":prep()
elif a.phase=="acquire":acquire_all()
else:held_all()
