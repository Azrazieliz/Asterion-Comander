#!/usr/bin/env python3
"""High-level original resource application objectives without a supplied
event graph. Native infers a mechanism and Android project, independent
drivers verify actual loopback effects and compile unsigned APKs."""
import argparse,pathlib,json,subprocess,hashlib,time,sys
GOALS=[
 ("job","Build a download manager application that fetches files from multiple HTTP URLs and saves them to local files. Run transfers concurrently in the background. Preserve a persistent job queue and event history across restart. Let me retry failed jobs and cancel waiting or in-progress jobs."),
 ("resource","Create a document cache application that retrieves document bytes from HTTP addresses and writes local files. Handle multiple resources concurrently in the background. Keep durable resource records and history across restart. Allow retry after error and cancellation before or during a transfer.")
]
def sha(b):return hashlib.sha256(b).hexdigest()
def write(p,v):p.write_text(json.dumps(v,indent=2,sort_keys=True)+"\n")
def native(kernel,q):
 start=time.monotonic();quanta=0
 with subprocess.Popen([str(kernel),"--host-continuation"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)as p:
  while True:
   p.stdin.write(json.dumps(q)+"\n");p.stdin.flush();r=json.loads(p.stdout.readline());quanta+=1
   if not r["ok"]:return {"nativeError":r["error"],"quanta":quanta}
   v=r["result"]
   if v.get("complete") or v.get("state")!="suspended":break
   blocker=v.get("blocker")or {}
   if blocker.get("kind")in ("memory","interrupted","cancelled"):return {"unresolved":blocker,"quanta":quanta}
   if not v.get("checkpoint") or q.get("checkpoint")==v["checkpoint"]:return {"unresolved":"no changed native continuation","quanta":quanta}
   q["checkpoint"]=v["checkpoint"]
  p.stdin.close()
 return {"nativeResult":v,"quanta":quanta,"elapsedSeconds":time.monotonic()-start}
def main():
 p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 mechanisms=[];interfaces=[];actual=[]
 for entity,objective in GOALS:
  result=native(a.kernel,{"operation":"cognition.engineering.mechanism.invent","objective":objective,"sourceRoot":"original-high-level-resource-"+entity,"grant":{"memoryBytes":256<<20,"steps":4096,"work":128}})
  record={"entity":entity,"originalObjective":objective,"nativeMechanism":result}
  v=result.get("nativeResult",{})
  if v.get("state")=="native-lifecycle-source-proposed":
   mechanisms.append(v)
   draft=native(a.kernel,{"operation":"cognition.engineering.interface.plan","mechanism":v,"grant":{"memoryBytes":256<<20}})
   record["nativeInterface"]=draft
   i=draft.get("nativeResult",{})
   if i.get("state")=="native-lifecycle-interface-source-proposed":interfaces.append(i)
  actual.append(record)
 report={"schema":"asterion.control.inferred-high-level-resource-application-assessment/1","originalObjectivesDevelopmentAuthored":True,"eventGraphNotSupplied":True,"sourceOrExpectedEvaluationsNotSupplied":True,"actualNativeCases":actual,"mechanisms":mechanisms,"interfaces":interfaces,"generalEngineeringQualified":False,"androidDeviceExecuted":False}
 write(a.out/"work.json",report)
 print(json.dumps({"actual":[{"entity":r["entity"],"mechanism":r["nativeMechanism"].get("nativeResult",{}).get("state"),"interface":r.get("nativeInterface",{}).get("nativeResult",{}).get("state")}for r in actual],"mechanisms":len(mechanisms),"interfaces":len(interfaces)}))
 if len(mechanisms)!=len(GOALS)or len(interfaces)!=len(GOALS):raise SystemExit(1)
 for m in mechanisms:
  assert m["contract"]["graphDerivation"]=="inferred-typed-effect-lifecycle" and not m["provenance"]["originalGraphDerivedFromExplicitOwnerClauses"] and m["provenance"]["graphDerivedFromOriginalEffectAndExecutionRequirements"]
if __name__=="__main__":main()
