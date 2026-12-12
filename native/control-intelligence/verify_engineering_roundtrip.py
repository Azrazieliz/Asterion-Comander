#!/usr/bin/env python3
"""Independent original-source and generated-source semantic qualification.

External: generic CPython syntax, exact source selection, behavior oracle and
unfamiliar inputs. Native: semantic lowering, dependency resolution, source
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
    grant = {"steps": 100000, "primitiveWork": 10000000, "memoryBytes": 512 << 20}
    result = kernel({"operation": "cognition.program.run", "program": program, "input": inputs, "grant": grant})
    grants, previous = 1, 0
    while result["state"] == "suspended":
        progress = result["receipt"]["totalSteps"]
        if progress <= previous:
            raise RuntimeError(f"no progress under admitted execution grant: {result.get('blocker')}")
        previous = progress
        result = kernel({"operation": "cognition.program.resume", "checkpoint": result["checkpoint"], "grant": grant})
        grants += 1
    if result["state"] != "completed":
        raise RuntimeError(result)
    return result["result"], {"grants": grants, **result["receipt"]}

def bound_input(kernel, binding, formals):
    return kernel({"operation": "cognition.engineering.python.arguments", "binding": binding, "formals": formals})["input"]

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
    kernel = Kernel(args.kernel.resolve(), host_continuation=True)
    started = time.monotonic()
    source = subprocess.check_output(["git", "show", f"{BASE}:{RELATIVE}"], cwd=ROOT, text=True)
    report = {"schema": "asterion.control.pro02-engineering-source-qualification/1", "baselineCommit": BASE, "sourcePath": RELATIVE,
        "sourceSha256": sha(source), "kernelSha256": sha(args.kernel.read_bytes()), "sourceHead": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "actualWorkingTreeChanged": subprocess.check_output(["git", "status", "--porcelain"], cwd=ROOT, text=True) != "", "cases": [], "historicalGeneratedSource": [],
        "attribution": {"external": ["compiler implementation", "generic CPython syntax", "source selection", "independent CPython oracle", "post-implementation unfamiliar inputs"], "native": ["semantic lowering of exact original function syntax", "lexical and cross-function call binding", "native source emission", "reimported native execution"], "nativeCompilerInventionClaimed": False},
        "qualifierSha256": sha(Path(__file__).read_bytes()), "generalEngineeringQualified": False, "generalSelfEvolutionQualified": False, "androidExecuted": False}
    try:
        parsed = definitions(source)
        scan = kernel({"operation": "cognition.engineering.python.scan", "source": source, "sourcePath": RELATIVE, "definitions": parsed, "grant": {"steps": 3, "memoryBytes": 256 << 20}})
        while not scan["complete"]:
            if scan["blocker"]["kind"] != "renewable-function-grant":
                raise RuntimeError(scan["blocker"])
            scan = kernel({"operation": "cognition.engineering.python.scan", "checkpoint": scan["checkpoint"], "grant": {"steps": 3, "memoryBytes": 256 << 20}})
        report["originalSourceScan"] = {"provided": len(parsed), "admitted": [v["entry"] for v in scan["admitted"]], "unresolved": scan["unresolved"], "receipt": scan["receipt"], "pro01Admitted": 11, "pro01Unresolved": 13}
        namespace = isolated(source)
        inputs = original_inputs()
        for row in scan["admitted"]:
            entry = row["entry"]
            item = {"entry": entry, "inputsAvailable": len(inputs.get(entry, [])), "passed": 0, "failed": 0, "outcomes": []}
            report["cases"].append(item)
            try:
                imported = kernel({"operation": "cognition.engineering.python.import", "source": source, "sourcePath": RELATIVE, "definitions": parsed, "entry": entry})
                emitted = kernel({"operation": "cognition.engineering.python.emit", "source": source, "binding": imported["binding"], "program": imported["program"]})
                generated = emitted["replacementSource"]
                restored = kernel({"operation": "cognition.engineering.python.import", "source": generated, "sourcePath": RELATIVE, "definitions": definitions(generated), "entry": entry})
                generated_namespace = isolated(generated)
                item.update({"importedProgramDigest": imported["binding"]["programDigest"], "emittedSourceSha256": sha(generated), "reimportedProgramDigest": restored["binding"]["programDigest"]})
                for index, inp in enumerate(inputs.get(entry, [])):
                    expected = invoke(namespace[entry], inp)
                    native_input = bound_input(kernel, imported["binding"], inp)
                    restored_input = bound_input(kernel, restored["binding"], inp)
                    actual, receipt = execute(kernel, imported["program"], native_input)
                    reimported, restored_receipt = execute(kernel, restored["program"], restored_input)
                    emitted_actual = invoke(generated_namespace[entry], inp)
                    matched = all(canonical(value) == canonical(expected) for value in (actual, reimported, emitted_actual))
                    item["passed" if matched else "failed"] += 1
                    item["outcomes"].append({"index": index, "input": inp, "expected": expected, "native": actual, "emittedPython": emitted_actual, "reimportedNative": reimported, "matched": matched, "nativeSteps": receipt["totalSteps"], "reimportedSteps": restored_receipt["totalSteps"]})
            except Exception as error:
                item["error"] = str(error)
                item["failed"] += item["inputsAvailable"] - item["passed"] - item["failed"]
        # The frozen Pro01 source/outputs are not used to fit a new source model.
        retained = json.loads((ROOT / "native/control-intelligence/evidence/engineering/source-binder-hygiene.json").read_text())
        corrected = (ROOT / "shared/asterion-files/asterion/owned/resolver_native.py").read_text()
        namespace = isolated(corrected)
        for historical in retained["cases"]:
            entry = historical["entry"]
            cases = historical["priorRetentionCases"] + historical["freshScopeCases"] + [historical["captureFitCase"]]
            item = {"entry": entry, "sourceSha256": sha(corrected), "provided": len(cases), "passed": 0, "failed": 0, "outcomes": []}
            report["historicalGeneratedSource"].append(item)
            try:
                imported = kernel({"operation": "cognition.engineering.python.import", "source": corrected, "sourcePath": RELATIVE, "definitions": definitions(corrected), "entry": entry})
                item["recognizedRuntimeHelpers"] = len(imported.get("recognizedCompilerRuntime", {}))
                item["programDigest"] = imported["binding"]["programDigest"]
                for case in cases:
                    inp = case["input"]
                    expected = invoke(namespace[entry], inp)
                    actual, receipt = execute(kernel, imported["program"], inp)
                    matched = canonical(actual) == canonical(expected)
                    item["passed" if matched else "failed"] += 1
                    item["outcomes"].append({"id": case["id"], "inputSha256": sha(canonical(inp)), "expectedSha256": sha(canonical(expected)), "actualSha256": sha(canonical(actual)), "matched": matched, "nativeSteps": receipt["totalSteps"]})
            except Exception as error:
                item["error"] = str(error)
                item["failed"] += item["provided"] - item["passed"] - item["failed"]
        report["summary"] = {"originalFunctions": len(parsed), "sourceAdmitted": len(scan["admitted"]), "sourceUnresolved": len(scan["unresolved"]),
            "inputCasesProvided": sum(map(len, inputs.values())), "unsupportedInputCases": sum(len(inputs.get(v["entry"], [])) for v in scan["unresolved"]),
            "differentialInputs": sum(v["inputsAvailable"] for v in report["cases"]), "differentialPassed": sum(v["passed"] for v in report["cases"]), "differentialFailed": sum(v["failed"] for v in report["cases"]),
            "historicalConstructorPassed": sum(v["passed"] for v in report["historicalGeneratedSource"]), "historicalConstructorFailed": sum(v["failed"] for v in report["historicalGeneratedSource"]),
            "errors": sum("error" in v for v in report["cases"] + report["historicalGeneratedSource"])}
        report["completed"] = True
    finally:
        report["kernelCalls"] = kernel.calls
        report["elapsedSeconds"] = time.monotonic() - started
        kernel.close()
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps(report.get("summary", {"completed": False})))
    return 0 if report.get("summary", {}).get("errors") == 0 and not report["summary"]["differentialFailed"] and not report["summary"]["historicalConstructorFailed"] else 1
if __name__ == "__main__":
    raise SystemExit(main())
