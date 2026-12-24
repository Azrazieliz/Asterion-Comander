#!/usr/bin/env python3
"""Independent original event protocol cases; native receives only traces.
The two original requirement oracles run only in the evaluator, never Control.
The generated files are then executed as standalone Python and JavaScript.
"""
import argparse,collections,concurrent.futures,hashlib,json,pathlib,random,subprocess,sys
def sha(x):return hashlib.sha256(x).hexdigest()
# Separate original requirement implementations. Events are external strings;
# state names below are not present in any native inference request.
def sync(state,event):
 if event=="inspect":return state,{"synced":state=="clean","requiresAttention":state=="conflict"}
 if event=="edit":
  return (("conflict",{"action":"record-conflict"})if state in ("remote","conflict") else ("local",{"action":"mark-local-dirty"}))
 if event=="remote-change":
  return (("conflict",{"action":"record-conflict"})if state in ("local","conflict") else ("remote",{"action":"mark-remote-dirty"}))
 if event=="reconcile":
  if state=="local":return "clean",{"action":"upload"}
  if state=="remote":return "clean",{"action":"download"}
  if state=="conflict":return "conflict",{"action":"request-resolution"}
  return "clean",{"action":"noop"}
 if event=="prefer-local" and state=="conflict":return "local",{"action":"choose-local"}
 if event=="prefer-remote" and state=="conflict":return "remote",{"action":"choose-remote"}
 return state,{"action":"reject"}
def job(state,event):
 if event=="inspect":return state,{"busy":state in ("running","paused"),"queued":state=="queued","finished":state in ("done","failed")}
 edges={
  ("waiting","enqueue"):("queued","persist-job"),("queued","start"):("running","launch"),
  ("running","pause"):("paused","checkpoint"),("paused","resume"):("running","restore"),
  ("running","finish"):("done","publish-result"),("running","fail"):("failed","record-error"),
  ("failed","retry"):("queued","requeue"),("done","enqueue"):("queued","persist-job"),
  ("failed","enqueue"):("queued","persist-job"),
  ("queued","cancel"):("waiting","remove-job"),("running","cancel"):("waiting","interrupt"),
  ("paused","cancel"):("waiting","discard-checkpoint")
 }
 next_state,action=edges.get((state,event),(state,"reject"))
 return next_state,{"action":action}
# Independently authored scenarios, fixed before native inference.
DOMAINS=[
 {"name":"document-sync","objective":"Track local and remote changes, reconcile clean/dirty copies, resolve conflicts explicitly and preserve state when invalid operations are attempted.",
  "initial":"clean","events":["edit","remote-change","reconcile","prefer-local","prefer-remote","inspect"],"oracle":sync,
  "held":[["edit","remote-change","reconcile","prefer-remote","reconcile","inspect"],["remote-change","edit","prefer-local","reconcile","reconcile","inspect"],["prefer-local","edit","prefer-remote","reconcile","inspect"],["remote-change","reconcile","remote-change","edit","prefer-remote","edit","inspect"]]},
 {"name":"background-job","objective":"Persist a background job lifecycle with queueing, launch, pause/resume, retries, successful publication, cancellation and invalid-transition rejection.",
  "initial":"waiting","events":["enqueue","start","pause","resume","finish","fail","retry","cancel","inspect"],"oracle":job,
  "held":[["enqueue","start","pause","resume","fail","retry","start","finish","inspect"],["enqueue","cancel","start","enqueue","start","cancel","inspect"],["enqueue","start","pause","cancel","resume","inspect"],["enqueue","start","finish","enqueue","start","fail","enqueue","start","finish","inspect"]]}
]
def observe(d,events):
 state=d["initial"];rows=[]
 for event in events:
  state,output=d["oracle"](state,event)
  rows.append({"event":event,"output":output})
 return rows
