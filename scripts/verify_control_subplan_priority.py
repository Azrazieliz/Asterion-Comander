#!/usr/bin/env python3
"""Resume the exact prior full search with a source-acquired vector priority.
The compact priority cannot discard, replace, or independently qualify the
original frontier. Both profiles receive the same per-slice physical grant.
"""
import argparse,concurrent.futures,hashlib,json,pathlib
from verify_control_subplan_transfer import Native,fit_rows,assess
def run(kernel,source,kind,previous,out,steps,slices,memory):
    native=Native(kernel)
    try:
        prior=json.loads((previous/(kind+"-cursor.json")).read_bytes())
        q={"operation":"cognition.engineering.prioritize_acquired_construction","searchCheckpoint":prior["checkpoint"],"grammar":source[kind+"Grammar"],"observations":fit_rows(source),"grant":{"steps":steps,"executionSteps":8192,"memoryBytes":memory}}
        saved=out/(kind+"-priority-cursor.json")
        if saved.exists():
            old=json.loads(saved.read_bytes());q["checkpoint"]=old["checkpoint"]
        for i in range(slices):
            result=native.call(q)
            print(json.dumps({"profile":kind,"priorityState":result["state"],"attempted":result.get("attempted"),"cost":result.get("cost"),"blocker":result.get("blocker")}),flush=True)
            saved.write_text(json.dumps(result,separators=(",",":")))
            if result["state"]!="suspended" or result.get("blocker",{}).get("kind")=="memory":break
            q["checkpoint"]=result["checkpoint"]
        report={"profile":kind,"originalFullSearchWork":prior["workPerformed"],"actualNativeVectorPriority":True,"priorityState":result["state"],"priorityAttempts":result.get("attempted"),"priorityCost":result.get("cost"),"originalFullSearchPreserved":result["completeSearchPreserved"],"priorSearchCheckpointSha256":hashlib.sha256(json.dumps(prior["checkpoint"],sort_keys=True,separators=(",",":")).encode()).hexdigest(),"activationAuthorized":False}
        if result["state"]=="seed":
            report["nativeSeedDerivation"]=result["derivation"]
            # The original complete search independently replays the
            # proposed priority program on the whole fitting set.
            q={"operation":"cognition.engineering.resume","checkpoint":result["searchCheckpoint"],"grant":{"steps":8192,"executionSteps":8192,"memoryBytes":memory}}
            for i in range(slices):
                ordinary=native.call(q)
                print(json.dumps({"profile":kind,"fullSearchState":ordinary["state"],"receipt":ordinary["receipt"]}),flush=True)
                (out/(kind+"-full-search-cursor.json")).write_text(json.dumps(ordinary["checkpoint"],separators=(",",":")))
                if ordinary["state"]!="suspended" or ordinary.get("reason",{}).get("kind")=="memory":break
                q["checkpoint"]=ordinary["checkpoint"]
            report["actualCompleteSearchState"]=ordinary["state"];report["actualCompleteSearchReceipt"]=ordinary["receipt"]
            if ordinary["state"]=="candidate":
                candidate=ordinary["candidate"];ids=set(source["learnedReceipt"]["closedCompositeSubplanIds"])
                report["candidate"]=candidate;report["usedLearnedSubplans"]=[x for x in candidate["productionDerivation"]if x in ids]
                report["actualIndependentHeldAssessment"]=assess(native,candidate)
        (out/(kind+"-priority-report.json")).write_text(json.dumps(report,indent=2))
        return report
    finally:native.close()
def main():
    p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--acquisition",type=pathlib.Path,required=True);p.add_argument("--prior",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--steps",type=int,default=512);p.add_argument("--slices",type=int,default=64);p.add_argument("--memory",type=int,default=512<<20);a=p.parse_args()
    a.out.mkdir(parents=True,exist_ok=True);source=json.loads(a.acquisition.read_bytes())
    with concurrent.futures.ThreadPoolExecutor(max_workers=2)as pool:
        futures=[pool.submit(run,a.kernel,source,kind,a.prior,a.out,a.steps,a.slices,a.memory)for kind in ["baseline","learned"]];reports=[f.result()for f in futures]
    summary={"schema":"asterion.control.independent-subplan-priority-transfer/1","originalAcquisitionSha256":hashlib.sha256(a.acquisition.read_bytes()).hexdigest(),"fitBehaviorGeneratedByControlFromDistinctObjective":True,"targetProgramProvided":False,"evaluationCasesIndependentlyAuthored":True,"profiles":reports,"generalIntelligenceQualified":False,"activationAuthorized":False}
    (a.out/"assessment.json").write_text(json.dumps(summary,indent=2))
    print(json.dumps({"profiles":[{"profile":r["profile"],"priority":r["priorityState"],"actualCandidate":r.get("actualCompleteSearchState"),"independentPass":r.get("actualIndependentHeldAssessment",{}).get("passed"),"learnedSubplansUsed":len(r.get("usedLearnedSubplans",[]))}for r in reports]}))
if __name__=="__main__":main()
