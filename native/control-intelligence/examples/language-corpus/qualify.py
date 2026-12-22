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
parser.add_argument("--manifest", type=Path, help="Explicit frozen original-source cohort; defaults to the unchanged Pro01 manifest")
parser.add_argument("--kernel", required=True, type=Path)
parser.add_argument("--output", required=True, type=Path)
parser.add_argument("--continuations", required=True, type=Path)
parser.add_argument("--grant-work", type=int, default=10000)
parser.add_argument("--selection-grant-work", type=int, help="Larger renewable selection slice after internally checkpointed fitting")
parser.add_argument("--construction-profile", choices=("source-tree-v1", "relational-attachments-v1"), default="source-tree-v1")
parser.add_argument("--generalize", action="store_true", help="Apply fit-only contrastive semantic abstraction before a separate protected evaluation")
parser.add_argument("--diagnose", action="store_true", help="Record immutable per-node evaluation diagnoses without fitting heldout annotations")
parser.add_argument("--mode", choices=("grammar", "morphology"), default="grammar")
parser.add_argument("--single-grant", action="store_true", help="Retain each first work suspension for an explicit later invocation")
parser.add_argument("--resume-saved", action="store_true", help="Resume existing matching checkpoint requests instead of restarting their work")
parser.add_argument("--renewable-acquisition", action="store_true", help="Use native document cursors and native independent selection including resumable native and semantic fitting")
parser.add_argument("--restart-between-grants", action="store_true", help="Reopen the native process after each saved work suspension")
args = parser.parse_args()
if args.grant_work <= 0:
    parser.error("--grant-work must admit positive work")
manifest_file = args.manifest.resolve() if args.manifest else Path(__file__).resolve().parent / "manifest.json"
root = manifest_file.parent
manifest = json.loads(manifest_file.read_text())
documents = []
for source in manifest["sources"]:
    original = (root / source["file"]).read_bytes()
    assert hashlib.sha256(original).hexdigest() == source["sourceSha256"]
    documents.append({"id": source["file"], "sourceWork": source["sourceWork"],
                      "sourceRoots": [source["sourceSha256"]], "sourceSha256": source["sourceSha256"],
                      "partition": source["partition"], "language": source["language"], "text": original.decode("utf-8"),
                      "constructionProfile": args.construction_profile})
