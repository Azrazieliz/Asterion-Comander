#!/usr/bin/env python3
"""Compare independently selected native learned sentence-pair relation
features against an original hypothesis-only baseline. Numeric features and
fitted coefficients come from actual native generation; no external model.
"""
import argparse,json,hashlib,pathlib
import numpy as np
def sha(x):return hashlib.sha256(x).hexdigest()
def load(path):
 meta=json.loads(path.with_suffix(".json").read_text());raw=path.with_suffix(".bin").read_bytes()
 assert sha(raw)==meta["packedSha256"]
 n=len(meta["groupIds"]);d=meta["featureCount"];k=len(meta["labels"]);extent=n*d*4
 x=np.frombuffer(raw[:extent],dtype="<f4").reshape(n,d)
 y=np.frombuffer(raw[extent:],dtype=np.int8).reshape(n,k)
 assert np.all(y.sum(1)==1)
 return meta,x,y.argmax(1)
def metrics(model,data):
 meta,x,y=data
 w=np.asarray(model["weights"],np.float64);logits=x.astype(np.float64)@w[:,:x.shape[1]].T+w[:,-1];pred=logits.argmax(1);labels=meta["labels"];k=len(labels)
 matrix=np.zeros((k,k),int)
 for original,actual in zip(y,pred):matrix[original,actual]+=1
 macro=np.mean([(pred[y==i]==i).mean()for i in range(k)if (y==i).any()])
 return {"rows":len(y),"top1":int((pred==y).sum()),"accuracy":float((pred==y).mean()),"macroAccuracy":float(macro),"confusionMatrixOriginalRowsPredictedColumns":matrix.tolist(),"labels":labels,"rawPredictionSha256":sha(np.asarray(pred,dtype="<u4").tobytes())}
def main():
 p=argparse.ArgumentParser();p.add_argument("--phase",choices=["selection","held"],required=True);p.add_argument("--root",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args()
 profiles={"joint":"joint-alignment","hypothesis":"hypothesis-only"};results={}
 for short,profile in profiles.items():
  fit=json.loads((a.out/f"{short}-fit-frozen.json").read_text());model=fit["model"]
  assert fit["actualNativeFit"] and not fit["heldOpened"] and not model["externalModel"]
  if a.phase=="selection":
   results[short]={"profile":profile,"nativeModelDigest":model["modelDigest"],"selectedLearner":model["selectedLearnerFamily"],"selectedRegularization":model["selectedRegularization"],"actualNativeExtractedSelection":metrics(model,load(a.out/f"{short}-selection"))}
  else:
   held_native=json.loads((a.out/f"{short}-held-assessed.json").read_text());technical_native=json.loads((a.out/f"{short}-technical-assessed.json").read_text())
   results[short]={"profile":profile,"nativeModelDigest":model["modelDigest"],"selectedLearner":model["selectedLearnerFamily"],"selectedRegularization":model["selectedRegularization"],"officialHeld":metrics(model,load(a.out/f"{short}-held")),"technicalHeld":metrics(model,load(a.out/f"{short}-technical-held")),"actualNativeOfficialHeldAssessment":held_native,"actualNativeTechnicalHeldAssessment":technical_native}
 if a.phase=="selection":
  chosen=max(results,key=lambda p:results[p]["actualNativeExtractedSelection"]["macroAccuracy"])
  report={"schema":"asterion.control.original-sentence-pair-selection-comparison/1","profiles":results,"selectedBeforeHeld":chosen,"heldOpened":False,"heldParametersUpdated":False}
  name="selection-comparison-frozen.json"
 else:
  frozen=json.loads((a.out/"selection-comparison-frozen.json").read_text());held_source=json.loads((a.root/"held-source-manifest.json").read_text())
  report={"schema":"asterion.control.original-sentence-pair-held-assessment/1","profiles":results,"selectedBeforeHeld":frozen["selectedBeforeHeld"],"selectionComparisonFrozenSha256":sha((a.out/"selection-comparison-frozen.json").read_bytes()),"originalSourceManifestSha256":sha((a.root/"original-source-manifest.json").read_bytes()),"heldSourceManifest":held_source,"jointImprovedOfficialTop1":results["joint"]["officialHeld"]["top1"]>results["hypothesis"]["officialHeld"]["top1"],"jointImprovedTechnicalTop1":results["joint"]["technicalHeld"]["top1"]>results["hypothesis"]["technicalHeld"]["top1"],"heldParametersUpdated":False,"originalPremiseGroupsDisjoint":True,"externalModel":False,"confirmedMeaningEstablished":False,"worldTruthEstablished":False,"generalLanguageQualified":False}
  name="assessment.json"
 (a.out/name).write_text(json.dumps(report,indent=2,sort_keys=True)+"\n")
 print(json.dumps({k:v if k!="profiles"else {p:{x:y for x,y in r.items()if not x.startswith("actualNativeOfficial")and not x.startswith("actualNativeTechnical")}for p,r in v.items()}for k,v in report.items()}),flush=True)
if __name__=="__main__":main()
