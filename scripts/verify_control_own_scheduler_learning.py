#!/usr/bin/env python3
"""Native active learning against Control's actual shipping scheduler source.
Original source oracle executes isolated encrypted task journals. Native receives
only event/output traces and formulates additional source questions; the held
scenarios, actual source code and invariants never enter the learner.
"""
import argparse,hashlib,json,pathlib,random,subprocess,sys
def sha(x):return hashlib.sha256(x).hexdigest()
EVENTS=["pause","resume","cancel","run","restart","observe"]
FIXED=[
 (["pause","run","restart","run","resume","run","run"],[("paused",0),("paused",0),("paused",0),("paused",0),("queued",0),("completed",1),("completed",1)]),
 (["cancel","restart","resume","run"],[("cancelled",0),("cancelled",0),("cancelled",0),("cancelled",0)]),
 (["run","pause","resume","cancel","restart","run"],[("completed",1)]*6),
 (["pause","resume","pause","cancel","run","restart"],[("paused",0),("queued",0),("paused",0),("cancelled",0),("cancelled",0),("cancelled",0)]),
 (["observe","restart","observe","resume","observe"],[("queued",0)]*5)]
def main():
 p=argparse.ArgumentParser();p.add_argument("--repo",type=pathlib.Path,required=True);p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--java",type=pathlib.Path,required=True);p.add_argument("--classes",type=pathlib.Path,required=True);p.add_argument("--json-jar",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--native-revision",required=True);p.add_argument("--source-revision",required=True);a=p.parse_args()
 a.out.mkdir(parents=True,exist_ok=True)
 sys.path.insert(0,str(a.repo/"scripts"));from verify_control_protocol_transfer import native,native_probes
 oracle=subprocess.Popen([str(a.java),"-XX:-UsePerfData","-cp",str(a.classes)+":"+str(a.json_jar),"com.asterion.control.ControlTaskLifecycleOracle"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
 def observe(events):
  oracle.stdin.write(json.dumps(events,separators=(',',':'))+"\n");oracle.stdin.flush()
  r=json.loads(oracle.stdout.readline())
  if not r["ok"]:raise RuntimeError(r)
  return [{"event":e,"output":o}for e,o in zip(events,r["outputs"])]
 try:
  rng=random.Random(92643);held_words={tuple(e)for e,_ in FIXED}
  random_cases=[]
  while len(random_cases)<128:
   e=tuple(rng.choices(EVENTS,k=rng.randint(9,24)))
   if e not in held_words:random_cases.append(list(e));held_words.add(e)
  held=[{"events":e,"expected":[r["output"]for r in observe(e)],"independentRequirements":x}for e,x in FIXED]
  for case in held:
   actual=[(r["status"],r["handlerInvocations"])for r in case["expected"]]
   if actual!=[tuple(x)for x in case["independentRequirements"]]:raise RuntimeError({"originalSchedulerRequirementMismatch":case,"actual":actual})
  held.extend({"events":e,"expected":[r["output"]for r in observe(e)]}for e in random_cases)
  (a.out/"independent-held-source.json").write_text(json.dumps(held,sort_keys=True))
  sparse=[{"id":f"original-task-event-{i}","partition":"fit","steps":observe([event])}for i,event in enumerate(EVENTS)]
  original=list(sparse);seen={tuple([e])for e in EVENTS}
  prior,resumes=native(a.kernel,{"operation":"cognition.induction.protocol_infer","traces":sparse,"grant":{"steps":32,"memoryBytes":128<<20}})
  assert prior["state"]=="candidate"
  result=prior;rounds=[];counterexamples=0
  while True:
   probes,slices=native_probes(a.kernel,result);new=[];excluded=0
   for probe in probes:
    seq=tuple(probe["events"])
    if seq in held_words:excluded+=1;continue
    if seq in seen:continue
    seen.add(seq);new.append({"id":probe["id"],"partition":"fit","steps":observe(seq)})
   if not new:
    rounds.append({"probes":len(probes),"newOriginalObservations":0,"excludedHeldOverlap":excluded,"slices":slices,"converged":True});break
   previous=result
   result,more=native(a.kernel,{"operation":"cognition.induction.protocol_refine","prior":result,"priorTraces":original,"newTraces":new,"grant":{"steps":32,"memoryBytes":128<<20}})
   original.extend(new);resumes+=more
   assert result["state"]=="candidate" and result["refinement"]["priorSourceReplayed"]
   n=len(result["refinement"]["observedPriorCounterexamples"]);counterexamples+=n
   rounds.append({"probes":len(probes),"newOriginalObservations":len(new),"excludedHeldOverlap":excluded,"slices":slices,"counterexamples":n,"inferredStates":result["candidate"]["inferredStates"],"modelChanged":result["candidate"]["modelDigest"]!=previous["candidate"]["modelDigest"]})
   print(json.dumps(rounds[-1]),flush=True)
   (a.out/"original-fit-traces.json").write_text(json.dumps(original,sort_keys=True))
   (a.out/"candidate-round.json").write_text(json.dumps(result,sort_keys=True))
  (a.out/"candidate.json").write_text(json.dumps(result,sort_keys=True))
  for f in result["candidate"]["generatedFiles"]:
   (a.out/f["path"]).write_text(f["source"])
  py="""import json,pathlib,protocol
cases=json.loads(pathlib.Path('independent-held-source.json').read_text());out=[]
for case in cases:
 s=0;observed=[]
 for e in case['events']:
  r=protocol.step(s,e);s=r['state'];assert r['known'];observed.append(r['output'])
 out.append(observed)
print(json.dumps(out))
"""
  js="""import fs from 'node:fs';import {step} from './protocol.mjs';const cases=JSON.parse(fs.readFileSync('independent-held-source.json','utf8')),out=[];for(const c of cases){let s=0;const observed=[];for(const e of c.events){const r=step(s,e);s=r.state;if(!r.known)throw Error('unknown held event');observed.push(r.output);}out.push(observed);}console.log(JSON.stringify(out));"""
  (a.out/"evaluate.py").write_text(py);(a.out/"evaluate.mjs").write_text(js)
  subprocess.run([sys.executable,"-m","py_compile","protocol.py"],cwd=a.out,check=True)
  subprocess.run(["node","--check","protocol.mjs"],cwd=a.out,check=True)
  expected=[c["expected"]for c in held];py_result=json.loads(subprocess.check_output([sys.executable,"evaluate.py"],cwd=a.out,text=True));js_result=json.loads(subprocess.check_output(["node","evaluate.mjs"],cwd=a.out,text=True))
  def summary(actual):
   return {"traces":len(expected),"correctTraces":sum(x==y for x,y in zip(actual,expected)),"steps":sum(map(len,expected)),"correctSteps":sum(x==y for xs,ys in zip(actual,expected)for x,y in zip(xs,ys)),"allPassed":actual==expected}
  report={"schema":"asterion.control.owned-actual-scheduler-self-learning/1","nativeSourceRevision":a.native_revision,"actualSchedulerSourceRevision":a.source_revision,"actualSchedulerSourceSha256":sha((a.repo/"android/app/src/main/java/com/asterion/control/ControlCognitiveTasks.java").read_bytes()),"actualOriginalSourceBehaviorExecuted":True,"isolatedSyntheticEncryptedTaskStore":True,"nativeGeneratedBehaviorQuestions":rounds,"actualFitTraces":len(original),"originalPrefixStates":result["originalPrefixStates"],"initialInferredStates":prior["candidate"]["inferredStates"],"finalInferredStates":result["candidate"]["inferredStates"],"firstCounterexamples":counterexamples,"nativeResumedSlices":resumes,"sourceObservationsDigest":result["originalTraceDigest"],"modelDigest":result["candidate"]["modelDigest"],"independentRequirementInvariantScenarios":len(FIXED),"originalSchedulerPassedIndependentInvariants":True,"actualPythonReplay":summary(py_result),"actualJavaScriptReplay":summary(js_result),"crossLanguageAgreement":py_result==js_result,"heldSourceSha256":sha((a.out/"independent-held-source.json").read_bytes()),"fitSourceSha256":sha((a.out/"original-fit-traces.json").read_bytes()),"originalSourceCodeSuppliedToNative":False,"ownerRequirementCasesSuppliedToNative":False,"restrictedToQuiescentSingleTaskLifecycle":True,"concurrentRunningCancellationNotQualified":True,"androidDeviceExecuted":False,"externalEffectsAuthorized":False,"generalSelfEvolutionQualified":False}
  (a.out/"assessment.json").write_text(json.dumps(report,indent=2,sort_keys=True)+"\n")
  print(json.dumps(report),flush=True)
 finally:oracle.stdin.close();oracle.wait()
if __name__=="__main__":main()
