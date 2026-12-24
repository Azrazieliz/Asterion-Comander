#!/usr/bin/env python3
"""Actual native global relation hypotheses on reserved original source
photo graphs. Original source boxes and candidate positive relation topology
are supplied; original category and relation labels stay in the evaluator.
"""
import argparse,collections,concurrent.futures,hashlib,json,pathlib,subprocess
import numpy as np
def sha(x):return hashlib.sha256(x).hexdigest()
def call(proc,q):
 proc.stdin.write(json.dumps(q,separators=(',',':'))+"\n");proc.stdin.flush()
 r=json.loads(proc.stdout.readline())
 if r.get("ok")is False:raise RuntimeError(r)
 return r.get("result",r)
def main():
 p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--source",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--revision",required=True);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 source=json.loads((a.source/"graphs.json").read_text());index=json.loads((a.source/"crop-index.json").read_text());lookup={(x["imageId"],tuple(x["box"])):i for i,x in enumerate(index)}
 rgb=np.memmap(a.source/"crops.bin",dtype=np.uint8,mode="r",shape=(len(index),96*96*3))
 graphs=[g for g in source["graphs"]if all((g["imageId"],tuple(r["box"]))in lookup for r in g["regions"])]
 groups=[graphs[i::6]for i in range(6)]
 def lane(group):
  proc=subprocess.Popen([str(a.kernel)],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);records=[]
  try:
   for g in group:
    q={"operation":"cognition.vision.joint_region_graph","regionProfile":"expanded-relation-pooled","regions":[{"regionId":n["regionId"],"box":n["box"],"rgb96":rgb[lookup[(g["imageId"],tuple(n["box"]))]].tolist()}for n in g["regions"]],"candidatePairs":[{"subject":e["subject"],"object":e["object"]}for e in g["candidatePairs"]],"grant":{"memoryBytes":256<<20}}
    result=call(proc,q)
    if result["state"]!="ranked":
     records.append({"imageId":g["imageId"],"sourceNodes":len(g["regions"]),"sourceEdges":len(g["candidatePairs"]),"state":result["state"],"blocker":result.get("blocker")});continue
    assert result["exactGlobalDiscreteAssignment"]and not result["relationshipExistsEstablished"]and not result["verifiedSceneTruthEstablished"]and result["conditionalRelationTriplesScored"]==len(g["candidatePairs"])*41600
    assert result["globalRelativeLogScore"]+1e-8>=result["independentConsistentBaselineLogScore"]
    truth_labels={n["regionId"]:n["trueSourceClass"]for n in g["regions"]};actual={n["regionId"]:n["sourceClassId"]for n in result["regions"]}
    truth_edges={(e["subject"],e["object"]):e["trueRelations"]for e in g["candidatePairs"]}
    def correct(edge):
     a,b=edge["subjectRegion"],edge["objectRegion"]
     return edge["subjectSourceClass"]==truth_labels[a]and edge["objectSourceClass"]==truth_labels[b]and edge["relation"]in truth_edges[a,b]
    for e in result["candidateRelationEdges"]:
     h=e["globallyConsistentHypothesis"];assert h["subjectSourceClass"]==actual[h["subjectRegion"]]and h["objectSourceClass"]==actual[h["objectRegion"]]
    record={"imageId":g["imageId"],"sourceNodes":len(g["regions"]),"sourceEdges":len(g["candidatePairs"]),"state":"ranked","undirectedCycle":g["undirectedCycle"],"globalCorrectNodes":sum(n["sourceClassId"]==truth_labels[n["regionId"]]for n in result["regions"]),"independentCorrectNodes":sum(n["independentTopSourceClass"]==truth_labels[n["regionId"]]for n in result["regions"]),"globalCorrectTriples":sum(correct(e["globallyConsistentHypothesis"])for e in result["candidateRelationEdges"]),"independentJointPairCorrectTriples":sum(correct(e["independentPairJointBaseline"])for e in result["candidateRelationEdges"]),"separateTopClassCorrectTriples":sum(correct(e["separateTopClassThenRelationBaseline"])for e in result["candidateRelationEdges"]),"independentPairConflictRegions":len(result["independentPairLabelConflictRegions"]),"globalRelativeLogScore":result["globalRelativeLogScore"],"independentConsistentBaselineLogScore":result["independentConsistentBaselineLogScore"],"largestInducedFactorEntries":result["largestInducedFactorEntries"],"conditionalRelationTriplesScored":result["conditionalRelationTriplesScored"],"exactSourceGraph":g,"globalNodes":result["regions"],"globalEdges":result["candidateRelationEdges"]}
    records.append(record)
    if len(records)%20==0:print("native graph lane",len(records),flush=True)
  finally:proc.stdin.close();proc.wait()
  return records
 with concurrent.futures.ThreadPoolExecutor(max_workers=6)as pool:records=[r for group in pool.map(lane,groups)for r in group]
 actual=[r for r in records if r["state"]=="ranked"]
 def metrics(xs):
  keys=["sourceNodes","sourceEdges","globalCorrectNodes","independentCorrectNodes","globalCorrectTriples","independentJointPairCorrectTriples","separateTopClassCorrectTriples","independentPairConflictRegions","conditionalRelationTriplesScored"]
  return {"graphs":len(xs),**{k:sum(r[k]for r in xs)for k in keys},"graphsWithIndependentPairConflicts":sum(r["independentPairConflictRegions"]>0 for r in xs),"maxNodes":max((r["sourceNodes"]for r in xs),default=0),"maxInducedFactorEntries":max((r["largestInducedFactorEntries"]for r in xs),default=0)}
 report={"schema":"asterion.control.reserved-original-visual-graph-assessment/1","sourceRevision":a.revision,"sourceGraphManifestSha256":sha((a.source/"graphs.json").read_bytes()),"originalSourceAttributionSha256":sha((a.source/"original-image-attribution.json").read_bytes()),"excludedPriorOriginalTestImages":source["previousOriginalTestImagesExcluded"],"plannedOriginalGraphs":len(source["graphs"]),"actualOriginalPhotos":len({r["imageId"]for r in actual}),"metrics":metrics(actual),"actualCycleMetrics":metrics([r for r in actual if r["undirectedCycle"]]),"blockedOriginalGraphs":[r for r in records if r["state"]!="ranked"],"globalAssignmentConsistentForAllActualRegions":True,"globalSuppliedModelScoreNeverBelowIndependentConsistentAssignment":True,"originalBoxesAndCandidateRelationshipTopologySupplied":True,"objectDetectionEstablished":False,"relationshipExistsEstablished":False,"generalVisualQualified":False,"androidDeviceExecuted":False,"externalModel":False}
 (a.out/"actual-rows.json").write_text(json.dumps(records,sort_keys=True));report["actualRowsSha256"]=sha((a.out/"actual-rows.json").read_bytes())
 (a.out/"assessment.json").write_text(json.dumps(report,indent=2,sort_keys=True)+"\n")
 print(json.dumps({k:v for k,v in report.items()if k!="blockedOriginalGraphs"}),flush=True)
if __name__=="__main__":main()
