#!/usr/bin/env python3
"""Compare primitive source acquisition with reusable learned subplans.

Native construction receives the source-acquired grammar and prospectively
generated behavior from a distinct original objective, never the target
program. Independent held cases are evaluated only after candidate selection.
An experiment ending with an unfinished search preserves its cursor.
"""
import argparse,concurrent.futures,hashlib,json,pathlib,subprocess
def sha(data):return hashlib.sha256(data).hexdigest()
class Native:
    def __init__(self,path):
        self.p=subprocess.Popen([str(path),"--host-continuation"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
    def call(self,q):
        self.p.stdin.write(json.dumps(q,separators=(",",":"))+"\n");self.p.stdin.flush()
        line=self.p.stdout.readline()
        if not line:raise RuntimeError("native kernel exited")
        r=json.loads(line)
        if r.get("ok") is False:raise RuntimeError(str(r.get("error"))[:1000])
        return r["result"] if r.get("ok") is True else r
    def close(self):self.p.stdin.close();self.p.wait(timeout=30)
def fit_rows(source):
    # All source-derived prospective behavior is fitting in this different
    # acquisition experiment; none of it qualifies independent transfer.
    return [{"id":c["id"],"sourceRoot":source["targetSourceRoot"],"partition":"fit","input":{"problem":c["input"]},"output":c["expected"]}for c in source["targetProspectiveBehavior"]]
HELD=[
    (7,[5,2,-3],6),(-5,[-6,-9,-3],-20),(4,[],4),(-8,[9],-8),(3,[5,5,5],13),(-2,[0,-4,12,3],-3),
    (20,[1,7,-4,-1,6],22),(-11,[-1,-1,-1,-1],-14)
]
def assess(native,candidate):
    rows=[{"id":f"independent-station-behavior-{i}","sourceRoot":"independent-station-behavior-check-20261224","partition":"evaluation","input":{"problem":{"local":local,"dependencyValues":deps}},"output":expected}for i,(local,deps,expected)in enumerate(HELD)]
    q={"operation":"cognition.engineering.evaluate","candidate":candidate,"cases":rows,"grant":{"steps":4096,"executionSteps":4096,"memoryBytes":128<<20}}
    while True:
        r=native.call(q)
        if r["state"]!="suspended":return r
        q["checkpoint"]=r["checkpoint"]
def search(kernel,source,kind,out,steps,slices,memory):
    native=Native(kernel);cursor=out/(kind+"-cursor.json");candidate=None;work=0
    try:
        if cursor.exists():
            prior=json.loads(cursor.read_bytes());q={"operation":"cognition.engineering.resume","checkpoint":prior["checkpoint"]};work=prior["workPerformed"]
        else:q={"operation":"cognition.engineering.construct","grammar":source[kind+"Grammar"],"observations":fit_rows(source)}
        q["grant"]={"steps":steps,"executionSteps":steps,"memoryBytes":memory}
        for i in range(slices):
            result=native.call(q);receipt=result["receipt"];work+=receipt["schedulingStepsThisGrant"]
            print(json.dumps({"profile":kind,"state":result["state"],"work":work,"frontier":receipt["frontierSize"],"executed":receipt["executedTotal"],"reason":result.get("reason")}),flush=True)
            cursor.write_text(json.dumps({"checkpoint":result["checkpoint"],"workPerformed":work},separators=(",",":")))
            if result["state"]=="candidate":candidate=result["candidate"];break
            if result["state"]!="suspended" or result.get("reason",{}).get("kind")=="memory":break
            q={"operation":"cognition.engineering.resume","checkpoint":result["checkpoint"],"grant":q["grant"]}
        report={"profile":kind,"state":result["state"],"workPerformed":work,"receipt":receipt,"grammarProductions":len(source[kind+"Grammar"]["productions"]),"actualNativeSearch":True,"unfinishedCursorRetained":result["state"]=="suspended"}
        if candidate:
            learned=set(source["learnedReceipt"]["closedCompositeSubplanIds"])
            report.update({"candidate":candidate,"usedLearnedSubplans":[x for x in candidate["productionDerivation"] if x in learned],"actualIndependentHeldAssessment":assess(native,candidate)})
        (out/(kind+"-report.json")).write_text(json.dumps(report,indent=2))
        return report
    finally:native.close()
def main():
    p=argparse.ArgumentParser();p.add_argument("--kernel",required=True,type=pathlib.Path);p.add_argument("--acquisition",required=True,type=pathlib.Path);p.add_argument("--out",required=True,type=pathlib.Path);p.add_argument("--steps",type=int,default=2000);p.add_argument("--experiment-slices",type=int,default=12);p.add_argument("--memory",type=int,default=128<<20);args=p.parse_args()
    args.out.mkdir(parents=True,exist_ok=True);source=json.loads(args.acquisition.read_bytes())
    with concurrent.futures.ThreadPoolExecutor(max_workers=2)as pool:
        futures=[pool.submit(search,args.kernel,source,kind,args.out,args.steps,args.experiment_slices,args.memory)for kind in ["baseline","learned"]]
        reports=[f.result()for f in futures]
    summary={"schema":"asterion.control.independent-learned-subplan-transfer/1","acquisitionSha256":sha(args.acquisition.read_bytes()),"targetOriginalObjective":source["targetOriginalObjective"],"targetProgramProvidedToSearch":False,"nativeAcquiredClosedSubplans":source["learnedReceipt"]["closedCompositeSubplansAcquired"],"sourceDerivedBehaviorUsedForFit":True,"independentlyAuthoredHeldCasesSelectedAfterFit":True,"experimentSchedulingGrants":{"stepsPerSlice":args.steps,"slicesPerProfile":args.experiment_slices,"memoryPerProfile":args.memory},"reports":reports,"generalIntelligenceQualified":False,"activationAuthorized":False}
    (args.out/"assessment.json").write_text(json.dumps(summary,indent=2))
    print(json.dumps({"profiles":[{"profile":r["profile"],"state":r["state"],"work":r["workPerformed"],"independentPass":r.get("actualIndependentHeldAssessment",{}).get("passed"),"usedLearnedSubplans":len(r.get("usedLearnedSubplans",[]))}for r in reports]}))
if __name__=="__main__":main()