def native(kernel,q):
 p=subprocess.Popen([str(kernel),"--host-continuation"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
 try:
  resumes=0
  while True:
   p.stdin.write(json.dumps(q,separators=(',',':'))+"\n");p.stdin.flush()
   line=p.stdout.readline()
   if not line:raise RuntimeError("native exited")
   rr=json.loads(line)
   if rr.get("ok")is False:raise RuntimeError(rr)
   r=rr.get("result",rr)
   if r["state"]!="suspended":return r,resumes
   if r["blocker"]["kind"]!="work":raise RuntimeError(r)
   q["checkpoint"]=r["checkpoint"];resumes+=1
 finally:p.stdin.close();p.wait()
def native_probes(kernel,candidate):
 p=subprocess.Popen([str(kernel),"--host-continuation"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
 q={"operation":"cognition.induction.protocol_probe","model":candidate["candidate"]["model"],"modelDigest":candidate["candidate"]["modelDigest"],"eventSequenceDepth":2,"grant":{"steps":64,"memoryBytes":128<<20}}
 probes=[];slices=0
 try:
  while True:
   p.stdin.write(json.dumps(q,separators=(',',':'))+"\n");p.stdin.flush()
   rr=json.loads(p.stdout.readline())
   if rr.get("ok")is False:raise RuntimeError(rr)
   r=rr.get("result",rr);assert r["candidateOutputsSupplied"]is False and r["originalObservationRequired"]
   probes.extend(r["probes"]);slices+=1
   if r["state"]=="generated":return probes,slices
   if r["blocker"]["kind"]!="work":raise RuntimeError(r)
   q["checkpoint"]=r["checkpoint"]
 finally:p.stdin.close();p.wait()
def run(d,a):
 out=a.out/d["name"];out.mkdir(parents=True,exist_ok=True)
 rng=random.Random(92643);held=d["held"]+[rng.choices(d["events"],k=4000)]
 # Freeze external cases, not passed to native.
 cases=[{"events":events,"expected":[r["output"]for r in observe(d,events)]}for events in held]
 (out/"independent-held.json").write_text(json.dumps(cases,sort_keys=True))
 sparse=[{"id":f"{d['name']}-initial-{i}","partition":"fit","steps":observe(d,[event])}for i,event in enumerate(d["events"])]
 (out/"original-sparse-traces.json").write_text(json.dumps(sparse,sort_keys=True))
 prior,initial_resumes=native(a.kernel,{"operation":"cognition.induction.protocol_infer","traces":sparse,"grant":{"steps":32,"memoryBytes":128<<20}})
 assert prior["state"]=="candidate"
 (out/"prior-candidate.json").write_text(json.dumps(prior,sort_keys=True))
 # Native owns case formulation from its inferred state graph; the external
 # oracle merely supplies observed outputs. No oracle state identifiers or
 # held scenarios enter the inference request.
 all_fit=list(sparse);seen={tuple([e])for e in d["events"]};held_words={tuple(x)for x in held}
 r=prior;rounds=[];resumes=0;counterexamples=0
 while True:
  probes,probe_slices=native_probes(a.kernel,r)
  new=[];excluded=0
  for probe in probes:
   seq=tuple(probe["events"])
   if seq in held_words:excluded+=1;continue
   if seq in seen:continue
   seen.add(seq)
   new.append({"id":probe["id"],"partition":"fit","steps":observe(d,seq)})
  if not new:
   rounds.append({"nativeGeneratedProbes":len(probes),"newOriginalObservations":0,"heldOverlapExcluded":excluded,"nativeProbeSlices":probe_slices,"converged":True});break
  prior_round=r
  r,more_resumes=native(a.kernel,{"operation":"cognition.induction.protocol_refine","prior":r,"priorTraces":all_fit,"newTraces":new,"grant":{"steps":32,"memoryBytes":128<<20}})
  assert r["state"]=="candidate"and r["refinement"]["priorSourceReplayed"]
  resumes+=more_resumes;all_fit.extend(new)
  observed=len(r["refinement"]["observedPriorCounterexamples"]);counterexamples+=observed
  rounds.append({"nativeGeneratedProbes":len(probes),"newOriginalObservations":len(new),"heldOverlapExcluded":excluded,"nativeProbeSlices":probe_slices,"priorModelDigest":prior_round["candidate"]["modelDigest"],"newModelDigest":r["candidate"]["modelDigest"],"observedCounterexamples":observed,"newInferredStates":r["candidate"]["inferredStates"]})
  print(json.dumps({"domain":d["name"],"round":len(rounds),**rounds[-1]}),flush=True)
 assert counterexamples>0 and r["candidate"]["modelDigest"]!=prior["candidate"]["modelDigest"]
 fit=all_fit
 (out/"original-fit-traces.json").write_text(json.dumps(fit,sort_keys=True))
 (out/"native-probe-rounds.json").write_text(json.dumps(rounds,indent=2,sort_keys=True)+"\n")
 assert r["state"]=="candidate" and r["heldCasesUsed"]is False and r["explicitDomainStateNamesProvided"]is False
 (out/"candidate.json").write_text(json.dumps(r,sort_keys=True))
 for f in r["candidate"]["generatedFiles"]:
  assert f["path"] in ("protocol.py","protocol.mjs");(out/f["path"]).write_text(f["source"])
 # Replay the independently authored fixed scenarios through the actual
 # native inferred-model operation in addition to the emitted runtimes.
 native_process=subprocess.Popen([str(a.kernel),"--host-continuation"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
 native_correct=0;native_total=0
 try:
  for case in cases[:len(d["held"])]:
   state=0
   for event,expected in zip(case["events"],case["expected"]):
    req={"operation":"cognition.induction.protocol_apply","model":r["candidate"]["model"],"modelDigest":r["candidate"]["modelDigest"],"protocolState":state,"event":event}
    native_process.stdin.write(json.dumps(req,separators=(',',':'))+"\n");native_process.stdin.flush()
    reply=json.loads(native_process.stdout.readline());answer=reply.get("result",reply)
    assert answer["known"] and not answer["externalEffectsAuthorized"]
    native_total+=1;native_correct+=int(answer["output"]==expected);state=answer["protocolState"]
   req["protocolState"]=state;req["event"]={"never-observed":True}
   native_process.stdin.write(json.dumps(req,separators=(',',':'))+"\n");native_process.stdin.flush()
   reply=json.loads(native_process.stdout.readline());answer=reply.get("result",reply)
   assert not answer["known"] and answer["protocolState"]==state and not answer["externalEffectsAuthorized"]
 finally:native_process.stdin.close();native_process.wait()
 # Run both actual generated cross-language sources under separate processes.
 py="""import json,pathlib,protocol
cases=json.loads(pathlib.Path('independent-held.json').read_text())
results=[]
for case in cases:
 s=0;observed=[]
 for e in case['events']:
  r=protocol.step(s,e);s=r['state'];assert r['known'];observed.append(r['output'])
 results.append(observed)
 r=protocol.step(s,{'unobserved':True});assert r=={'state':s,'known':False}
print(json.dumps(results))
"""
 js="""import fs from 'node:fs';import {step} from './protocol.mjs';
const cases=JSON.parse(fs.readFileSync('independent-held.json','utf8')),results=[];
for(const c of cases){let s=0;const obs=[];for(const e of c.events){const r=step(s,e);s=r.state;if(!r.known)throw Error('held transition unknown');obs.push(r.output);}
results.push(obs);const r=step(s,{unobserved:true});if(r.known||r.state!==s)throw Error('unknown changed state');}console.log(JSON.stringify(results));
"""
 (out/"check.py").write_text(py);(out/"check.mjs").write_text(js)
 subprocess.run([sys.executable,"-m","py_compile","protocol.py"],cwd=out,check=True)
 subprocess.run(["node","--check","protocol.mjs"],cwd=out,check=True)
 outputs=[]
 for cmd in ([sys.executable,"check.py"],["node","check.mjs"]):
  actual=json.loads(subprocess.check_output(cmd,cwd=out,text=True));outputs.append(actual)
 expected=[c["expected"]for c in cases]
 def metrics(actual):
  return {"correctSteps":sum(x==y for xs,ys in zip(actual,expected)for x,y in zip(xs,ys)),"totalSteps":sum(map(len,expected)),"perfectTraces":sum(x==y for x,y in zip(actual,expected)),"totalTraces":len(expected),"allPassed":actual==expected}
 report={"domain":d["name"],"originalObjective":d["objective"],"sourceTraceSha256":sha((out/"original-fit-traces.json").read_bytes()),"independentHeldSha256":sha((out/"independent-held.json").read_bytes()),"fitTraces":len(fit),"nativeGeneratedProbeRounds":rounds,"nativeGeneratedProbeEvidenceSha256":sha((out/"native-probe-rounds.json").read_bytes()),"initialSparseTraceSha256":sha((out/"original-sparse-traces.json").read_bytes()),"initialInferredStates":prior["candidate"]["inferredStates"],"initialModelDigest":prior["candidate"]["modelDigest"],"actualRefinementCounterexampleCount":counterexamples,"originalPriorTracesReplayed":r["refinement"]["priorSourceReplayed"],"fitSteps":r["observedSteps"],"originalPrefixStates":r["originalPrefixStates"],"inferredStates":r["candidate"]["inferredStates"],"mergeAttempts":r["mergeAttempts"],"rejectedConflicts":r["rejectedConflicts"],"acceptedMerges":r["acceptedMerges"],"resumedSlices":initial_resumes+resumes,"modelDigest":r["candidate"]["modelDigest"],"actualNativeFixedScenarios":{"correctSteps":native_correct,"totalSteps":native_total,"allPassed":native_correct==native_total},"actualPython":metrics(outputs[0]),"actualJavaScript":metrics(outputs[1]),"crossLanguageAgreement":outputs[0]==outputs[1],"unknownEventPreservedState":True,"generatedSourceSha256":{f["path"]:sha(f["source"].encode())for f in r["candidate"]["generatedFiles"]},"originalStateIdentifiersNotSupplied":True,"independentlyAuthoredScenarioCount":len(d["held"]),"deterministicallySampledLongTraceCount":1}
 (out/"report.json").write_text(json.dumps(report,indent=2,sort_keys=True)+"\n")
 print(json.dumps(report),flush=True);return report
def main():
 p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--revision",required=True);a=p.parse_args()
 a.out.mkdir(parents=True,exist_ok=True)
 with concurrent.futures.ThreadPoolExecutor(max_workers=2)as pool:reports=list(pool.map(lambda d:run(d,a),DOMAINS))
 summary={"schema":"asterion.control.independent-observed-protocol-transfer/1","sourceRevision":a.revision,"manualImplementation":"generic prefix tree and deterministic congruence merging; generic standalone Python and JavaScript transition interpreter","nativeInvention":"new deterministic state partitions and transition tables, plus behavioral questions derived from inferred states; original source oracle only answers generated questions, no explicit source states or target transition table","actualHostExecution":True,"networkOrBackgroundEffectExecution":False,"androidDeviceQualified":False,"generalEngineeringQualified":False,"heldCasesUsedDuringInference":False,"reports":reports}
 (a.out/"assessment.json").write_text(json.dumps(summary,indent=2,sort_keys=True)+"\n")
if __name__=="__main__":main()
