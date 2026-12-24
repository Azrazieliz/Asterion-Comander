#!/usr/bin/env python3
"""Original neural representation training and independent unopened source
transfer. No external model, old held labels not used for parameter selection."""
import argparse,pathlib,json,collections,urllib.request
from assess_control_original_sentence_pair_learning import load,metrics,sha
from verify_control_compositional_sentence_pair_transfer import read,write,group,LABELS
SOURCE="https://huggingface.co/datasets/nyu-mll/multi_nli/resolve/da70db2af9d09693783c3320c4249840212ee221/data/validation_matched-00000-of-00001.parquet"
def prepare(root,prior,out):
 assert not (out/"fresh-held.jsonl").exists()
 write(out/"plan.json",{"schema":"asterion.control.owned-neural-pair-transfer-plan/1","originalSourceManifestSha256":sha((root/"original-source-manifest.json").read_bytes()),"trainingFiles":{x:sha((root/x).read_bytes())for x in ["acquire.jsonl","fit.jsonl"]},"selectionSha256":sha((root/"selection.jsonl").read_bytes()),"comparisonFrozenModelSha256":sha((prior/"distributional-fit-frozen.json").read_bytes()),"comparisonFrozenBankSha256":sha((prior/"distributional-bank.json").read_bytes()),"trainingEpochsProspectivelyAllocated":4,"architecture":"shared trainable unigram, ordered bigram and character-trigram embeddings; directional pair composition and nonlinear hidden classifier learned end-to-end from original raw annotated pairs","externalModel":False,"freshSourcePublisher":"https://courant.nyu.edu/~sbowman/multinli/","freshSourceMirror":SOURCE,"sourceLicense":"Original corpus mixed OANC, CC BY 3.0, CC BY-SA 3.0 and public-domain source terms; raw original text stays local.","selectionCriterion":"original SNLI validation macro accuracy only; fresh matched MultiNLI untouched before frozen native model; previously opened evaluations remain regressions","heldOpened":False,"heldParametersUpdated":False})
def acquire(root,prior,out):
 plan=read(out/"plan.json");fit=read(out/"neural-fit-frozen.json")
 assert fit["actualNativeFit"] and fit["heldOpened"] is False and fit["model"]["epochs"]==plan["trainingEpochsProspectivelyAllocated"]
 assert all(sha((root/x).read_bytes())==d for x,d in plan["trainingFiles"].items()) and sha((root/"selection.jsonl").read_bytes())==plan["selectionSha256"]
 freeze={"planSha256":sha((out/"plan.json").read_bytes()),"modelSha256":sha((out/"neural-fit-frozen.json").read_bytes()),"selectedEpoch":fit["model"]["selected_epoch"],"heldOpened":False}
 write(out/"selection-frozen.json",freeze)
 path=out/"fresh-matched.parquet"
 with urllib.request.urlopen(urllib.request.Request(SOURCE,headers={"User-Agent":"Asterion Original Source Research/1"}),timeout=90)as response:data=response.read()
 assert data[:4]==data[-4:]==b"PAR1";path.write_bytes(data)
 import pyarrow.parquet as pq
 table=pq.read_table(path,columns=["premise","hypothesis","label","genre"])
 used=set(read(root/"used-premise-groups.json"))
 for file in [(prior.parent/"control-compositional-sentence-transfer"/"cross-genre-held.jsonl"),prior/"fresh-held.jsonl"]:
  used.update(r["group"]for r in map(json.loads,file.read_text().splitlines()))
 rows=[];excluded=0
 for i,(p,h,label,genre)in enumerate(zip(*(table[k].to_pylist()for k in ["premise","hypothesis","label","genre"]))):
  if label not in (0,1,2):continue
  g=group(p)
  if g in used:excluded+=1;continue
  rows.append({"id":"original-multinli-matched-"+str(i),"group":g,"premise":p,"hypothesis":h,"label":LABELS[label],"genre":genre})
 dest=out/"fresh-held.jsonl";dest.write_text("".join(json.dumps(r,ensure_ascii=False,separators=(",",":"))+"\n"for r in rows))
 write(out/"fresh-source-manifest.json",{"publisher":plan["freshSourcePublisher"],"sourceMirror":SOURCE,"parquetSha256":sha(data),"rows":len(rows),"sourcePremiseGroups":len({r["group"]for r in rows}),"excludedPriorPremiseGroups":excluded,"genres":dict(collections.Counter(r["genre"]for r in rows)),"originalRowsSha256":sha(dest.read_bytes()),"selectionFrozenSha256":sha((out/"selection-frozen.json").read_bytes()),"heldOpenedAfterSelectionFrozen":True,"externalModel":False})
def report(prior,out):
 freeze=read(out/"selection-frozen.json");source=read(out/"fresh-source-manifest.json");assert source["selectionFrozenSha256"]==sha((out/"selection-frozen.json").read_bytes())
 model=read(prior/"distributional-fit-frozen.json")["model"];baseline=metrics(model,load(out/"distributional-fresh-held"))
 neural={key:read(out/("neural-"+key+".json"))for key in ["fresh","official","technical","prior-cross-genre","prior-adversarial"]}
 assert all(x["actualNativeAssessment"]and not x["heldParametersUpdated"]and x["modelFileSha256"]==freeze["modelSha256"]for x in neural.values())
 report={"schema":"asterion.control.owned-neural-pair-transfer-assessment/1","selectionFrozen":freeze,"freshSource":source,"actualNativeTraining":{k:v for k,v in read(out/"neural-fit-frozen.json").items()if k!="model"},"priorDistributionalFresh":baseline,"actualNativePriorFreshAssessment":read(out/"distributional-fresh-assessed.json"),"actualNativeNeuralAssessments":neural,"priorDistributionalHistoricalRegressions":read(prior/"assessment.json")["profiles"]["distributional"],"candidateActivated":False,"generalLanguageQualified":False,"externalModel":False}
 write(out/"assessment.json",report);print(json.dumps({"priorFresh":baseline["top1"],"neural":{k:v["metrics"]for k,v in neural.items()}}))
def main():
 p=argparse.ArgumentParser();p.add_argument("--phase",required=True,choices=["prepare","acquire-held","report"]);p.add_argument("--root",type=pathlib.Path,required=True);p.add_argument("--prior",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 if a.phase=="prepare":prepare(a.root,a.prior,a.out)
 elif a.phase=="acquire-held":acquire(a.root,a.prior,a.out)
 else:report(a.prior,a.out)
if __name__=="__main__":main()
