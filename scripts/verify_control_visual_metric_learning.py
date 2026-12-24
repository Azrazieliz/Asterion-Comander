#!/usr/bin/env python3
"""Native local visual descriptor + source-trained prototype mixture.
Original fit/selection crop groups stay separate from the held original
photo graph crops. Native pixel descriptors and native fitted model only."""
import argparse,pathlib,json,hashlib,subprocess,concurrent.futures,collections,time,numpy as np
from verify_control_original_source_role_learning import read,write,invoke,sha
SIZE=96*96*3
GRID=[{"prototypes":k,"localWeight":w}for k in (1,4,8)for w in (0.,.25,.5,.75,1.)]
def prepare(fit_root,held_root,model,out):
 source=read(fit_root/"crop-metadata.json");held_index=read(held_root/"crop-index.json");graphs=read(held_root/"graphs.json");head=read(model);classes=set(head["sourceClassIds"])
 lanes={"fit":[],"selection":[],"held":[]}
 for i,r in enumerate(source):
  assert r["partition"]in ("fit","selection") and r["classId"]in classes
  lanes[r["partition"]].append({"rowId":"validation:"+str(i),"sourceGroup":r["id"],"classId":r["classId"],"rasterSha256":r["rasterSha256"],"cropIndex":i})
 labels={(g["imageId"],tuple(r["box"])):r["trueSourceClass"]for g in graphs["graphs"]for r in g["regions"]}
 for i,r in enumerate(held_index):
  label=labels[(r["imageId"],tuple(r["box"]))]
  if label not in classes:continue
  lanes["held"].append({"rowId":"test:"+str(i),"sourceGroup":r["imageId"],"classId":label,"rasterSha256":r["rasterSha256"],"cropIndex":i})
 groups={k:{r["sourceGroup"]for r in v}for k,v in lanes.items()}
 assert not(groups["fit"]&groups["selection"] or groups["fit"]&groups["held"] or groups["selection"]&groups["held"])
 for k,r in lanes.items():write(out/(k+".json"),r)
 manifest={"schema":"asterion.control.visual-metric-source-split/1","originalFitAnnotationSha256":head["originalAnnotations"],"originalHeldAnnotationSha256":graphs["originalHeldAnnotationSha256"],"originalFitMetadataSha256":sha((fit_root/"crop-metadata.json").read_bytes()),"originalHeldCropMetadataSha256":sha((held_root/"crop-index.json").read_bytes()),"originalHeldGraphMetadataSha256":sha((held_root/"graphs.json").read_bytes()),"originalFitRasterBytesSha256":sha((fit_root/"crops.bin").read_bytes()),"originalHeldRasterBytesSha256":sha((held_root/"crops.bin").read_bytes()),"originalBaselineHeadSha256":head["weightsSha256"],"classIds":head["sourceClassIds"],"partitions":{k:{"rows":len(v),"imageGroups":len(groups[k]),"sha256":sha((out/(k+".json")).read_bytes())}for k,v in lanes.items()},"profileGrid":GRID,"sourceImageGroupsDisjoint":True,"previousHeldPhotosAssessedForDifferentRegionGraphRanking":True,"heldLabelsNotUsedForFitOrSelection":True,"externalModel":False}
 write(out/"manifest.json",manifest);print(json.dumps(manifest["partitions"]))
