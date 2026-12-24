#!/usr/bin/env python3
"""Independent original scale objectives; expected outcomes derive from
chain structure, not the native parser/solver."""
import argparse,json,pathlib,subprocess,time,hashlib
p=argparse.ArgumentParser();p.add_argument('--kernel',type=pathlib.Path,required=True);p.add_argument('--out',type=pathlib.Path,required=True);a=p.parse_args()
def verify(p,h,relation,name):
 q={"operation":"cognition.semantic.compositional_entailment","premises":p,"hypothesis":h,"grant":{"memoryBytes":256<<20}}
 started=time.monotonic();r=json.loads(subprocess.run([str(a.kernel)],input=json.dumps(q),text=True,check=True,capture_output=True).stdout)
 if not r['ok']:return {"name":name,"error":r.get("error"),"expected":relation,"matches":False}
 d=r['result'];return {"name":name,"premises":len(p),"expected":relation,"observed":d["relation"],"matches":relation==d["relation"],"formalVariables":d.get("formalVariables"),"formalFactors":d.get("formalFactors"),"modelEvidence":d["models"],"elapsedSeconds":time.monotonic()-started,"originalObjectiveSha256":hashlib.sha256(json.dumps(q).encode()).hexdigest()}
rows=[]
n=256
chain=[f"If (stage {i} is ready) then (stage {i+1} is ready)." for i in range(n)]
rows.append(verify(chain+["Stage 0 is ready."],f"Stage {n} is ready.","entailed","256 independent implication links"))
rows.append(verify(chain+[f"Stage {n} is ready."],"Stage 0 is ready.","underdetermined","No reversal of 256 implications"))
n=64
chain=[f"event {i} before event {i+1}." for i in range(n-1)]
rows.append(verify(chain,f"Event 0 before event {n-1}.","entailed","64 ordered events"))
rows.append(verify(chain+[f"Event {n-1} before event 0."],"The pipeline is complete.","inconsistent-premises","64-node temporal cycle"))
n=96
chain=[f"If (at least {i+1} shards are available) then (stage {i} is ready)." for i in range(n)]
chain += [f"If (stage {i} is ready) then (stage {i+1} is ready)." for i in range(n-1)]
rows.append(verify(chain+["Exactly 1 shards are available."],f"Stage {n-1} is ready.","entailed","96 count conditions connected to a logical chain"))
r={"schema":"asterion.control.controlled-composition-scale-assessment/1","originalObjectivesDevelopmentAuthored":True,"actualNativeExecution":True,"generalLanguageQualified":False,"cases":rows}
a.out.write_text(json.dumps(r,indent=2)+"\n")
print(json.dumps([{k:v for k,v in x.items()if k!="modelEvidence"}for x in rows]))
if not all(x["matches"]for x in rows):raise SystemExit(1)
