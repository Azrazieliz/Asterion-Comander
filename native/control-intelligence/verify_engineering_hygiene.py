#!/usr/bin/env python3
"""Independent qualification of a capture-avoiding native successor.

External: review counterexample, generic compiler infrastructure, oracle,
CPython syntax/compilation and acceptance. Native: ordinary WP09 hygiene
construction, retained hypothesis refinement, execution and exact source
emission. No corrected Python expression is supplied to the native search.
"""
from __future__ import annotations
import argparse
import ast
import builtins
import hashlib
import json
import random
import secrets
import subprocess
import sys
from pathlib import Path
from verify_engineering_source import Kernel, ROOT, ORIGINAL, CORPUS, BASELINE_REVISION, definitions, sha, owned_body

def same_json(left, right):
    # Python's ordinary equality conflates booleans and integers. The source
    # agreement check preserves their actual JSON representations instead.
    options = {"sort_keys": True, "ensure_ascii": False, "allow_nan": False, "separators": (",", ":")}
    return json.dumps(left, **options) == json.dumps(right, **options)

def native_construct(kernel, program, inputs):
    grant = {"steps": 20000, "memoryBytes": 512 << 20, "primitiveWork": 10000000}
    result = kernel({"operation": "cognition.program.run", "program": program, "input": inputs, "grant": grant})
    renewals = 0
    while result["state"] == "suspended":
        previous = result["receipt"]["totalSteps"]
        result = kernel({"operation": "cognition.program.resume", "checkpoint": result["checkpoint"], "grant": grant})
        renewals += 1
        assert result["receipt"]["totalSteps"] > previous, {"constructorPhysicalGrantMadeNoProgress": result}
    assert result["state"] == "completed", result
    return result["result"], {"renewals": renewals, **result["receipt"]}

def isolated(source, entry):
    definitions = {node.name: node for node in ast.parse(source).body if isinstance(node, ast.FunctionDef)}
    selected = {}
    pending = [entry]
    permitted_builtins = {name: getattr(builtins, name) for name in (
        "len", "type", "list", "dict", "str", "int", "float", "bool", "sorted", "enumerate", "range", "all",
        "TypeError", "ValueError", "KeyError")}
    forbidden = (ast.Import, ast.ImportFrom, ast.With, ast.AsyncWith, ast.Global, ast.Nonlocal, ast.ClassDef,
                 ast.Await, ast.Yield, ast.YieldFrom, ast.Delete)
    while pending:
        name = pending.pop()
        if name in selected:
            continue
        node = definitions[name]
        if node.decorator_list:
            raise AssertionError("emitted source has a decorator")
        for child in ast.walk(node):
            if isinstance(child, forbidden):
                raise AssertionError(f"emitted source left the closed constructor profile: {type(child).__name__}")
            if isinstance(child, ast.Attribute) and child.attr not in {"startswith", "split", "replace", "join"}:
                raise AssertionError(f"emitted source has an unadmitted attribute: {child.attr}")
            if isinstance(child, ast.Call) and isinstance(child.func, ast.Name) and child.func.id in definitions:
                pending.append(child.func.id)
        selected[name] = node
    code = compile(ast.fix_missing_locations(ast.Module(body=list(selected.values()), type_ignores=[])), f"native-hygienic-{entry}", "exec")
    namespace = {"__builtins__": permitted_builtins}
    exec(code, namespace)
    return namespace[entry], sorted(selected)

def execute_program(expression, case):
    program = expression.copy() if expression.get("schema") == "asterion.program/1" else owned_body(expression)
    if "executionScope" in case:
        program["body"] = {"op": "let", "bindings": [{"name": name, "value": {"op": "const", "value": value}}
            for name, value in case["executionScope"].items()], "body": program["body"]}
    return program

