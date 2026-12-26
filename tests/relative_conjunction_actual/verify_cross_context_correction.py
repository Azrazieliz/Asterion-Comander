"""One independently source-qualified multilingual correction after unrelated
conversation. Existing native role transfer gains selective revision authority."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument("kernel",type=Path);ap.add_argument("source_context",type=Path);ap.add_argument("output",type=Path);args=ap.parse_args();args.output.mkdir(parents=True,exist_ok=True)
context=json.loads(args.source_context.read_text());grant={"memoryBytes":768<<20,"work":50000,"transitions":16,"steps":16384}
proc=subprocess.Popen([str(args.kernel.resolve()),"--host-continuation"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);index=0
def turn(text,lang="en"):
 global index,context
 index+=1;q={"operation":"cognition.interact","text":text,"sourceId":"utterance:"+hashlib.sha256(f"{index}:{text}".encode()).hexdigest(),"language":lang,"objectiveAnalysisAuthorized":True,"grant":grant,**{k:context[k]for k in ("knowledge","discourse","nativeLearning","selfModel")if k in context}}
 for _ in range(120):
  proc.stdin.write(json.dumps(q)+"\n");proc.stdin.flush();r=json.loads(proc.stdout.readline());assert r["ok"],r.get("error");d=r["result"]
  if d["state"]not in ("suspended","in_progress"):break
  q={"operation":"cognition.interact","checkpoint":d["checkpoint"],"grant":grant}
 context=d["context"];(args.output/f"{index}.json").write_text(json.dumps(d,indent=2));print(json.dumps({"text":text,"state":d["state"],"answer":d["answer"],"status":d["answers"].get("status")}),flush=True);return d
def binds(d):return {v for row in d["answers"].get("solutions",[]) for v in row["bindings"].values()}
try:
 pairs=["When I say Mira possède Atlas, I mean Mira owns Atlas.","When I say Omar possède Nova, I mean Omar owns Nova.","When I say Ada possède Lyra, I mean Ada owns Lyra."]
 for phrase,state in zip(pairs,["fitting-owner-equivalence","frozen-awaiting-heldout-equivalence","source-disjoint-validated-role-equivalence"]):
  d=turn(phrase);assert d["answers"]["learningStatus"]==state
 d=turn("Vera owns Vega.");assert d["state"]=="answered"
 old=next(f for f in context["knowledge"]["bases"] if f["atom"]=={"predicate":"own","arguments":["vera","vega"],"negative":False})
 prior=turn("Who owns Vega?");assert "vera" in binds(prior)
 assert turn("Does Paris host Orion?")["answers"]["status"]=="supported"
 correction=turn("Correction : Vera possède Orion.","fr")
 assert correction["state"]=="answered",correction
 repair=correction["meaning"]["crossContextCorrection"];assert repair["targetRevalidated"] and not repair["ownerConfirmedReading"]
 assert repair["target"]["priorFactId"]==old["id"] and repair["target"]["sourceDisjointValidated"]
 assert repair["originalMarkerEvidence"]["originalSourceLexicalSenses"]
 assert correction["revisionReceipt"]["supersededFact"]==old["id"]
 assert not any(f["id"]==old["id"]for f in context["knowledge"]["bases"])
 assert any(f["atom"]=={"predicate":"own","arguments":["vera","orion"],"negative":False} for f in context["knowledge"]["bases"])
 updates=correction["answers"]["conversationPurposeUpdates"]
 assert any(r["originalQuestionText"]=="Who owns Vega?" and "vera" not in {b.get("answer")for b in r["currentAnswerOutcome"]["supportedBindings"]}for r in updates)
 assert "vera" not in binds(turn("Who owns Vega?"))
 print("PASS: original-source French repair marker and validated role mapping selectively replace an earlier English fact across topic shift; previous question is autonomously reevaluated.")
finally:proc.stdin.close();proc.wait()
