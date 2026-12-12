#!/usr/bin/env python3
"""External, reproducible runtime fidelity and renewable-workload experiment.

This program and its Python oracle are externally authored test machinery,
not an acquired native procedure. Original WP09 and the Control continuation
execute the same actual program. Timings include the host JSON checkpoint
transport; they are Linux host measurements, not Android qualification.
"""
from __future__ import annotations
import argparse
import hashlib
import json
import platform
import time
from pathlib import Path
from verify_engineering_source import Kernel

def const(value):
    return {"op": "const", "value": value}

def variable(name):
    return {"op": "var", "name": name}

def integer(operator, *args):
    return {"op": "integer", "operator": operator, "args": list(args)}

PROJECT = {"op": "map", "itemName": "x", "indexName": "ordinal", "value": {"op": "input"},
    "body": {"op": "record", "fields": {"score": integer("mul", variable("x"), const(3)),
        "selected": {"op": "compare", "operator": "eq", "args": [integer("rem", variable("x"), const(5)), const(0)]}}}}
SELECT = {"op": "filter", "itemName": "row", "indexName": "ordinal", "value": PROJECT,
    "body": {"op": "get", "value": variable("row"), "path": "/selected"}}
PROGRAM = {"schema": "asterion.program/1", "numericPolicy": "strict-reference-v1", "functions": {},
    "body": {"op": "fold", "accumulatorName": "total", "itemName": "row", "indexName": "ordinal", "initial": const(0),
        "value": SELECT, "body": integer("add", variable("total"), {"op": "get", "value": variable("row"), "path": "/score"})}}

def memory(pid):
    try:
        fields = {}
        for line in Path(f"/proc/{pid}/status").read_text().splitlines():
            if line.startswith(("VmRSS:", "VmHWM:")):
                key, value, unit = line.split()
                fields[key[:-1]] = int(value) * 1024
        return {"rssBytes": fields.get("VmRSS"), "processPeakRssBytes": fields.get("VmHWM")}
    except OSError:
        return {"rssBytes": None, "processPeakRssBytes": None}

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--kernel", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--counts", type=int, nargs="+", default=[1024, 4096, 8192])
    parser.add_argument("--grant", type=int, default=2048)
    args = parser.parse_args()
    kernel = Kernel(args.kernel.resolve(), host_continuation=True)
    report = {"schema": "asterion.control.independent-continuation-workload/1",
        "host": platform.platform(), "kernelSha256": hashlib.sha256(args.kernel.read_bytes()).hexdigest(),
        "runtime": kernel({"operation": "foundation.inspect"}), "program": PROGRAM,
        "externalAttribution": ["test program", "independent Python numeric/list oracle", "input sequence", "measurement harness"],
        "inputRule": "values[i] = ((i * 7919) % 10007) - 5000", "results": [],
        "androidExecuted": False, "acquiredCompetenceClaim": False, "frontierQualification": False,
        "hostContinuationAuthority": "explicit controlled test-process launch; checkpoint seals detect corruption and do not authenticate an untrusted caller",
        "timingScope": "wall time includes JSON encoding, process transport, durable checkpoint restoration and result serialization",
        "memoryScope": "actual Linux process RSS/high-water observations; includes linked runtime and allocator retention"}
    def save():
        args.output.parent.mkdir(parents=True, exist_ok=True)
        args.output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    try:
        for count in args.counts:
            assert count > 0
            values = [((i * 7919) % 10007) - 5000 for i in range(count)]
            expected = sum(value * 3 for value in values if value % 5 == 0)
            started = time.monotonic()
            reference = kernel({"operation": "foundation.program.execute", "program": PROGRAM, "input": values,
                "limits": {"work": 1000000000, "read_bytes": 64 << 20, "output_bytes": 64 << 20,
                    "memory_bytes": 512 << 20, "depth": 1024, "branches": 10000000}})
            reference_seconds = time.monotonic() - started
            assert reference["result"] == expected
            started = time.monotonic()
            single = kernel({"operation": "cognition.program.run", "program": PROGRAM, "input": values,
                "grant": {"steps": 10000000, "memoryBytes": 256 << 20, "primitiveWork": 100000000}})
            single_seconds = time.monotonic() - started
            assert single["state"] == "completed" and single["result"] == expected
            started = time.monotonic()
            result = kernel({"operation": "cognition.program.run", "program": PROGRAM, "input": values,
                "grant": {"steps": args.grant, "memoryBytes": 256 << 20, "primitiveWork": 100000000}})
            grants = 1
            prior_steps = 0
            checkpoint_bytes = []
            before_restart = None
            peak_rss = 0
            while result["state"] == "suspended":
                checkpoint = result["checkpoint"]
                checkpoint_bytes.append(len(json.dumps(checkpoint, ensure_ascii=False, separators=(",", ":")).encode()))
                current_steps = result["receipt"]["totalSteps"]
                assert current_steps > prior_steps, result["blocker"]
                prior_steps = current_steps
                peak_rss = max(peak_rss, memory(kernel.process.pid)["processPeakRssBytes"] or 0)
                if grants == 3:
                    before_restart = current_steps
                    kernel.close()
                    kernel = Kernel(args.kernel.resolve(), host_continuation=True)
                result = kernel({"operation": "cognition.program.resume", "checkpoint": checkpoint,
                    "grant": {"steps": args.grant, "memoryBytes": 256 << 20, "primitiveWork": 100000000}})
                grants += 1
            renewed_seconds = time.monotonic() - started
            assert result["state"] == "completed" and result["result"] == expected
            assert result["receipt"]["totalSteps"] == single["receipt"]["totalSteps"]
            assert result["receipt"]["totalNativeWork"] == single["receipt"]["totalNativeWork"]
            assert result["receipt"]["lifetimeAllowance"] is None
            assert not result["checkpoint"]["state"]["collections"], "completed temporary collection handles leaked"
            observed_memory = memory(kernel.process.pid)
            peak_rss = max(peak_rss, observed_memory["processPeakRssBytes"] or 0)
            row = {"inputValues": count, "expected": expected, "result": result["result"], "originalWP09Result": reference["result"],
                "originalSeconds": reference_seconds, "singleGrantSeconds": single_seconds, "renewedGrantSeconds": renewed_seconds,
                "renewedGrants": grants, "stepsPerGrant": args.grant, "committedSteps": result["receipt"]["totalSteps"],
                "committedNativeWork": result["receipt"]["totalNativeWork"], "originalNativeWork": reference["receipt"]["work"],
                "identicalResultAndCommittedWorkAcrossGrantSizes": True, "processRestartAfterCommittedSteps": before_restart,
                "processRestartContinuedExactState": before_restart is not None, "temporaryCollectionsReleased": True,
                "maximumCheckpointEncodedBytes": max(checkpoint_bytes, default=0), "totalCheckpointEncodedBytes": sum(checkpoint_bytes),
                "observedProcessPeakRssBytes": peak_rss, "finalProcessRssBytes": observed_memory["rssBytes"],
                "receipt": result["receipt"]}
            report["results"].append(row)
            save()
            print(json.dumps({key: row[key] for key in ("inputValues", "renewedGrants", "committedSteps", "originalSeconds", "singleGrantSeconds", "renewedGrantSeconds", "observedProcessPeakRssBytes")}), flush=True)
        report["completed"] = True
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
