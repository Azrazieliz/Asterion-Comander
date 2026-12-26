"""One real native decision-learning conversation. Three different source
tradeoffs qualify transfer to a fourth; source withdrawal revokes it.
An explicit author correction changes only the preference relation, not
the independently observed facts or authority."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument("kernel",type=Path);ap.add_argument("source_context",type=Path);ap.add_argument("output",type=Path);args=ap.parse_args();args.output.mkdir(parents=True,exist_ok=True)
context=json.loads(args.source_context.read_text());grant={"memoryBytes":768<<20,"work":50000,"transitions":16,"steps":16384}
proc=subprocess.Popen([str(args.kernel.resolve()),"--host-continuation"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);index=0
def turn(text,remove=None):
 global index,context
 index+=1;source="utterance:"+hashlib.sha256(f"{index}:{text}".encode()).hexdigest()
 q={"operation":"cognition.interact","text":text,"sourceId":source,"language":"en","objectiveAnalysisAuthorized":True,"grant":grant,**{k:context[k]for k in ("knowledge","discourse","nativeLearning","selfModel")if k in context}}
 if remove:q["removeSources"]=remove
 for _ in range(120):
  proc.stdin.write(json.dumps(q)+"\n");proc.stdin.flush();r=json.loads(proc.stdout.readline());assert r["ok"],r.get("error");d=r["result"]
  if d["state"]not in ("suspended","in_progress"):break
  q={"operation":"cognition.interact","checkpoint":d["checkpoint"],"grant":grant}
 context=d["context"];(args.output/f"{index}.json").write_text(json.dumps(d,indent=2));print(json.dumps({"text":text,"state":d["state"],"answer":d["answer"],"result":d["answers"].get("status")}),flush=True);return d,source
def decision(a,b,remove=None):
 return turn(f"Which would you choose for serving Paris and serving Lyon: {a} or {b}?",remove=remove)
def choose_lyon(d):
 options=d["answers"]["criterionPriorityDeliberation"]["pending"]["questionOptions"]
 assert "serving Lyon" in options
 return turn(str(options.index("serving Lyon")+1))
try:
 pairs=[("Talon","Rhea"),("Ceres","Dione"),("Elara","Iris"),("Kora","Leto")]
 for a,b in pairs:
  for q in (f"{a} serves Paris.",f"{a} does not serve Lyon.",f"{b} serves Lyon.",f"{b} does not serve Paris."):assert turn(q)[0]["state"]=="answered"
 base_ids={f["id"]for f in context["knowledge"]["bases"]};reply_roots=[]
 for a,b in pairs[:3]:
  d,_=decision(a,b);assert d["answers"]["recommendedAlternative"] is None
  chosen,source=choose_lyon(d);assert chosen["answers"]["recommendedAlternative"]==b.lower();reply_roots.append(source)
 model=context["discourse"]["sourceAuthorDecisionModel"];validated=next(r for r in model if r["ownerSource"]==reply_roots[-1])
 proof=validated["transferValidation"];assert proof["state"]=="source-disjoint-validated-decision-order" and proof["fitSources"]==reply_roots[:2] and proof["heldoutSource"]==reply_roots[-1] and proof["noTargetDerivedRefitting"]
 d,_=decision(*pairs[3]);p=d["answers"]["criterionPriorityDeliberation"];assert p["state"]=="recommended-under-source-qualified-owner-learning" and d["answers"]["recommendedAlternative"]=="leto" and not p["externalEffectsAuthorized"]
 d,_=decision(*pairs[3],remove=[reply_roots[0]]);assert d["answers"]["recommendedAlternative"] is None
 d,_=turn("I prefer serving Paris to serving Lyon.");assert d["answers"]["status"]=="source-author-preference-retained"
 d,_=decision(*pairs[3]);assert d["answers"]["recommendedAlternative"]=="kora"
 d,_=turn("I prefer serving Lyon to serving Paris.");assert d["answers"]["status"]=="source-author-preference-retained"
 d,_=decision(*pairs[3]);assert d["answers"]["recommendedAlternative"] is None
 d,_=turn("Actually, I prefer serving Lyon to serving Paris.");assert d["answers"]["status"]=="source-author-preference-retained"
 d,_=decision(*pairs[3]);assert d["answers"]["recommendedAlternative"]=="leto"
 assert {f["id"]for f in context["knowledge"]["bases"]}==base_ids
 assert context["discourse"]["sourceAuthorDecisionGraph"]["independentJudgmentPreserved"] and not context["discourse"]["sourceAuthorDecisionGraph"]["externalEffectsAuthorized"]
 print("PASS: real owner decision transfer with source-disjoint frozen validation, unfamiliar choice, withdrawal, conflicting and explicitly corrected preferences; actual facts unchanged.")
finally:proc.stdin.close();proc.wait()
