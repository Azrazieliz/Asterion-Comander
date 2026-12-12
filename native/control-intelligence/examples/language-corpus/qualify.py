#!/usr/bin/env python3
"""Reproduce source-disjoint linguistic acquisition with the actual native kernel.

This evaluates a physical grant per unfamiliar sentence, retaining unfinished
native requests as resumable state. Suspensions are not incorrect answers and
neither a source import nor a successful fit constitutes broad language ability.
"""
import argparse
import collections
import hashlib
import json
from pathlib import Path
import subprocess
import time

parser = argparse.ArgumentParser()
parser.add_argument("--kernel", required=True, type=Path)
parser.add_argument("--output", required=True, type=Path)
parser.add_argument("--continuations", required=True, type=Path)
parser.add_argument("--grant-work", type=int, default=10000)
parser.add_argument("--mode", choices=("grammar", "morphology"), default="grammar")
parser.add_argument("--single-grant", action="store_true", help="Retain each first work suspension for an explicit later invocation")
parser.add_argument("--resume-saved", action="store_true", help="Resume existing matching checkpoint requests instead of restarting their work")
args = parser.parse_args()
if args.grant_work <= 0:
    parser.error("--grant-work must admit positive work")
root = Path(__file__).resolve().parent
manifest = json.loads((root / "manifest.json").read_text())
documents = []
for source in manifest["sources"]:
    original = (root / source["file"]).read_bytes()
    assert hashlib.sha256(original).hexdigest() == source["sourceSha256"]
    documents.append({"id": source["file"], "sourceWork": source["sourceWork"],
                      "sourceRoots": [source["sourceSha256"]], "sourceSha256": source["sourceSha256"],
                      "partition": source["partition"], "language": source["language"], "text": original.decode("utf-8")})
