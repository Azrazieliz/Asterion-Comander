#!/usr/bin/env python3
"""Exercise connected acquisition using an actual original source constructor.

External code supplies source selection, parser syntax, fitting observations
and independent assessment. Native code acquires productions, chooses its
construction mechanism, retains prior cursors, composes and executes a
procedure, assesses it, extracts reusable source and invalidates dependence.
The original procedure is present in the acquired source: no invention claim.
"""
from __future__ import annotations

import argparse
import json
import time
from pathlib import Path

from verify_engineering_repository import load_sources, program
from verify_engineering_roundtrip import BASE, RecordedKernel, canonical, durable_json, execute, sha
from verify_engineering_scoped_reuse import holes, independent_cases, observation, renew


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--kernel", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    grant = {"steps": 4096, "executionSteps": 256, "primitiveWork": 1000000, "memoryBytes": 512 << 20}
    kernel = RecordedKernel(args.kernel.resolve(), args.output)
    started = time.monotonic()
    report = {"schema": "asterion.control.pro02-connected-original-source/1", "completed": False,
        "kernelSha256": sha(args.kernel.read_bytes()), "qualifierSha256": sha(Path(__file__).read_bytes()),
        "sourceRevision": BASE, "claim": "source-derived reconstruction, connected acquisition and reuse",
        "algorithmicNoveltyClaimed": False, "originalProcedurePresentInAcquiredSource": True,
        "independentLabelsSuppliedToSearch": False, "generalIntelligenceQualified": False,
        "activationAuthorized": False, "androidExecuted": False, "transitions": [], "priorProcessCalls": 0,
        "events": [{"path": args.output.with_suffix(".events.jsonl").name}]}

    def save():
        report["elapsedSeconds"] = time.monotonic() - started
        report["kernelCalls"] = report["priorProcessCalls"] + kernel.calls
        durable_json(args.output, report)

    def checkpoint(label, value):
        target = args.output.with_suffix(f".{label}.checkpoint.json")
        durable_json(target, value)
        return {"path": target.name, "sha256": sha(target.read_bytes()), "nativeDigest": value["digest"]}

    def drive(request, stage):
        kernel.context = {"stage": stage}
        while True:
            request["grant"] = grant
            result = kernel(request)
            report["transitions"].append({"stage": stage, "operation": request["operation"],
                "state": result["state"], "phase": result.get("phase"), "blocker": result.get("blocker"),
                "progress": result.get("progress"), "constructionStrategy": result.get("constructionStrategy"),
                "nativeCheckpointDigest": result.get("checkpoint", {}).get("digest")})
            save()
            if result["state"] != "suspended":
                return result
            renew(result.get("blocker") or {}, grant)
            request = {"operation": "cognition.acquire.resume", "checkpoint": result["checkpoint"]}

    save()
    try:
        _, namespaces, files = load_sources()
        report["sourceUnits"] = [{key: value[key] for key in ("path", "module", "sha256")} for value in files]
        kernel.context = {"stage": "original-repository-closure"}
        linked = kernel({"operation": "cognition.engineering.repository.import",
            "snapshot": {"repositoryId": "asterion-files/original", "revision": BASE, "files": files},
            "entry": {"module": "asterion.owned.construction_native", "symbol": "flat"}, "grant": grant})
        report["repositoryClosure"] = {key: linked[key] for key in ("snapshotDigest", "closureDigest", "sourceClosure", "resolvedSymbols", "programDigest")}
        parameter = {"op": "input", "path": "/rows"}
        body, receipt = execute(kernel, linked["program"], {"value": parameter})
        if canonical(body) != canonical(namespaces["construction_native"]["flat"](parameter)):
            raise AssertionError("Native constructor differs from independently executed original CPython")
        report["constructorReceipt"] = receipt
        report["originalExecutable"] = program(body)
        lineage = [f"{v['path']}@{v['sourceSha256']}" for v in linked["sourceClosure"]]
        root = f"original-flat-construction:{linked['programDigest']}"
        source = {"sourceRoot": root, "sourceLineage": lineage, "inputTypes": {"/rows": "array"}, "program": program(body)}
        initial_source = {"sourceRoot": f"{root}:selected-input-subtree", "sourceLineage": lineage,
            "inputTypes": {"/rows": "array"}, "program": program(body["value"])}
        report["sourceSelection"] = {"external": "initial actual input subtree followed by full original constructed program",
            "initialCorpus": [initial_source], "additionalCorpus": [source], "targetProgramSeedSuppliedToConstruction": False}
        fitting = [observation("connected-fit-multiple", [[1], [2, 3]], "fit"),
            observation("connected-fit-empty-positions", [[], [4], []], "fit"),
            observation("connected-fit-multiplicity", [[5, 5], [0]], "fit")]
        report["fitObservations"] = fitting
        initial_request = {"operation": "cognition.acquire.start", "objectiveId": "original-source-flat-reuse",
            "corpus": [initial_source], "observations": fitting, "resultType": "array"}
        report["initialRequest"] = initial_request
        initial = drive(initial_request, "input-only-source-gap")
        if initial["phase"] != "needs-evidence" or initial["constructionStrategy"] != "behavioral-composition":
            raise AssertionError({"expectedActualSourceGap": initial})
        report["initialGap"] = {key: initial[key] for key in ("phase", "gap", "constructionStrategy", "constructionHistory")}
        initial_artifact = checkpoint("initial-cycle", initial["checkpoint"])
        report["initialCycleCheckpointArtifact"] = initial_artifact
        previous = initial["checkpoint"]["state"]["inductionCursor"]
        report["priorBehavioralCursorDigest"] = previous["digest"]

        # A fresh native process receives the exact checkpoint read from disk.
        report["priorProcessCalls"] = kernel.calls
        kernel.close()
        restarted_output = args.output.with_name(args.output.stem + "-restarted.json")
        kernel = RecordedKernel(args.kernel.resolve(), restarted_output)
        report["events"].append({"path": restarted_output.with_suffix(".events.jsonl").name})
        restored = json.loads((args.output.parent / initial_artifact["path"]).read_text())
        report["processRestarts"] = 1
        kernel.context = {"stage": "source-extension-after-restart"}
        extended = kernel({"operation": "cognition.acquire.sources", "checkpoint": restored, "corpus": [source]})
        constructed = drive({"operation": "cognition.acquire.resume", "checkpoint": extended["checkpoint"]}, "source-directed-construction")
        if constructed["phase"] != "awaiting-assessment" or constructed["constructionStrategy"] != "scope-directed-construction":
            raise AssertionError({"expectedScopedCandidate": constructed})
        state = constructed["checkpoint"]["state"]
        report["priorBehavioralCursorExactlyRetained"] = state["inductionCursor"] == previous
        if not report["priorBehavioralCursorExactlyRetained"]:
            raise AssertionError("Earlier behavioral construction cursor changed during strategy selection")
        grammar = state["grammar"]
        report["grammar"] = grammar
        report["grammarShape"] = {"productions": len(grammar["productions"]),
            "scopeCreatingHoles": sum(bool(h.get("bind")) for p in grammar["productions"] for h in holes(p["template"])),
            "wholeProcedureRetained": any(p["template"] == body for p in grammar["productions"])}
        if not report["grammarShape"]["scopeCreatingHoles"] or report["grammarShape"]["wholeProcedureRetained"]:
            raise AssertionError("Connected construction must use actual binding holes without a whole-procedure production")
        report["candidate"] = constructed["candidate"]
        report["constructionHistory"] = constructed["constructionHistory"]
        report["candidateCycleCheckpointArtifact"] = checkpoint("candidate-cycle", constructed["checkpoint"])
        report["constructionTotals"] = {key: state["scopedCursor"]["state"][key] for key in ("expanded", "executed", "rejected", "invalid", "nativeSteps", "priorityProfile")}
        independent = independent_cases()
        report["independentCases"] = independent
        leaked = {**independent[0], "sourceRoot": fitting[0]["sourceRoot"]}
        try:
            kernel({"operation": "cognition.acquire.assess", "checkpoint": constructed["checkpoint"], "cases": [leaked], "grant": grant})
        except RuntimeError as error:
            report["leakedSourceRejected"] = "source-disjoint" in str(error)
            report["leakedSourceError"] = str(error)
        else:
            report["leakedSourceRejected"] = False
        assessed = drive({"operation": "cognition.acquire.assess", "checkpoint": constructed["checkpoint"], "cases": independent}, "independent-assessment")
        if assessed["phase"] != "assessed" or not assessed["assessment"]["passed"]:
            raise AssertionError({"independentAssessment": assessed})
        report["assessment"] = {key: value for key, value in assessed["assessment"].items() if key != "checkpoint"}
        report["assessedCycleCheckpointArtifact"] = checkpoint("assessed-cycle", assessed["checkpoint"])
        kernel.context = {"stage": "native-reuse-extraction"}
        reuse = kernel({"operation": "cognition.acquire.reuse", "checkpoint": assessed["checkpoint"], "grant": grant})
        while reuse["state"] == "suspended":
            renew(reuse.get("blocker") or {}, grant)
            reuse = kernel({"operation": "cognition.engineering.acquire", "checkpoint": reuse["checkpoint"], "grant": grant})
        if reuse["state"] != "acquired":
            raise AssertionError({"reuseOutcome": reuse})
        report["reusableGrammar"] = reuse["grammar"]
        report["reuseContainsAssessedProcedure"] = any(p["template"] == constructed["candidate"]["program"]["body"] for p in reuse["grammar"]["productions"])
        kernel.context = {"stage": "dependent-source-retraction"}
        retracted = kernel({"operation": "cognition.acquire.retract", "checkpoint": assessed["checkpoint"], "removeSources": [root]})
        report["retraction"] = retracted
        report["summary"] = {"fitCases": len(fitting), "independentCases": len(independent),
            "independentPassed": sum(row["passed"] for row in assessed["assessment"]["results"]),
            "sourceGapObserved": True, "processRestarts": 1,
            "priorBehavioralCursorExactlyRetained": report["priorBehavioralCursorExactlyRetained"],
            "scopeSelectedFromSource": constructed["constructionStrategy"] == "scope-directed-construction",
            "wholeProcedureRetainedDuringConstruction": False, "reuseContainsAssessedProcedure": report["reuseContainsAssessedProcedure"],
            "leakedSourceRejected": report["leakedSourceRejected"],
            "dependentCompetenceInvalidated": retracted["invalidated"] and retracted["checkpoint"] is None}
        report["completed"] = True
        report["passed"] = all(report["summary"][key] for key in ("priorBehavioralCursorExactlyRetained", "scopeSelectedFromSource", "reuseContainsAssessedProcedure", "leakedSourceRejected", "dependentCompetenceInvalidated"))
    except Exception as error:
        report["error"] = str(error)
        report["passed"] = False
    finally:
        for artifact in report["events"]:
            path = args.output.parent / artifact["path"]
            if path.exists():
                artifact["sha256"] = sha(path.read_bytes())
        save()
        kernel.close()
    print(json.dumps(report.get("summary", {"completed": report["completed"], "error": report.get("error")})))
    return 0 if report.get("passed") else 1


if __name__ == "__main__":
    raise SystemExit(main())
