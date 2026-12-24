#!/usr/bin/env python3
"""Source-owned aligned phrase/context evidence, compared with frozen native
SNLI models and a fresh original MultiNLI cross-genre evaluation. No external
model or held-label acquisition; original raw text stays local."""
import argparse,pathlib,json,hashlib,collections,urllib.request
import numpy as np
from assess_control_original_sentence_pair_learning import load,metrics,sha
LABELS=["entailment","neutral","contradiction"]
SOURCE="https://huggingface.co/datasets/nyu-mll/multi_nli/resolve/da70db2/data/validation_mismatched-00000-of-00001.parquet"
def read(p):return json.loads(p.read_text())
def write(p,v):p.write_text(json.dumps(v,indent=2,sort_keys=True)+"\n")
def prepare(root,prior,out):
 original=read(root/"original-source-manifest.json")
 plan={"schema":"asterion.control.compositional-sentence-transfer-plan/1","originalSNLIManifestSha256":sha((root/"original-source-manifest.json").read_bytes()),"originalAcquisition":original["evidence"],"frozenPriorBankSha256":sha((prior/"bank.json").read_bytes()),"frozenPriorModels":{p:sha((prior/(p+"-fit-frozen.json")).read_bytes())for p in ("hypothesis","joint")},"newProfile":"joint-compositional","minimumSourceSupport":3,"selectionCriteria":"original SNLI validation macro accuracy, with official original holdout and independent previously unassessed cross-genre transfer kept outside fit","freshHeldSource":"MultiNLI Corpus 1.0, NYU Machine Learning for Language","originalPublisher":"https://courant.nyu.edu/~sbowman/multinli/","mirror":SOURCE,"sourceLicense":"Original corpus mixed OANC, CC BY 3.0, CC BY-SA 3.0 and public-domain source terms; publication retains original attribution; raw source stays local.","heldOpened":False,"heldParametersUpdated":False,"externalModel":False}
 write(out/"plan.json",plan)
def selection(root,prior,out):
 plan=read(out/"plan.json");assert sha((prior/"bank.json").read_bytes())==plan["frozenPriorBankSha256"]
 profiles={}
 for name in ("hypothesis","joint","compositional"):
  loc=out if name=="compositional"else prior;f=read(loc/(name+"-fit-frozen.json"));assert f["actualNativeFit"] and not f["heldOpened"]
  profiles[name]={"modelDigest":f["model"]["modelDigest"],"actualSelection":metrics(f["model"],load(loc/(name+"-selection")))}
 chosen=max(profiles,key=lambda p:profiles[p]["actualSelection"]["macroAccuracy"])
 freeze={"profiles":profiles,"chosenBeforeFreshHeld":chosen,"newModelFileSha256":sha((out/"compositional-fit-frozen.json").read_bytes()),"newBankSha256":sha((out/"compositional-bank.json").read_bytes()),"planSha256":sha((out/"plan.json").read_bytes()),"heldOpened":False,"heldParametersUpdated":False}
 write(out/"selection-frozen.json",freeze);print(json.dumps(freeze))
