#!/usr/bin/env python3
"""Frozen native original-text contextual learning. ANLI test splits are
opened only after selection; noncommercial research data stays local."""
import argparse,pathlib,json,collections,urllib.request
import numpy as np
from assess_control_original_sentence_pair_learning import load,metrics,sha
from verify_control_compositional_sentence_pair_transfer import read,write,group,LABELS
PUBLISHER="https://github.com/facebookresearch/anli/"
REVISION="8e4813d81f46d313dac7892e1c28076917cfcdf9"
ROUNDS={f"r{i}":f"https://huggingface.co/datasets/facebook/anli/resolve/{REVISION}/plain_text/test_r{i}-00000-of-00001.parquet" for i in (1,2,3)}
def prepare(root,prior,out):
 assert not (out/"fresh-held.jsonl").exists()
 write(out/"plan.json",{"schema":"asterion.control.distributional-sentence-transfer-plan/1","originalAcquisitionManifestSha256":sha((root/"original-source-manifest.json").read_bytes()),"priorModelSha256":sha((prior/"compositional-fit-frozen.json").read_bytes()),"priorBankSha256":sha((prior/"compositional-bank.json").read_bytes()),"newProfile":"joint-distributional","contextWidth":96,"relativeWindow":2,"unsupervisedExactTokenSequenceDeduplication":True,"minimumContextSupport":5,"selection":"SNLI original validation macro accuracy only; fresh ANLI never opened before freeze; previous original MultiNLI, official SNLI and technical results remain regressions","freshHeldSource":PUBLISHER,"freshHeldMirrors":ROUNDS,"license":"CC BY-NC 4.0, local noncommercial research evaluation only, no raw source redistribution or product training.","heldOpened":False,"heldParametersUpdated":False,"externalModel":False})
def selection(prior,out):
 plan=read(out/"plan.json");assert sha((prior/"compositional-fit-frozen.json").read_bytes())==plan["priorModelSha256"] and not (out/"fresh-held.jsonl").exists()
 profiles={}
 for name,loc in [("compositional",prior),("distributional",out)]:
  f=read(loc/(name+"-fit-frozen.json"));assert f["actualNativeFit"] and not f["heldOpened"]
  profiles[name]={"modelDigest":f["model"]["modelDigest"],"actualSelection":metrics(f["model"],load(loc/(name+"-selection")))}
 freeze={"profiles":profiles,"chosenBeforeFreshHeld":max(profiles,key=lambda n:profiles[n]["actualSelection"]["macroAccuracy"]),"modelFileSha256":sha((out/"distributional-fit-frozen.json").read_bytes()),"bankSha256":sha((out/"distributional-bank.json").read_bytes()),"planSha256":sha((out/"plan.json").read_bytes()),"heldOpened":False,"heldParametersUpdated":False}
 write(out/"selection-frozen.json",freeze);print(json.dumps(freeze))
def acquire(root,prior,out):
 freeze=read(out/"selection-frozen.json");plan=read(out/"plan.json")
 assert freeze["planSha256"]==sha((out/"plan.json").read_bytes()) and freeze["modelFileSha256"]==sha((out/"distributional-fit-frozen.json").read_bytes()) and freeze["bankSha256"]==sha((out/"distributional-bank.json").read_bytes())
 used=set(read(root/"used-premise-groups.json"))
 used.update(row["group"]for row in map(json.loads,(prior/"cross-genre-held.jsonl").read_text().splitlines()))
 import pyarrow.parquet as pq
 rows=[];pins={};excluded=0
 for round_,url in ROUNDS.items():
  path=out/(round_+".parquet")
  if not path.exists():
   with urllib.request.urlopen(urllib.request.Request(url,headers={"User-Agent":"Asterion Original Source Research/1"}),timeout=90)as response:data=response.read()
   assert data[:4]==data[-4:]==b"PAR1";path.write_bytes(data)
  pins[round_]=sha(path.read_bytes());table=pq.read_table(path,columns=["uid","premise","hypothesis","label"])
  for uid,p,h,label in zip(*(table[k].to_pylist()for k in ["uid","premise","hypothesis","label"])):
   if label not in (0,1,2):continue
   g=group(p)
   if g in used:excluded+=1;continue
   rows.append({"id":"original-anli-"+round_+"-"+uid,"group":g,"premise":p,"hypothesis":h,"label":LABELS[label],"round":round_})
 dest=out/"fresh-held.jsonl";dest.write_text("".join(json.dumps(r,ensure_ascii=False,separators=(",",":"))+"\n"for r in rows))
 write(out/"fresh-source-manifest.json",{"publisher":PUBLISHER,"sourceMirrors":ROUNDS,"parquetSha256":pins,"rows":len(rows),"sourcePremiseGroups":len({r["group"]for r in rows}),"excludedPriorPremiseGroups":excluded,"roundCounts":dict(collections.Counter(r["round"]for r in rows)),"heldRowsSha256":sha(dest.read_bytes()),"selectionFrozenSha256":sha((out/"selection-frozen.json").read_bytes()),"heldOpenedAfterSelectionFrozen":True,"rawSourceRedistributed":False,"externalModel":False})
def held(prior,out):
 freeze=read(out/"selection-frozen.json");source=read(out/"fresh-source-manifest.json")
 assert source["selectionFrozenSha256"]==sha((out/"selection-frozen.json").read_bytes())
 rows=list(map(json.loads,(out/"fresh-held.jsonl").read_text().splitlines()));rounds=np.array([r["round"]for r in rows]);profiles={}
 for name,loc in [("compositional",prior),("distributional",out)]:
  model=read(loc/(name+"-fit-frozen.json"))["model"];meta,x,y=load(out/(name+"-fresh-held"));assert meta["groupIds"]==[r["id"]for r in rows]
  by={}
  for round_ in sorted(set(rounds)):
   mask=rounds==round_;by[round_]=metrics(model,(meta,x[mask],y[mask]))
  p={"freshANLIHeld":metrics(model,(meta,x,y)),"byRound":by,"actualNativeAssessment":read(out/(name+"-fresh-assessed.json"))}
  for suffix in ("held","technical-held","cross-genre-held"):p["regression-"+suffix]=metrics(model,load(loc/(name+"-"+suffix)))
  profiles[name]=p
 report={"schema":"asterion.control.distributional-sentence-transfer-assessment/1","selectionFrozen":freeze,"freshOriginalSource":source,"profiles":profiles,"actualNativeFit":True,"externalModel":False,"heldParametersUpdated":False,"candidateActivated":False,"generalLanguageQualified":False}
 write(out/"assessment.json",report);print(json.dumps({n:{"fresh":v["freshANLIHeld"],"official":v["regression-held"],"technical":v["regression-technical-held"],"crossGenre":v["regression-cross-genre-held"]}for n,v in profiles.items()}))
def main():
 p=argparse.ArgumentParser();p.add_argument("--phase",required=True,choices=["prepare","selection","acquire-held","held"]);p.add_argument("--root",type=pathlib.Path,required=True);p.add_argument("--prior",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 if a.phase=="prepare":prepare(a.root,a.prior,a.out)
 elif a.phase=="selection":selection(a.prior,a.out)
 elif a.phase=="acquire-held":acquire(a.root,a.prior,a.out)
 else:held(a.prior,a.out)
if __name__=="__main__":main()
