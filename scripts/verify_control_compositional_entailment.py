#!/usr/bin/env python3
"""Development-authored, fixed technical-language cases, independent of the
implementation. An independent exhaustive Boolean oracle tests fresh shapes."""
import argparse, hashlib, itertools, json, pathlib, random, subprocess
CASES = [
 ("If (the relay is active) then (the gate is open).; The relay is active.", "The gate is open.", "entailed"),
 ("If (the relay is active) then (the gate is open).; The gate is not open.", "The relay is not active.", "entailed"),
 ("If (the relay is active) then (the gate is open).; The gate is open.", "The relay is active.", "underdetermined"),
 ("(the cache is stale) or (the journal is damaged).; The cache is not stale.", "The journal is damaged.", "entailed"),
 ("(the cache is stale) and (the journal is damaged).", "The cache is not stale.", "contradicted"),
 ("Not ((the index is ready) and (the manifest is valid)).; The index is ready.", "The manifest is not valid.", "entailed"),
 ("Exactly 8 replicas are ready.; At least 3 replicas are offline.", "At most 8 replicas are ready.", "entailed"),
 ("At least 17 segments are verified.; At most 17 segments are verified.", "Exactly 17 segments are verified.", "entailed"),
 ("At most 4 packages are retained.", "At least 5 packages are retained.", "contradicted"),
 ("At most 4 packages are retained.", "Exactly 2 packages are retained.", "underdetermined"),
 ("Not (exactly 2 jobs are queued).; At least 2 jobs are queued.; At most 3 jobs are queued.", "Exactly 3 jobs are queued.", "entailed"),
 ("Exactly 0 sessions are active.", "At least 1 sessions are active.", "contradicted"),
 ("Index creation before snapshot export.; Snapshot export before remote validation.", "Index creation before remote validation.", "entailed"),
 ("First render after process startup.; Final export after first render.", "Process startup before final export.", "entailed"),
 ("Index creation before snapshot export.", "Snapshot export before index creation.", "contradicted"),
 ("Index creation before snapshot export.", "Index creation before remote validation.", "underdetermined"),
 ("Not (local commit before remote acknowledgement).; Remote acknowledgement before publication.", "Local commit before publication.", "underdetermined"),
 ("If (at least 3 disks are healthy) then (the array is writable).; Exactly 4 disks are healthy.", "The array is writable.", "entailed"),
 ("If (local commit before publication) then (the receipt is retained).; Local commit before acknowledgement.; Acknowledgement before publication.", "The receipt is retained.", "entailed"),
 ("If (the queue is empty) then (exactly 0 jobs are pending).; The queue is empty.", "At least 1 jobs are pending.", "contradicted"),
 ("The store is available.; The store is not available.", "The queue is empty.", "inconsistent-premises"),
 ("Checkpoint before unlock.; Unlock before checkpoint.", "Unlock before checkpoint.", "inconsistent-premises"),
 ("At least 12 files are present.; At most 3 files are present.", "The store is available.", "inconsistent-premises"),
 ("The store is available.; The queue is empty.", "(the store is available) and (the queue is empty).", "entailed"),
 ("The store is available.; The queue is empty.", "(the store is available) and (the queue is not empty).", "contradicted"),
 ("The store is available.", "The queue is empty.", "underdetermined"),
 ("At least 2 sessions are active.; Not (at least 3 sessions are active).", "Exactly 2 sessions are active.", "entailed"),
 ("The job is ready and the store is online.", "The job is ready.", "unresolved"),
 ("Several tasks completed last week.", "The application is qualified.", "unresolved"),
 ("Every package is signed.", "A package is signed.", "unresolved"),
]
def evaluate(kernel,premises,hypothesis):
 q={"operation":"cognition.semantic.compositional_entailment","premises":premises,"hypothesis":hypothesis,"grant":{"memoryBytes":134217728}}
 r=subprocess.run([str(kernel)],input=json.dumps(q),text=True,capture_output=True,check=True)
 out=json.loads(r.stdout)
 return out.get("result",out)
