#!/usr/bin/env python3
"""Independent original-source and generated-source semantic qualification.

External: generic CPython syntax, exact source selection, behavior oracle and
deterministic conformance/regression inputs. Native: semantic lowering, dependency resolution, source
reconstruction and execution of ordinary WP09 programs. This is compiler and
source-understanding evidence, not autonomous invention of the compiler.
"""
from __future__ import annotations
import argparse, ast, builtins, hashlib, inspect, json, random, subprocess, time
from pathlib import Path
from verify_engineering_source import Kernel, definitions, ROOT
BASE = "0fdb60ae13975f1c1f4b2d9d5e711a82123082fe"
RELATIVE = "asterion/owned/resolver_native.py"

def sha(value):
    return hashlib.sha256(value if isinstance(value, bytes) else value.encode()).hexdigest()

def canonical(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, allow_nan=False, separators=(",", ":"))

def account_input_repetition(report):
    original_rows = []
    historical_rows = []
    for row in report.get("cases", []):
        observations = row.get("outcomes", [])
        distinct = len({canonical(value["input"]) for value in observations})
        original_rows.append({"entry": row["entry"], "executions": len(observations),
            "distinctInputs": distinct, "repeatedInputExecutions": len(observations) - distinct})
    for row in report.get("historicalGeneratedSource", []):
        observations = row.get("outcomes", [])
        distinct = len({value["inputSha256"] for value in observations})
        historical_rows.append({"entry": row["entry"], "executions": len(observations),
            "distinctInputs": distinct, "repeatedInputExecutions": len(observations) - distinct})
    report["inputAccounting"] = {"identity": "entry plus exact JSON input; historical inputs use retained SHA-256 of exact canonical JSON",
        "allOutcomesRetained": True, "repeatedExecutionsAreNotAdditionalDistinctCases": True,
        "originalFunctions": original_rows, "historicalConstructors": historical_rows}
    report["summary"].update({
        "differentialDistinctEntryInputPairs": sum(row["distinctInputs"] for row in original_rows),
        "differentialRepeatedInputExecutions": sum(row["repeatedInputExecutions"] for row in original_rows),
        "historicalDistinctEntryInputPairs": sum(row["distinctInputs"] for row in historical_rows),
        "historicalRepeatedInputExecutions": sum(row["repeatedInputExecutions"] for row in historical_rows)})

def isolated(source):
    selected = [n for n in ast.parse(source).body if isinstance(n, ast.FunctionDef)]
    # Only definitions are installed. No original top-level imports or code run.
    for node in selected:
        if node.decorator_list:
            raise AssertionError("No decorated original functions in this evaluator")
        for default in node.args.defaults + [x for x in node.args.kw_defaults if x is not None]:
            try:
                ast.literal_eval(default)
            except (ValueError, TypeError) as error:
                raise AssertionError("Nonliteral definition-time expression") from error
    allowed = ("list", "tuple", "dict", "len", "type", "bool", "str", "int", "float", "abs", "all", "sorted", "enumerate", "range", "TypeError", "ValueError", "KeyError")
    namespace = {"__builtins__": {n: getattr(builtins, n) for n in allowed}}
    code = compile(ast.fix_missing_locations(ast.Module(body=selected, type_ignores=[])), "independent-source-oracle", "exec")
    exec(code, namespace)
    return namespace

def invoke(function, inputs):
    positional, keywords = [], {}
    for parameter in inspect.signature(function).parameters.values():
        value = inputs.get(parameter.name, parameter.default)
        if value is inspect.Parameter.empty:
            raise AssertionError(f"missing oracle formal: {parameter.name}")
        if parameter.kind in (parameter.POSITIONAL_ONLY, parameter.POSITIONAL_OR_KEYWORD):
            positional.append(value)
        elif parameter.kind == parameter.VAR_POSITIONAL:
            positional.extend(inputs.get(parameter.name, []))
        elif parameter.kind == parameter.KEYWORD_ONLY:
            keywords[parameter.name] = value
        elif parameter.kind == parameter.VAR_KEYWORD:
            keywords.update(inputs.get(parameter.name, {}))
    return function(*positional, **keywords)

