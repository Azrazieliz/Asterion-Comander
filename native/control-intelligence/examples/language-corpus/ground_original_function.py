#!/usr/bin/env python3
"""Original-source operational grounding, with a shared-source oracle boundary.

The original function is externally authored. Fresh inputs and an independent
runtime establish conformance, not algorithm invention or new world knowledge.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(ROOT / "native/control-intelligence"))
from verify_engineering_source import definitions
from verify_engineering_roundtrip import isolated, invoke as reference_invoke

BASE = "0fdb60ae13975f1c1f4b2d9d5e711a82123082fe"
SOURCE_PATH = "asterion/owned/resolver_native.py"
EXPECTED_SOURCE = "57f5c34b2ef5fc74738335620a27bbb5d89117d6c0375852e1ea6dcf999dfe76"
ENTRY = "get"
# Fixed before source execution or native fitting. These are formal arguments
# to the original constructor, not hand-authored expected output programs.
FIT = [
    {"value": {"op": "input", "path": "/language-fit-a"}, "path": "/name"},
    {"value": {"op": "input", "path": "/language-fit-b"}, "path": "/items/0", "default": 0},
    {"value": {"op": "const", "value": {"language-fit-c": []}}, "path": "/missing", "default": None},
]
ASSESSMENT = [
    {"value": {"op": "input", "path": "/language-held-a"}, "path": ""},
    {"value": {"op": "input", "path": "/language-held-b"}, "path": "/a~1b/~0tag", "default": ["fallback", 3]},
    {"value": {"op": "const", "value": ["language-held-c", 5]}, "path": "/1", "default": {"nested": True}},
    {"value": {"op": "input", "path": "/language-held-d"}, "path": "/flag", "default": False},
]
NOVEL = {"value": {"op": "input", "path": "/language-novel"}, "path": "/levels/3/value", "default": {"missing": ["owner", 99]}}

parser = argparse.ArgumentParser()
parser.add_argument("--kernel", type=Path, required=True)
parser.add_argument("--output", type=Path, required=True)
parser.add_argument("--continuations", type=Path, required=True)
args = parser.parse_args()
args.continuations.mkdir(parents=True, exist_ok=True)

def canonical(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()

def digest(value):
    return hashlib.sha256(value if isinstance(value, bytes) else canonical(value)).hexdigest()

source_bytes = subprocess.check_output(["git", "show", f"{BASE}:{SOURCE_PATH}"], cwd=ROOT)
assert digest(source_bytes) == EXPECTED_SOURCE
source = source_bytes.decode()
oracle = isolated(source)[ENTRY]
process = None
starts = 0

def reopen():
    global process, starts
    if process is not None:
        process.stdin.close()
        process.wait()
    process = subprocess.Popen([str(args.kernel.resolve()), "--host-continuation"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    starts += 1

def invoke(request):
    process.stdin.write(json.dumps(request, ensure_ascii=False) + "\n")
    process.stdin.flush()
    reply = json.loads(process.stdout.readline())
    if not reply.get("ok"):
        raise RuntimeError(reply.get("error"))
    return reply["result"]

def retain(name, request):
    path = args.continuations / (name + ".json")
    temporary = path.with_suffix(".pending")
    temporary.write_text(json.dumps(request, ensure_ascii=False))
    temporary.replace(path)

reopen()
build = invoke({"operation": "foundation.inspect"})
imported = invoke({"operation": "cognition.engineering.python.import", "source": source, "sourcePath": SOURCE_PATH,
                   "definitions": definitions(source), "entry": ENTRY})
model = invoke({"operation": "cognition.language.bootstrap"})["model"]
context = "Control uses get."
request = {"operation": "cognition.language.investigate", "model": model, "text": context, "language": "en",
           "sourceWork": "developer-context-for-original-function-identity", "sourceRoots": [digest(context)],
           "grant": {"work": 113, "memoryBytes": 134217728}}
while True:
    inquiry = invoke(request)
    if inquiry["state"] != "suspended":
        break
    if inquiry.get("blocker") != "work":
        raise RuntimeError(inquiry.get("blocker"))
    request["checkpoint"] = inquiry["checkpoint"]
    retain("original-context", request)
    reopen()
lexical = [row["lexicalEvidence"] for row in inquiry["learningObjectives"] if row["surface"] == ENTRY]
assert lexical, inquiry

def observe(formals, partition, index):
    native_input = invoke({"operation": "cognition.engineering.python.arguments", "binding": imported["binding"], "formals": formals})["input"]
    output = reference_invoke(oracle, formals)
    measurement = {"originalSourceSha256": EXPECTED_SOURCE, "entry": ENTRY, "formals": formals, "output": output,
                   "partition": partition, "runtime": "isolated-CPython"}
    return {"id": f"{partition}-{index}", "sourceRoot": digest(measurement), "input": native_input, "output": output, "partition": partition}, measurement

fitting = [observe(row, "fit", index) for index, row in enumerate(FIT)]
assessment = [observe(row, "evaluation", index) for index, row in enumerate(ASSESSMENT)]
candidate = {"program": imported["program"], "trainingRoots": [EXPECTED_SOURCE], "constructedBy": "native-import-of-externally-authored-original-function"}
request = {"operation": "cognition.language.ground", "model": model, "lexicalEvidence": lexical, "candidates": [candidate],
           "observations": [row for row, _ in fitting], "evaluation": [row for row, _ in assessment],
           "grant": {"steps": 1, "executionSteps": 97, "memoryBytes": 134217728}}
grants = []
while True:
    grounded = invoke(request)
    grants.append(grounded["progress"])
    if grounded["state"] != "suspended":
        break
    if grounded.get("blocker") and grounded["blocker"].get("kind") not in ("renewable-step-grant", "renewable-work-grant"):
        raise RuntimeError(grounded["blocker"])
    request["checkpoint"] = grounded["checkpoint"]
    retain("original-grounding", request)
    reopen()
assert grounded["state"] == "grounded-within-observations", grounded
model = grounded["model"]
model_bytes = (json.dumps(model, ensure_ascii=False, indent=2) + "\n").encode()
(args.continuations / "grounded-model.json").write_bytes(model_bytes)
parsed = invoke({"operation": "cognition.language.parse", "model": model, "text": "Nexus preserves get.", "language": "en"})
assert parsed["state"] == "understood", parsed
novel_input = invoke({"operation": "cognition.engineering.python.arguments", "binding": imported["binding"], "formals": NOVEL})["input"]
applied = invoke({"operation": "cognition.language.apply_grounded", "model": model, "lexeme": lexical[0]["lexeme"], "input": novel_input,
                  "grant": {"steps": 100000, "primitiveWork": 1000000, "memoryBytes": 134217728}})
expected = reference_invoke(oracle, NOVEL)
assert applied["state"] == "completed" and applied["result"] == expected, applied
report = {"schema": "asterion.control.original-function-language-grounding/1", "kernelSha256": digest(args.kernel.read_bytes()),
          "nativeBuild": {key: build[key] for key in ("controlSourceRevision", "sourceDirtyAtBuild", "wp09Revision", "host")},
          "originalSource": {"revision": BASE, "path": SOURCE_PATH, "sha256": EXPECTED_SOURCE, "entry": ENTRY},
          "nativeImport": imported, "rawContext": context, "contextInvestigation": inquiry,
          "fitMeasurements": [measurement for _, measurement in fitting], "protectedMeasurements": [measurement for _, measurement in assessment],
          "grounding": {key: value for key, value in grounded.items() if key != "model"}, "groundingGrants": grants,
          "newClause": parsed, "unseenFormals": NOVEL, "actualOperationalResult": applied, "independentRuntimeExpected": expected,
          "retainedModelRevision": model["revision"], "retainedModelSerializedSha256": digest(model_bytes), "nativeProcessStarts": starts,
          "qualification": "fresh-input and independent-runtime conformance to the declared original constructor function",
          "sharedOriginalSourceForCandidateAndOracle": True, "independentAlgorithmDiscovery": False,
          "sourceAlgorithmExternallyAuthored": True, "contextAndInputsDeveloperAuthored": True,
          "nativeAchievements": ["semantic import of original source", "raw-context lexical hypotheses", "observed operational meaning retention",
                                 "meaning transfer to a different clause", "actual native application on unseen structured input"],
          "generalLanguageQualified": False, "worldKnowledgeQualified": False}
args.output.parent.mkdir(parents=True, exist_ok=True)
args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
process.stdin.close()
process.wait()
print(json.dumps({"state": grounded["state"], "clauseState": parsed["state"], "actualResult": applied["result"], "nativeProcessStarts": starts}))
