"""One ordinary native conversation exercising scoped acquisition and proofs.
Known members are not a closed world; a universal needs actual source rules,
a counterexample needs a joined witness, and past scope is not present truth."""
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
 for _ in range(160):
  proc.stdin.write(json.dumps(q)+"\n");proc.stdin.flush();r=json.loads(proc.stdout.readline());assert r["ok"],r.get("error");d=r["result"]
  if d["state"]not in ("suspended","in_progress"):break
  q={"operation":"cognition.interact","checkpoint":d["checkpoint"],"grant":grant}
 context=d["context"];(args.output/f"{index}.json").write_text(json.dumps(d,indent=2));print(json.dumps({"text":text,"state":d["state"],"answer":d["answer"],"status":d["answers"].get("status")}),flush=True);return d,source
def scoped(d,status):
 assert d["state"]=="answered" and d["meaning"]["act"]=="scoped-quantified-query",d
 r=d["answers"];assert r["status"]==status and r["allOriginalReadingsEvaluated"] and not r["worldFactsAsserted"] and not r["externalEffectsAuthorized"] and not r["absenceIsFalse"]
 return r["readings"]
try:
 q="Does every device that serves Paris monitor Orion?"
 before_ids={f["id"]for f in context["knowledge"]["bases"]}
 first,src=turn(q);scoped(first,"unknown")
 assert {f["id"]for f in context["knowledge"]["bases"]}==before_ids
 d,_=turn("Atlas monitors Orion.");assert d["state"]=="answered"
 d,_=turn(q);rows=scoped(d,"unknown");assert any("atlas" in r["knownAffirmativeMembers"] for r in rows);assert all(not r["symbolicEntailmentEstablished"] and not r["universeExhaustivenessEstablished"] for r in rows)
 rule,rule_root=turn("If a device supports a server, the device monitors the server.");assert rule["meaning"]["act"]=="rule"
 d,_=turn(q);rows=scoped(d,"supported");assert all(r["symbolicEntailmentEstablished"] for r in rows)
 d,_=turn("Does any device that serves Paris monitor Orion?");scoped(d,"supported")
 d,_=turn("Does no device that serves Paris monitor Orion?");rows=scoped(d,"refuted");assert any("atlas" in r["knownContraryMembers"] for r in rows)
 d,_=turn("If a device serves Paris, does the device monitor Orion?");rows=scoped(d,"supported");assert all(r["symbolicEntailmentEstablished"] and not r["causalIdentificationEstablished"] for r in rows)
 d,_=turn("Did every device that serves Paris monitor Orion?");rows=scoped(d,"unknown");assert all(r["temporalScopeUnresolved"] for r in rows)
 d,_=turn("Does any device that serves Paris monitor Orion? Does Mira own Atlas?");assert d["answers"]["status"]=="compound-answered" and len(d["answers"]["clauses"])==2 and not d["answers"]["crossClauseVariableBindingAssumed"]
 assert any(r["query"]["act"]=="scoped-quantified-query" and r["originalSourceSpan"] for r in context["discourse"]["sourceDialoguePurposes"])
 d,_=turn("Explain your answer to "+q);rows=scoped(d,"supported");assert d["answers"]["quantifiedExplanation"]["originalScopeReplayed"]
 d,_=turn(q,remove=[rule_root]);rows=scoped(d,"unknown");assert all(not r["symbolicEntailmentEstablished"] for r in rows)
 assert not any(f["atom"]["arguments"] and any(isinstance(v,str)and v.startswith("scope-arbitrary-")for v in f["atom"]["arguments"])for f in context["knowledge"]["bases"])
 print("PASS: native original scoped quantification, independent symbolic implication proof, actual contrary witnesses, temporal limits, compound scope, explanation and source withdrawal.")
finally:proc.stdin.close();proc.wait()
