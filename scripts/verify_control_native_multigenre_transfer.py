import json,pathlib,urllib.request,hashlib,heapq,collections,argparse
import pyarrow.parquet as pq
p=pathlib.Path("control-native-multigenre-alignment");plan=json.loads((p/"plan.json").read_text())
parser=argparse.ArgumentParser();parser.add_argument("--phase",choices=["fit","fresh"],required=True);a=parser.parse_args()
sha=lambda b:hashlib.sha256(b).hexdigest()
def group(s):return sha(" ".join(s.casefold().split()).encode())
def write(name,obj):(p/name).write_text(json.dumps(obj,sort_keys=True,indent=2)+"\n")
def read_groups():
 prior=set()
 paths=["/tmp/control-original-sentence-pairs/acquire.jsonl","/tmp/control-original-sentence-pairs/fit.jsonl","/tmp/control-original-sentence-pairs/selection.jsonl","/tmp/control-original-sentence-pairs/held.jsonl","/tmp/control-neural-pair-transfer/fresh-held.jsonl","/tmp/control-distributional-sentence-transfer/fresh-held.jsonl","/tmp/control-structural-pair-transfer/fresh-held.jsonl","control-native-token-alignment/fresh.jsonl","control-native-channel-alignment/fresh.jsonl","control-native-proposition-assessment/fresh.jsonl","control-native-lexical-entailment-assessment/fresh.jsonl"]
 if a.phase=="fresh":paths.extend([str(p/"multinli-fit.jsonl"),str(p/"multinli-selection.jsonl")])
 for path in paths:
  for line in pathlib.Path(path).read_text().splitlines():
   r=json.loads(line);prior.add(group(r["premise"]))
 return prior
def acquire(url,dest):
 if not dest.exists():
  with urllib.request.urlopen(url,timeout=120)as r,open(dest,"wb")as f:
   while chunk:=r.read(1<<20):f.write(chunk)
def fit():
 prior=read_groups();source=p/"original-multinli-train.parquet";acquire(plan["mirror"],source)
 heaps=collections.defaultdict(list);counts=collections.Counter();excluded=0;total=0
 for batch in pq.ParquetFile(source).iter_batches(batch_size=8192,columns=["premise","hypothesis","label","genre"]):
  for r in batch.to_pylist():
   total+=1;g=group(r["premise"])
   if g in prior:excluded+=1;continue
   if r["label"]not in (0,1,2):continue
   part="selection"if int(g[:16],16)%10==0 else "fit";label=["entailment","neutral","contradiction"][r["label"]];genre=r["genre"];k=(genre,label,part);counts[k]+=1
   row={"id":"original-multigenre-train-"+str(total),"group":g,"premise":r["premise"],"hypothesis":r["hypothesis"],"label":label,"genre":genre}
   # Unique index is the secondary heap key; deterministic source group
   # assignment precedes every label-based selection decision.
   rank=int(sha(("native-multigenre/1:"+g+":"+row["id"]).encode()),16);h=heaps[k];quota=plan["selectionQuotaPerGenreClass"]if part=="selection"else plan["trainingQuotasPerGenreClass"]
   if len(h)<quota:heapq.heappush(h,(-rank,total,row))
   elif -rank>h[0][0]:heapq.heapreplace(h,(-rank,total,row))
 selected={key:[]for key in ("fit","selection")}
 for (genre,label,part),h in sorted(heaps.items()):selected[part].extend(r for _,_,r in sorted(h,reverse=True))
 groups={k:{r["group"]for r in v}for k,v in selected.items()};assert not(groups["fit"]&groups["selection"] or groups["fit"]&prior or groups["selection"]&prior)
 for k,rows in selected.items():(p/("multinli-"+k+".jsonl")).write_text("".join(json.dumps(r,separators=(",",":"))+"\n"for r in rows))
 old=pathlib.Path("/tmp/control-original-sentence-pairs")
 (p/"snli-fit.jsonl").write_bytes((old/"acquire.jsonl").read_bytes()+(old/"fit.jsonl").read_bytes())
 (p/"mixed-selection.jsonl").write_bytes((old/"selection.jsonl").read_bytes()+(p/"multinli-selection.jsonl").read_bytes())
 write("source-receipt.json",{"originalPublisher":plan["originalSource"],"originalParquetSha256":sha(source.read_bytes()),"originalRows":total,"excludedPriorPremiseRows":excluded,"priorGroupCount":len(prior),"actualFitRows":len(selected["fit"]),"actualSelectionRows":len(selected["selection"]),"actualFitGroups":len(groups["fit"]),"actualSelectionGroups":len(groups["selection"]),"genreLabelCounts":{"/".join(k):len(v)for k,v in heaps.items()},"originalFitGroupsDisjoint":True,"sourceFiles":{n:sha((p/n).read_bytes())for n in ["snli-fit.jsonl","multinli-fit.jsonl","multinli-selection.jsonl","mixed-selection.jsonl"]},"heldOpened":False})
 print("original multi-genre selected",len(selected["fit"]),len(selected["selection"]),flush=True)
def fresh():
 models={k:p/(k+"-fit-frozen.json")for k in ("pooling","channel")}
 assert all(f.is_file()and json.loads(f.read_text())["heldOpened"]is False for f in models.values());prior=read_groups()
 source=p/"original-anli-r2-train.parquet";acquire(plan["freshMirror"],source);eligible=[];excluded=0
 for i,r in enumerate(pq.read_table(source).to_pylist()):
  g=group(r["premise"])
  if g in prior:excluded+=1;continue
  if r["label"]not in(0,1,2):continue
  eligible.append({"id":"fresh-anli-r2-train-"+str(i),"group":g,"premise":r["premise"],"hypothesis":r["hypothesis"],"label":["entailment","neutral","contradiction"][r["label"]]})
 selected=sorted(eligible,key=lambda r:(sha(("multigenre-fresh/1:"+r["group"]).encode()),r["id"]))[:5000]
 (p/"fresh.jsonl").write_text("".join(json.dumps(r)+"\n"for r in selected))
 write("fresh-source.json",{"originalParquetSha256":sha(source.read_bytes()),"candidateModelSha256":{k:sha(f.read_bytes())for k,f in models.items()},"priorPremiseGroups":len(prior),"excludedExactPriorPremiseRows":excluded,"eligibleOriginalRows":len(eligible),"freshRows":len(selected),"freshSha256":sha((p/"fresh.jsonl").read_bytes()),"sourceTrainingPartitionUsedOnlyForIndependentResearchEvaluation":True,"heldOpenedAfterSelectionFrozen":True})
if a.phase=="fit":fit()
else:fresh()
