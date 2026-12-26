"""One integrated native conversation proving explanation preserves the
original independent query, not a conjunction of its current answer leaves."""
import argparse, hashlib, json, subprocess
from pathlib import Path
ap=argparse.ArgumentParser()
ap.add_argument("kernel",type=Path); ap.add_argument("source_context",type=Path); ap.add_argument("output",type=Path)
args=ap.parse_args(); args.output.mkdir(parents=True,exist_ok=True)
context=json.loads(args.source_context.read_text()); grant={"memoryBytes":768<<20,"work":50000,"transitions":16,"steps":16384}
proc=subprocess.Popen([str(args.kernel.resolve()),"--host-continuation"],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
index=0
def turn(text):
    global context,index
    index+=1
    request={"operation":"cognition.interact","text":text,"sourceId":"utterance:"+hashlib.sha256(f"{index}:{text}".encode()).hexdigest(),"language":"en","objectiveAnalysisAuthorized":True,"grant":grant,**{k:context[k] for k in ("knowledge","discourse","nativeLearning","selfModel") if k in context}}
    for _ in range(120):
        proc.stdin.write(json.dumps(request)+"\n");proc.stdin.flush()
        receipt=json.loads(proc.stdout.readline());assert receipt["ok"],receipt.get("error")
        result=receipt["result"]
        if result["state"] not in ("suspended","in_progress"):break
        request={"operation":"cognition.interact","checkpoint":result["checkpoint"],"grant":grant}
    context=result["context"];(args.output/f"{index}.json").write_text(json.dumps(result,indent=2))
    print(json.dumps({"text":text,"state":result["state"],"answer":result["answer"],"status":result["answers"].get("status")}),flush=True)
    return result
def same_scope(original,explanation):
    assert explanation["state"]=="answered",explanation
    scope=explanation["answers"]["purposeExplanation"]
    assert scope["queryReplayed"] and scope["originalProjection"]==original["meaning"]["act"]
    assert scope["originalAtoms"]==original["meaning"]["atoms"]
    assert scope["originalExclusions"]==original["meaning"].get("excludedBinding")
    assert scope["worldFactsAsserted"] is False
    assert scope["externalEffectsAuthorized"] is False
    assert explanation["answers"]["closureComplete"] is True
    assert explanation["answers"]["absenceIsFalse"] is False
    assert all(r["belief"] and r["sources"] for r in explanation.get("explanationSteps") or [])
try:
    question="Who owns the device that serves Paris?"
    a=turn(question);assert a["answers"]["status"]=="supported"
    original_ids={r["id"] for r in context["knowledge"]["bases"]}
    b=turn("Why?");same_scope(a,b)
    assert a["answers"]["solutions"]==b["answers"]["solutions"]
    assert {r["id"] for r in context["knowledge"]["bases"]}==original_ids
    c=turn("Does Paris host Orion?");assert c["answers"]["status"]=="supported"
    d=turn("Nova serves Paris.")
    updated=turn("Explain your answer to "+question);same_scope(a,updated)
    assert {r["bindings"]["answer"] for r in updated["answers"]["solutions"]}=={"mira","omar"}
    choices=turn("Explain your earlier answer")
    assert choices["state"]=="unresolved" and choices["blocker"]["kind"]=="explanation-purpose-selection",choices
    ids=context["discourse"]["pendingSourcePurposeExplanation"]["ids"]
    records=context["discourse"]["sourceDialoguePurposes"]
    by_id={r["queryIdentity"]:r["originalText"] for r in records}
    selected=next(i+1 for i,id_ in enumerate(ids) if by_id[id_]==question)
    chosen=turn(str(selected));same_scope(a,chosen)
    assert chosen["answers"]["solutions"]==updated["answers"]["solutions"]
    print("PASS: original WH conjunction preserved, exact changed binding scope independently replayed after topic shift, explicit disambiguation, no new facts from explanation.")
finally:
    proc.stdin.close();proc.wait()
