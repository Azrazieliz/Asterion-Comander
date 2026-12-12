#!/usr/bin/env python3
"""Independent host qualification of a native-authored real source repair.

External harness: CPython syntax parsing, selecting actual repository functions,
ordinary collection semantics as oracle, isolated CPython compilation, source
snapshots, held-out cases, and reporting. Native Control: semantic lowering,
source grammar acquisition, baseline observation/diagnosis, candidate search,
case execution, and exact Python replacement-expression generation. This
harness supplies no patch text. WP09's original interpreter independently
cross-checks every final constructed program and its Python source emitter.
"""
from __future__ import annotations
import argparse
import ast
import hashlib
import json
import random
import secrets
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ORIGINAL = ROOT / "shared/asterion-files/asterion/owned/resolver_native.py"
CORPUS = ROOT / "shared/asterion-files/asterion/knowledge_providers.py"
BASELINE_REVISION = "dbe1e5338e7bcc868d18c19aca43ca8e6aa51ec3"

def sha(data):
    return hashlib.sha256(data.encode()).hexdigest()

def syntax(value):
    if isinstance(value, ast.AST):
        result = {"_type": type(value).__name__}
        result.update({k: syntax(v) for k, v in ast.iter_fields(value)})
        result.update({k: getattr(value, k) for k in ("lineno", "col_offset", "end_lineno", "end_col_offset") if hasattr(value, k)})
        return result
    if isinstance(value, list):
        return [syntax(v) for v in value]
    if value is Ellipsis or isinstance(value, (bytes, complex)):
        return {"_unsupportedPythonConstant": type(value).__name__, "representation": repr(value)}
    return value

def definitions(source):
    return {node.name: syntax(node) for node in ast.parse(source).body if isinstance(node, ast.FunctionDef)}

class Kernel:
    def __init__(self, path, *, host_continuation=False):
        command = [str(path)] + (["--host-continuation"] if host_continuation else [])
        self.process = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        self.calls = 0
    def reply(self, request):
        self.process.stdin.write(json.dumps(request, ensure_ascii=False, separators=(",", ":")) + "\n")
        self.process.stdin.flush()
        reply = self.process.stdout.readline()
        if not reply:
            raise RuntimeError(f"native kernel stopped with {self.process.poll()}")
        decoded = json.loads(reply)
        self.calls += 1
        return decoded
    def __call__(self, request):
        decoded = self.reply(request)
        if not decoded.get("ok"):
            raise RuntimeError(decoded)
        return decoded["result"]
    def close(self):
        self.process.stdin.close()
        self.process.wait(timeout=10)

def owned_body(body):
    return {"schema": "asterion.program/1", "numericPolicy": "strict-reference-v1", "body": body, "functions": {}}

def constructor_input(operation, name="index"):
    if operation == "map":
        body = {"op": "at", "value": {"op": "input", "path": "/coordinates"}, "key": {"op": "var", "name": name}}
        values = {"op": "input", "path": "/indices"}
    else:
        body = {"op": "compare", "operator": "gt", "numeric": "exact-real",
                "args": [{"op": "var", "name": name}, {"op": "input", "path": "/threshold"}]}
        values = {"op": "input", "path": "/values"}
    return {"value": values, "name": name, "body" if operation == "map" else "predicate": body}

def oracle(operation, context):
    return [context["coordinates"][i] for i in context["indices"]] if operation == "map" else [v for v in context["values"] if v > context["threshold"]]

def observation(operation, identity, context, *, partition="fit", name="index"):
    return {"id": identity, "sourceRoot": f"{partition}:{identity}:{sha(json.dumps(context, sort_keys=True))}",
            "partition": partition, "input": constructor_input(operation, name), "executionInput": context,
            "output": oracle(operation, context)}