def boolean_examples():
 rng=random.Random(9261); names=["the pump is ready","the bridge is connected","the container is empty","the lock is engaged","the signal is valid"]
 def form(depth):
  if depth==0 or rng.random()<.30:
   i=rng.randrange(len(names));return names[i],lambda a:a[i]
  op=rng.randrange(4);x,fx=form(depth-1)
  if op==0:return f"not ({x})",lambda a:not fx(a)
  y,fy=form(depth-1)
  if op==1:return f"({x}) and ({y})",lambda a:fx(a) and fy(a)
  if op==2:return f"({x}) or ({y})",lambda a:fx(a) or fy(a)
  return f"if ({x}) then ({y})",lambda a:not fx(a) or fy(a)
 for _ in range(120):
  p=[form(3) for _ in range(rng.randrange(1,5))];h,fh=form(3)
  m=[fh(a) for a in itertools.product((False,True),repeat=len(names)) if all(f(a) for _,f in p)]
  yield [s for s,_ in p],h,"inconsistent-premises" if not m else "entailed" if all(m) else "contradicted" if not any(m) else "underdetermined"
def witness_valid(result,model,expected_hypothesis):
 # Independent direct interpreter of the exposed typed source representation;
 # original-language correctness is evaluated separately by the frozen cases.
 atoms={(x["subject"],x["copula"],x["predicate"]):x["truth"] for x in model["atomicAssignments"]}
 counts={x["property"]:int(x["representativeCount"]) for x in model["countAssignments"]}
 times={x["event"]:x["rank"] for x in model["temporalRanks"]}
 def ev(e):
  k=e["kind"]
  if k=="atom":return atoms[e["subject"],e["copula"],e["predicate"]]
  if k=="count":
   n=counts[e["property"]];m=int(e["number"]);return {"at-least":n>=m,"at-most":n<=m,"exactly":n==m}[e["comparison"]]
  if k=="before":return times[e["earlier"]]<times[e["later"]]
  if k=="not":return not ev(e["operand"])
  if k=="binary":
   l,r=ev(e["left"]),ev(e["right"]);return {"and":l and r,"or":l or r,"implies":not l or r}[e["operator"]]
  raise ValueError(k)
 return all(ev(p) for p in result["parsedPremises"]) and ev(result["parsedHypothesis"])==expected_hypothesis
def main():
 a=argparse.ArgumentParser();a.add_argument("--kernel",type=pathlib.Path,required=True);a.add_argument("--out",type=pathlib.Path,required=True);args=a.parse_args()
 examples=[(p.split("; "),h,e) for p,h,e in CASES]+list(boolean_examples())
 rows=[]
 for p,h,e in examples:
  r=evaluate(args.kernel,p,h);actual=r.get("relation")
  models=r.get("models") or {}; checked=0;valid=True
  for key,truth in (("premisesAndHypothesis",True),("premisesAndNegatedHypothesis",False)):
   if models.get(key) is not None:
    checked+=1;valid=valid and witness_valid(r,models[key],truth)
  rows.append({"premises":p,"hypothesis":h,"expected":e,"observed":actual,"modelEvidence":r.get("models"),"parsed":r.get("parsed"),"witnessesIndependentlyChecked":checked,"witnessesValid":valid,"matches":actual==e and valid})
 print(json.dumps({"fixedCases":len(CASES),"randomBooleanCases":len(examples)-len(CASES),"passed":sum(x["matches"] for x in rows),"total":len(rows)}))
 result={"schema":"asterion.control.compositional-entailment-assessment/1","originalObjectivesDevelopmentAuthored":True,"independentExhaustiveBooleanOracle":True,"oracleSeed":9261,"caseDigest":hashlib.sha256(json.dumps(examples).encode()).hexdigest(),"actualNativeExecution":True,"generalLanguageQualified":False,"physicalDeviceExecuted":False,"cases":rows}
 args.out.write_text(json.dumps(result,indent=2)+"\n")
 if not all(x["matches"] for x in rows):raise SystemExit(1)
if __name__=="__main__":main()
