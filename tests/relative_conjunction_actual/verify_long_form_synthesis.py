"""One original native analysis/revision. The content graph must invent a
relevant inquiry from actual source role constraints, evaluate alternatives,
render a structured multi-paragraph document and revise it after actual new
evidence without treating hypothetical prerequisites as facts."""
import argparse,hashlib,json,subprocess
from pathlib import Path
ap=argparse.ArgumentParser();ap.add_argument("kernel",type=Path);ap.add_argument("source_context",type=Path);ap.add_argument("output",type=Path);args=ap.parse_args();args.output.mkdir(parents=True,exist_ok=True)
context=json.loads(args.source_context.read_text());grant={"memoryBytes":768<<20,"work":50000,"transitions":16,"steps":16384}
proc=subprocess.Popen([str(args.kernel.resolve()),"--host-continuation"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);index=0
def turn(text):
 global index,context
 index+=1;source="utterance:"+hashlib.sha256(f"{index}:{text}".encode()).hexdigest()
 q={"operation":"cognition.interact","text":text,"sourceId":source,"language":"en","objectiveAnalysisAuthorized":True,"grant":grant,**{k:context[k]for k in ("knowledge","discourse","nativeLearning","selfModel")if k in context}}
 for _ in range(160):
  proc.stdin.write(json.dumps(q)+"\n");proc.stdin.flush();r=json.loads(proc.stdout.readline());assert r["ok"],r.get("error");d=r["result"]
  if d["state"]not in ("suspended","in_progress"):break
  q={"operation":"cognition.interact","checkpoint":d["checkpoint"],"grant":grant}
 context=d["context"];(args.output/f"{index}.json").write_text(json.dumps(d,indent=2));print(json.dumps({"text":text,"state":d["state"],"answer":d["answer"],"result":d["answers"].get("status")}),flush=True);return d,source
try:
 assert turn("If a device supports a server, the device monitors the server.")[0]["meaning"]["act"]=="rule"
 assert turn("If a device serves a city, the device monitors the city.")[0]["meaning"]["act"]=="rule"
 g,gs=turn("How can Nova monitor Orion?");assert g["answers"]["status"]=="native-goal-deliberation"
 before={f["id"]for f in context["knowledge"]["bases"]}
 original="Analyze Nova, Orion and Paris."
 d,source=turn(original);assert d["state"]=="answered" and d["answers"]["status"]=="source-grounded-long-form-synthesis",d
 r=d["answers"];assert r["originalObjective"]==original and r["actualEvidenceClosureVerified"] and not r["worldFactsAsserted"] and not r["externalEffectsAuthorized"]
 plan=r["argumentPlan"];assert len(plan["claims"])>1 and plan["logicalAndRhetoricalEdges"]
 assert any(t["origin"]=="retained-owner-goal" for t in plan["targetInquiries"])
 assert any(t["origin"]=="independently-derived-source-rule-inquiry" and t["originalRoleClassWitnesses"] for t in plan["targetInquiries"])
 assert any(h["independentlyVerifiedConditionalRoute"] and h["assumptions"] for h in plan["conditionalExplanations"])
 assert len(r["sections"])>=2 and any(s["kind"]=="conditional-explanations-and-novel-inquiries" for s in r["sections"])
 assert {f["id"]for f in context["knowledge"]["bases"]}==before
 prior=context["discourse"]["sourceLongFormSyntheses"][0];assert prior["originalSource"]==source
 update,_=turn("Nova serves Paris.");assert update["answers"]["longFormSynthesisReassessment"][0]["originalReportSource"]==source
 revised,_=turn("Revise the analysis.");r=revised["answers"];assert r["status"]=="source-grounded-long-form-synthesis" and r["originalObjective"]==original
 assert revised["meaning"]["revisesReportDigest"]==context["discourse"]["sourceLongFormSyntheses"][0]["priorReportDigest"]
 assert any(s["kind"]=="supported-objective-consequences" for s in r["sections"])
 assert all(not h["independentlyVerifiedConditionalRoute"] or h["hypothesesAreFacts"] is False for h in r["argumentPlan"]["conditionalExplanations"])
 print("PASS: native original discourse acquisition, proof-linked synthesis, novel source-derived inquiry, qualified explanations, and selective evidence-driven revision.")
finally:proc.stdin.close();proc.wait()