def capture(operation, identity, carried, *, partition="fit", width=0, nested=False, items=None):
    items = [8, 4, 11] if items is None else items
    prefix = "$asterion-ordinal"
    long_name = "external/" + "é" * width
    scope = {prefix: carried, long_name: 17 + width}
    if operation == "map":
        body = {"op": "record", "fields": {"outer": {"op": "var", "name": prefix},
            "other": {"op": "var", "name": long_name}, "item": {"op": "var", "name": "index"},
            "literal": {"op": "const", "value": {"op": "var", "name": prefix + "_" * (200 + width)}}}}
        expected = [{"outer": carried, "other": 17 + width, "item": item,
            "literal": {"op": "var", "name": prefix + "_" * (200 + width)}} for item in items]
        if nested:
            body["fields"]["shadow"] = {"op": "let", "bindings": [{"name": prefix, "value": {"op": "const", "value": -31}}],
                "body": {"op": "map", "value": {"op": "const", "value": [2, 5]}, "itemName": "nested", "indexName": "nestedOrdinal",
                    "body": {"op": "array", "items": [{"op": "var", "name": prefix}, {"op": "var", "name": "nested"}]}}}
            for value in expected:
                value["shadow"] = [[-31, 2], [-31, 5]]
    else:
        body = {"op": "and", "items": [{"op": "compare", "operator": "eq", "args": [
            {"op": "var", "name": long_name}, {"op": "const", "value": 17 + width}]}, {"op": "var", "name": prefix}]}
        expected = items if carried else []
        if nested:
            body = {"op": "let", "bindings": [{"name": "temporary", "value": {"op": "var", "name": prefix}}],
                "body": {"op": "and", "items": [body, {"op": "let", "bindings": [{"name": prefix, "value": {"op": "const", "value": True}}], "body": {"op": "var", "name": prefix}}]}}
    constructor = {"value": {"op": "const", "value": items}, "name": "index", "body" if operation == "map" else "predicate": body}
    return {"id": identity, "sourceRoot": f"{partition}:{identity}:{sha(json.dumps([constructor, scope], sort_keys=True))}",
        "partition": partition, "input": constructor, "executionInput": None, "executionScope": scope, "output": expected}

def unusual_scope_cases(operation, entry):
    """Independent edge cases generated only after the successor is frozen."""
    rows = []
    for ordinal, name in enumerate(("", "$asterion-ordinal_", "$asterion-ordinal" + "_" * 63,
                                    "\u0000", "λ/名/" + "é" * 257)):
        carried = 19 + ordinal if operation == "map" else bool(ordinal % 2)
        row = capture(operation, f"{entry}-unrestricted-name-{ordinal}", 71 if operation == "map" else True,
                      partition="evaluation", nested=True, items=[9, 2, 9])
        row["executionScope"][name] = carried
        body = row["input"]["body" if operation == "map" else "predicate"]
        if operation == "map":
            body["fields"]["unusual"] = {"op": "var", "name": name}
            body["fields"]["pattern"] = {"op": "var", "name": "$asterion-ordinal"}
            body["fields"]["matched"] = {"op": "match", "value": {"op": "const", "value": {"op": "var", "name": 17}},
                "pattern": {"op": "var", "name": 17}}
            for value in row["output"]:
                value.update({"unusual": carried, "pattern": 71, "matched": {"matched": True, "bindings": {}}})
        else:
            row["input"]["predicate"] = {"op": "and", "items": [body, {"op": "var", "name": name}]}
            row["output"] = [9, 2, 9] if carried else []
        row["sourceRoot"] = "evaluation:" + row["id"] + ":" + sha(json.dumps([row["input"], row["executionScope"]], sort_keys=True))
        rows.append(row)
    return rows

