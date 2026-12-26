"""One integrated acquired-language conversation: source assertions from
multiple French sentences feed ordinary English inference and retained goals,
then separately scoped French questions recall those same actual facts."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument("kernel",type=Path);ap.add_argument("source_context",type=Path);ap.add_argument("output",type=Path);args=ap.parse_args();args.output.mkdir(parents=True,exist_ok=True)
context=json.loads(args.source_context.read_text());grant={"memoryBytes":768<<20,"work":50000,"transitions":16,"steps":16384}
proc=subprocess.Popen([str(args.kernel.resolve()),"--host-continuation"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);index=0
def turn(text,lang="en",remove=None):
 global index,context
 index+=1;source="utterance:"+hashlib.sha256(f"{index}:{text}".encode()).hexdigest()
 q={"operation":"cognition.interact","text":text,"sourceId":source,"language":lang,"objectiveAnalysisAuthorized":True,"grant":grant,**{k:context[k]for k in ("knowledge","discourse","nativeLearning","selfModel")if k in context}}
 if remove:q["removeSources"]=remove
 for _ in range(120):
  proc.stdin.write(json.dumps(q)+"\n");proc.stdin.flush();r=json.loads(proc.stdout.readline());assert r["ok"],r.get("error");d=r["result"]
  if d["state"]not in ("suspended","in_progress"):break
  q={"operation":"cognition.interact","checkpoint":d["checkpoint"],"grant":grant}
 context=d["context"];(args.output/f"{index}.json").write_text(json.dumps(d,indent=2));print(json.dumps({"text":text,"state":d["state"],"answer":d["answer"],"status":d["answers"].get("status")}),flush=True);return d,source
try:
 teaching=["When I say Mira possède Atlas, I mean Mira owns Atlas.","When I say Omar possède Nova, I mean Omar owns Nova.","When I say Ada possède Lyra, I mean Ada owns Lyra."]
 roots=[]
 for text,want in zip(teaching,["fitting-owner-equivalence","frozen-awaiting-heldout-equivalence","source-disjoint-validated-role-equivalence"]):
  d,id_=turn(text);roots.append(id_);assert d["answers"]["learningStatus"]==want
 assert turn("Vera is a person.")[0]["state"]=="answered"
 assert turn("Vega is a device.")[0]["state"]=="answered"
 rule,_=turn("If a person owns a device, the person monitors the device.");assert rule["meaning"]["act"]=="rule"
 objective,goalroot=turn("How can Vera monitor Vega?");assert objective["answers"]["status"]=="native-goal-deliberation"
 d,source=turn("Vera possède Vega. Ada possède Lyra.","fr")
 assert d["state"]=="answered" and len(d["meaning"]["atoms"])==2 and d["meaning"]["foreignCompoundStructure"]["independentClauseScopes"]
 assert all(a["predicate"]=="fr:posséder" for a in d["meaning"]["atoms"])
 assert not any(f["atom"]=={"predicate":"own","arguments":["vera","vega"],"negative":False} for f in context["knowledge"]["bases"])
 projections=context["discourse"]["sourceRoleProjectionState"]["receipts"]
 assert any(r["canonicalAtom"]=={"predicate":"own","arguments":["vera","vega"],"negative":False} and set(roots)<=set(r["sourceRoots"]) and source in r["sourceRoots"] for r in projections)
 assert any(u["goalSource"]==goalroot and u["establishedGoalConditions"]==u["totalGoalConditions"] for u in d["answers"]["goalAgendaUpdates"])
 task_updates=d["answers"]["semanticTaskContinuityUpdates"];assert any(u["taskSource"]==goalroot and not u["artifactModified"] and not u["originalObjectiveModified"] for u in task_updates)
 proof,_=turn("Does Vera monitor Vega?");assert proof["answers"]["status"]=="supported"
 questions,_=turn("Qui possède Vega ? Qui possède Lyra ?","fr");assert questions["answers"]["status"]=="compound-answered"
 assert "vera" in {r["bindings"]["answer"] for r in questions["answers"]["clauses"][0]["answer"]["solutions"]}
 assert "ada" in {r["bindings"]["answer"] for r in questions["answers"]["clauses"][1]["answer"]["solutions"]}
 assert questions["answers"]["crossClauseVariableBindingAssumed"] is False
 d,_=turn("Does Vera monitor Vega?",remove=[roots[0]]);assert d["answers"]["status"]!="supported"
 assert not any(roots[0] in r["sources"] for r in context["knowledge"]["rules"])
 print("PASS: original source clauses compose without flattening scope; validated canonical projection enables actual ordinary rules and retained goal/task reassessment; withdrawal removes dependent proof.")
finally:proc.stdin.close();proc.wait()
