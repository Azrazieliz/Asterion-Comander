import argparse,pathlib,json,hashlib,zipfile,io,urllib.request,subprocess,collections,concurrent.futures
p=argparse.ArgumentParser();p.add_argument("--phase",choices=["fresh","assess"],required=True);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--binary",type=pathlib.Path,required=True);p.add_argument("--lanes",type=int,default=3);a=p.parse_args()
def sha(b):return hashlib.sha256(b).hexdigest()
def write(name,obj):(a.out/name).write_text(json.dumps(obj,sort_keys=True,indent=2)+"\n")
def rows(path):return [json.loads(l)for l in path.read_text().splitlines()if l]
def group(s):return sha(" ".join(s.casefold().split()).encode())
def fresh():
 plan=json.loads((a.out/"plan.json").read_text());raw=urllib.request.urlopen(plan["archive"],timeout=60).read();(a.out/"original.zip").write_bytes(raw)
 prior=set()
 for path in ["/tmp/control-original-sentence-pairs/acquire.jsonl","/tmp/control-original-sentence-pairs/held.jsonl","/tmp/control-neural-pair-transfer/fresh-held.jsonl","/tmp/control-structural-pair-transfer/fresh-held.jsonl","control-native-proposition-assessment/fresh.jsonl"]:
  for r in rows(pathlib.Path(path)):prior.add(group(r["premise"]))
 with zipfile.ZipFile(io.BytesIO(raw))as z:
  entries=[n for n in z.namelist()if n.endswith((".jsonl",".json"))and not n.startswith("__MACOSX")]
  assert len(entries)==1,entries
  data=z.read(entries[0]).decode("utf-8-sig")
  try:original=json.loads(data)
  except json.JSONDecodeError:original=[json.loads(l)for l in data.splitlines()if l]
 selected=[];excluded=0
 for r in original:
  if group(r["sentence1"])in prior:excluded+=1;continue
  if r["gold_label"]not in ("entailment","neutral","contradiction"):continue
  selected.append({"id":r["pairID"],"premise":r["sentence1"],"hypothesis":r["sentence2"],"label":r["gold_label"]})
 (a.out/"fresh.jsonl").write_text("".join(json.dumps(r)+"\n"for r in selected))
 write("fresh-source.json",{"archiveSha256":sha(raw),"rows":len(selected),"originalRows":len(original),"priorGroups":len(prior),"excludedExactPriorPremiseRows":excluded,"freshSha256":sha((a.out/"fresh.jsonl").read_bytes()),"labels":dict(collections.Counter(r["label"]for r in selected))})
def evaluate(name,data):
 def lane(l):
  raw="".join(json.dumps({k:r[k]for k in ("id","premise","hypothesis")})+"\n"for r in l)
  r=subprocess.run([str(a.binary),"402653184"],input=raw,text=True,capture_output=True,check=True)
  predictions=[json.loads(x)for x in r.stdout.splitlines()];assert len(predictions)==len(l)
  out=[]
  for source,pred in zip(l,predictions):
   assert source["id"]==pred["id"]
   v=pred["result"];out.append({"id":source["id"],"label":source["label"],"strict":v["strict"],"contextual":v["contextual"],"polarity":v.get("polarity"),"error":v.get("error"),"evidenceSha256":sha(json.dumps(v,sort_keys=True).encode())})
  return out
 with concurrent.futures.ThreadPoolExecutor(max_workers=a.lanes)as e:actual=[r for l in e.map(lane,[data[i::a.lanes]for i in range(a.lanes)])for r in l]
 actual.sort(key=lambda r:r["id"]);write(name+"-actual.json",actual)
 profiles={}
 for profile in ("strict","contextual"):
  covered=[r for r in actual if r[profile]=="entailment"];profiles[profile]={"resolved":len(covered),"correct":sum(r["label"]=="entailment"for r in covered),"false":sum(r["label"]!="entailment"for r in covered),"unresolved":len(actual)-len(covered)}
 return {"rows":len(actual),"profiles":profiles,"nativeErrors":sum(r["error"]is not None for r in actual),"actualRowsSha256":sha((a.out/(name+"-actual.json")).read_bytes())}
def assess():
 technical=[("A poodle is running.","An animal is running.","entailment"),("An animal is running.","A poodle is running.","neutral"),("Every animal is sleeping.","Every poodle is sleeping.","entailment"),("Every poodle is sleeping.","Every animal is sleeping.","neutral"),("No animal is running.","No poodle is running.","entailment"),("No poodle is running.","No animal is running.","neutral"),("A person is holding a violin.","A person is holding an instrument.","entailment"),("A person is holding an instrument.","A person is holding a violin.","neutral"),("A fake poodle is running.","A fake animal is running.","neutral"),("The dog is running.","The animal is running.","neutral"),("A man may be holding a violin.","A man may be holding an instrument.","entailment"),("Some sparrows are flying.","Some birds are flying.","entailment")]
 tech=[{"id":str(i),"premise":p,"hypothesis":h,"label":l}for i,(p,h,l)in enumerate(technical)]
 r={"schema":"asterion.control.source-backed-lexical-entailment-assessment/1","binarySha256":sha(a.binary.read_bytes()),"planSha256":sha((a.out/"plan.json").read_bytes()),"historicalMED":evaluate("historical",rows(pathlib.Path("control-native-proposition-assessment/fresh.jsonl"))),"freshBreakingNLI":evaluate("fresh",rows(a.out/"fresh.jsonl")),"independentTechnical":evaluate("technical",tech),"freshSource":json.loads((a.out/"fresh-source.json").read_text()),"candidateActivated":False,"generalLanguageQualified":False,"externalModel":False}
 write("assessment.json",r);print(json.dumps(r),flush=True)
if a.phase=="fresh":fresh()
else:assess()
