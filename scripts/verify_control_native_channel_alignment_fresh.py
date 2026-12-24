import json,pathlib,urllib.request,hashlib,collections
import pyarrow.parquet as pq
p=pathlib.Path("control-native-channel-alignment");plan=json.loads((p/"plan.json").read_text());fit=p/"fit-frozen.json";assert fit.is_file()
sha=lambda b:hashlib.sha256(b).hexdigest()
model=json.loads(fit.read_text());assert model["heldOpened"] is False
prior=set()
for path in ["/tmp/control-original-sentence-pairs/acquire.jsonl","/tmp/control-original-sentence-pairs/fit.jsonl","/tmp/control-original-sentence-pairs/selection.jsonl","/tmp/control-original-sentence-pairs/held.jsonl","/tmp/control-neural-pair-transfer/fresh-held.jsonl","/tmp/control-distributional-sentence-transfer/fresh-held.jsonl","/tmp/control-structural-pair-transfer/fresh-held.jsonl","control-native-token-alignment/fresh.jsonl","control-native-proposition-assessment/fresh.jsonl","control-native-lexical-entailment-assessment/fresh.jsonl"]:
 for l in pathlib.Path(path).read_text().splitlines():
  r=json.loads(l);prior.add(sha(" ".join(r["premise"].casefold().split()).encode()))
dest=p/"original-r1-train.parquet";dest.write_bytes(urllib.request.urlopen(plan["freshSourceMirror"],timeout=120).read())
eligible=[];excluded=0
for i,r in enumerate(pq.read_table(dest).to_pylist()):
 group=sha(" ".join(r["premise"].casefold().split()).encode())
 if group in prior:excluded+=1;continue
 label=["entailment","neutral","contradiction"][r["label"]];eligible.append({"id":"fresh-anli-r1-train-"+str(i),"group":group,"premise":r["premise"],"hypothesis":r["hypothesis"],"label":label})
rows=sorted(eligible,key=lambda r:(sha(("channel-fresh/1:"+r["group"]).encode()),r["id"]))[:5000]
(p/"fresh.jsonl").write_text("".join(json.dumps(r)+"\n"for r in rows))
(p/"fresh-source.json").write_text(json.dumps({"publisher":plan["freshOriginalSource"],"originalParquetSha256":sha(dest.read_bytes()),"originalSourcePartition":"train_r1, not fitted by any compared candidate; source training label quality differs from official adjudicated validation/test","modelFrozenSha256":sha(fit.read_bytes()),"excludedExactPriorPremiseRows":excluded,"eligibleOriginalRows":len(eligible),"freshRows":len(rows),"sourcePremiseGroups":len({r["group"]for r in rows}),"labels":dict(collections.Counter(r["label"]for r in rows)),"heldOpenedAfterSelectionFrozen":True,"freshSha256":sha((p/"fresh.jsonl").read_bytes())},indent=2)+"\n")
