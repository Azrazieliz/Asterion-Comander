import argparse,pathlib,json,csv,hashlib,subprocess,urllib.request,concurrent.futures,collections
p=argparse.ArgumentParser();p.add_argument("--phase",choices=["fresh","assess"],required=True);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--binary",type=pathlib.Path,required=True);p.add_argument("--lanes",type=int,default=3);a=p.parse_args()
def sha(b):return hashlib.sha256(b).hexdigest()
def write(name,obj):(a.out/name).write_text(json.dumps(obj,sort_keys=True,indent=2)+"\n")
def read_jsonl(path):return [json.loads(l)for l in path.read_text().splitlines()if l]
def group(s):return sha(" ".join(s.casefold().split()).encode())
def fresh():
 plan=json.loads((a.out/"plan.json").read_text());raw=urllib.request.urlopen(plan["freshOriginalSource"],timeout=60).read()
 (a.out/"MED.tsv").write_bytes(raw)
 prior=set()
 for path in ["/tmp/control-original-sentence-pairs/acquire.jsonl","/tmp/control-original-sentence-pairs/held.jsonl","/tmp/control-neural-pair-transfer/fresh-held.jsonl","/tmp/control-structural-pair-transfer/fresh-held.jsonl"]:
  for r in read_jsonl(pathlib.Path(path)):prior.add(group(r["premise"]))
 rows=[];skipped=0
 for r in csv.DictReader(raw.decode("utf-8-sig").splitlines(),delimiter="\t"):
  if not r["genre"].startswith("crowd"):continue
  if group(r["sentence1"])in prior:skipped+=1;continue
  assert r["gold_label"]in ("entailment","neutral")
  rows.append({"id":r["pairID"],"premise":r["sentence1"],"hypothesis":r["sentence2"],"label":r["gold_label"]})
 (a.out/"fresh.jsonl").write_text("".join(json.dumps(r)+"\n"for r in rows))
 write("fresh-source.json",{"originalSha256":sha(raw),"rows":len(rows),"priorPremiseGroups":len(prior),"excludedExactPriorPremiseRows":skipped,"freshRowsSha256":sha((a.out/"fresh.jsonl").read_bytes()),"labels":dict(collections.Counter(r["label"]for r in rows))})
def evaluate(name,rows):
 def lane(l):
  data="".join(json.dumps({k:r[k]for k in ("id","premise","hypothesis")})+"\n"for r in l)
  r=subprocess.run([str(a.binary),"402653184"],input=data,text=True,capture_output=True,check=True)
  predicted=[json.loads(line)for line in r.stdout.splitlines()];assert len(predicted)==len(l)
  result=[]
  for source,obs in zip(l,predicted):
   assert source["id"]==obs["id"];v=obs["result"];relation=v["relation"]
   target=source["label"];correct=(relation==target)if name!="fresh"else (relation=="entailment")== (target=="entailment")
   result.append({"id":source["id"],"expected":target,"actual":relation,"correctIfResolved":correct if relation!="unresolved" else None,"rule":v.get("rule")})
  return result
 with concurrent.futures.ThreadPoolExecutor(max_workers=a.lanes)as e:actual=[r for l in e.map(lane,[rows[i::a.lanes]for i in range(a.lanes)])for r in l]
 actual.sort(key=lambda r:r["id"]);write(name+"-actual.json",actual)
 resolved=[r for r in actual if r["actual"]!="unresolved"]
 return {"rows":len(rows),"resolved":len(resolved),"correctResolved":sum(r["correctIfResolved"]for r in resolved),"falseResolved":sum(not r["correctIfResolved"]for r in resolved),"unresolved":len(rows)-len(resolved),"ruleCounts":dict(collections.Counter(r["rule"]for r in resolved)),"actualRowsSha256":sha((a.out/(name+"-actual.json")).read_bytes())}
def assess():
 historical=read_jsonl(pathlib.Path("/tmp/control-structural-pair-transfer/fresh-held.jsonl"))
 fresh=read_jsonl(a.out/"fresh.jsonl")
 # Independently authored statements are withheld from native inference code;
 # actual raw text passes through the learned parser, not constructed graphs.
 examples=[
 ("A child is painting in a studio.","A child is painting.","entailment"),
 ("A child is painting.","A child is painting in a studio.","neutral"),
 ("A woman is reading a book in a library.","A woman is reading a book.","entailment"),
 ("A man is not running in a park.","A man is not running.","neutral"),
 ("Alice is swimming.","Alice is not swimming.","contradiction"),
 ("Alice is swimming in a pool.","Alice is not swimming in a pool.","contradiction"),
 ("A woman is swimming.","A woman is not swimming.","neutral"),
 ("A cat is chasing a dog.","A dog is chasing a cat.","neutral"),
 ("Every child is painting in a studio.","A child is painting.","neutral"),
 ("A child might be painting in a studio.","A child is painting.","neutral"),
 ("A child is painting in a studio.","A child is playing in a studio.","neutral"),
 ("A child is reading in a studio.","A child is reading in a studio.","entailment"),
 ("A woman is writing a letter.","A woman is writing a different letter.","neutral"),
 ("Leo is eating.","Leo is not eating.","contradiction"),
 ("A dog is resting under a table.","A dog is resting.","entailment"),
 ("A dog is resting under a table.","A dog is resting beside a table.","neutral")
 ]
 technical=[{"id":str(i),"premise":x,"hypothesis":y,"label":z}for i,(x,y,z)in enumerate(examples)]
 r={"schema":"asterion.control.native-proposition-pair-assessment/1","binarySha256":sha(a.binary.read_bytes()),"planSha256":sha((a.out/"plan.json").read_bytes()),"historicalSICK":evaluate("historical",historical),"freshCrowdMED":evaluate("fresh",fresh),"independentlyAuthoredRawText":evaluate("technical",technical),"freshSource":json.loads((a.out/"fresh-source.json").read_text()),"nativeCandidateActivated":False,"generalLanguageQualified":False,"externalModel":False}
 write("assessment.json",r);print(json.dumps(r),flush=True)
if a.phase=="fresh":fresh()
else:assess()
