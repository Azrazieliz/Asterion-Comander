#!/usr/bin/env python3
"""Original Stanford SNLI data mirror, exact premise-group separation.
No parsing model or pre-trained vectors are used. All original raw text stays
local. Technical held examples are independently written before native fit.
"""
import argparse,collections,hashlib,json,pathlib
import pyarrow.parquet as pq
LABELS=["entailment","neutral","contradiction"]
def sha(x):return hashlib.sha256(x).hexdigest()
def group(p):return sha(" ".join(p.casefold().split()).encode())
def load(path):
 t=pq.read_table(path,columns=["premise","hypothesis","label"])
 return t["premise"].to_pylist(),t["hypothesis"].to_pylist(),t["label"].to_pylist()
TECHNICAL=[
 ("A paused task did not execute while the worker was unavailable.","The task did not execute during that period.","entailment"),
 ("No external service was contacted.","An external service was contacted.","contradiction"),
 ("The source compiled successfully.","The application passed all independent evaluation cases.","neutral"),
 ("Every queued job is retained until it is cancelled.","A queued job that has not been cancelled is retained.","entailment"),
 ("The transfer wrote its output without overwriting the original file.","The transfer overwrote the original file.","contradiction"),
 ("The device was connected to the network.","The native model received an external response.","neutral"),
 ("The worker resumed after the checkpoint was restored.","The checkpoint was restored before the worker resumed.","entailment"),
 ("Not all workers completed.","No worker completed.","neutral"),
 ("The application has no internet permission.","The application has internet permission.","contradiction"),
 ("Exactly two tasks completed.","Three tasks completed.","contradiction"),
 ("The candidate passed nine of ten independent tests.","The candidate did not pass every independent test.","entailment"),
 ("The original source remained unchanged.","The candidate was compiled on a host machine.","neutral"),
 ("The controller learned a state transition from observations.","The controller learned at least one transition.","entailment"),
 ("The job was cancelled before it started.","The job had already started before cancellation.","contradiction"),
 ("The application detected a likely relation between two visible objects.","The relation definitely exists in the real world.","neutral"),
 ("No file was modified during the dry run.","A file was modified during the dry run.","contradiction"),
 ("The original model was retained alongside the candidate.","The original model was not deleted.","entailment"),
 ("The selected source contains a function with two parameters.","The function returns an integer.","neutral"),
 ("The process cannot connect without an authorized credential.","The process connected despite having no authorized credential.","contradiction"),
 ("All three outputs were independently checked.","At least one output was independently checked.","entailment"),
 ("The new implementation uses a different data structure.","It uses less memory than the previous implementation.","neutral"),
 ("The file is missing, but the operation did not fail.","The operation failed.","contradiction"),
 ("The application wrote the journal and then restarted.","The journal was written before restart.","entailment"),
 ("A request may be suspended if insufficient memory is available.","This request was suspended.","neutral"),
 ("The owner explicitly declined the action.","The owner explicitly authorized the action.","contradiction"),
 ("The source library exposes a method for closing a resource.","There is a method that can close a resource.","entailment"),
 ("A visual candidate has the highest relative score.","The candidate is correct.","neutral"),
 ("The new API permits only read operations.","The new API permits write operations.","contradiction"),
 ("Every completed job has a stored result.","A completed job has a stored result.","entailment"),
 ("The task remains unresolved because evidence is incomplete.","The task will be completed tomorrow.","neutral"),
 ("The browser test passed, but the native test failed.","Both the browser test and the native test passed.","contradiction"),
 ("The two implementations produced identical output.","Their outputs were the same.","entailment"),
 ("The system uses three parallel lanes.","Each lane has its own persistent memory.","neutral"),
 ("The recovery succeeded without contacting a remote server.","A remote server was contacted during recovery.","contradiction"),
 ("The owner requested a source-only build, so the APK was not installed.","The APK was not installed.","entailment"),
 ("The original model improved on one metric and declined on another.","The model met every product requirement.","neutral"),
 ("The state was restored from a retained checkpoint.","The state was initialized without restoring the checkpoint.","contradiction"),
 ("If the destination cannot be written, the original is preserved. The destination could not be written.","The original is preserved.","entailment"),
 ("The task completed because the source was available.","The source was stored on the user's phone.","neutral"),
 ("The dependency was not loaded in either process.","The dependency was loaded in at least one process.","contradiction"),
 ("Both the Java and Python candidates reproduced the held result.","The Python candidate reproduced the held result.","entailment"),
 ("The system learned a four-state protocol.","The four-state protocol can control all possible network services.","neutral")
]
def record(p,h,l,part,i):
 return {"id":f"stanford-snli:{part}:{i}","group":group(p),"premise":p,"hypothesis":h,"label":LABELS[l]}
