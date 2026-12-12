#!/usr/bin/env python3
"""Compare exact native proof views on the retained known-lexicon failures.

This is a deterministic work/equivalence diagnostic, not a reduced language
qualification denominator. The complete original assessment remains separate.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import time

parser = argparse.ArgumentParser()
parser.add_argument("--kernel", type=Path, required=True)
parser.add_argument("--model", type=Path, required=True)
parser.add_argument("--cases", type=Path, required=True)
parser.add_argument("--output", type=Path, required=True)
args = parser.parse_args()
model = json.loads(args.model.read_text())
source = json.loads(args.cases.read_text())
cases = [row for row in source["cases"] if not row["unknownLexicalIdentities"] and not row["unacquiredForms"]]
process = subprocess.Popen([str(args.kernel.resolve()), "--host-continuation"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)

def invoke(request):
    process.stdin.write(json.dumps(request, ensure_ascii=False) + "\n")
    process.stdin.flush()
    reply = json.loads(process.stdout.readline())
    if not reply.get("ok"):
        raise RuntimeError(reply.get("error"))
    return reply["result"]

def proof_outcomes(reply):
    return sorted(json.dumps({key: row[key] for key in ("meaning", "lexicalFormReplay", "surfaceReplayed", "cost")}, ensure_ascii=False, sort_keys=True)
                  for row in reply["interpretations"])

build = invoke({"operation": "foundation.inspect"})
comparisons = []
for case in cases:
    runs = []
    for full in (True, False):
        request = {"operation": "cognition.language.parse", "model": model, "text": case["text"], "language": case["language"],
                   "rootCategories": model["grammar"]["categories"], "referenceFullProofGrammar": full,
                   "grant": {"work": 500000, "primitiveWork": 50000000, "memoryBytes": 536870912}}
        start = time.perf_counter()
        while True:
            reply = invoke(request)
            if reply["state"] != "suspended" or reply.get("suspension") != "work":
                break
            request["checkpoint"] = reply["checkpoint"]
        runs.append({"view": "full-reference" if full else "exact-tree-dependencies", "result": reply,
                     "retainedInterpretationProofWork": sum(row["nativeAdmission"]["observedWork"] for row in reply["interpretations"]),
                     "diagnosticElapsedSeconds": time.perf_counter() - start})
    equivalent = runs[0]["result"]["state"] == runs[1]["result"]["state"] and proof_outcomes(runs[0]["result"]) == proof_outcomes(runs[1]["result"])
    comparison = {"id": case["id"], "text": case["text"], "runs": runs, "equivalent": equivalent}
    comparisons.append(comparison)
    print(json.dumps({"id": case["id"], "equivalent": equivalent, "nativeProofWork": [run["retainedInterpretationProofWork"] for run in runs]}), flush=True)
process.stdin.close()
process.wait()
report = {"schema": "asterion.control.language-proof-view-comparison/1", "kernelSha256": hashlib.sha256(args.kernel.read_bytes()).hexdigest(),
          "nativeBuild": {key: build[key] for key in ("controlSourceRevision", "sourceDirtyAtBuild", "wp09Revision", "host")},
          "modelRevision": model["revision"], "caseReportSha256": hashlib.sha256(args.cases.read_bytes()).hexdigest(),
          "selectionRule": "all known-lexicon cases from the retained original all-subtree assessment; no selection by corrected outcome",
          "scope": "native deterministic proof work and semantic/form equivalence; not an isolated wall-time benchmark or language qualification",
          "expectedAnswersProvidedToParser": False, "comparisons": comparisons, "allEquivalent": all(row["equivalent"] for row in comparisons),
          "allCasesHaveVerifiedInterpretations": bool(comparisons) and all(run["result"]["completeSearch"] and run["result"]["interpretations"] for row in comparisons for run in row["runs"])}
args.output.parent.mkdir(parents=True, exist_ok=True)
args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
