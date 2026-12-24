#!/usr/bin/env python3
"""Bind original region-annotation categorical fitting rows to the owned
96-D encoder embedding for the existing native feature learner. Negative
labels mean other enrolled annotation categories for this particular crop
ranking task, never verified absence of an object from a full photo.
"""
import argparse,json,hashlib,pathlib
import numpy as np
def sha(x):return hashlib.sha256(x).hexdigest()
def embedding(repo,features):
 p=repo/"native/control-intelligence/assets/visual";m=json.loads((p/"original-narrative-encoder-runtime.json").read_text());raw=(p/"original-narrative-encoder.f32").read_bytes()
 assert sha(raw)==m["packedModelSha256"]
 t=m["tensors"]["imageW"];part=raw[t["offsetBytes"]:t["offsetBytes"]+t["bytes"]];assert sha(part)==t["sha256"]
 w=np.frombuffer(part,dtype="<f4").reshape(t["shape"]);v=features@w;return (v/np.maximum(np.linalg.norm(v,axis=1,keepdims=True),1e-6)).astype("<f4"),m
def pack(a,source,partition,classes):
 meta=json.loads((source/"crop-metadata.json").read_text());f=np.load(source/"features.npy");features,m=embedding(a.repo,f)
 assert len(meta)==len(features)
 rows=[i for i,r in enumerate(meta)if r["partition"]==partition];index={c:i for i,c in enumerate(classes)}
 x=features[rows];y=np.zeros((len(rows),len(classes)),dtype=np.int8);groups=[];labels=[]
 for i,ix in enumerate(rows):
  r=meta[ix];y[i,index[r["classId"]]]=1;labels.append(index[r["classId"]]);groups.append(sha(json.dumps({"image":r["id"],"box":r["box"],"classId":r["classId"]},sort_keys=True).encode()))
 assert len(groups)==len(set(groups))
 raw=x.tobytes()+y.tobytes()
 (a.out/(partition+".bin")).write_bytes(raw)
 d={"schema":"asterion.control.original-packed-feature-source/1","sourceRoot":"original-relation-region-source:"+sha((source/"crop-metadata.json").read_bytes())+":"+partition,"featureIdentity":"asterion.owned.narrative-encoder:"+m["originalFittedModelSha256"]+":normalized-region-96","featureCount":96,"labels":classes,"groupIds":groups,"packedSha256":sha(raw),"unknownLabelValue":-1,"labelScope":"single supplied annotated region category; no verified absence claim for a full image"}
 (a.out/(partition+".json")).write_text(json.dumps(d,sort_keys=True))
 np.savez_compressed(a.out/(partition+"-categorical.npz"),embedding=x,labels=np.asarray(labels))
 print(partition,x.shape,y.shape,sha(raw),flush=True)
 return {meta[i]["id"]for i in rows}
def metrics(logits,y):
 order=np.argsort(-logits,axis=1,kind="stable");return {"boxes":len(y),"top1":int((order[:,0]==y).sum()),"top3":int(np.sum((order[:,:3]==y[:,None]).any(1))),"macroTop1":float(np.mean([(order[y==i,0]==i).mean()for i in sorted(set(y))]))}
def main():
 p=argparse.ArgumentParser();p.add_argument("--phase",choices=["fit-selection","select-comparison","held","assess-held"],required=True);p.add_argument("--repo",type=pathlib.Path,required=True);p.add_argument("--fit",type=pathlib.Path,required=True);p.add_argument("--held",type=pathlib.Path);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 frozen=json.loads((a.fit/"selection-frozen.json").read_text());classes=frozen["sourceClassIds"]
 if a.phase=="fit-selection":
  x=pack(a,a.fit/"fit-selection","fit",classes);y=pack(a,a.fit/"fit-selection","selection",classes);assert x.isdisjoint(y)
 elif a.phase=="held":
  assert (a.out/"native-fit.json").is_file() and (a.out/"selection-comparison-frozen.json").is_file()
  pack(a,a.held,"held",classes)
 else:
  candidate=json.loads((a.out/"native-fit.json").read_text());model=candidate["model"];assert model["labels"]==classes and model["featureCount"]==96
  part="selection"if a.phase=="select-comparison"else"held";data=np.load(a.out/(part+"-categorical.npz"));w=np.asarray(model["weights"],np.float64)
  raw_logits=data["embedding"].astype(np.float64)@w[:,:96].T+w[:,96];r=metrics(raw_logits,data["labels"])
  if part=="selection":
   summary={"nativeModelDigest":model["modelDigest"],"nativeSelectedLearnerFamily":model["selectedLearnerFamily"],"nativeSelectedRegularization":model["selectedRegularization"],"nativeCategoricalSelection":r,"pooledMultinomialSelection":frozen["selection"],"selectedForResearchComparisonBeforeHeld":"native-original-embedding"if r["macroTop1"]>frozen["selection"]["macroTop1"]else"owned-pooled-multinomial","heldOpened":False,"heldParametersUpdated":False}
   (a.out/"selection-comparison-frozen.json").write_text(json.dumps(summary,indent=2,sort_keys=True)+"\n")
  else:
   summary={"nativeModelDigest":model["modelDigest"],"nativeCategoricalHeld":r,"heldParametersUpdated":False,"originalSourcePartitionDisjoint":True,"nativeFeatureHeldAssessment":json.loads((a.out/"native-held.json").read_text()),"externalModel":False}
   (a.out/"native-categorical-held-assessment.json").write_text(json.dumps(summary,indent=2,sort_keys=True)+"\n")
  print(json.dumps(summary),flush=True)
if __name__=="__main__":main()