def isolated_function(source, entry):
    node = next(n for n in ast.parse(source).body if isinstance(n, ast.FunctionDef) and n.name == entry)
    admitted = (ast.FunctionDef, ast.arguments, ast.arg, ast.Return, ast.Dict, ast.List, ast.Tuple, ast.Constant,
                ast.Name, ast.Load, ast.IfExp, ast.Compare, ast.Eq, ast.NotEq, ast.Lt, ast.LtE, ast.Gt,
                ast.GtE, ast.In, ast.BoolOp, ast.And, ast.Or, ast.UnaryOp, ast.Not, ast.Subscript)
    unexpected = [type(n).__name__ for n in ast.walk(node) if not isinstance(n, admitted)]
    if unexpected:
        raise AssertionError(f"candidate left isolated source profile: {unexpected}")
    code = compile(ast.fix_missing_locations(ast.Module(body=[node], type_ignores=[])), f"isolated-native-{entry}.py", "exec")
    namespace = {"__builtins__": {}}
    exec(code, namespace)
    return namespace[entry]

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--kernel", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--candidate-source", type=Path, required=True)
    parser.add_argument("--baseline-revision", default=BASELINE_REVISION,
                        help="immutable Git source revision; the corrected working file is never its own baseline")
    parser.add_argument("--replay-evidence", type=Path,
                        help="reproduce frozen native program identities and exact held-out inputs from a recorded run")
    parser.add_argument("--require-integrated", action="store_true",
                        help="also require integrated production source bytes to equal the native-generated candidate")
    args = parser.parse_args()
    replay = json.loads(args.replay_evidence.read_text()) if args.replay_evidence else None
    baseline_revision = subprocess.check_output(["git", "rev-parse", args.baseline_revision + "^{commit}"], cwd=ROOT, text=True).strip()
    def original_source(path):
        return subprocess.check_output(["git", "show", f"{baseline_revision}:{path.relative_to(ROOT)}"], cwd=ROOT).decode("utf-8")
    kernel = Kernel(args.kernel.resolve(), host_continuation=True)
    original = original_source(ORIGINAL)
    corpus_source = original_source(CORPUS)
    current = original
    evidence = {"schema": "asterion.control.independent-engineering-experiment/1",
        "baselineRepositoryCommit": baseline_revision, "baselineSourcePinnedIndependently": True,
        "sourcePath": str(ORIGINAL.relative_to(ROOT)), "sourceSha256": sha(original),
        "corpusPath": str(CORPUS.relative_to(ROOT)), "corpusSha256": sha(corpus_source),
        "nativeRuntime": kernel({"operation": "foundation.inspect"}), "cases": [],
        "externalPython": sys.version, "kernelSha256": hashlib.sha256(args.kernel.read_bytes()).hexdigest(),
        "hostContinuationAuthority": "explicit controlled test-process launch; never a source-controlled request field or native candidate capability",
        "attribution": {"externalHarness": ["original-file and donor-corpus selection", "CPython parsing", "independent behavior oracle",
            "fresh held-out case generation", "isolated CPython compile", "actual WP09 interpreter cross-check", "evidence capture"],
            "nativeControl": ["source-wide conditional binding-hazard discovery", "source semantic lowering", "source production acquisition", "baseline observation and binding diagnostics",
                "candidate construction and evaluation", "exact Python replacement generation"]},
        "generalEngineeringQualified": False, "generalSelfEvolutionQualified": False, "androidExecuted": False,
        "integratedSourceModifiedByHarness": False}
    def save():
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(json.dumps(evidence, ensure_ascii=False, indent=2) + "\n")
    try:
        discovered = kernel({"operation": "cognition.engineering.python.scan", "source": original,
            "sourcePath": str(ORIGINAL.relative_to(ROOT)), "definitions": definitions(original),
            "grant": {"steps": 1, "memoryBytes": 1}})
        if discovered["state"] != "suspended" or discovered["receipt"]["functionsInspected"] != 0:
            raise AssertionError("source scan did not preserve unstarted work under a small physical memory grant")
        untrusted = Kernel(args.kernel.resolve())
        try:
            denied = untrusted.reply({"operation": "cognition.engineering.python.scan", "checkpoint": discovered["checkpoint"],
                "hostContinuation": True, "grant": {"steps": 1, "memoryBytes": 256 << 20}})
            if denied.get("ok") or not denied.get("error", "").startswith("E_PERMISSION"):
                raise AssertionError("a request payload granted its own continuation authority")
        finally:
            untrusted.close()
        corrupt = json.loads(json.dumps(discovered["checkpoint"]))
        corrupt["state"]["source"] += "\n# altered after capture\n"
        rejected = kernel.reply({"operation": "cognition.engineering.python.scan", "checkpoint": corrupt,
            "grant": {"steps": 1, "memoryBytes": 256 << 20}})
        if rejected.get("ok") or not rejected.get("error", "").startswith("E_INTEGRITY"):
            raise AssertionError("source scan accepted an altered checkpoint")
        scan_grants = 1
        while discovered["state"] == "suspended":
            discovered = kernel({"operation": "cognition.engineering.python.scan", "checkpoint": discovered["checkpoint"],
                "grant": {"steps": 32, "memoryBytes": 256 << 20}})
            scan_grants += 1
        evidence["nativeSourceDiscovery"] = {key: value for key, value in discovered.items() if key != "checkpoint"}
        evidence["nativeSourceDiscovery"]["renewedGrants"] = scan_grants
        evidence["nativeSourceDiscovery"]["resumedAfterMemoryAdmission"] = True
        evidence["nativeSourceDiscovery"]["alteredCheckpointRejected"] = True
        evidence["nativeSourceDiscovery"]["untrustedPayloadCannotGrantContinuationAuthority"] = True
        targets = {}
        for admitted in discovered["admitted"]:
            operation = admitted["summary"]["generatedOperation"]
            if operation in ("map", "filter") and admitted["summary"]["bindingHazards"]:
                if operation in targets:
                    raise AssertionError("multiple native-discovered source targets need separate external behavioral challenges")
                targets[operation] = admitted["entry"]
        if set(targets) != {"map", "filter"}:
            raise AssertionError({"missingNativeSourceDiscovery": targets})
        for operation, exemplar in [("map", "Map"), ("filter", "Filter")]:
            entry = targets[operation]
            imported = kernel({"operation": "cognition.engineering.python.import", "source": current,
                "sourcePath": str(ORIGINAL.relative_to(ROOT)), "definitions": definitions(current), "entry": entry})
            learned = kernel({"operation": "cognition.engineering.python.import", "source": corpus_source,
                "sourcePath": str(CORPUS.relative_to(ROOT)), "definitions": definitions(corpus_source), "entry": exemplar})
            grammar = kernel({"operation": "cognition.engineering.acquire", "retainWholePrograms": True, "start": "object",
                "corpus": [{"sourceRoot": f"{CORPUS.relative_to(ROOT)}@{sha(corpus_source)}:{exemplar}", "program": learned["program"]}],
                "grant": {"steps": 4096, "memoryBytes": 256 << 20}})
            while grammar["state"] == "suspended":
                grammar = kernel({"operation": "cognition.engineering.acquire", "checkpoint": grammar["checkpoint"],
                    "grant": {"steps": 4096, "memoryBytes": 256 << 20}})
            contexts = ([{"indices": [2, 0], "coordinates": [10, 20, 30]}, {"indices": [3, 1, 3], "coordinates": [8, -5, 13, 21]},
                         {"indices": [], "coordinates": []}] if operation == "map" else
                        [{"values": [11, -7, 4, 2], "threshold": 3}, {"values": [-2, 3, 2, 9], "threshold": 2}, {"values": [], "threshold": -1}])
            fitting = [observation(operation, f"{entry}-fit-{i}", context) for i, context in enumerate(contexts)]
            fitting.append(observation(operation, f"{entry}-ordinary-binding", contexts[0], name="element"))
            request = {"operation": "cognition.engineering.repair", "program": imported["program"], "grammar": grammar["grammar"],
                "observations": fitting, "repairScope": ["/body"], "grant": {"steps": 20000, "executionSteps": 4096, "memoryBytes": 256 << 20}}
            result = kernel(request)
            grants = 1
            while result["state"] == "suspended":
                result = kernel({"operation": "cognition.engineering.resume", "checkpoint": result["checkpoint"], "grant": request["grant"]})
                grants += 1
                if grants % 10 == 0:
                    print(json.dumps({"entry": entry, "grants": grants, "progress": result["receipt"]}), flush=True)
            if result["state"] != "candidate":
                raise AssertionError({"entry": entry, "nativeSearch": result})
            candidate = result["candidate"]
            proposed = kernel({"operation": "cognition.engineering.python.emit", "source": current,
                "binding": imported["binding"], "program": candidate["program"]})
            function = isolated_function(proposed["replacementSource"], entry)
            original_function = isolated_function(current, entry)
            # Candidate frozen before independently generating any assessment.
            previous = next((case for case in replay["cases"] if case["entry"] == entry), None) if replay else None
            if previous and candidate["programDigest"] != previous["nativeCandidate"]["programDigest"]:
                raise AssertionError("replayed native construction changed its frozen program")
            seed = int(previous["independentChallengeSeed"]) if previous else secrets.randbits(128)
            rng = random.Random(seed)
            holdouts = []
            for index in range(48):
                count = rng.randrange(1, 15)
                if operation == "map":
                    values = [rng.randrange(-100000, 100000) for _ in range(count)]
                    context = {"coordinates": values, "indices": [rng.randrange(count) for _ in range(rng.randrange(0, 20))]}
                else:
                    context = {"values": [rng.randrange(-100000, 100000) for _ in range(count)], "threshold": rng.randrange(-100000, 100000)}
                holdouts.append(observation(operation, f"{entry}-heldout-{index}", context, partition="evaluation"))
                holdouts.append(observation(operation, f"{entry}-retention-{index}", context, partition="retention", name="element"))
            if operation == "map":
                holdouts.append(observation(operation, f"{entry}-identity-retention", {"indices": list(range(9)), "coordinates": list(range(100, 109))}, partition="retention"))
            if previous and holdouts != previous["qualificationCases"]:
                raise AssertionError("replayed independent cases differ from recorded evidence")
            assessment = kernel({"operation": "cognition.engineering.evaluate", "candidate": candidate, "cases": holdouts,
                "grant": {"steps": 4096, "executionSteps": 4096, "memoryBytes": 256 << 20}})
            while assessment["state"] == "suspended":
                assessment = kernel({"operation": "cognition.engineering.evaluate.resume", "checkpoint": assessment["checkpoint"],
                    "grant": {"steps": 4096, "executionSteps": 4096, "memoryBytes": 256 << 20}})
            if not assessment["passed"]:
                raise AssertionError(assessment)
            direct = []
            for case in fitting + holdouts:
                values = case["input"]
                expression = values["body" if operation == "map" else "predicate"]
                emitted = function(values["value"], values["name"], expression)
                lowered = kernel({"operation": "foundation.program.execute", "program": candidate["program"], "input": values})
                if emitted != lowered["result"]:
                    raise AssertionError("native-authored Python and native generator semantics differ")
                executed = kernel({"operation": "foundation.program.execute", "program": owned_body(emitted), "input": case["executionInput"]})
                if executed["result"] != case["output"]:
                    raise AssertionError({"directWP09Mismatch": case, "actual": executed})
                old = original_function(values["value"], values["name"], expression)
                baseline_reply = kernel.reply({"operation": "foundation.program.execute", "program": owned_body(old), "input": case["executionInput"]})
                baseline = {"result": baseline_reply["result"]["result"]} if baseline_reply.get("ok") else {"error": baseline_reply["error"]}
                improved = not baseline_reply.get("ok") or baseline["result"] != executed["result"]
                direct.append({"case": case["id"], "partition": case["partition"], "sourceRoot": case["sourceRoot"], "expected": case["output"],
                    "actual": executed["result"], "baseline": baseline, "improved": improved,
                    "retained": case["partition"] == "retention" and not improved, "nativeWork": executed["receipt"]["work"]})
            case_evidence = {"entry": entry, "exemplar": exemplar, "originalBinding": imported["binding"],
                "grammarSourceRoots": grammar["grammar"]["sourceDigests"], "nativeCandidate": candidate, "nativeSearchReceipt": result["receipt"],
                "sourcePatch": {k: v for k, v in proposed.items() if k != "replacementSource"}, "independentChallengeSeed": str(seed),
                "fitCases": fitting, "qualificationCases": holdouts,
                "assessment": {k: v for k, v in assessment.items() if k != "checkpoint"}, "directWP09": direct, "isolatedPythonCompiled": True,
                "candidateSourceAndNativeGeneratorAgree": True, "baselineFailures": sum(v["improved"] for v in direct), "allIndependentAndRetentionPassed": True}
            evidence["cases"].append(case_evidence)
            current = proposed["replacementSource"]
            args.candidate_source.parent.mkdir(parents=True, exist_ok=True)
            args.candidate_source.write_text(current)
            evidence["candidateSourceSha256"] = sha(current)
            save()
            print(json.dumps({"entry": entry, "nativeGeneratedPatch": True, "baselineFailures": case_evidence["baselineFailures"],
                "independentAndRetentionCases": len(holdouts), "allPassed": True}), flush=True)
        evidence["completed"] = True
        evidence["kernelCalls"] = kernel.calls
        evidence["integratedSourceSha256"] = sha(ORIGINAL.read_text())
        evidence["integratedSourceMatchesNativeCandidate"] = ORIGINAL.read_text() == current
        evidence["replayedFrozenEvidence"] = bool(replay)
        if args.require_integrated and not evidence["integratedSourceMatchesNativeCandidate"]:
            raise AssertionError("integrated source differs from independently verified native-generated bytes")
        if evidence["integratedSourceMatchesNativeCandidate"]:
            # A real downstream production emitter, not a harness-authored
            # replacement program. Only its explicit lexical context is bound
            # by this independent test. Baseline uses the immutable original
            # Python helper; the current emitter imports the corrected file.
            sys.path.insert(0, str(ROOT / "shared/asterion-files"))
            from asterion.owned import motion_verification_native as motion
            entry = "motion.verify.spatial-snapshot"
            pointer = "/fields/byDriver/entries/body/items/1/fields/pose/fields/value"
            def selected_expression(functions):
                expression = functions[entry]["body"]
                for component in pointer.split("/")[1:]:
                    expression = expression[int(component)] if isinstance(expression, list) else expression[component]
                return expression
            corrected_expression = selected_expression(motion.verification_functions())
            integrated_map = motion.map_
            try:
                motion.map_ = isolated_function(original, targets["map"])
                baseline_expression = selected_expression(motion.verification_functions())
            finally:
                motion.map_ = integrated_map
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
                after = kernel({"operation": "foundation.program.execute", "program": bound(corrected_expression), "input": actual_input})
                before = kernel.reply({"operation": "foundation.program.execute", "program": bound(baseline_expression), "input": actual_input})
                expected = oracle("map", context)
                if after["result"] != expected:
                    raise AssertionError({"actualProductionCallerMismatch": after, "context": context, "expected": expected})
                results.append({"input": actual_input, "expected": expected, "actual": after["result"], "baseline": before,
                    "improved": not before.get("ok") or before["result"]["result"] != expected})
            module_path = ROOT / "shared/asterion-files/asterion/owned/motion_verification_native.py"
            evidence["actualProductionCaller"] = {"sourcePath": str(module_path.relative_to(ROOT)), "sourceSha256": sha(module_path.read_text()),
                "function": entry, "exactSourceExpressionPointer": pointer, "baselineExpression": baseline_expression,
                "integratedExpression": corrected_expression, "independentContexts": results, "allPassed": True,
                "scope": "actual emitted coordinate-selection subtree with externally supplied lexical context; full spatial verification unqualified"}
            evidence["kernelCalls"] = kernel.calls
        save()
    except Exception as error:
        evidence["completed"] = False
        evidence["error"] = str(error)
        save()
        raise
    finally:
        kernel.close()

if __name__ == "__main__":
    main()