def actual_production_caller(kernel, original, candidate, map_entry):
    # The exact unmodified production emitter supplies this program subtree.
    # Only the constructor dependency and the explicit lexical input differ.
    sys.path.insert(0, str(ROOT / "shared/asterion-files"))
    from asterion.owned import motion_verification_native as motion
    entry = "motion.verify.spatial-snapshot"
    pointer = "/fields/byDriver/entries/body/items/1/fields/pose/fields/value"
    def selected_expression(functions):
        expression = functions[entry]["body"]
        for component in pointer.split("/")[1:]:
            expression = expression[int(component)] if isinstance(expression, list) else expression[component]
        return expression
    saved = motion.map_
    try:
        motion.map_, _ = isolated(original, map_entry)
        baseline_expression = selected_expression(motion.verification_functions())
        motion.map_, _ = isolated(candidate, map_entry)
        candidate_expression = selected_expression(motion.verification_functions())
    finally:
        motion.map_ = saved
    def bound(expression):
        return owned_body({"op": "let", "bindings": [
            {"name": "field", "value": {"op": "input", "path": "/field"}},
            {"name": "state", "value": {"op": "input", "path": "/state"}}], "body": expression})
    contexts = [{"indices": [4, 0, 2], "coordinates": [1.25, -2.5, 0.5, 7.0, -9.5]},
        {"indices": [1, 1, 0], "coordinates": [-5, 13, 20]}, {"indices": [], "coordinates": []},
        {"indices": [0, 1, 2, 3], "coordinates": [10, 20, 30, 40]}, {"indices": [0, 0, 0, 0], "coordinates": [8]}]
    results = []
    for context in contexts:
        actual_input = {"field": {"coordinateBinding": {"indices": context["indices"]}}, "state": {"coordinates": context["coordinates"]}}
        expected = [context["coordinates"][index] for index in context["indices"]]
        after = kernel({"operation": "foundation.program.execute", "program": bound(candidate_expression), "input": actual_input})
        before = kernel.reply({"operation": "foundation.program.execute", "program": bound(baseline_expression), "input": actual_input})
        assert same_json(after["result"], expected), {"actualProductionCallerMismatch": after, "context": context, "expected": expected}
        results.append({"input": actual_input, "expected": expected, "actual": after["result"], "baseline": before,
            "improved": not before.get("ok") or not same_json(before["result"]["result"], expected)})
    module_path = ROOT / "shared/asterion-files/asterion/owned/motion_verification_native.py"
    return {"sourcePath": str(module_path.relative_to(ROOT)), "sourceSha256": sha(module_path.read_text()),
        "function": entry, "exactSourceExpressionPointer": pointer, "baselineExpression": baseline_expression,
        "candidateExpression": candidate_expression, "independentContexts": results, "allPassed": True,
        "scope": "actual emitted coordinate-selection subtree with externally supplied lexical context; full spatial verification unqualified"}

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--kernel", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--candidate-source", type=Path, required=True)
    parser.add_argument("--prior-evidence", type=Path, required=True)
    parser.add_argument("--replay-evidence", type=Path)
    parser.add_argument("--require-integrated", action="store_true")
    args = parser.parse_args()
    initial = json.loads(args.prior_evidence.read_text())
    replay = json.loads(args.replay_evidence.read_text()) if args.replay_evidence else None
    original = subprocess.check_output(["git", "show", f"{BASELINE_REVISION}:{ORIGINAL.relative_to(ROOT)}"], cwd=ROOT).decode()
    corpus = subprocess.check_output(["git", "show", f"{BASELINE_REVISION}:{CORPUS.relative_to(ROOT)}"], cwd=ROOT).decode()
    current = original
    kernel = Kernel(args.kernel.resolve(), host_continuation=True)
    grant = {"steps": 20000, "executionSteps": 4096, "memoryBytes": 512 << 20, "primitiveWork": 10000000}
    report = {"schema": "asterion.control.independent-hygienic-source-successor/1", "cases": [],
        "baselineRepositoryCommit": BASELINE_REVISION, "sourcePath": str(ORIGINAL.relative_to(ROOT)), "sourceSha256": sha(original),
        "supersededCandidateSha256": initial["candidateSourceSha256"], "priorEvidence": str(args.prior_evidence),
        "kernelSha256": hashlib.sha256(args.kernel.read_bytes()).hexdigest(), "runtime": kernel({"operation": "foundation.inspect"}),
        "hostContinuationAuthority": "external controlled process-launch flag; not a request payload or candidate capability",
        "attribution": {"external": ["independent capture counterexample", "general native hygiene/compiler implementation", "generic CPython parser and isolated compilation", "independent behavior oracle and acceptance"],
            "native": ["capture-avoiding ordinary WP09 program construction", "retained search refinement and predecessor rejection", "new source production acquisition", "behavioral execution", "exact Python successor generation"]},
        "generalEngineeringQualified": False, "generalSelfEvolutionQualified": False, "androidExecuted": False,
        "constructorExecutor": "native explicit-stack WP09 continuation engine, independently cross-checked against emitted Python",
        "generatedProgramOracle": "unchanged original WP09 evaluator plus independent Python expected behavior",
        "legacyRecursiveConstructorReference": {"state": "not-qualified", "observedBlocker": "direct recursive WP09 constructor evaluation overflowed the default Rust test-thread stack; no stack allowance was enlarged",
            "evidence": "native/control-intelligence/evidence/engineering/hygiene-legacy-executor-failure.json"},
        "generatedPythonRoundTripImportQualified": False,
        "retainedReconstructionSource": "exact ordinary WP09 candidate program and emitted-source correspondence; the admitted Python importer does not yet reimport all generated helper control flow",
        "integratedSourceModifiedByHarness": False}
    def save():
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    def resume(result, operation):
        while result["state"] == "suspended":
            result = kernel({"operation": operation, "checkpoint": result["checkpoint"], "grant": grant})
        return result
    try:
        for prior in initial["cases"]:
            entry = prior["entry"]
            operation = "map" if prior["exemplar"] == "Map" else "filter"
            imported = kernel({"operation": "cognition.engineering.python.import", "source": current, "sourcePath": str(ORIGINAL.relative_to(ROOT)),
                "definitions": definitions(current), "entry": entry})
            donor = kernel({"operation": "cognition.engineering.python.import", "source": corpus, "sourcePath": str(CORPUS.relative_to(ROOT)),
                "definitions": definitions(corpus), "entry": prior["exemplar"]})
            learned = resume(kernel({"operation": "cognition.engineering.acquire", "retainWholePrograms": True, "start": "object",
                "corpus": [{"sourceRoot": f"{CORPUS.relative_to(ROOT)}@{sha(corpus)}:{prior['exemplar']}", "program": donor["program"]}], "grant": grant}), "cognition.engineering.acquire")
            first = resume(kernel({"operation": "cognition.engineering.repair", "program": imported["program"], "grammar": learned["grammar"],
                "observations": prior["fitCases"], "repairScope": ["/body"], "grant": grant}), "cognition.engineering.resume")
            assert first["state"] == "candidate", first
            assert first["candidate"]["programDigest"] == prior["nativeCandidate"]["programDigest"]
            new_fit = capture(operation, f"{entry}-independent-capture-refinement", 73 if operation == "map" else True)
            predecessor_expression, predecessor_execution = native_construct(kernel, first["candidate"]["program"], new_fit["input"])
            predecessor_outcome = kernel.reply({"operation": "foundation.program.execute", "program": execute_program(predecessor_expression, new_fit), "input": new_fit["executionInput"]})
            assert not predecessor_outcome.get("ok") or not same_json(predecessor_outcome["result"]["result"], new_fit["output"]), "refinement requires an actual counterexample"
            proposal = kernel({"operation": "cognition.engineering.hygienize", "original": imported["program"], "candidate": first["candidate"]})
            extended = resume(kernel({"operation": "cognition.engineering.acquire", "prior": learned["grammar"], "retainWholePrograms": True,
                "corpus": [{"sourceRoot": proposal["sourceRoot"], "sourceLineage": proposal["predecessorTrainingRoots"], "program": proposal["program"]}], "grant": grant}), "cognition.engineering.acquire")
            revised = kernel({"operation": "cognition.engineering.refine", "checkpoint": first["checkpoint"], "grammar": extended["grammar"], "observations": [new_fit]})
            result = resume(revised, "cognition.engineering.resume")
            assert result["state"] == "candidate", result
            candidate = result["candidate"]
            assert candidate["programDigest"] != first["candidate"]["programDigest"]
            proposed = kernel({"operation": "cognition.engineering.python.emit", "source": current, "binding": imported["binding"], "program": candidate["program"]})
            function, dependencies = isolated(proposed["replacementSource"], entry)
            before_function, _ = isolated(current, entry)
            prior_replay = next((r for r in replay["cases"] if r["entry"] == entry), None) if replay else None
            if prior_replay:
                assert candidate["programDigest"] == prior_replay["nativeCandidate"]["programDigest"]
            seed = int(prior_replay["freshScopeSeed"]) if prior_replay else secrets.randbits(128)
            rng = random.Random(seed)
            retained = []
            for row in prior["qualificationCases"]:
                row = json.loads(json.dumps(row))
                row["partition"] = "retention"
                row["id"] = "predecessor-retention:" + row["id"]
                retained.append(row)
            fresh = [capture(operation, f"{entry}-fresh-scope-{i}", rng.randrange(-100000, 100000) if operation == "map" else bool(rng.randrange(2)),
                partition="evaluation", width=rng.randrange(1, 49), nested=bool(i % 2), items=[rng.randrange(-1000, 1000) for _ in range(rng.randrange(0, 11))]) for i in range(40)]
            fresh += unusual_scope_cases(operation, entry)
            if prior_replay:
                assert fresh == prior_replay["freshScopeCases"]
            case_report = {"entry": entry, "originalBinding": imported["binding"], "predecessorProgramDigest": first["candidate"]["programDigest"],
                "predecessorSearchReceipt": first["receipt"], "nativeHygieneProposal": proposal,
                "nativeRefinementReceipt": result["receipt"], "nativeCandidate": candidate, "captureFitCase": new_fit,
                "predecessorCounterexample": {"generatedExpression": predecessor_expression, "observedOutcome": predecessor_outcome,
                    "expected": new_fit["output"], "failed": True, "constructorReceipt": predecessor_execution},
                "sourceProposal": {key: value for key, value in proposed.items() if key != "replacementSource"}, "isolatedDependencies": dependencies,
                "priorRetentionCases": retained, "freshScopeSeed": str(seed), "freshScopeCases": fresh,
                "qualificationState": "frozen-before-execution"}
            report["cases"].append(case_report)
            save()
            assessment = resume(kernel({"operation": "cognition.engineering.evaluate", "candidate": candidate, "cases": retained + fresh, "grant": grant}), "cognition.engineering.evaluate.resume")
            case_report["assessment"] = {key: value for key, value in assessment.items() if key != "checkpoint"}
            save()
            assert assessment["passed"], assessment
            direct = []
            case_report["directWP09"] = direct
            for case in prior["fitCases"] + [new_fit] + retained + fresh:
                values = case["input"]
                body = values["body" if operation == "map" else "predicate"]
                actual_expression = function(values["value"], values["name"], body)
                generated, constructor_receipt = native_construct(kernel, candidate["program"], values)
                if not same_json(generated, actual_expression):
                    case_report["failedSourceAgreement"] = {"case": case["id"], "nativeGenerated": generated, "emittedPythonGenerated": actual_expression}
                assert same_json(generated, actual_expression), "native generator and emitted Python disagree"
                actual = kernel({"operation": "foundation.program.execute", "program": execute_program(actual_expression, case), "input": case["executionInput"]})
                if not same_json(actual["result"], case["output"]):
                    case_report["failedDirectExecution"] = {"case": case["id"], "actual": actual["result"], "expected": case["output"]}
                assert same_json(actual["result"], case["output"]), {"case": case, "actual": actual}
                baseline = kernel.reply({"operation": "foundation.program.execute", "program": execute_program(before_function(values["value"], values["name"], body), case), "input": case["executionInput"]})
                direct.append({"case": case["id"], "partition": case["partition"], "expected": case["output"], "actual": actual["result"], "baseline": baseline,
                    "generatedOrdinal": actual_expression.get("indexName"), "matched": True, "constructorReceipt": constructor_receipt})
            case_report.update({"directWP09": direct, "allRetainedAndFreshCasesPassed": True,
                "sourceAndNativeProgramAgree": True, "qualificationState": "passed-within-recorded-scope"})
            current = proposed["replacementSource"]
            args.candidate_source.parent.mkdir(parents=True, exist_ok=True)
            args.candidate_source.write_text(current)
            report["candidateSourceSha256"] = sha(current)
            save()
            print(json.dumps({"entry": entry, "priorCasesRetained": len(retained), "freshScopeCasesPassed": len(fresh), "nativeGeneratedSuccessor": True}), flush=True)
        map_entry = next(case["entry"] for case in initial["cases"] if case["exemplar"] == "Map")
        report["actualProductionCaller"] = actual_production_caller(kernel, original, current, map_entry)
        report["summary"] = {"priorQualificationCasesRetained": sum(len(case["priorRetentionCases"]) for case in report["cases"]),
            "newCasesFrozenAfterCandidateSelection": sum(len(case["freshScopeCases"]) for case in report["cases"]),
            "directSourceAgreementAndOriginalGeneratedProgramChecks": sum(len(case["directWP09"]) for case in report["cases"]),
            "realProductionCallerContexts": len(report["actualProductionCaller"]["independentContexts"]),
            "predecessorCandidatesRejectedByActualCounterexamples": len(report["cases"])}
        report["completed"] = True
        report["integratedSourceMatchesNativeCandidate"] = ORIGINAL.read_text() == current
        if args.require_integrated and not report["integratedSourceMatchesNativeCandidate"]:
            raise AssertionError("integrated source is not the independently verified successor")
        report["kernelCalls"] = kernel.calls
        save()
    except Exception as error:
        report["completed"] = False
        report["error"] = str(error)
        save()
        raise
    finally:
        kernel.close()

if __name__ == "__main__":
    main()
