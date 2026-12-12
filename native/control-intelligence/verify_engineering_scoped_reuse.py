#!/usr/bin/env python3
"""Reconstruct an actual original procedure through acquired binding holes.

This is source-derived reconstruction and reuse. The original source already
contains the flattening procedure; no algorithmic invention is claimed. Native
Control imports its cross-file constructor, extracts typed productions without
retaining a complete-procedure production, searches scoped compositions from
fit observations, and executes source-disjoint independent cases.
"""
from __future__ import annotations
import argparse, gzip, json, random, time
from pathlib import Path
from verify_engineering_repository import load_sources, program
from verify_engineering_roundtrip import BASE, RecordedKernel, canonical, durable_json, execute, sha

def holes(value):
    if isinstance(value, dict):
        if "$hole" in value:
            yield value
        elif value.get("op") != "const":
            for key, child in value.items():
                if key != "pattern":
                    yield from holes(child)
    elif isinstance(value, list):
        for child in value:
            yield from holes(child)

def operations(value):
    if isinstance(value, dict):
        if "op" in value:
            yield value["op"]
        if value.get("op") != "const":
            for key, child in value.items():
                if key != "pattern":
                    yield from operations(child)
    elif isinstance(value, list):
        for child in value:
            yield from operations(child)

def observation(identity, rows, partition):
    return {"id": identity, "sourceRoot": f"{partition}:original-flat-reuse:{identity}", "input": {"rows": rows},
            "output": [value for row in rows for value in row], "partition": partition}

def independent_cases():
    # These are generated only after the native candidate is frozen. The
    # candidate receives each input, never these expected outputs or this code.
    rows = [[], [[]], [[None], [False, True]], [["λ", "名"], [], ["é", "\u0340", "\u0300"]],
            [[1, 2], [[3]], []], [[{"a": [1]}], [{"b": 2}, None]]]
    rng = random.Random(202612120203)
    values = [None, False, True, 0, -7, 2 ** 53 + 1, "λ/名", {"nested": [1, None]}, [3, 4]]
    rows += [[[rng.choice(values) for _ in range(rng.randrange(5))] for _ in range(count)] for count in (1, 3, 7, 16, 33, 64)]
    return [observation(f"independent-{index}", value, "evaluation") for index, value in enumerate(rows)]

def renew(reason, grant):
    kind = reason.get("kind")
    if kind == "execution-grant":
        return renew(reason.get("detail", {}), grant)
    if kind in ("work-grant", "renewable-step-grant", "renewable-function-grant") or kind is None:
        return
    if kind == "primitive-grant":
        work = reason.get("requestedPrimitiveWork", reason.get("minimumPrimitiveWork", 0))
        if work > grant["primitiveWork"]:
            grant["primitiveWork"] = work
            return
    raise RuntimeError({"actualBoundary": reason, "nativeCheckpointRetained": True})

def evidence_bytes(path):
    actual = path if path.exists() else path.with_name(path.name + ".gz")
    encoded = actual.read_bytes()
    decoded = gzip.decompress(encoded) if actual.suffix == ".gz" else encoded
    return decoded, {"path": actual.name, "sha256": sha(encoded), "uncompressedSha256": sha(decoded),
        "encoding": "gzip" if actual.suffix == ".gz" else "identity"}

