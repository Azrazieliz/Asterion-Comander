#!/usr/bin/env python3
"""Independent tree and cyclic source-constraint optimum reference, compared
with actual native dynamic exact variable elimination. Both use original
finite hypotheses and explicit hard impossibilities, with no world claim."""
import argparse,collections,hashlib,json,random,pathlib,subprocess
def sha(x):return hashlib.sha256(x).hexdigest()
def score_factor(f,domains,assignment):
 i=0
 for v in f["variables"]:i=i*domains[v]+assignment[v]
 return f["logScores"][i]
def make(domains,edges,seed):
 rng=random.Random(seed);feasible=[rng.randrange(d)for d in domains]
 unary=[[rng.randint(-7,9)for _ in range(k)]for k in domains];pair={}
 factors=[{"variables":[i],"logScores":u}for i,u in enumerate(unary)]
 for a,b in edges:
  a,b=sorted((a,b));table=[]
  for x in range(domains[a]):
   for y in range(domains[b]):
    table.append(None if (x,y)!=(feasible[a],feasible[b])and rng.random()<.12 else rng.randint(-8,10))
  pair[a,b]=table;factors.append({"variables":[a,b],"logScores":table})
 def edge_score(a,b,x,y):
  if a>b:a,b,x,y=b,a,y,x
  z=pair[a,b][x*domains[b]+y];return float('-inf')if z is None else z
 return factors,unary,edge_score
def tree_reference(domains,edges,unary,edge_score):
 adj=collections.defaultdict(list)
 for a,b in edges:adj[a].append(b);adj[b].append(a)
 def walk(v,parent):
  out=list(unary[v])
  for child in adj[v]:
   if child==parent:continue
   down=walk(child,v)
   for x in range(domains[v]):out[x]+=max(down[y]+edge_score(v,child,x,y)for y in range(domains[child]))
  return out
 return max(walk(0,None))
def ring_reference(domains,unary,edge_score):
 best=float('-inf')
 for first in range(domains[0]):
  v=[float('-inf')]*domains[0];v[first]=unary[0][first]
  for i in range(1,len(domains)):
   v=[unary[i][y]+max(v[x]+edge_score(i-1,i,x,y)for x in range(domains[i-1]))for y in range(domains[i])]
  best=max(best,max(v[y]+edge_score(len(domains)-1,0,y,first)for y in range(domains[-1])))
 return best
def main():
 p=argparse.ArgumentParser();p.add_argument("--kernel",type=pathlib.Path,required=True);p.add_argument("--out",type=pathlib.Path,required=True);p.add_argument("--revision",required=True);p.add_argument("--work-steps",type=int,default=64);a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True)
 rng=random.Random(92643);tree=[rng.randint(3,8)for _ in range(144)];tree_edges=[(rng.randrange(i),i)for i in range(1,len(tree))]
 ring=[rng.randint(4,7)for _ in range(64)];ring_edges=[(i,i+1)for i in range(len(ring)-1)]+[(len(ring)-1,0)]
 reports=[]
 for name,domains,edges,reference in [("heterogeneous-tree",tree,tree_edges,tree_reference),("cyclic-ring",ring,ring_edges,ring_reference)]:
  factors,unary,edge=make(domains,edges,19385)
  expected=reference(domains,edges,unary,edge)if name=="heterogeneous-tree"else reference(domains,unary,edge)
  req={"operation":"cognition.semantic.exact_factor_map","domainCardinalities":domains,"factors":factors,"grant":{"memoryBytes":64<<20,"steps":a.work_steps}}
  raw=json.dumps(req,separators=(',',':')).encode();(a.out/(name+"-original.json")).write_bytes(raw)
  proc=subprocess.Popen([str(a.kernel),"--host-continuation"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True);slices=0;mid_context=0;authorizationVerified=False
  try:
   while True:
    proc.stdin.write(json.dumps(req,separators=(',',':'))+"\n");proc.stdin.flush()
    rr=json.loads(proc.stdout.readline());r=rr.get("result",rr)
    if r["state"]!="suspended":break
    assert r["blocker"]["kind"]=="work"and r["lifetimeAllowance"]is None
    slices+=1;mid_context+=int((r.get("progress",{}).get("pendingContextRow")or 0)>0)
    req["checkpoint"]=r["checkpoint"]
    if not authorizationVerified:
     denied=json.loads(subprocess.check_output([str(a.kernel)],input=json.dumps(req,separators=(',',':'))+"\n",text=True))
     assert denied.get("ok")is False and "E_PERMISSION"in denied["error"]
     authorizationVerified=True
  finally:proc.stdin.close();proc.wait()
  assert slices>0 and authorizationVerified
  assert r["state"]=="maximum"and r["globalMaximumEstablishedForSuppliedFactors"]and not r["worldTruthEstablished"]
  actual_scores=[score_factor(f,domains,r["assignment"])for f in factors];assert all(x is not None for x in actual_scores)
  assert sum(actual_scores)==r["logScore"]==expected
  reports.append({"case":name,"variables":len(domains),"sourceFactors":len(factors),"originalInputSha256":sha(raw),"independentReferenceOptimum":expected,"actualNativeOptimum":r["logScore"],"allHardConstraintsSatisfied":True,"largestInducedFactorEntries":r["largestFactorEntries"],"nativeEliminationOrder":r["eliminationOrder"],"nativeRetainedContinuationSlices":slices,"actualMidContextContinuations":mid_context,"actualNativeCandidateValuesTested":r["candidateValuesTested"],"unauthenticatedContinuationRefused":authorizationVerified})
 report={"schema":"asterion.control.resumable-exact-factor-inference-assessment/1","sourceRevision":a.revision,"actualOriginalObjectives":reports,"independentReferenceAlgorithms":True,"actualNativeExecution":True,"generalIntelligenceQualified":False,"androidDeviceExecuted":False}
 (a.out/"assessment.json").write_text(json.dumps(report,indent=2,sort_keys=True)+"\n");print(json.dumps(report),flush=True)
if __name__=="__main__":main()