def execute(kernel, program, inputs):
    # Physical grants keep long constructors observable and their committed
    # computation recoverable. They do not impose a lifetime computation cap.
    grant = {"steps": 2048, "primitiveWork": 1000000, "memoryBytes": 512 << 20}
    result = kernel({"operation": "cognition.program.run", "program": program, "input": inputs, "grant": grant})
    grants, previous = 1, 0
    while result["state"] == "suspended":
        progress = result["receipt"]["totalSteps"]
        blocker = result.get("blocker", {})
        increased = False
        if blocker.get("kind") == "primitive-grant":
            requested = blocker.get("requestedPrimitiveWork", blocker.get("minimumPrimitiveWork", 0))
            if requested > grant["primitiveWork"]:
                grant["primitiveWork"] = requested
                increased = True
        elif blocker.get("kind") != "renewable-step-grant":
            raise RuntimeError({"actualResourceBoundary": blocker, "receipt": result["receipt"], "checkpointPreservedByRecordedKernel": hasattr(kernel, "record")})
        if progress <= previous and not increased:
            raise RuntimeError(f"no progress under admitted execution grant: {result.get('blocker')}")
        previous = progress
        result = kernel({"operation": "cognition.program.resume", "checkpoint": result["checkpoint"], "grant": grant})
        grants += 1
    if result["state"] != "completed":
        raise RuntimeError(result)
    return result["result"], {"grants": grants, **result["receipt"]}

def bound_input(kernel, binding, formals):
    return kernel({"operation": "cognition.engineering.python.arguments", "binding": binding, "formals": formals})["input"]

def durable_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_name(path.name + ".writing")
    temporary.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n")
    temporary.replace(path)

class RecordedKernel(Kernel):
    """External evaluator journal; native continuation state is kept verbatim."""
    def __init__(self, path, output):
        super().__init__(path, host_continuation=True)
        self.output = output
        output.parent.mkdir(parents=True, exist_ok=True)
        self.events = output.with_suffix(".events.jsonl")
        self.events.write_text("")
        self.context = {}
    def record(self, value):
        with self.events.open("a") as stream:
            stream.write(json.dumps({"elapsedMonotonic": time.monotonic(), **self.context, **value}, ensure_ascii=False) + "\n")
            stream.flush()
    def __call__(self, request):
        event = {"call": self.calls + 1, "operation": request["operation"], "entry": request.get("entry")}
        self.record({**event, "phase": "start"})
        start = time.monotonic()
        result = super().__call__(request)
        seconds = time.monotonic() - start
        if result.get("state") == "suspended" and "checkpoint" in result:
            durable_json(self.output.with_suffix(".checkpoint.json"), {"requestOperation": request["operation"], "context": self.context, "checkpoint": result["checkpoint"], "receipt": result.get("receipt"), "blocker": result.get("blocker")})
        self.record({**event, "phase": "returned", "seconds": seconds, "state": result.get("state"), "receipt": result.get("receipt"), "blocker": result.get("blocker")})
        return result

