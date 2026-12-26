"""One native multi-turn planning discussion with independently authored goals,
a compound revision, intervening topic, actual observed progress and correction."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument("kernel",type=Path);ap.add_argument("source_context",type=Path);ap.add_argument("output",type=Path);args=ap.parse_args();args.output.mkdir(parents=True,exist_ok=True)
context=json.loads(args.source_context.read_text());grant={"memoryBytes":768<<20,"work":50000,"transitions":16,"steps":16384}
proc=subprocess.Popen([str(args.kernel.resolve()),"--host-continuation"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);index=0
def turn(text,remove=None):
 global index,context
 index+=1; q={"operation":"cognition.interact","text":text,"sourceId":"utterance:"+hashlib.sha256(f"{index}:{text}".encode()).hexdigest(),"language":"en","objectiveAnalysisAuthorized":True,"grant":grant,**{k:context[k]for k in ("knowledge","discourse","nativeLearning","selfModel")if k in context}}
 if remove:q["removeSources"]=remove
 for _ in range(120):
  proc.stdin.write(json.dumps(q)+"\n");proc.stdin.flush();r=json.loads(proc.stdout.readline());assert r["ok"],r.get("error");d=r["result"]
  if d["state"]not in ("suspended","in_progress"):break
  q={"operation":"cognition.interact","checkpoint":d["checkpoint"],"grant":grant}
 context=d["context"];(args.output/f"{index}.json").write_text(json.dumps(d,indent=2));print(json.dumps({"text":text,"state":d["state"],"answer":d["answer"],"status":d["answers"].get("status")}),flush=True);return d
def goal(d):
 assert d["state"]=="answered" and d["answers"]["status"]=="native-goal-deliberation",d
 r=d["answers"]["goalDeliberation"];assert not r["externalEffectsAuthorized"] and not r["worldFactsAsserted"]
 assert r["agendaSchema"]=="asterion.control.source-goal-agenda/1"
 return r
try:
 assert turn("If a device supports a server, the device monitors the server.")["meaning"]["act"]=="rule"
 q1="How can Nova monitor Orion?"
 q2="How can Nova serve Paris?"
 a=goal(turn(q1));b=goal(turn(q2));assert a["agendaIdentitySource"]!=b["agendaIdentitySource"]
 c=goal(turn("Also, how can Nova support Orion?"))
 assert c["agendaIdentitySource"]==b["agendaIdentitySource"] and len(c["goalComponents"])==2 and {"serve","support"}=={g["predicate"] for g in c["goals"]}
 assert c["goalComponents"][0]["source"]==b["goalSource"] and c["goalComponents"][1]["source"]!=b["goalSource"]
 assert len(context["discourse"]["sourceGoalAgenda"])==2
 assert turn("Does Paris host Orion?")["answers"]["status"]=="supported"
 observed=turn("Nova serves Paris.")
 updates={v["agendaIdentitySource"]:v for v in observed["answers"]["goalAgendaUpdates"]}
 assert set(updates)=={a["agendaIdentitySource"],b["agendaIdentitySource"]},updates
 assert all(v["proofQueryPerformed"] and not v["actualExecutionPerformed"] and not v["worldFactsAsserted"] for v in updates.values())
 old=goal(turn("Return to the goal: "+q1));assert old["agendaIdentitySource"]==a["agendaIdentitySource"] and old["state"]=="already-supported"
 before={f["id"]for f in context["knowledge"]["bases"]}
 revised=goal(turn("Instead, how can Nova serve Paris?"))
 assert revised["agendaIdentitySource"]==a["agendaIdentitySource"] and len(revised["goalComponents"])==1
 assert revised["goals"]==b["goals"]
 assert len(context["discourse"]["sourceGoalAgenda"])==2 and {f["id"]for f in context["knowledge"]["bases"]}==before
 print("PASS: persisted independent goals, source-exact compound extension, cross-topic actual proof progress, selective correction, no inferred execution or invented facts.")
finally:proc.stdin.close();proc.wait()
