#!/usr/bin/env python3
"""Compare frozen exact native retrieval rankings across implementations.
No training or model selection, no held labels enter ranking scores."""
import argparse,pathlib,json,time
from verify_control_original_source_role_learning import read,write,invoke,inputs,sha
def main():
 p=argparse.ArgumentParser();p.add_argument("--split",type=pathlib.Path,required=True);p.add_argument("--baseline",type=pathlib.Path,required=True);p.add_argument("--candidate",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);a=p.parse_args()
 root=a.split;freeze=read(root/"selection-frozen.json");fit=read(root/"fit-frozen.json")
 assert sha((root/"fit-frozen.json").read_bytes())==freeze["modelSha256"]
 assert sha((root/"selection-assessment.json").read_bytes())==freeze["selectionSha256"]
 _,q=inputs(root,"held");q["grant"]["memoryBytes"]=512<<20
 # Fixed independently chosen subset for a timed exact ranking regression;
 # never a runtime search or lifetime cap.
 q["observations"]=sorted(q["observations"],key=lambda r:sha(("control-context-latency-v1:"+r["id"]).encode()))[:10]
 profiles=[{"weight":0.0,"contextWeight":0.0,"contextLearnedWeight":0.0},{"weight":1.0,"contextWeight":0.0,"contextLearnedWeight":0.0},freeze["chosenProfile"]]
 q.update(operation="cognition.engineering.repository.role_assess",model=fit["model"],modelDigest=fit["modelDigest"],partition="held",profiles=profiles)
 results={}
 for name,kernel in [("baseline",a.baseline),("candidate",a.candidate)]:
  start=time.monotonic();result=invoke(kernel,q);results[name]={"elapsedSeconds":time.monotonic()-start,"actualNative":result}
 b=results["baseline"]["actualNative"];c=results["candidate"]["actualNative"]
 exact=b["profiles"]==c["profiles"] and b["allSourceDeclarationsScored"]==c["allSourceDeclarationsScored"] and b["candidateCodeBodiesScored"]==c["candidateCodeBodiesScored"]
 report={"schema":"asterion.control.source-context-score-performance-parity/1","actualNativeExactRankParity":exact,"actualOriginalHeldQueries":len(q["observations"]),"originalSourceDeclarations":b["allSourceDeclarationsScored"],"frozenModelDigest":fit["modelDigest"],"actual":results,"speedup":results["baseline"]["elapsedSeconds"]/results["candidate"]["elapsedSeconds"],"modelParametersUpdated":False,"generalLanguageQualified":False}
 write(a.out,report);print(json.dumps({"exact":exact,"rows":len(q["observations"]),"declarations":b["allSourceDeclarationsScored"],"speedup":report["speedup"],"baselineSeconds":results["baseline"]["elapsedSeconds"],"candidateSeconds":results["candidate"]["elapsedSeconds"]}))
 if not exact:raise SystemExit(1)
if __name__=="__main__":main()
