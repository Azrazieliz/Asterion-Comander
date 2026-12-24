import json,pathlib,urllib.request,hashlib,collections
import pyarrow.parquet as pq
p=pathlib.Path("control-native-language-ensemble");plan=json.loads((p/"plan.json").read_text());fit=p/"fit-frozen.json";assert fit.is_file()and json.loads(fit.read_text())["heldOpened"]is False
sha=lambda b:hashlib.sha256(b).hexdigest()
prior=set()
paths=["/tmp/control-original-sentence-pairs/acquire.jsonl","/tmp/control-original-sentence-pairs/fit.jsonl","/tmp/control-original-sentence-pairs/selection.jsonl","/tmp/control-original-sentence-pairs/held.jsonl","/tmp/control-neural-pair-transfer/fresh-held.jsonl","/tmp/control-distributional-sentence-transfer/fresh-held.jsonl","/tmp/control-structural-pair-transfer/fresh-held.jsonl","control-native-token-alignment/fresh.jsonl","control-native-channel-alignment/fresh.jsonl","control-native-proposition-assessment/fresh.jsonl","control-native-lexical-entailment-assessment/fresh.jsonl","control-native-multigenre-alignment/multinli-fit.jsonl","control-native-multigenre-alignment/multinli-selection.jsonl","control-native-multigenre-alignment/fresh.jsonl"]
for path in paths:
 for l in pathlib.Path(path).read_text().splitlines():
  r=json.loads(l);prior.add(sha(" ".join(r["premise"].casefold().split()).encode()))
dest=p/"original-r3-train.parquet"
with urllib.request.urlopen(plan["freshMirror"],timeout=120)as r,open(dest,"wb")as f:
 while chunk:=r.read(1<<20):f.write(chunk)
eligible=[];excluded=0
for i,r in enumerate(pq.read_table(dest).to_pylist()):
 group=sha(" ".join(r["premise"].casefold().split()).encode())
 if group in prior:excluded+=1;continue
 if r["label"]not in (0,1,2):continue
 label=["entailment","neutral","contradiction"][r["label"]];eligible.append({"id":"fresh-anli-r3-train-"+str(i),"group":group,"premise":r["premise"],"hypothesis":r["hypothesis"],"label":label})
rows=sorted(eligible,key=lambda r:(sha(("native-ensemble-fresh/1:"+r["group"]).encode()),r["id"]))[:5000]
(p/"fresh.jsonl").write_text("".join(json.dumps(r)+"\n"for r in rows))
(p/"fresh-source.json").write_text(json.dumps({"publisher":plan["freshOriginalSource"],"originalParquetSha256":sha(dest.read_bytes()),"originalSourcePartition":"train_r3, not fitted by compared candidates; original training label quality differs from adjudicated development and test","arbitrationFrozenSha256":sha(fit.read_bytes()),"excludedExactPriorPremiseRows":excluded,"eligibleOriginalRows":len(eligible),"freshRows":len(rows),"sourcePremiseGroups":len({r["group"]for r in rows}),"labels":dict(collections.Counter(r["label"]for r in rows)),"heldOpenedAfterSelectionFrozen":True,"freshSha256":sha((p/"fresh.jsonl").read_bytes())},indent=2)+"\n")
