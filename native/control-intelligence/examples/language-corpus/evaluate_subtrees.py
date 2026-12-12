#!/usr/bin/env python3
"""Evaluate every nontrivial exact original heldout subtree without fitting it.

The native parser receives only original excerpt text, language and all acquired
root categories. Source dependency annotations remain solely in the evaluator.
Unknown vocabulary and ambiguous or blocked interpretations stay in the report.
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
parser.add_argument("--model", required=True, type=Path)
parser.add_argument("--output", required=True, type=Path)
parser.add_argument("--continuations", required=True, type=Path)
parser.add_argument("--profile", required=True)
parser.add_argument("--whole-utterances", action="store_true", help="Evaluate each unchanged complete original selection sentence with its original root categories")
parser.add_argument("--grant-work", type=int, default=50000)
args = parser.parse_args()
manifest_file = args.manifest.resolve() if args.manifest else Path(__file__).resolve().parent / "manifest.json"
root = manifest_file.parent
manifest = json.loads(manifest_file.read_text())
model = json.loads(args.model.read_text())
kernel_sha = hashlib.sha256(args.kernel.read_bytes()).hexdigest()
model_sha = hashlib.sha256(args.model.read_bytes()).hexdigest()
process = subprocess.Popen([str(args.kernel.resolve()), "--host-continuation"], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)

def invoke(request):
    process.stdin.write(json.dumps(request, ensure_ascii=False) + "\n")
    process.stdin.flush()
    line = process.stdout.readline()
    if not line:
        raise RuntimeError("Native kernel ended without a result")
    value = json.loads(line)
    if not value.get("ok"):
        raise RuntimeError(value.get("error"))
    return value["result"]

build = invoke({"operation": "foundation.inspect"})
native_build = {key: build[key] for key in ("controlSourceRevision", "sourceDirtyAtBuild", "wp09Revision", "host")}
documents = []
fit_surfaces = []
for source in manifest["sources"]:
    raw = (root / source["file"]).read_bytes()
    assert hashlib.sha256(raw).hexdigest() == source["sourceSha256"]
    if source["partition"] == "fit":
        # Audit exact surface overlap without reading fit dependency answers.
        # This does not select cases or change any native parser input.
        for line in raw.decode().splitlines():
            if line.startswith("# text = "):
                fit_surfaces.append({"text": line[len("# text = "):], "language": source["language"],
                                     "sourceWork": source["sourceWork"], "sourceSha256": source["sourceSha256"]})
        continue
    if source["partition"] != "selection":
        continue
    documents.append({"id": source["file"], "sourceWork": source["sourceWork"], "sourceRoots": [source["sourceSha256"]],
                      "sourceSha256": source["sourceSha256"], "partition": "selection", "language": source["language"], "text": raw.decode()})
imported = invoke({"operation": "cognition.language.import_conllu", "documents": documents})
lexemes = {row["id"]: row for row in model["grammar"]["lexemes"]}
args.continuations.mkdir(parents=True, exist_ok=True)
cases = []
unsupported = []
for row in imported["observations"]:
    nodes = {node["id"]: node for node in row["tree"]["nodes"]}
    for node in nodes.values():
        if args.whole_utterances:
            if node["id"] != row["tree"]["root"]:
                continue
        elif node["category"] == "utterance":
            continue
        descendants = []
        pending = [node["id"]]
        while pending:
            child = nodes[pending.pop()]
            descendants.append(child)
            pending.extend(edge["id"] for edge in child["children"])
        lexical = [child for child in descendants if child.get("lexeme") is not None]
        if not args.whole_utterances and len(lexical) < 3:
            continue
        identity = row["id"] + ":" + node["id"]
        if len(node["spans"]) != 1:
            unsupported.append({"id": identity, "state": "not-presented-as-contiguous-text", "reason": "source subtree has multiple original yields", "spans": node["spans"], "lexicalNodes": len(lexical)})
            continue
        start, end = node["spans"][0]
        unknown_identities = [child["lexeme"] for child in lexical if child["lexeme"] not in lexemes]
        unknown_forms = []
        for child in lexical:
            known = lexemes.get(child["lexeme"])
            begin, finish = child["lexicalSpan"]
            surface = row["text"][begin:finish]
            if known and not any(form["text"] == surface for form in known["forms"]):
                unknown_forms.append(surface)
        literal = row["text"][start:end]
        overlaps = [{key: value for key, value in source.items() if key != "text"}
                    for source in fit_surfaces if source["language"] == row["language"] and literal in source["text"]]
        cases.append({"id": identity, "sourceWork": row["sourceWork"], "sourceDocumentSha256": row["sourceDocumentSha256"],
                      "originalSentenceId": row["originalSentenceId"], "characterSpan": [start, end], "text": row["text"][start:end],
                      "language": row["language"], "expected": node["meaning"], "sourceCategory": node["category"], "lexicalNodes": len(lexical),
                      "literalSubstringInFitOriginal": bool(overlaps), "fitSurfaceOverlapSources": overlaps,
                      "unknownLexicalIdentities": unknown_identities, "unacquiredForms": unknown_forms})

def normalize(meaning):
    if args.whole_utterances:
        return meaning
    return meaning["content"] if isinstance(meaning, dict) and meaning.get("kind") == "linguistic-dependency-interpretation" else meaning

started = time.perf_counter()
results = []
for index, case in enumerate(cases):
    # The source category and expected meaning intentionally stay out of request.
    request = {"operation": "cognition.language.parse", "model": model, "text": case["text"], "language": case["language"],
               "rootCategories": model["rootCategories"] if args.whole_utterances else model["grammar"]["categories"], "grant": {"work": args.grant_work, "memoryBytes": 536870912, "primitiveWork": 50000000}}
    calls = 0
    checkpoint_file = args.continuations / (str(index) + ".json")
    while True:
        try:
            result = invoke(request)
        except RuntimeError as error:
            result = {"state": "native-error", "error": str(error), "interpretations": [], "completeSearch": False, "progress": {"totalWork": request.get("checkpoint", {}).get("totalWork", 0)}}
        calls += 1
        if result["state"] != "suspended":
            break
        request["checkpoint"] = result["checkpoint"]
        checkpoint_file.write_text(json.dumps(request, ensure_ascii=False))
        if result["suspension"] != "work":
            break
    if result["state"] != "suspended" and checkpoint_file.exists():
        checkpoint_file.unlink()
    interpretations = result.get("interpretations", [])
    unique = {json.dumps(normalize(row["meaning"]), sort_keys=True, ensure_ascii=False) for row in interpretations}
    target = json.dumps(case["expected"], sort_keys=True, ensure_ascii=False)
    exact = result.get("completeSearch") is True and unique == {target}
    present = target in unique
    retained = dict(case, state=result["state"], exactSemanticInterpretation=exact, expectedAmongAlternatives=present,
                    interpretedAlternatives=len(unique), result=result, calls=calls)
    results.append(retained)
    print(json.dumps({"id": case["id"], "state": result["state"], "exact": exact, "expectedAmongAlternatives": present,
                      "unknownLexemes": len(case["unknownLexicalIdentities"]), "work": result["progress"]["totalWork"]}), flush=True)
report = {"schema": "asterion.control.original-subtree-qualification/1", "kernelSha256": kernel_sha, "nativeBuild": native_build, "modelFileSha256": model_sha,
          "sourceManifestSha256": hashlib.sha256(manifest_file.read_bytes()).hexdigest(),
          "modelRevision": model["revision"], "constructionProfile": args.profile,
          "caseSelection": "every complete aligned original selection utterance; unchanged text and expected meaning" if args.whole_utterances else "every aligned selection subtree with at least three lexical nodes; exact single original span; no selection by parser success or lexical availability",
          "scope": "complete-original-utterances" if args.whole_utterances else "all-nontrivial-original-subtrees",
          "parserInputs": "fit model, exact original text, language, acquired utterance roots" if args.whole_utterances else "fit model, exact original excerpt, language, all acquired root categories; no source tree, expected category or semantic answer",
          "cases": results, "sourceFragmentBoundaries": unsupported, "sourceAlignmentGaps": imported["unresolvedAlignments"],
          "denominator": len(results), "exact": sum(row["exactSemanticInterpretation"] for row in results),
          "expectedAmongAlternatives": sum(row["expectedAmongAlternatives"] for row in results),
          "exactMetric": "complete native search and equality of the entire returned meaning set with the original expected meaning" if args.whole_utterances else "complete native search and equality of all dependency-content interpretations with the original expected content; only the pre-existing utterance wrapper is projected away",
          "nativeUnderstoodAndExact": sum(row["state"] == "understood" and row["exactSemanticInterpretation"] for row in results),
          "outcomes": dict(collections.Counter(row["state"] for row in results)),
          "knownLexiconCases": sum(not row["unknownLexicalIdentities"] and not row["unacquiredForms"] for row in results),
          "knownLexiconExact": sum(row["exactSemanticInterpretation"] and not row["unknownLexicalIdentities"] and not row["unacquiredForms"] for row in results),
          "fitSurfaceAudit": {"literalSubstringSeenInFit": sum(row["literalSubstringInFitOriginal"] for row in results),
                              "literalSubstringUnseenInFit": sum(not row["literalSubstringInFitOriginal"] for row in results),
                              "unseenExact": sum(row["exactSemanticInterpretation"] and not row["literalSubstringInFitOriginal"] for row in results),
                              "unseenExpectedAmongAlternatives": sum(row["expectedAmongAlternatives"] and not row["literalSubstringInFitOriginal"] for row in results)},
          "elapsedSeconds": time.perf_counter() - started, "selectionUsedToFit": False,
          "groundedWorldComprehensionQualified": False, "generalLanguageQualified": False}
args.output.parent.mkdir(parents=True, exist_ok=True)
args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
process.stdin.close()
process.wait()
print(json.dumps({key: report[key] for key in ("denominator", "exact", "expectedAmongAlternatives", "outcomes", "knownLexiconCases", "knownLexiconExact")}))