def group(p):return sha(" ".join(p.casefold().split()).encode())
def acquire(root,out):
 freeze=read(out/"selection-frozen.json");plan=read(out/"plan.json");assert freeze["planSha256"]==sha((out/"plan.json").read_bytes())
 assert freeze["newModelFileSha256"]==sha((out/"compositional-fit-frozen.json").read_bytes()) and freeze["newBankSha256"]==sha((out/"compositional-bank.json").read_bytes())
 path=out/"multinli-validation-mismatched.parquet"
 if not path.exists():
  with urllib.request.urlopen(urllib.request.Request(plan["mirror"],headers={"User-Agent":"Asterion Original Source Research/1"}),timeout=90)as response:data=response.read()
  if not data.startswith(b"PAR1")or not data.endswith(b"PAR1"):raise RuntimeError("original MultiNLI parquet verification")
  path.write_bytes(data)
 import pyarrow.parquet as pq
 table=pq.read_table(path,columns=["premise","hypothesis","label","genre"])
 used=set(read(root/"used-premise-groups.json"));rows=[];excluded=0
 for i,(premise,hypothesis,label,genre)in enumerate(zip(*(table[k].to_pylist()for k in ["premise","hypothesis","label","genre"]))):
  if label not in (0,1,2):continue
  g=group(premise)
  if g in used:excluded+=1;continue
  rows.append({"id":"original-multinli-mismatched-"+str(i),"group":g,"premise":premise,"hypothesis":hypothesis,"label":LABELS[label],"genre":genre})
 dest=out/"cross-genre-held.jsonl";dest.write_text("".join(json.dumps(r,ensure_ascii=False,separators=(",",":"))+"\n"for r in rows))
 receipt={"schema":"asterion.control.original-cross-genre-held-source/1","originalPublisher":plan["originalPublisher"],"sourceMirror":plan["mirror"],"sourceLicense":plan["sourceLicense"],"originalParquetSha256":sha(path.read_bytes()),"heldRows":len(rows),"sourcePremiseGroups":len({r["group"]for r in rows}),"heldRowsSha256":sha(dest.read_bytes()),"excludedPriorPremiseGroups":excluded,"genres":dict(collections.Counter(r["genre"]for r in rows)),"selectionFrozenSha256":sha((out/"selection-frozen.json").read_bytes()),"heldOpenedAfterSelectionFrozen":True,"externalModel":False}
 write(out/"cross-genre-source-manifest.json",receipt);print(json.dumps(receipt))
def held(root,prior,out):
 freeze=read(out/"selection-frozen.json");cross=read(out/"cross-genre-source-manifest.json")
 assert cross["selectionFrozenSha256"]==sha((out/"selection-frozen.json").read_bytes())
 rows=[json.loads(line)for line in (out/"cross-genre-held.jsonl").read_text().splitlines()];genres=np.array([r["genre"]for r in rows])
 profiles={}
 for name in ("hypothesis","joint","compositional"):
  loc=out if name=="compositional"else prior;f=read(loc/(name+"-fit-frozen.json"));model=f["model"]
  cross_data=load(out/(name+"-cross-genre-held"));meta,x,y=cross_data
  assert meta["groupIds"]==[r["id"]for r in rows]
  by={}
  for genre in sorted(set(genres)):
   mask=genres==genre;by[genre]=metrics(model,(meta,x[mask],y[mask]))
  p={"freshCrossGenreHeld":metrics(model,cross_data),"byGenre":by,"actualNativeCrossGenreAssessment":read(out/(name+"-cross-genre-assessed.json"))}
  if name=="compositional":
   for suffix,key in [("held","officialSNLIRegression"),("technical-held","independentTechnicalRegression")]:p[key]=metrics(model,load(out/(name+"-"+suffix)))
  else:
   p["officialSNLIRegression"]=metrics(model,load(prior/(name+"-held")));p["independentTechnicalRegression"]=metrics(model,load(prior/(name+"-technical-held")))
  profiles[name]=p
 report={"schema":"asterion.control.compositional-sentence-pair-transfer-assessment/1","selectionFrozen":freeze,"freshHeldSource":cross,"profiles":profiles,"newProfileActualNativeFit":True,"crossGenreHeldOpenedAfterSelectionFrozen":True,"heldParametersUpdated":False,"externalModel":False,"generalLanguageQualified":False,"confirmedMeaningEstablished":False}
 write(out/"assessment.json",report);print(json.dumps({k:{n:v[n]for n in ["freshCrossGenreHeld","officialSNLIRegression","independentTechnicalRegression"]}for k,v in profiles.items()}))
def main():
 p=argparse.ArgumentParser();p.add_argument("--phase",required=True,choices=["prepare","selection","acquire-transfer-held","held"]);p.add_argument("--root",type=pathlib.Path,required=True);p.add_argument("--prior",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 if a.phase=="prepare":prepare(a.root,a.prior,a.out)
 elif a.phase=="selection":selection(a.root,a.prior,a.out)
 elif a.phase=="acquire-transfer-held":acquire(a.root,a.out)
 else:held(a.root,a.prior,a.out)
if __name__=="__main__":main()
