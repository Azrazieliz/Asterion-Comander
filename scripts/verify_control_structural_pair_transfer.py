#!/usr/bin/env python3
"""Independent native neural/dependency-role residual assessment; original
SICK research held source is acquired only after candidate selection."""
import argparse,pathlib,json,hashlib,collections,csv,io,zipfile,urllib.request
import numpy as np
from assess_control_original_sentence_pair_learning import metrics,load,sha
from verify_control_compositional_sentence_pair_transfer import read,write,group,LABELS
SOURCE="https://zenodo.org/records/2787612/files/SICK.zip?download=1"
def prepare(root,neural,out,lanes):
 assert not (out/"fresh-held.jsonl").exists()
 plan={"schema":"asterion.control.neural-structural-pair-transfer-plan/1","originalNeuralModelSha256":sha((neural/"neural-fit-frozen.json").read_bytes()),"originalSourceManifestSha256":sha((root/"original-source-manifest.json").read_bytes()),"fitSha256":sha((root/"fit.jsonl").read_bytes()),"selectionSha256":sha((root/"selection.jsonl").read_bytes()),"learnedNativeStructureModelRevision":"0ea625a4887a9b8855ec37d744e16db44cb1f15ab4fe47e9bdbc77e21529ecde","nativeStructuralWidth":32,"selectionCriterion":"original SNLI validation macro accuracy only; neural model fixed; structural residual versus calibrated neural-only from original fit; fresh SICK test untouched","sourceSupervisionScope":"original fit rows were seen in the neural upstream training, reused for residual fitting; original selection and fresh SICK are not fitted","freshSourcePublisher":"https://doi.org/10.5281/zenodo.2787612","freshSourceMirror":SOURCE,"license":"CC BY-NC-SA 3.0; local noncommercial research evaluation only, no raw source redistribution or product training.","heldOpened":False,"heldParametersUpdated":False,"externalModel":False}
 write(out/"plan.json",plan)
 for split in ("fit","selection"):
  rows=(root/(split+".jsonl")).read_text().splitlines();n=len(rows)
  for lane in range(lanes):
   part=rows[n*lane//lanes:n*(lane+1)//lanes];(out/(split+f"-part{lane}.jsonl")).write_text("\n".join(part)+"\n")
def merge(out,split,lanes,source):
 parts=[load(out/(split+f"-part{i}-features"))for i in range(lanes)]
 metas=[p[0]for p in parts];assert all(m["featureIdentity"]==metas[0]["featureIdentity"]and m["featureCount"]==35 for m in metas)
 x=np.concatenate([p[1]for p in parts],axis=0);y=np.concatenate([p[2]for p in parts],axis=0);ids=[id for m in metas for id in m["groupIds"]]
 original=[json.loads(line)["id"]for line in source.read_text().splitlines()];assert ids==original and x.shape==(len(ids),35)
 # Same actual native score prefix, projected without fitting or recomputing
 # any values, serves as the calibrated neural-only ablation.
 for profile,features in [("neural-structural",x),("neural-only",x[:,:3])]:
  data=np.asarray(features,dtype="<f4").tobytes()+np.eye(3,dtype=np.uint8)[y].tobytes()
  meta=dict(metas[0]);meta.update(sourceRoot="original-sentence-pair:"+sha(source.read_bytes()),featureIdentity=metas[0]["featureIdentity"].rsplit(":",1)[0]+":"+profile,featureCount=features.shape[1],groupIds=ids,packedSha256=sha(data))
  prefix=out/(profile+"-"+split);prefix.with_suffix(".bin").write_bytes(data);write(prefix.with_suffix(".json"),meta)
def selection(out):
 plan=read(out/"plan.json");profiles={}
 for name in ("neural-only","neural-structural"):
  f=read(out/(name+"-fit-frozen.json"));assert f["actualNativeFit"]and not f["heldOpened"]
  profiles[name]={"modelDigest":f["model"]["modelDigest"],"actualSelection":metrics(f["model"],load(out/(name+"-selection")))}
 freeze={"profiles":profiles,"chosenBeforeFreshHeld":max(profiles,key=lambda n:profiles[n]["actualSelection"]["macroAccuracy"]),"modelFileSha256":{n:sha((out/(n+"-fit-frozen.json")).read_bytes())for n in profiles},"planSha256":sha((out/"plan.json").read_bytes()),"heldOpened":False,"heldParametersUpdated":False}
 write(out/"selection-frozen.json",freeze);print(json.dumps(freeze))
def acquire(root,neural,out):
 freeze=read(out/"selection-frozen.json");assert freeze["planSha256"]==sha((out/"plan.json").read_bytes())and all(sha((out/(n+"-fit-frozen.json")).read_bytes())==d for n,d in freeze["modelFileSha256"].items())
 path=out/"SICK.zip"
 if not path.exists():
  with urllib.request.urlopen(urllib.request.Request(SOURCE,headers={"User-Agent":"Asterion Original Source Research/1"}),timeout=90)as response:raw=response.read()
  path.write_bytes(raw)
 raw=path.read_bytes();z=zipfile.ZipFile(io.BytesIO(raw));name=next(n for n in z.namelist()if n.lower().endswith("sick.txt"))
 content=z.read(name);used=set(read(root/"used-premise-groups.json"))
 for file in [neural/"fresh-held.jsonl",neural.parent/"control-compositional-sentence-transfer"/"cross-genre-held.jsonl",neural.parent/"control-distributional-sentence-transfer"/"fresh-held.jsonl"]:
  used.update(r["group"]for r in map(json.loads,file.read_text().splitlines()))
 rows=[];excluded=0
 for row in csv.DictReader(io.StringIO(content.decode("utf-8-sig")),delimiter="\t"):
  if row["SemEval_set"].strip().upper()!="TEST":continue
  p=row["sentence_A"];h=row["sentence_B"];label=row["entailment_label"].strip().lower()
  if label not in LABELS:continue
  g=group(p)
  if g in used or group(h)in used:excluded+=1;continue
  rows.append({"id":"original-sick-"+row["pair_ID"],"group":g,"premise":p,"hypothesis":h,"label":label})
 dest=out/"fresh-held.jsonl";dest.write_text("".join(json.dumps(r,ensure_ascii=False,separators=(",",":"))+"\n"for r in rows))
 write(out/"fresh-source-manifest.json",{"publisher":"https://doi.org/10.5281/zenodo.2787612","originalZipSha256":sha(raw),"originalSourceTextSha256":sha(content),"rows":len(rows),"sourcePremiseGroups":len({r["group"]for r in rows}),"excludedExactPriorPremiseGroups":excluded,"labels":dict(collections.Counter(r["label"]for r in rows)),"originalRowsSha256":sha(dest.read_bytes()),"selectionFrozenSha256":sha((out/"selection-frozen.json").read_bytes()),"heldOpenedAfterSelectionFrozen":True,"externalModel":False})
def report(out):
 freeze=read(out/"selection-frozen.json");source=read(out/"fresh-source-manifest.json");assert source["selectionFrozenSha256"]==sha((out/"selection-frozen.json").read_bytes())
 profiles={}
 for name in ("neural-only","neural-structural"):
  f=read(out/(name+"-fit-frozen.json"));model=f["model"]
  profiles[name]={"freshSICK":metrics(model,load(out/(name+"-fresh-held"))),"actualNativeFreshAssessment":read(out/(name+"-fresh-assessed.json"))}
 report={"schema":"asterion.control.neural-structural-pair-transfer-assessment/1","selectionFrozen":freeze,"freshSource":source,"directOriginalNeuralFreshAssessment":read(out/"direct-neural-fresh.json"),"profiles":profiles,"candidateActivated":False,"generalLanguageQualified":False,"externalModel":False,"heldParametersUpdated":False}
 write(out/"assessment.json",report);print(json.dumps({n:v["freshSICK"]for n,v in profiles.items()}))
def main():
 p=argparse.ArgumentParser();p.add_argument("--phase",required=True,choices=["prepare","merge-fit","merge-selection","merge-fresh","selection","acquire-held","report"]);p.add_argument("--root",type=pathlib.Path,required=True);p.add_argument("--neural",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--lanes",type=int,default=3);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 if a.phase=="prepare":prepare(a.root,a.neural,a.out,a.lanes)
 elif a.phase.startswith("merge-"):
  split=a.phase.split("-")[1];merge(a.out,split if split!="fresh"else "fresh-held",a.lanes,a.root/(split+".jsonl")if split!="fresh"else a.out/"fresh-held.jsonl")
 elif a.phase=="selection":selection(a.out)
 elif a.phase=="acquire-held":acquire(a.root,a.neural,a.out)
 else:report(a.out)
if __name__=="__main__":main()