kernel_digest = hashlib.sha256(args.kernel.read_bytes()).hexdigest()
kernel_stat = args.kernel.stat()
kernel_identity = (kernel_stat.st_dev, kernel_stat.st_ino, kernel_stat.st_size, kernel_stat.st_mtime_ns)
def open_kernel():
    current = args.kernel.stat()
    if (current.st_dev, current.st_ino, current.st_size, current.st_mtime_ns) != kernel_identity:
        raise RuntimeError("Native executable changed during qualification; retained checkpoint requires an explicit new execution record")
    return subprocess.Popen([str(args.kernel.resolve()), "--host-continuation"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
process = open_kernel()
process_starts = 1
def restart_kernel():
    global process, process_starts
    process.stdin.close()
    process.wait()
    process = open_kernel()
    process_starts += 1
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
build = invoke({"operation": "foundation.inspect"})
native_build = {key: build[key] for key in ("controlSourceRevision", "sourceDirtyAtBuild", "wp09Revision", "host")}
started = time.perf_counter()
imported = None if args.mode == "morphology" else invoke({"operation": "cognition.language.import_conllu", "documents": documents})
args.continuations.mkdir(parents=True, exist_ok=True)
if args.mode == "morphology":
    policy = {"maximumObservations": 100000, "minimumFitWorks": 2, "minimumSelectionWorks": 1,
              "maximumRules": 8192, "minimumStemCharacters": 2, "minimumDistinctLemmas": 2,
              "minimumSelectionExactFraction": 1.0}
    acquired = invoke({"operation": "cognition.language.acquire_corpus_morphology", "documents": documents,
                       "policy": policy, "limits": {"work": 50000000, "read_bytes": 67108864,
                       "output_bytes": 67108864, "memory_bytes": 536870912, "depth": 256, "branches": 1000000}})
    (args.continuations / "morphology-response.json").write_text(json.dumps(acquired, ensure_ascii=False))
    lexical_import = invoke({"operation": "cognition.language.import_corpus_lexical",
                             "documents": documents, "policy": policy})
    if lexical_import["corpusDocuments"] != acquired["corpusDocuments"]:
        raise RuntimeError("Independent lexical source alignment changed")
    lexical = {row["id"]: row for row in lexical_import["observations"]}
    if len(lexical) != acquired["lexicalObservationCount"]:
        raise RuntimeError("Duplicate or missing original lexical observation")
    fit_lemmas = {(row["language"], row["lemma"]) for row in lexical.values() if row["partition"] == "fit"}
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
              "kernelSha256": kernel_digest,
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
acquisition_grants = []
resume_origin = None
limits = {"work": 50000000, "read_bytes": 67108864, "output_bytes": 67108864,
          "memory_bytes": 536870912, "depth": 256, "branches": 1000000}
if args.renewable_acquisition:
    request = {"operation": "cognition.language.learn", "documents": documents, "policy": policy, "limits": limits,
               "grant": {"work": args.grant_work, "memoryBytes": 536870912}}
    retained = args.continuations / "acquisition-request.json"
    if args.resume_saved and retained.exists():
        request["checkpoint"] = json.loads(retained.read_text())["checkpoint"]
        resume_origin = {"totalWork": request["checkpoint"]["totalWork"], "stateDigest": request["checkpoint"]["stateDigest"], "committedInductionSteps": request["checkpoint"].get("committedInductionSteps", 0), "checkpointFileSha256": hashlib.sha256(retained.read_bytes()).hexdigest()}
    while True:
        acquired = invoke(request)
        acquisition_grants.append({"phase": acquired["phase"], "state": acquired["state"], "suspension": acquired["suspension"], "progress": acquired["progress"]})
        print(json.dumps({"acquisitionPhase": acquired["phase"], "state": acquired["state"], "progress": acquired["progress"]}), flush=True)
        if acquired["state"] != "suspended":
            if retained.exists():
                retained.unlink()
            break
        request["checkpoint"] = acquired["checkpoint"]
        pending = retained.with_suffix(".pending")
        pending.write_text(json.dumps(request, ensure_ascii=False))
        pending.replace(retained)
        if acquired["suspension"] != "work":
            raise RuntimeError("Native acquisition retained its checkpoint for changed physical admission: " + str(acquired.get("diagnostic") or acquired["suspension"]))
        if acquired["phase"] == "selection" and args.selection_grant_work:
            request["grant"]["work"] = args.selection_grant_work
        if args.restart_between_grants:
            restart_kernel()
else:
    acquired = invoke({"operation": "cognition.language.acquire", "observations": imported["observations"],
                       "policy": policy, "evaluateSemanticSelection": False, "limits": limits})
model = acquired["model"]
base_model_revision = model["revision"]
if args.generalize:
    generalized = invoke({"operation": "cognition.language.generalize", "model": model})
    model = generalized["model"]
    (args.continuations / "semantic-abstraction.json").write_text(json.dumps({key: value for key, value in generalized.items() if key != "model"}, ensure_ascii=False, indent=2) + "\n")
selection_from_acquisition = args.renewable_acquisition and not args.generalize
if args.diagnose:
    diagnoses = [invoke({"operation": "cognition.language.diagnose", "model": model, "text": row["text"],
                         "language": row["language"], "observation": row})
                 for row in imported["observations"] if row["partition"] == "selection"]
    (args.continuations / "holdout-diagnostics.json").write_text(json.dumps({
        "constructionProfile": args.construction_profile, "kernelSha256": kernel_digest,
        "modelRevision": model["revision"], "selectionUsedToFit": False, "diagnoses": diagnoses}, ensure_ascii=False, indent=2) + "\n")
model_file = args.continuations / "acquired-model.json"
model_file.write_text(json.dumps(model, ensure_ascii=False))
measurements = []
for row in imported["observations"]:
    if row["partition"] != "selection":
        continue
    request = {"operation": "cognition.language.parse", "model": model, "text": row["text"], "language": row["language"],
               "grant": {"work": args.grant_work, "memoryBytes": 134217728}}
    saved = args.continuations / (hashlib.sha256(row["id"].encode()).hexdigest() + ".json")
    if args.resume_saved and saved.exists() and not selection_from_acquisition:
        retained = json.loads(saved.read_text())
        if retained["model"]["revision"] != model["revision"] or retained["text"] != row["text"] or retained["language"] != row["language"]:
            raise RuntimeError("Persisted continuation belongs to different acquired evidence or task")
        request["checkpoint"] = retained["checkpoint"]
    started_from_work = request.get("checkpoint", {}).get("totalWork", 0)
    before = time.perf_counter()
    grants = []
    while True:
        reply = (next(result["result"] for result in acquired["semanticSelection"] if result["observation"] == row["id"])
                 if selection_from_acquisition else invoke(request))
        grants.append({"state": reply["state"], "suspension": reply.get("suspension"), "progress": reply["progress"]})
        if reply.get("checkpoint") is not None:
            request["checkpoint"] = reply["checkpoint"]
            saved.write_text(json.dumps(request, ensure_ascii=False))
        elif saved.exists():
            saved.unlink()
        # Renewable physical work slices are not a lifetime attempt ceiling.
        # A real memory/cancellation/native-verification blocker remains saved.
        if selection_from_acquisition or args.single_grant or reply["state"] != "suspended" or reply.get("suspension") != "work":
            break
        if args.restart_between_grants:
            restart_kernel()
    expected = next(n["meaning"] for n in row["tree"]["nodes"] if n["id"] == row["tree"]["root"])
    exact = reply["state"] == "understood" and reply["interpretations"][0]["meaning"] == expected
    measurements.append({"id": row["id"], "language": row["language"], "sourceSha256": row["sourceDocumentSha256"],
                         "state": reply["state"], "exact": exact, "completeSearch": reply["completeSearch"],
                         "progress": reply["progress"], "continuationSaved": reply.get("checkpoint") is not None,
                         "startedFromCommittedWork": started_from_work, "grants": None if selection_from_acquisition else grants,
                         "text": row["text"], "actualInterpretations": reply["interpretations"],
                         "completionProof": reply.get("completionProof"),
                         "nativeResponseSha256": hashlib.sha256(json.dumps(reply, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()).hexdigest(),
                         "grantHistoryLocation": "acquisitionGrants" if selection_from_acquisition else "this.grants",
                         "seconds": None if selection_from_acquisition else time.perf_counter() - before})
    print(json.dumps({"id": row["id"], "state": reply["state"], "grants": None if selection_from_acquisition else len(grants),
                      "committedWork": reply["progress"]["totalWork"]}), flush=True)
process.stdin.close()
process.wait()
report = {"schema": "asterion.control.linguistic-corpus-qualification/1",
          "kernelSha256": kernel_digest, "nativeBuild": native_build,
          "baseModelRevision": base_model_revision, "fitOnlySemanticAbstraction": args.generalize,
          "modelRevision": model["revision"], "sourceDocuments": imported["documents"],
          "unresolvedSourceAlignments": imported["unresolvedAlignments"],
          "acquisitionState": acquired["state"],
          "constructionProfile": args.construction_profile, "rules": len(model["grammar"]["rules"]),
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
          "acquisitionMode": "native renewable sources, node/rule fitting, semantic induction and independent selection" if args.renewable_acquisition else "atomic acquisition; separate renewable selection",
          "acquisitionGrants": acquisition_grants, "resumeOrigin": resume_origin,
          "executionTimingScope": "this harness invocation; earlier retained work is identified separately when resumed",
          "inductionBoundary": acquired.get("inductionBoundary"),
          "nativeProcessStarts": process_starts,
          "evaluationPolicy": policy,
          "physicalParseGrant": ({"work": args.grant_work, "acquisitionMemoryBytes": 536870912,
                                  "childMemoryAdmission": "remaining after retained source/model/selection state"}
                                 if args.renewable_acquisition else {"work": args.grant_work, "memoryBytes": 134217728}),
          "continuationAuthority": "controlled native host; --host-continuation",
          "suspensionsAreFailures": False}
args.output.parent.mkdir(parents=True, exist_ok=True)
args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
print(json.dumps({"acquisitionState": report["acquisitionState"], "rules": report["rules"], "lexemes": report["lexemes"],
                  "outcomes": report["outcomes"], "exactUnfamiliarInterpretations": report["exactUnfamiliarInterpretations"]}))
