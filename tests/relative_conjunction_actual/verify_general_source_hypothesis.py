"""One independent native mechanism acquisition over a supplied source graph.
The three-premise fork joins separate observed roles; simpler mechanisms
are challenged with explicit contrary evidence. The owner asks in natural
language, and an independent later observation tests a frozen prediction."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument("kernel",type=Path);ap.add_argument("source_context",type=Path);ap.add_argument("output",type=Path);args=ap.parse_args();args.output.mkdir(parents=True,exist_ok=True)
context=json.loads(args.source_context.read_text());grant={"memoryBytes":768<<20,"work":50000,"transitions":16,"steps":16384}
proc=subprocess.Popen([str(args.kernel.resolve()),"--host-continuation"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);index=0
def run(q):
 proc.stdin.write(json.dumps(q)+"\n");proc.stdin.flush();r=json.loads(proc.stdout.readline());assert r["ok"],r.get("error");return r["result"]
def held(name):
 h=14695981039346656037
 for byte in name.encode():h=((h^byte)*1099511628211)&((1<<64)-1)
 return h%3==0
names=["arden","briar","cedar","dione","elara","flora","gaea","helia","iris","juno","kora","leto","mira","nara","orla","rhea","sara","talon","vera","xena","yara","zora","atlas","nova","orion","lyra","vega"]
fit=[n for n in names if not held(n)];hold=[n for n in names if held(n)];used=set();facts=[]
def take(pool):
 value=next(v for v in pool if v not in used);used.add(value);return value
def fact(p,a,b,negative=False):
 source="utterance:"+hashlib.sha256(f"{p}:{a}:{b}:{negative}".encode()).hexdigest()
 facts.append({"id":"actual-"+source[10:],"atom":{"predicate":p,"arguments":[a,b],"negative":negative},"epistemic":"trusted","sources":[source],"valid":{"from":None,"until":None}})
def example(a,b,c,head=True):
 fact("own",a,b);fact("support",a,c);fact("serve",b,c)
 if head:fact("use",a,c)
for _ in range(2):example(take(fit),take(fit),take(fit))
example(take(hold),take(hold),take(fit))
a,b,c=take(fit),take(fit),take(fit);example(a,b,c,False)
prediction=(a,c)
# Independently stated contra cases eliminate simple one-edge shortcuts.
x,y=take(fit),take(fit);fact("support",x,y);fact("use",x,y,True)
x,b2,y=take(fit),take(fit),take(fit);fact("own",x,b2);fact("serve",b2,y);fact("use",x,y,True)
q={"operation":"cognition.semantic.reason","facts":facts,"rules":[],"workGrant":50000,"memoryBytes":768<<20}
for _ in range(120):
 d=run(q)
 if d["complete"]:break
 q={"operation":"cognition.semantic.reason","checkpoint":d["checkpoint"],"workGrant":50000,"memoryBytes":768<<20}
assert d["complete"];context["knowledge"]=d["checkpoint"]
def turn(text):
 global context,index
 index+=1; q={"operation":"cognition.interact","text":text,"language":"en","sourceId":"utterance:"+hashlib.sha256(f"{index}:{text}".encode()).hexdigest(),"objectiveAnalysisAuthorized":True,"grant":grant,**{k:context[k]for k in ("knowledge","discourse","nativeLearning","selfModel")if k in context}}
 for _ in range(200):
  d=run(q)
  if d["state"]not in ("suspended","in_progress"):break
  q={"operation":"cognition.interact","checkpoint":d["checkpoint"],"grant":grant}
 context=d["context"];(args.output/f"{index}.json").write_text(json.dumps(d,indent=2));print(json.dumps({"text":text,"state":d["state"],"answer":d["answer"],"result":d["answers"].get("status")}),flush=True);return d
try:
 before={f["id"]for f in context["knowledge"]["bases"]}
 d=turn("What hypotheses can you infer from these relationships?")
 assert d["answers"]["status"]=="source-general-hypotheses-formed",d
 candidates=[h for h in d["answers"]["hypotheses"] if h["status"]=="source-disjoint-validated-hypothesis" and len(h["premises"])==3 and h["conclusion"]["predicate"]=="use"]
 assert candidates,candidates
 h=next(h for h in candidates if {p["predicate"]for p in h["premises"]}=={"own","support","serve"})
 assert len(h["fitExamples"])>=2 and h["heldoutExamples"] and set(h["fitObservationRoots"]).isdisjoint(h["heldoutObservationRoots"])
 assert any(p["atom"]=={"predicate":"use","arguments":list(prediction),"negative":False} for p in h["proposedObservationCases"])
 assert h["ruleActivated"] is False and {f["id"]for f in context["knowledge"]["bases"]}==before
 assert not context["knowledge"]["rules"]
 d=turn(f"{prediction[0].capitalize()} uses {prediction[1].capitalize()}.");updates=d["answers"]["generalHypothesisObservationUpdates"]
 assert any(r["hypothesisIdentity"]==h["hypothesisIdentity"] and r["status"]=="new-independent-prediction-supported" and not r["ruleActivated"] for r in updates)
 print("PASS: new arbitrary connected mechanism, actual source-disjoint frozen replay, unknown prediction, independent new observation, no rule activation.")
finally:proc.stdin.close();proc.wait()