def construct_and_evaluate(kernel, report, request, grant, output, save):
    fitting = report["fitObservations"]
    report.setdefault("searchReceipts", [])
    kernel.context = {"stage": "native-scoped-construction"}
    save()
    while True:
        result = kernel(request)
        report["searchReceipts"].append(result["receipt"])
        report["lastSearchState"] = result["state"]
        if "searchOrdering" in result:
            report["searchOrdering"] = result["searchOrdering"]
        save()
        if result["state"] == "candidate":
            break
        if result["state"] != "suspended":
            raise RuntimeError({"sourceSearchOutcome": result["state"], "reason": result["reason"]})
        renew(result["reason"], grant)
        request = {"operation": "cognition.engineering.resume", "checkpoint": result["checkpoint"], "grant": grant}
    candidate = result["candidate"]
    report["candidate"] = candidate
    checkpoint_path = output.with_suffix(".search-checkpoint.json")
    durable_json(checkpoint_path, result["checkpoint"])
    report["candidateSearchCheckpointArtifact"] = {"path": checkpoint_path.name, "sha256": sha(checkpoint_path.read_bytes())}
    if not {"fold", "concat"}.issubset(set(operations(candidate["program"]))):
        raise AssertionError("Selected candidate does not exercise the intended source binding and composition")
    independent = independent_cases()
    report["independentCases"] = independent
    kernel.context = {"stage": "independent-native-evaluation"}
    save()
    evaluation = kernel({"operation": "cognition.engineering.evaluate", "candidate": candidate, "cases": independent, "grant": grant})
    while not evaluation["complete"]:
        renew(evaluation["blocker"], grant)
        evaluation = kernel({"operation": "cognition.engineering.evaluate.resume", "checkpoint": evaluation["checkpoint"], "grant": grant})
    report["evaluation"] = {key: value for key, value in evaluation.items() if key != "checkpoint"}
    leaked = {**independent[0], "sourceRoot": fitting[0]["sourceRoot"]}
    try:
        kernel({"operation": "cognition.engineering.evaluate", "candidate": candidate, "cases": [leaked], "grant": grant})
    except RuntimeError as error:
        report["leakedSourceRejected"] = "source-disjoint" in str(error)
        report["leakedSourceError"] = str(error)
    else:
        report["leakedSourceRejected"] = False
    report["summary"] = {"fitCases": len(fitting), "independentCases": len(independent), "passed": sum(row["passed"] for row in evaluation["results"]), "failed": len(evaluation["failedObservations"]), "nativeExpanded": result["receipt"]["expandedTotal"], "nativeExecuted": result["receipt"]["executedTotal"], "nativeRejected": result["receipt"]["rejected"], "nativeInvalid": result["receipt"]["invalid"], "scopeCreatingHoles": report["grammarShape"]["scopeCreatingHoles"], "wholeProcedureRetained": False, "frontierAtCandidate": result["receipt"]["frontierSize"]}
    report["completed"] = True
    report["passed"] = evaluation["passed"] and report["leakedSourceRejected"]

