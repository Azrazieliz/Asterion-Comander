import json,pathlib,urllib.request,hashlib,collections
import pyarrow.parquet as pq
p=pathlib.Path("control-native-token-alignment");plan=json.loads((p/"plan.json").read_text());fit=p/"fit-frozen.json";assert fit.is_file()
sha=lambda b:hashlib.sha256(b).hexdigest()
model=json.loads(fit.read_text());assert model["heldOpened"] is False
prior=set()
for path in ["/tmp/control-original-sentence-pairs/acquire.jsonl","/tmp/control-original-sentence-pairs/fit.jsonl","/tmp/control-original-sentence-pairs/selection.jsonl","/tmp/control-original-sentence-pairs/held.jsonl","/tmp/control-neural-pair-transfer/fresh-held.jsonl","/tmp/control-distributional-sentence-transfer/fresh-held.jsonl","/tmp/control-structural-pair-transfer/fresh-held.jsonl"]:
 for l in pathlib.Path(path).read_text().splitlines():
  r=json.loads(l);prior.add(sha(" ".join(r["premise"].casefold().split()).encode()))
rows=[];excluded=0;hashes={};rounds=collections.Counter()
for split,url in plan["freshSourceMirrors"].items():
 dest=p/(split+".parquet");dest.write_bytes(urllib.request.urlopen(url,timeout=60).read());hashes[split]=sha(dest.read_bytes())
 for i,r in enumerate(pq.read_table(dest).to_pylist()):
  group=sha(" ".join(r["premise"].casefold().split()).encode())
  if group in prior:excluded+=1;continue
  label=["entailment","neutral","contradiction"][r["label"]];rows.append({"id":"fresh-anli-dev-"+split+"-"+str(i),"group":group,"premise":r["premise"],"hypothesis":r["hypothesis"],"label":label});rounds[split]+=1
(p/"fresh.jsonl").write_text("".join(json.dumps(r)+"\n"for r in rows))
(p/"fresh-source.json").write_text(json.dumps({"publisher":plan["freshOriginalSource"],"originalParquetSha256":hashes,"modelFrozenSha256":sha(fit.read_bytes()),"excludedExactPriorPremiseRows":excluded,"freshRows":len(rows),"sourcePremiseGroups":len({r["group"]for r in rows}),"roundCounts":dict(rounds),"heldOpenedAfterSelectionFrozen":True,"freshSha256":sha((p/"fresh.jsonl").read_bytes())},indent=2)+"\n")