def original_inputs(seed=12022026):
    rng = random.Random(seed)
    rows = {name: [] for name in ("const", "var", "record", "array", "get", "at", "bind", "call", "compare", "branch", "map_", "filter_", "get_or", "concat", "merge", "unique", "require", "function", "schema_object", "schema_const", "native_role", "resolver_contract", "request_program", "normalize_catalog")}
    for i in range(10):
        value = [None, False, 0, "", {"é/~": [True, 7]}, [3, 1, 3], 2 ** 53 + 1, "λ/名", rng.randrange(-100000, 100000), []][i]
        atom = {"op": "const", "value": value}
        var = {"op": "var", "name": f"caller-{i}"}
        fields = {"first": atom, "other": var}
        data = {
            "const": {"value": value}, "var": {"name": f"name-{i}-é"}, "record": {"fields": fields}, "array": {"items": [atom, var]},
            "at": {"value": atom, "key": var}, "bind": {"bindings": [[f"first-{i}", atom], [f"other-{i}", var]], "body": var},
            "call": {"name": f"owned:{i}", "args": [atom, var]}, "compare": {"operator": ["eq", "ne", "lt", "le", "gt", "ge", "in", "eq", "lt", "ne"][i], "left": atom, "right": var},
            "branch": {"condition": atom, "yes": var, "no": value}, "map_": {"value": atom, "name": f"item-{i}", "body": var},
            "filter_": {"value": atom, "name": f"item-{i}", "predicate": var}, "get_or": {"value": atom, "path": f"/field-{i}", "fallback": var},
            "concat": {"args": [atom, var]}, "merge": {"args": [atom, var]}, "unique": {"value": atom},
            "require": {"condition": atom, "value": var, "code": f"E_CASE_{i}"}, "function": {"parameters": [f"argument-{i}"], "body": atom},
            "schema_object": {"fields": fields}, "schema_const": {"value": atom}, "native_role": {"semantic_id": f"meaning:{i}", "native_type": f"type:{i}"},
            "resolver_contract": {"decoder": i % 2 == 0},
            "get": {"value": atom, "path": f"/field-{i}", **({"default": value} if i % 3 else {})},
            "request_program": {"namespace": f"namespace:{i}:λ/名", "catalog_id": f"actual:catalog:{i}", "decoder_id": f"actual:decoder:{i}"},
            "normalize_catalog": {"catalog": {"namespace": f"namespace:{i}", "query_limit": 3+i, "max_query_depth": 2, "max_patch_changes": 1, "permitted_effects": [], "retention": {}, "records": {"objects": [{"id": f"actual:{i}"}]}}, "namespace": f"namespace:{i}", "records": {"objects": {f"actual:{i}": {"id": f"actual:{i}"}}, "assertions": {}, "relations": {}, "mechanisms": {}}}}
        for name, inputs in data.items():
            rows[name].append(inputs)
    return rows

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--kernel", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    kernel = RecordedKernel(args.kernel.resolve(), args.output)
    started = time.monotonic()
    source = subprocess.check_output(["git", "show", f"{BASE}:{RELATIVE}"], cwd=ROOT, text=True)
    report = {"schema": "asterion.control.pro02-engineering-source-qualification/1", "baselineCommit": BASE, "sourcePath": RELATIVE,
        "sourceSha256": sha(source), "kernelSha256": sha(args.kernel.read_bytes()), "sourceHead": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "actualWorkingTreeChanged": subprocess.check_output(["git", "status", "--porcelain"], cwd=ROOT, text=True) != "", "cases": [], "historicalGeneratedSource": [],
        "attribution": {"external": ["compiler implementation", "generic CPython syntax", "source selection", "independent CPython oracle", "deterministic conformance/regression inputs"], "native": ["semantic lowering of exact original function syntax", "lexical and cross-function call binding", "native source emission", "reimported native execution"], "nativeCompilerInventionClaimed": False},
        "qualifierSha256": sha(Path(__file__).read_bytes()), "completed": False, "generalEngineeringQualified": False, "generalSelfEvolutionQualified": False, "androidExecuted": False}
    calls = {"kernelSha256": report["kernelSha256"], "firstCaseRawCalls": {}}
    inputs = original_inputs()
    report["suppliedInputCounts"] = {name: len(rows) for name, rows in inputs.items()}
    def persist():
        report["kernelCalls"] = kernel.calls
        report["elapsedSeconds"] = time.monotonic() - started
        durable_json(args.output, report)
    persist()
    try:
        parsed = definitions(source)
        scan = kernel({"operation": "cognition.engineering.python.scan", "source": source, "sourcePath": RELATIVE, "definitions": parsed, "grant": {"steps": 3, "memoryBytes": 256 << 20}})
        while not scan["complete"]:
            if scan["blocker"]["kind"] != "renewable-function-grant":
                raise RuntimeError(scan["blocker"])
            scan = kernel({"operation": "cognition.engineering.python.scan", "checkpoint": scan["checkpoint"], "grant": {"steps": 3, "memoryBytes": 256 << 20}})
        report["originalSourceScan"] = {"provided": len(parsed), "admitted": [v["entry"] for v in scan["admitted"]], "unresolved": scan["unresolved"], "receipt": scan["receipt"], "pro01Admitted": 11, "pro01Unresolved": 13}
        namespace = isolated(source)
        persist()
        for row in scan["admitted"]:
            entry = row["entry"]
            item = {"entry": entry, "inputsAvailable": len(inputs.get(entry, [])), "passed": 0, "failed": 0, "outcomes": []}
            report["cases"].append(item)
            kernel.context = {"caseEntry": entry, "stage": "source-preparation"}
            persist()
            try:
                imported = kernel({"operation": "cognition.engineering.python.import", "source": source, "sourcePath": RELATIVE, "definitions": parsed, "entry": entry})
                emitted = kernel({"operation": "cognition.engineering.python.emit", "source": source, "binding": imported["binding"], "program": imported["program"]})
                generated = emitted["replacementSource"]
                restored = kernel({"operation": "cognition.engineering.python.import", "source": generated, "sourcePath": RELATIVE, "definitions": definitions(generated), "entry": entry})
                generated_namespace = isolated(generated)
                item.update({"importedProgramDigest": imported["binding"]["programDigest"], "emittedSourceSha256": sha(generated), "reimportedProgramDigest": restored["binding"]["programDigest"]})
                for index, inp in enumerate(inputs.get(entry, [])):
                    kernel.context = {"caseEntry": entry, "caseIndex": index, "stage": "argument-binding"}
                    report["activeCase"] = kernel.context.copy()
                    persist()
                    expected = invoke(namespace[entry], inp)
                    native_input = bound_input(kernel, imported["binding"], inp)
                    restored_input = bound_input(kernel, restored["binding"], inp)
                    if index == 0:
                        physical_grant = {"steps": 2048, "primitiveWork": 1000000, "memoryBytes": 512 << 20}
                        calls["firstCaseRawCalls"][entry] = {"original": {"operation": "cognition.program.run", "program": imported["program"], "input": native_input, "grant": physical_grant}, "reimported": {"operation": "cognition.program.run", "program": restored["program"], "input": restored_input, "grant": physical_grant}}
                        durable_json(args.output.with_suffix(".calls.json"), calls)
                    kernel.context["stage"] = "original-native"
                    actual, receipt = execute(kernel, imported["program"], native_input)
                    kernel.context["stage"] = "reimported-native"
                    reimported, restored_receipt = execute(kernel, restored["program"], restored_input)
                    emitted_actual = invoke(generated_namespace[entry], inp)
                    matched = all(canonical(value) == canonical(expected) for value in (actual, reimported, emitted_actual))
                    item["passed" if matched else "failed"] += 1
                    item["outcomes"].append({"index": index, "input": inp, "expected": expected, "native": actual, "emittedPython": emitted_actual, "reimportedNative": reimported, "matched": matched, "nativeSteps": receipt["totalSteps"], "reimportedSteps": restored_receipt["totalSteps"]})
                    persist()
            except Exception as error:
                item["error"] = str(error)
                item["failed"] += item["inputsAvailable"] - item["passed"] - item["failed"]
                persist()
        # The frozen Pro01 source/outputs are not used to fit a new source model.
        retained = json.loads((ROOT / "native/control-intelligence/evidence/engineering/source-binder-hygiene.json").read_text())
        corrected = (ROOT / "shared/asterion-files/asterion/owned/resolver_native.py").read_text()
        namespace = isolated(corrected)
        for historical in retained["cases"]:
            entry = historical["entry"]
            cases = historical["priorRetentionCases"] + historical["freshScopeCases"] + [historical["captureFitCase"]]
            item = {"entry": entry, "sourceSha256": sha(corrected), "provided": len(cases), "passed": 0, "failed": 0, "outcomes": []}
            report["historicalGeneratedSource"].append(item)
            kernel.context = {"caseEntry": entry, "stage": "historical-source-preparation"}
            persist()
            try:
                imported = kernel({"operation": "cognition.engineering.python.import", "source": corrected, "sourcePath": RELATIVE, "definitions": definitions(corrected), "entry": entry})
                item["recognizedRuntimeHelpers"] = len(imported.get("recognizedCompilerRuntime", {}))
                item["programDigest"] = imported["binding"]["programDigest"]
                for case in cases:
                    kernel.context = {"caseEntry": entry, "caseId": case["id"], "stage": "historical-native"}
                    report["activeCase"] = kernel.context.copy()
                    inp = case["input"]
                    expected = invoke(namespace[entry], inp)
                    actual, receipt = execute(kernel, imported["program"], inp)
                    matched = canonical(actual) == canonical(expected)
                    item["passed" if matched else "failed"] += 1
                    item["outcomes"].append({"id": case["id"], "inputSha256": sha(canonical(inp)), "expectedSha256": sha(canonical(expected)), "actualSha256": sha(canonical(actual)), "matched": matched, "nativeSteps": receipt["totalSteps"]})
                    persist()
            except Exception as error:
                item["error"] = str(error)
                item["failed"] += item["provided"] - item["passed"] - item["failed"]
                persist()
        report["summary"] = {"originalFunctions": len(parsed), "sourceAdmitted": len(scan["admitted"]), "sourceUnresolved": len(scan["unresolved"]),
            "inputCasesProvided": sum(map(len, inputs.values())), "unsupportedInputCases": sum(len(inputs.get(v["entry"], [])) for v in scan["unresolved"]),
            "differentialInputs": sum(v["inputsAvailable"] for v in report["cases"]), "differentialPassed": sum(v["passed"] for v in report["cases"]), "differentialFailed": sum(v["failed"] for v in report["cases"]),
            "historicalConstructorPassed": sum(v["passed"] for v in report["historicalGeneratedSource"]), "historicalConstructorFailed": sum(v["failed"] for v in report["historicalGeneratedSource"]),
            "errors": sum("error" in v for v in report["cases"] + report["historicalGeneratedSource"])}
        account_input_repetition(report)
        report["completed"] = True
        report.pop("activeCase", None)
    finally:
        report["kernelCalls"] = kernel.calls
        report["elapsedSeconds"] = time.monotonic() - started
        kernel.close()
        persist()
    print(json.dumps(report.get("summary", {"completed": False})))
    return 0 if report.get("summary", {}).get("errors") == 0 and not report["summary"]["differentialFailed"] and not report["summary"]["historicalConstructorFailed"] else 1
if __name__ == "__main__":
    raise SystemExit(main())