def resume_saved_search(args):
    previous_bytes, prior_artifact = evidence_bytes(args.resume_from)
    report = json.loads(previous_bytes)
    logical_report = args.resume_from.with_suffix("") if args.resume_from.suffix == ".gz" else args.resume_from
    checkpoint_path = logical_report.with_suffix(".checkpoint.json")
    checkpoint_bytes, restored_artifact = evidence_bytes(checkpoint_path)
    saved = json.loads(checkpoint_bytes)
    if saved.get("context", {}).get("stage") != "native-scoped-construction" or report.get("lastSearchState") != "suspended" or report.get("completed"):
        raise ValueError("Resume requires an actual suspended source construction checkpoint")
    prior_kernel = report["kernelSha256"]
    next_kernel = sha(args.kernel.read_bytes())
    if prior_kernel != next_kernel:
        if not args.allow_kernel_migration:
            raise ValueError("A changed executable requires explicit --allow-kernel-migration and native checkpoint validation")
        report["kernelMigration"] = {"fromSha256": prior_kernel, "toSha256": next_kernel,
            "nativeOwnsCheckpointValidation": True, "externalFrontierRewritten": False}
        report["kernelSha256"] = next_kernel
    report["priorAttempt"] = {**prior_artifact, "elapsedSeconds": report["elapsedSeconds"],
        "kernelCalls": report["kernelCalls"], "error": report.get("error"), "qualifierSha256": report["qualifierSha256"],
        "kernelSha256": prior_kernel}
    for key in ("error", "passed", "summary"):
        report.pop(key, None)
    report["qualifierSha256"] = sha(Path(__file__).read_bytes())
    report["resumedExistingFrontier"] = True
    report["checkpointRestoredFrom"] = restored_artifact
    retained = args.output.with_suffix(".resume-checkpoint.json")
    retained.parent.mkdir(parents=True, exist_ok=True)
    retained.write_bytes(checkpoint_bytes)
    report["resumeCheckpointArtifact"] = {"path": retained.name, "sha256": sha(checkpoint_bytes), "nativeDigest": saved["checkpoint"]["digest"]}
    grant = {"steps": args.scheduling_steps, "executionSteps": 256, "primitiveWork": 1000000, "memoryBytes": args.memory_bytes}
    report["renewalGrant"] = grant
    kernel = RecordedKernel(args.kernel.resolve(), args.output)
    started = time.monotonic()
    def save():
        report["elapsedSeconds"] = time.monotonic() - started
        report["kernelCalls"] = kernel.calls
        durable_json(args.output, report)
    save()
    try:
        request = {"operation": "cognition.engineering.resume", "checkpoint": saved["checkpoint"], "grant": grant}
        if prior_kernel != next_kernel:
            # One physical scheduling step exposes the native migration before
            # normal search proceeds. The evaluator never rekeys a frontier.
            from collections import Counter
            kernel.context = {"stage": "native-legacy-frontier-migration"}
            migrated = kernel({**request, "grant": {**grant, "steps": 1}})
            before, after = saved["checkpoint"]["state"], migrated["checkpoint"]["state"]
            old_nodes = [node for nodes in before["frontier"].values() for node in nodes]
            retained = [node for nodes in after["frontier"].values() for node in nodes]
            for name in ("trial", "expanding"):
                if after.get(name):
                    retained.append(after[name]["node"])
            previous = Counter(canonical(node) for node in old_nodes)
            current = Counter(canonical(node) for node in retained)
            checks = {"allPriorFrontierNodesRetained": not (previous - current),
                "allPriorSeenTermsRetained": set(before["seen"]).issubset(after["seen"]),
                "observationsUnchanged": before["observations"] == after["observations"],
                "priorExecutionsUnchanged": before["executed"] == after["executed"],
                "priorRejectionsUnchanged": before["rejected"] == after["rejected"],
                "priorNativeStepsUnchanged": before["nativeSteps"] == after["nativeSteps"]}
            report["migrationVerification"] = {**checks, "priorFrontierNodes": len(old_nodes),
                "priorityProfile": after.get("priorityProfile"), "receipt": migrated["receipt"],
                "searchOrdering": migrated.get("searchOrdering")}
            migrated_path = args.output.with_suffix(".migration.checkpoint.json")
            durable_json(migrated_path, migrated["checkpoint"])
            report["migrationCheckpointArtifact"] = {"path": migrated_path.name, "sha256": sha(migrated_path.read_bytes())}
            report["searchReceipts"].append(migrated["receipt"])
            save()
            if not all(checks.values()) or migrated["state"] != "suspended":
                raise AssertionError({"actualMigration": report["migrationVerification"], "state": migrated["state"]})
            request = {"operation": "cognition.engineering.resume", "checkpoint": migrated["checkpoint"], "grant": grant}
        construct_and_evaluate(kernel, report, request, grant, args.output, save)
    except Exception as error:
        report["error"] = str(error)
        report["passed"] = False
    finally:
        save()
        kernel.close()
    print(json.dumps(report.get("summary", {"completed": report["completed"], "error": report.get("error")})))
    return 0 if report.get("passed") else 1

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--kernel", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--resume-from", type=Path)
    parser.add_argument("--allow-kernel-migration", action="store_true")
    parser.add_argument("--scheduling-steps", type=int, default=4096)
    parser.add_argument("--memory-bytes", type=int, default=512 << 20)
    args = parser.parse_args()
    if args.resume_from:
        return resume_saved_search(args)
    kernel = RecordedKernel(args.kernel.resolve(), args.output)
    start = time.monotonic()
    report = {"schema": "asterion.control.pro02-scoped-source-reuse/1", "completed": False,
        "kernelSha256": sha(args.kernel.read_bytes()), "qualifierSha256": sha(Path(__file__).read_bytes()), "sourceRevision": BASE,
        "claim": "source-derived reconstruction and reuse of an existing original procedure", "algorithmicNoveltyClaimed": False,
        "originalProcedurePresentInAcquiredSource": True, "independentLabelsSuppliedToSearch": False,
        "generalEngineeringQualified": False, "activationAuthorized": False, "androidExecuted": False}
    def save():
        report["elapsedSeconds"] = time.monotonic() - start
        report["kernelCalls"] = kernel.calls
        durable_json(args.output, report)
    save()
    try:
        sources, namespaces, files = load_sources()
        report["sourceUnits"] = [{key: value[key] for key in ("path", "module", "sha256")} for value in files]
        kernel.context = {"stage": "original-repository-closure"}
        linked = kernel({"operation": "cognition.engineering.repository.import", "snapshot": {"repositoryId": "asterion-files/original", "revision": BASE, "files": files}, "entry": {"module": "asterion.owned.construction_native", "symbol": "flat"}, "grant": {"memoryBytes": 512 << 20}})
        report["repositoryClosure"] = {key: linked[key] for key in ("snapshotDigest", "closureDigest", "sourceClosure", "resolvedSymbols", "programDigest")}
        parameter = {"op": "input", "path": "/rows"}
        body, receipt = execute(kernel, linked["program"], {"value": parameter})
        reference = namespaces["construction_native"]["flat"](parameter)
        if canonical(body) != canonical(reference):
            raise AssertionError("Native original constructor differs from independent CPython")
        original = program(body)
        report["originalExecutable"] = original
        report["constructorReceipt"] = receipt
        corpus = [{"sourceRoot": f"original-flat-construction:{linked['programDigest']}", "sourceLineage": [f"{v['path']}@{v['sourceSha256']}" for v in linked["sourceClosure"]], "inputTypes": {"/rows": "array"}, "program": original}]
        kernel.context = {"stage": "source-production-acquisition"}
        acquired = kernel({"operation": "cognition.engineering.acquire", "start": "array", "retainWholePrograms": False, "corpus": corpus, "grant": {"steps": 3, "memoryBytes": 512 << 20}})
        while acquired["state"] != "acquired":
            if acquired["state"] != "suspended":
                raise RuntimeError({"sourceAcquisitionOutcome": acquired})
            acquired = kernel({"operation": "cognition.engineering.acquire", "checkpoint": acquired["checkpoint"], "grant": {"steps": 3, "memoryBytes": 512 << 20}})
        grammar = acquired["grammar"]
        report["grammar"] = grammar
        report["grammarShape"] = {"productions": len(grammar["productions"]), "scopeCreatingHoles": sum(bool(h.get("bind")) for p in grammar["productions"] for h in holes(p["template"])), "scopeRequiredProductions": sum(bool(p.get("requires")) for p in grammar["productions"]), "wholeProcedureRetained": any(p["template"] == body for p in grammar["productions"])}
        if not report["grammarShape"]["scopeCreatingHoles"] or not report["grammarShape"]["scopeRequiredProductions"] or report["grammarShape"]["wholeProcedureRetained"]:
            raise AssertionError("The experiment must require acquired scope without a complete-procedure production")
        fitting = [observation("fit-multiple", [[1], [2, 3]], "fit"), observation("fit-empty-positions", [[], [4], []], "fit"), observation("fit-multiplicity", [[5, 5], [0]], "fit")]
        report["fitObservations"] = fitting
        grant = {"steps": args.scheduling_steps, "executionSteps": 256, "primitiveWork": 1000000, "memoryBytes": args.memory_bytes}
        request = {"operation": "cognition.engineering.construct", "grammar": grammar, "observations": fitting, "grant": grant}
        report["initialSearchRequest"] = request
        construct_and_evaluate(kernel, report, request, grant, args.output, save)
    except Exception as error:
        report["error"] = str(error)
        report["passed"] = False
    finally:
        save()
        kernel.close()
    print(json.dumps(report.get("summary", {"completed": report["completed"], "error": report.get("error")})))
    return 0 if report.get("passed") else 1

if __name__ == "__main__":
    raise SystemExit(main())
