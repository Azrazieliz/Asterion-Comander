#!/usr/bin/env python3
"""Independent execution of real original cross-module constructor closures.

External: exact source selection, generic CPython syntax and independent Python
oracle. Native: lexical dependency resolution, semantic lowering, construction
of actual WP09 terms, and their execution. No external solver supplies a term.
"""
from __future__ import annotations
import argparse, ast, json, random, subprocess, time
from pathlib import Path
from verify_engineering_source import Kernel, ROOT, syntax
from verify_engineering_roundtrip import BASE, canonical, execute, isolated, sha

MODULES = ("resolver_native", "production_native", "construction_native")

def program(body):
    return {"schema": "asterion.program/1", "numericPolicy": "strict-reference-v1", "functions": {}, "body": body}

def load_sources():
    sources, namespaces, snapshots = {}, {}, []
    for name in MODULES:
        path = f"asterion/owned/{name}.py"
        source = subprocess.check_output(["git", "show", f"{BASE}:{path}"], cwd=ROOT, text=True)
        sources[name] = source
        namespaces[name] = isolated(source)
        snapshots.append({"path": path, "module": f"asterion.owned.{name}", "source": source, "sha256": sha(source), "syntax": syntax(ast.parse(source))})
    # Install only explicitly imported functions from the supplied original
    # source modules. Unrelated packages and module initializers never run.
    for name in MODULES:
        for declaration in ast.parse(sources[name]).body:
            if isinstance(declaration, ast.ImportFrom) and declaration.level == 1 and declaration.module in namespaces:
                for imported in declaration.names:
                    namespaces[name][imported.asname or imported.name] = namespaces[declaration.module][imported.name]
    return sources, namespaces, snapshots

def cases():
    rng = random.Random(2026121202)
    result = {name: [] for name in ("flat", "kind_is", "range_", "all_")}
    for index in range(24):
        rows = [[rng.randrange(-25, 26), index], [], [None, "名/é", False]][: index % 4]
        if index % 5 == 0:
            rows += [[]]
        result["flat"].append(({"value": {"op": "input", "path": "/rows"}}, {"rows": rows}, [v for row in rows for v in row]))
        value = [None, True, 9, 2.5, "λ", [], {}][index % 7]
        kind = ["null", "boolean", "integer", "number", "string", "array", "object"][(index // 7 + index) % 7]
        matches = {"null": value is None, "boolean": type(value) is bool, "integer": type(value) is int,
                   "number": type(value) in (int, float), "string": type(value) is str, "array": type(value) is list, "object": type(value) is dict}[kind]
        result["kind_is"].append(({"value": {"op": "input", "path": "/value"}, "kind": kind}, {"value": value}, matches))
        result["range_"].append(({"count": {"op": "input", "path": "/count"}}, {"count": index}, list(range(index))))
        values = [rng.randrange(-20, 21) for _ in range(index % 7)]
        minimum = rng.randrange(-8, 9)
        predicate = {"op": "compare", "operator": "gt", "numeric": "exact-real", "args": [{"op": "var", "name": "original_item"}, {"op": "const", "value": minimum}]}
        result["all_"].append(({"value": {"op": "input", "path": "/values"}, "name": "original_item", "predicate": predicate}, {"values": values}, all(v > minimum for v in values)))
    return result

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--kernel", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    kernel = Kernel(args.kernel.resolve(), host_continuation=True)
    start = time.monotonic()
    sources, namespaces, files = load_sources()
    report = {"schema": "asterion.control.pro02-engineering-repository-qualification/1", "sourceRevision": BASE,
        "kernelSha256": sha(args.kernel.read_bytes()), "qualifierSha256": sha(Path(__file__).read_bytes()),
        "sourceHeadAtRun": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "sourceUnits": [{key: row[key] for key in ("path", "module", "sha256")} for row in files],
        "attribution": {"external": ["compiler implementation", "original source selection", "generic CPython syntax", "independent Python oracle", "deterministic conformance/regression inputs"], "native": ["cross-module lexical dependency resolution", "executable source lowering", "construction of ordinary WP09 programs", "execution of constructed programs"]},
        "cases": [], "generalRepositoryComprehensionQualified": False, "nativeCompilerInventionClaimed": False,
        "moduleInitializersExecuted": False, "optionalExternalPackagesImported": False, "androidExecuted": False}
    try:
        for entry, rows in cases().items():
            record = {"entry": entry, "provided": len(rows), "passed": 0, "failed": 0, "outcomes": []}
            report["cases"].append(record)
            try:
                linked = kernel({"operation": "cognition.engineering.repository.import", "snapshot": {"repositoryId": "asterion-files/original", "revision": BASE, "files": files}, "entry": {"module": "asterion.owned.construction_native", "symbol": entry}, "grant": {"memoryBytes": 512 << 20}})
                record.update({key: linked.get(key) for key in ("snapshotDigest", "closureDigest", "sourceClosure", "resolvedSymbols", "providedSourceUnits", "semanticallyReachedSourceUnits", "programDigest")})
                for index, (constructor_inputs, execution_input, expected) in enumerate(rows):
                    python_term = namespaces["construction_native"][entry](**constructor_inputs)
                    native_term, construction_receipt = execute(kernel, linked["program"], constructor_inputs)
                    native_result, execution_receipt = execute(kernel, program(native_term), execution_input)
                    python_result, _ = execute(kernel, program(python_term), execution_input)
                    matched = canonical(native_term) == canonical(python_term) and canonical(native_result) == canonical(expected) and canonical(python_result) == canonical(expected)
                    record["passed" if matched else "failed"] += 1
                    record["outcomes"].append({"index": index, "constructorInput": constructor_inputs, "executionInput": execution_input, "expected": expected,
                        "actual": native_result, "nativeTermSha256": sha(canonical(native_term)), "pythonTermSha256": sha(canonical(python_term)), "matched": matched,
                        "constructionSteps": construction_receipt["totalSteps"], "executionSteps": execution_receipt["totalSteps"]})
            except Exception as error:
                record["error"] = str(error)
                record["failed"] += record["provided"] - record["passed"] - record["failed"]
        for row in report["cases"]:
            row["distinctInputPairs"] = len({canonical([value["constructorInput"], value["executionInput"]]) for value in row["outcomes"]})
            row["repeatedInputExecutions"] = len(row["outcomes"]) - row["distinctInputPairs"]
        report["summary"] = {"entries": len(report["cases"]), "provided": sum(v["provided"] for v in report["cases"]), "passed": sum(v["passed"] for v in report["cases"]), "failed": sum(v["failed"] for v in report["cases"]), "errors": sum("error" in v for v in report["cases"]),
            "distinctEntryInputPairs": sum(v["distinctInputPairs"] for v in report["cases"]), "repeatedInputExecutions": sum(v["repeatedInputExecutions"] for v in report["cases"])}
    finally:
        report["elapsedSeconds"] = time.monotonic() - start
        report["kernelCalls"] = kernel.calls
        kernel.close()
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    print(json.dumps(report.get("summary", {"complete": False})))
    summary = report.get("summary", {})
    return 0 if summary.get("failed") == 0 and summary.get("errors") == 0 and summary.get("passed") == summary.get("provided") and summary.get("provided", 0) > 0 else 1

if __name__ == "__main__":
    raise SystemExit(main())