def write(path,rows):
 with path.open("w")as f:
  for row in rows:f.write(json.dumps(row,ensure_ascii=False,separators=(',',':'))+"\n")
 return {"rows":len(rows),"sourceSha256":sha(path.read_bytes()),"distinctPremiseGroups":len({r["group"]for r in rows}),"labels":dict(collections.Counter(r["label"]for r in rows))}
def main():
 p=argparse.ArgumentParser();p.add_argument("--phase",choices=["fit-selection","held"],required=True);p.add_argument("--source",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 if a.phase=="fit-selection":
  pp,hh,ll=load(a.source/"validation.parquet");selection=[record(p,h,l,"validation",i)for i,(p,h,l)in enumerate(zip(pp,hh,ll))if l in (0,1,2)]
  dev_groups={r["group"]for r in selection}
  pp,hh,ll=load(a.source/"train.parquet");pool=collections.defaultdict(list)
  for i,(p,h,l) in enumerate(zip(pp,hh,ll)):
   if l not in (0,1,2):continue
   g=group(p)
   if g in dev_groups:continue
   part="acquire"if int(g[:8],16)%100<75 else"fit"
   pool[part,l].append((sha(f"original-snli-selection/1:{part}:{i}".encode()),i))
  rows={}
  for part,count in [("acquire",40000),("fit",8000)]:
   chosen=[i for l in range(3)for _,i in sorted(pool[part,l])[:count]]
   rows[part]=[record(pp[i],hh[i],ll[i],part,i)for i in sorted(chosen)]
  rows["selection"]=selection
  groups={part:{r["group"]for r in rr}for part,rr in rows.items()}
  assert groups["acquire"].isdisjoint(groups["fit"])and groups["acquire"].isdisjoint(groups["selection"])and groups["fit"].isdisjoint(groups["selection"])
  evidence={part:write(a.out/(part+".jsonl"),rr)for part,rr in rows.items()}
  (a.out/"used-premise-groups.json").write_text(json.dumps(sorted(set().union(*groups.values()))))
  technical=[{"id":f"independent-technical-held-{i}","group":group(p),"premise":p,"hypothesis":h,"label":l}for i,(p,h,l)in enumerate(TECHNICAL)]
  evidence["independentTechnicalHeld"]=write(a.out/"technical-held.jsonl",technical)
  manifest={"schema":"asterion.control.original-sentence-pair-acquisition/1","originalSource":"https://nlp.stanford.edu/projects/snli/","originalPublisherMirror":"https://huggingface.co/datasets/stanfordnlp/snli/tree/main/plain_text","sourceLicense":"CC BY-SA 4.0, Stanford NLP Group; https://creativecommons.org/licenses/by-sa/4.0/","sourceParquetSha256":{n:sha((a.source/(n+".parquet")).read_bytes())for n in ("train","validation")},"sourceGroupDefinition":"exact normalized original premise hash; original publisher parquet does not include image IDs, so no image-level disjoint claim","sourceGroupsDisjoint":True,"acquisitionSplit":"whole premise group SHA bucket<75; fit >=75; exclude validation exact premise; deterministic row sample per category","evidence":evidence,"heldSourceNotOpened":True,"externalModel":False}
  (a.out/"original-source-manifest.json").write_text(json.dumps(manifest,indent=2,sort_keys=True)+"\n")
  print(json.dumps({k:v["rows"]for k,v in evidence.items()}),flush=True)
 else:
  assert (a.out/"joint-fit-frozen.json").is_file()and (a.out/"hypothesis-fit-frozen.json").is_file()
  used=set(json.loads((a.out/"used-premise-groups.json").read_text()));pp,hh,ll=load(a.source/"test.parquet")
  rows=[record(p,h,l,"test",i)for i,(p,h,l) in enumerate(zip(pp,hh,ll))if l in (0,1,2)and group(p)not in used]
  evidence=write(a.out/"held.jsonl",rows)
  result={"sourceTestParquetSha256":sha((a.source/"test.parquet").read_bytes()),"held":evidence,"excludedKnownPremiseGroups":sum(l in (0,1,2)and group(p)in used for p,l in zip(pp,ll)),"priorFitSelectionManifestSha256":sha((a.out/"original-source-manifest.json").read_bytes()),"heldOpenedAfterSelectionFrozen":True,"heldParametersUpdated":False}
  (a.out/"held-source-manifest.json").write_text(json.dumps(result,indent=2,sort_keys=True)+"\n");print(json.dumps(result),flush=True)
if __name__=="__main__":main()