def descriptor_lane(kernel,root,rows,index):
 result=[]
 with open(root/"crops.bin","rb")as f,subprocess.Popen([str(kernel)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as p:
  for i,r in enumerate(rows):
   f.seek(r["cropIndex"]*SIZE);pixels=f.read(SIZE);assert len(pixels)==SIZE and sha(pixels)==r["rasterSha256"]
   q={"operation":"cognition.vision.metric_descriptor","rgb96":list(pixels),"grant":{"memoryBytes":64<<20}}
   p.stdin.write(json.dumps(q,separators=(",",":"))+"\n");p.stdin.flush();res=json.loads(p.stdout.readline())
   if not res["ok"]:raise RuntimeError(res["error"])
   v=res["result"];assert v["rasterSha256"]==r["rasterSha256"]
   result.append({**r,"pooled":v["pooled"],"local":v["local"],"baselineLogits":v["baselineLogits"],"baselineClassIds":v["baselineClassIds"],"baselineHeadSha256":v["baselineHeadSha256"]})
   if (i+1)%100==0:print(json.dumps({"lane":index,"rows":i+1,"total":len(rows)}),flush=True)
  p.stdin.close()
 return result
def extract(kernel,root,out,lane,lanes_count):
 m=read(out/"manifest.json");p=out/(lane+".json");assert sha(p.read_bytes())==m["partitions"][lane]["sha256"]
 rows=read(p);groups=[rows[i::lanes_count]for i in range(lanes_count)]
 with concurrent.futures.ThreadPoolExecutor(max_workers=lanes_count)as ex:result=[r for group in ex.map(lambda x:descriptor_lane(kernel,root,x[1],x[0]),enumerate(groups))for r in group]
 result.sort(key=lambda r:r["rowId"]);assert all(r["baselineClassIds"]==m["classIds"] and r["baselineHeadSha256"]==m["originalBaselineHeadSha256"]for r in result)
 arrays={"pooled":np.asarray([r["pooled"]for r in result],dtype=np.float32),"local":np.asarray([r["local"]for r in result],dtype=np.float32),"baselineLogits":np.asarray([r["baselineLogits"]for r in result],dtype=np.float32)}
 np.savez(out/(lane+"-features.npz"),**arrays)
 metadata=[{k:v for k,v in r.items()if k not in ("pooled","local","baselineLogits")}for r in result];write(out/(lane+"-descriptors.json"),metadata)
 print(json.dumps({"partition":lane,"actualNativeDescriptors":len(result),"pooledWidth":arrays["pooled"].shape[1],"localWidth":arrays["local"].shape[1],"featuresSha256":sha((out/(lane+"-features.npz")).read_bytes())}),flush=True)
def source_rows(out,lane):
 arrays=np.load(out/(lane+"-features.npz"));rows=read(out/(lane+"-descriptors.json"))
 assert len(rows)==len(arrays["pooled"])==len(arrays["local"])==len(arrays["baselineLogits"])
 return [{**{k:r[k]for k in ("rowId","sourceGroup","classId","rasterSha256")},"pooled":arrays["pooled"][i].tolist(),"local":arrays["local"][i].tolist(),"baselineLogits":arrays["baselineLogits"][i].tolist()}for i,r in enumerate(rows)]
def fit_select(kernel,out,memory):
 m=read(out/"manifest.json");rows=source_rows(out,"fit")
 request={"operation":"cognition.vision.metric_fit","sourceRoot":m["originalFitMetadataSha256"],"classIds":m["classIds"],"rows":rows,"prototypeCounts":[1,4,8],"grant":{"memoryBytes":memory}}
 fit=invoke(kernel,request);write(out/"fit-frozen.json",fit)
 selection=source_rows(out,"selection")
 q={"operation":"cognition.vision.metric_assess","model":fit["model"],"modelDigest":fit["modelDigest"],"rows":selection,"profiles":GRID,"grant":{"memoryBytes":memory}}
 result=invoke(kernel,q);write(out/"selection-assessment.json",result)
 chosen=max(result["profiles"],key=lambda p:(p["macroTop1"],p["top1"],p["top5"],-p["prototypes"],-p["localWeight"]))
 freeze={"modelDigest":fit["modelDigest"],"modelSha256":sha((out/"fit-frozen.json").read_bytes()),"selectionSha256":sha((out/"selection-assessment.json").read_bytes()),"selectedProfile":{k:chosen[k]for k in ("prototypes","localWeight")},"selectionCriteria":"macro top1, total top1, top5, smaller prototype count, smaller local feature weight","heldParametersUpdated":False}
 write(out/"selection-frozen.json",freeze);print(json.dumps({"fit":{k:v for k,v in fit.items()if k!="model"},"selectionBaseline":result["baseline"],"selectionProfiles":result["profiles"],"chosen":freeze["selectedProfile"]}),flush=True)
def held(kernel,out,memory):
 freeze=read(out/"selection-frozen.json");assert sha((out/"fit-frozen.json").read_bytes())==freeze["modelSha256"] and sha((out/"selection-assessment.json").read_bytes())==freeze["selectionSha256"]
 fit=read(out/"fit-frozen.json");rows=source_rows(out,"held")
 q={"operation":"cognition.vision.metric_assess","model":fit["model"],"modelDigest":fit["modelDigest"],"rows":rows,"profiles":[freeze["selectedProfile"]],"grant":{"memoryBytes":memory}}
 result=invoke(kernel,q);write(out/"held-assessment.json",result)
 summary={"schema":"asterion.control.visual-metric-held-assessment/1","manifest":read(out/"manifest.json"),"selectionFrozen":freeze,"actualNativeHeld":result,"actualHeldEvidenceSha256":sha((out/"held-assessment.json").read_bytes()),"candidateActivated":False,"generalVisualQualified":False,"objectDetectionEstablished":False,"externalModel":False}
 write(out/"assessment.json",summary);print(json.dumps({"actualNativeHeld":result}),flush=True)
def main():
 p=argparse.ArgumentParser();p.add_argument("--phase",required=True,choices=["prepare","extract-fit-selection","fit-selection","extract-held","held"]);p.add_argument("--fit-root",type=pathlib.Path);p.add_argument("--held-root",type=pathlib.Path);p.add_argument("--model",type=pathlib.Path);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--kernel",type=pathlib.Path);p.add_argument("--lanes",type=int,default=3);p.add_argument("--memory",type=int,default=1536<<20);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 if a.phase=="prepare":prepare(a.fit_root,a.held_root,a.model,a.out)
 elif a.phase=="extract-fit-selection":
  for lane in ("fit","selection"):extract(a.kernel,a.fit_root,a.out,lane,a.lanes)
 elif a.phase=="fit-selection":fit_select(a.kernel,a.out,a.memory)
 elif a.phase=="extract-held":
  assert (a.out/"selection-frozen.json").is_file()
  extract(a.kernel,a.held_root,a.out,"held",a.lanes)
 else:held(a.kernel,a.out,a.memory)
if __name__=="__main__":main()
