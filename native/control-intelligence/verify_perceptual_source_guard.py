#!/usr/bin/env python3
"""Verify the actual corrected source guard, without importing optional ML stacks.

The exact constructor expression and its ordinary pure constructor dependencies
are compiled in an isolated host namespace. The constructed assertion then
executes on the real native kernel. No measurement or sensor outcome is faked.
"""
from __future__ import annotations
import argparse, ast, copy, hashlib, json, subprocess
from pathlib import Path
from verify_engineering_source import Kernel, ROOT
from verify_engineering_roundtrip import execute
BASE = ROOT / "shared/asterion-files/asterion/owned"

def selected(path, names):
    tree = ast.parse(path.read_text())
    rows = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name in names]
    if {n.name for n in rows} != set(names):
        raise AssertionError("exact original constructor dependency missing")
    return rows

def guard():
    definitions = []
    for path, names in [("resolver_native.py", ["const", "var", "array", "get", "at", "compare", "require"]),
                        ("production_native.py", ["length"]), ("construction_native.py", ["range_", "and_"]),
                        ("identification_native.py", ["filter_", "all_"])]:
        definitions += selected(BASE / path, names)
    namespace = {"__builtins__": {"list": list}}
    exec(compile(ast.fix_missing_locations(ast.Module(body=definitions, type_ignores=[])), "exact-pure-constructors", "exec"), namespace)
    function = selected(BASE / "perceptual_native.py", ["streamed_measurement_functions"])[0]
    extent = next(n.value for n in function.body if isinstance(n, ast.Assign) and any(isinstance(t, ast.Name) and t.id == "source_extent" for t in n.targets))
    namespace["source_extent"] = eval(compile(ast.Expression(extent), "original-source-extent", "eval"), namespace)
    expression = None
    for node in ast.walk(function):
        if isinstance(node, ast.Dict):
            fields = {k.value: v for k, v in zip(node.keys, node.values) if isinstance(k, ast.Constant)}
            if isinstance(fields.get("name"), ast.Constant) and fields["name"].value == "streamedRegions":
                expression = fields["value"]
                break
    if expression is None:
        raise AssertionError("actual corrected streamedRegions assertion absent")
    return eval(compile(ast.Expression(expression), "actual-corrected-source-guard", "eval"), namespace)

def main():
    parser=argparse.ArgumentParser();parser.add_argument("--kernel",type=Path,required=True);parser.add_argument("--output",type=Path,required=True);args=parser.parse_args()
    expression=guard()
    assert expression["op"] == "assert" and len(expression["condition"]["items"]) == 5
    current=(BASE / "perceptual_native.py").read_bytes()
    previous=subprocess.check_output(["git","show","074041ed67a37b863f933ee4f23de3627674423e:shared/asterion-files/asterion/owned/perceptual_native.py"],cwd=ROOT)
    baseline_error=None
    try:ast.parse(previous)
    except SyntaxError as error:baseline_error={"line":error.lineno,"message":error.msg}
    assert baseline_error is not None
    parsed=[]
    for path in BASE.glob("*native.py"):
        ast.parse(path.read_bytes());parsed.append(str(path.relative_to(ROOT)))
    valid={"sourceSha256":"fixture-original-source-digest","sourceExtent":[10,12],"completeOriginalCoverage":True,"regions":[{"region":0},{"region":1}]}
    variants=[("valid-synthetic-observations",valid,True)]
    for field,value in [("sourceSha256","different-source"),("sourceExtent",[10,11]),("completeOriginalCoverage",False),("regions",[{"region":0}]),("regions",[{"region":1},{"region":0}])]:
        altered=copy.deepcopy(valid);altered[field]=value;variants.append(("reject-"+field,altered,False))
    rows=[];kernel=Kernel(args.kernel.resolve(),host_continuation=True)
    try:
        for name,measured,accepted in variants:
            scope={"measured":measured,"sourceInfo":{"sha256":"fixture-original-source-digest"},"masks":[[True],[True]],"shape":[1,4,10,12]}
            program={"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":{},"body":{"op":"let","bindings":[{"name":key,"value":{"op":"const","value":value}} for key,value in scope.items()],"body":expression}}
            reply=kernel.reply({"operation":"cognition.program.run","program":program,"input":None,"grant":{"steps":10000,"memoryBytes":64<<20}})
            if reply.get("ok"):
                actual=reply["result"]
                observed={key:actual.get(key) for key in ("state","result","blocker","receipt")}
                observed["checkpointDigest"]=actual.get("checkpoint",{}).get("digest")
                passed=(accepted and actual["state"]=="completed" and actual["result"]==valid["regions"]) or (not accepted and actual["state"]=="blocked" and actual["blocker"]["kind"]=="program" and actual["blocker"]["detail"]=="E_PREDICATE: authenticated-complete-original-region-coverage")
            else:
                observed=reply.get("error");passed=not accepted and "authenticated-complete-original-region-coverage" in str(observed)
            rows.append({"case":name,"expectedAcceptance":accepted,"observed":observed,"passed":passed})
    finally:kernel.close()
    report={"schema":"asterion.control.pro02-perceptual-source-correction/1","path":"shared/asterion-files/asterion/owned/perceptual_native.py","beforeSha256":hashlib.sha256(previous).hexdigest(),"afterSha256":hashlib.sha256(current).hexdigest(),"baselineSyntaxError":baseline_error,"nativeSourceFilesParsed":len(parsed),"guardConjuncts":5,"cases":rows,"passed":all(row["passed"] for row in rows),"kernelSha256":hashlib.sha256(args.kernel.read_bytes()).hexdigest(),"attribution":"External Pro02 inspection and one-parenthesis source correction; actual source-derived assertion executed by native Control","observations":"synthetic guard inputs; no original image measurements or sensor execution claimed","wholeModuleImportQualified":False,"wholeModuleImportBlocker":"optional torch dependency is absent; the exact pure constructor closure is tested independently"}
    args.output.parent.mkdir(parents=True,exist_ok=True);args.output.write_text(json.dumps(report,indent=2)+"\n")
    print(json.dumps({"passed":report["passed"],"cases":len(rows),"nativeSourceFilesParsed":len(parsed)}));return 0 if report["passed"] else 1
if __name__=="__main__":raise SystemExit(main())