process = subprocess.Popen([str(args.kernel.resolve()), "--host-continuation"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
def invoke(request):
    process.stdin.write(json.dumps(request, ensure_ascii=False) + "\n")
    process.stdin.flush()
    line = process.stdout.readline()
    if not line:
        raise RuntimeError("Native kernel ended without a result")
    response = json.loads(line)
    if not response.get("ok"):
        raise RuntimeError(response.get("error"))
    return response["result"]
started = time.perf_counter()
imported = invoke({"operation": "cognition.language.import_conllu", "documents": documents})
args.continuations.mkdir(parents=True, exist_ok=True)
if args.mode == "morphology":
    policy = {"maximumObservations": 100000, "minimumFitWorks": 2, "minimumSelectionWorks": 1,
              "maximumRules": 8192, "minimumStemCharacters": 2, "minimumDistinctLemmas": 2,
              "minimumSelectionExactFraction": 1.0}
    acquired = invoke({"operation": "cognition.language.acquire_corpus_morphology", "documents": documents,
                       "policy": policy, "limits": {"work": 50000000, "read_bytes": 67108864,
                       "output_bytes": 67108864, "memory_bytes": 536870912, "depth": 256, "branches": 1000000}})
    (args.continuations / "morphology-response.json").write_text(json.dumps(acquired, ensure_ascii=False))
    lexical = {}
    fit_lemmas = set()
    for row in imported["observations"]:
        for node in row["tree"]["nodes"]:
            if node.get("lexeme") is not None:
                start, end = node["lexicalSpan"]
                lexical[row["id"] + ":" + node["id"]] = {
                    "lemma": node["lemma"], "surface": row["text"][start:end],
                    "language": row["language"], "category": node["category"]}
                if row["partition"] == "fit":
                    fit_lemmas.add((row["language"], node["lemma"]))
    selected = acquired["selection"]
    def independently_novel(row):
        value = lexical[row["id"]]
        return (value["language"], value["lemma"]) not in fit_lemmas
    nonidentity = [row for row in selected
                   if lexical[row["id"]]["lemma"].casefold() != lexical[row["id"]]["surface"].casefold()]
    report = {"schema": "asterion.control.linguistic-morphology-qualification/1",
              "state": acquired["state"], "modelRevision": acquired["morphology"]["revision"],
              "rules": len(acquired["morphology"]["rules"]), "observations": acquired["lexicalObservationCount"],
              "selectionCount": len(selected), "exactSelection": sum(row["exact"] for row in selected),
              "exactFraction": acquired["exactFraction"],
              "novelLemmaCases": sum(independently_novel(row) for row in selected),
              "novelLemmaExact": sum(independently_novel(row) and row["exact"] for row in selected),
              "novelLemmaDefinition": "language/lemma absent from every aligned fit observation, including patterns not retained by induction",
              "nativeRetainedRuleNovelLemmaCases": sum(row["novelLemma"] for row in selected),
              "sourceDocuments": acquired["corpusDocuments"],
              "unresolvedSourceAlignments": len(acquired["unresolvedAlignments"]),
              "nonIdentitySelection": len(nonidentity),
              "exactNonIdentity": sum(row["exact"] for row in nonidentity),
              "novelNonIdentity": sum(independently_novel(row) for row in nonidentity),
              "exactNovelNonIdentity": sum(independently_novel(row) and row["exact"] for row in nonidentity),
              "exactNonIdentityExamples": [dict(lexical[row["id"]], novelLemma=independently_novel(row))
                                            for row in nonidentity if row["exact"]],
              "selectionUsedToFit": False, "generalLanguageQualified": False, "worldFactsAsserted": False,
              "execution": "Native kernel process; exact executable identity recorded below",
              "kernelSha256": hashlib.sha256(args.kernel.read_bytes()).hexdigest(),
              "evaluationPolicy": policy,
              "sourceAnnotationsAuthoredBy": "Universal Dependencies source contributors",
              "nativeAuthored": ["productive affix transformation induction", "source-disjoint morphology evaluation"],
              "externalDevelopmentAuthored": ["importer", "induction algorithms", "evaluation harness"],
              "elapsedSeconds": time.perf_counter() - started,
              "interpretation": "Identity transformations and orthographic case changes are separated from nonidentity morphological transfer; the aggregate remains unresolved."}
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    process.stdin.close()
    process.wait()
    print(json.dumps({key: report[key] for key in ("state", "rules", "selectionCount", "exactSelection",
                                                   "nonIdentitySelection", "exactNonIdentity", "exactNovelNonIdentity")}))
    raise SystemExit(0)
policy = {"maximumObservations": 256, "minimumFitWorks": 2, "minimumSelectionWorks": 1,
          "maximumRules": 8192, "maximumLexemes": 8192, "costScale": 1000,
          "minimumSelectionExactFraction": 1.0,
          "grammarLimits": {"maximumNodes": 1024, "maximumStatesPerNode": 4096,
                            "maximumCombinations": 1000000, "maximumSegments": 32, "maximumTextBytes": 65536}}
acquired = invoke({"operation": "cognition.language.acquire", "observations": imported["observations"],
                   "policy": policy, "evaluateSemanticSelection": False,
                   "limits": {"work": 50000000, "read_bytes": 67108864, "output_bytes": 67108864,
                              "memory_bytes": 536870912, "depth": 256, "branches": 1000000}})
model = acquired["model"]
model_file = args.continuations / "acquired-model.json"
model_file.write_text(json.dumps(model, ensure_ascii=False))
measurements = []
for row in imported["observations"]:
    if row["partition"] != "selection":
        continue
    request = {"operation": "cognition.language.parse", "model": model, "text": row["text"], "language": row["language"],
               "grant": {"work": args.grant_work, "memoryBytes": 134217728}}
    saved = args.continuations / (hashlib.sha256(row["id"].encode()).hexdigest() + ".json")
    if args.resume_saved and saved.exists():
        retained = json.loads(saved.read_text())
        if retained["model"]["revision"] != model["revision"] or retained["text"] != row["text"] or retained["language"] != row["language"]:
            raise RuntimeError("Persisted continuation belongs to different acquired evidence or task")
        request["checkpoint"] = retained["checkpoint"]
    started_from_work = request.get("checkpoint", {}).get("totalWork", 0)
    before = time.perf_counter()
    grants = []
    while True:
        reply = invoke(request)
        grants.append({"state": reply["state"], "suspension": reply.get("suspension"), "progress": reply["progress"]})
        if reply.get("checkpoint") is not None:
            request["checkpoint"] = reply["checkpoint"]
            saved.write_text(json.dumps(request, ensure_ascii=False))
        elif saved.exists():
            saved.unlink()
        # Renewable physical work slices are not a lifetime attempt ceiling.
        # A real memory/cancellation/native-verification blocker remains saved.
        if args.single_grant or reply["state"] != "suspended" or reply.get("suspension") != "work":
            break
    expected = next(n["meaning"] for n in row["tree"]["nodes"] if n["id"] == row["tree"]["root"])
    exact = reply["state"] == "understood" and reply["interpretations"][0]["meaning"] == expected
    measurements.append({"id": row["id"], "language": row["language"], "sourceSha256": row["sourceDocumentSha256"],
                         "state": reply["state"], "exact": exact, "completeSearch": reply["completeSearch"],
                         "progress": reply["progress"], "continuationSaved": reply.get("checkpoint") is not None,
                         "startedFromCommittedWork": started_from_work, "grants": grants,
                         "seconds": time.perf_counter() - before})
    print(json.dumps({"id": row["id"], "state": reply["state"], "grants": len(grants),
                      "committedWork": reply["progress"]["totalWork"]}), flush=True)
process.stdin.close()
process.wait()
report = {"schema": "asterion.control.linguistic-corpus-qualification/1",
          "kernelSha256": hashlib.sha256(args.kernel.read_bytes()).hexdigest(),
          "modelRevision": model["revision"], "sourceDocuments": imported["documents"],
          "unresolvedSourceAlignments": imported["unresolvedAlignments"],
          "acquisitionState": acquired["state"], "rules": len(model["grammar"]["rules"]),
          "lexemes": len(model["grammar"]["lexemes"]),
          "surfaceSelection": [{"id": r["observation"], "exact": r["exactSurface"], "state": r["result"]["state"],
                                "reason": r["result"].get("reason"), "diagnostic": r["result"].get("diagnostic")} for r in acquired["surfaceSelection"]],
          "unfamiliarInterpretations": measurements, "outcomes": dict(collections.Counter(m["state"] for m in measurements)),
          "exactUnfamiliarInterpretations": sum(m["exact"] for m in measurements),
          "elapsedSeconds": time.perf_counter() - started,
          "sourceAnnotationsAuthoredBy": "Universal Dependencies source contributors",
          "nativeAuthored": ["synchronous grammar induction", "lexical/form inventory construction", "compositional dependency meanings", "inverse parsing attempts"],
          "externalDevelopmentAuthored": ["importer", "learning/parser algorithms", "evaluation harness"],
          "worldUnderstandingQualified": False, "generalLanguageQualified": False,
          "selectionUsedToFit": False,
          "evaluationPolicy": policy,
          "physicalParseGrant": {"work": args.grant_work, "memoryBytes": 134217728},
          "continuationAuthority": "controlled native host; --host-continuation",
          "suspensionsAreFailures": False}
args.output.parent.mkdir(parents=True, exist_ok=True)
args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"acquisitionState": report["acquisitionState"], "rules": report["rules"], "lexemes": report["lexemes"],
                  "outcomes": report["outcomes"], "exactUnfamiliarInterpretations": report["exactUnfamiliarInterpretations"]}))
