"""Matched native behavior gates for the learned Qwen3.5 repair adapter.

The native base and adapted model use the same prompts, deterministic decode,
and independently pinned regression tests. External cases measure localized
reference agreement, not executed upstream tests. Asterion cases require
actual network-isolated test acceptance.
"""
from __future__ import annotations

import argparse
import ast
import json
from pathlib import Path
import subprocess
import textwrap
import time
import urllib.request

from asterion_remote.independent_dev_executor import CandidateExecutor, CandidateRejected, verified_commit
from asterion_remote.isolated_test_runner import IsolatedContainerTests
from asterion_remote.local_model_provider import _NoRedirect
from scripts.control_qwen_cached_adaptation import SYSTEM, ast_equal, digest, make_span, parse_response, prompt, splice, write

CASES=(
    {"id":"staging_atomicity","base":"d75b9d323030b2b42bf1a504a63a6dfaae64f731^",
     "fixed":"d75b9d323030b2b42bf1a504a63a6dfaae64f731",
     "path":"scripts/control_ai_android_requirements.py","window":(28,31),
     "tests":["tests/test_control_android_requirements_staging.py"],
     "goal":"Do not create any staged destination until the complete snapshot has been serialized and encoded as UTF-8. Preserve exclusive creation, schema, newline and existing destination protection."},
    {"id":"parser_repair_feedback","base":"c8c2788d72fee708250ab349703eec71e7ac652f",
     "fixed":"02bf277475bb51ac15e2f68a61ccc87ab0e3ba62",
     "path":"asterion_remote/independent_dev_executor.py","symbol":"_check_file","window":(24,30),
     "tests":["tests/test_control_ai_executor.py"],
     "goal":"On static Python or JSON parse failure preserve the reviewed relative filename, one-based parser line and column and bounded real parser message in CandidateRejected.diagnostic; preserve its original reason, all validation and authorization guards, and do not execute candidate source."}
)


def git(root,*args):
    return subprocess.run(["git","-C",str(root),*args],check=True,capture_output=True,timeout=90).stdout


def infer(item):
    payload={"model":"reviewed-foundation","messages":[{"role":"system","content":SYSTEM},
            {"role":"user","content":prompt(item)}],"stream":False,"temperature":0.0,
            "seed":20261201,"max_tokens":512,"chat_template_kwargs":{"enable_thinking":False}}
    req=urllib.request.Request("http://127.0.0.1:18733/v1/chat/completions",
        data=json.dumps(payload,ensure_ascii=False).encode("utf-8"),
        headers={"Content-Type":"application/json"},method="POST")
    start=time.monotonic()
    with urllib.request.build_opener(urllib.request.ProxyHandler({}),_NoRedirect()).open(req,timeout=180) as reply:
        raw=reply.read(2_000_001)
    if len(raw)>2_000_000:
        raise ValueError("native_response_budget")
    response=json.loads(raw)
    if len(response.get("choices",[]))!=1:
        raise ValueError("invalid_native_response")
    return response,round(time.monotonic()-start,3)


def prepare_case(case,repo,scratch,image,out):
    base=git(repo,"rev-parse",case["base"]).decode().strip()
    root=scratch/("original-"+case["id"])
    git(repo,"worktree","add","--detach",str(root),base)
    for name in case["tests"]:
        destination=root/name
        destination.parent.mkdir(exist_ok=True,parents=True)
        destination.write_bytes(git(repo,"show",case["fixed"]+":"+name))
        git(root,"add","--",name)
    if git(root,"diff","--cached","--name-only"):
        git(root,"-c","user.name=Control Independent Test","-c","user.email=fixture@localhost.invalid",
            "commit","-m","Pin independent trusted tests")
    evaluation=verified_commit(root)
    original=git(root,"show",evaluation+":"+case["path"]).decode("utf-8")
    reference=git(repo,"show",case["fixed"]+":"+case["path"]).decode("utf-8")
    runner=IsolatedContainerTests(image,{case["id"]:case["tests"]})
    before=runner(root,case["id"])
    if before["exit_code"]!=1:
        raise RuntimeError("actual_baseline_defect_not_reproduced")
    # Use the existing runner for the parser's independent reference too.
    # This task targets the protected candidate executor itself: only the
    # externally reviewed evaluator writes this isolated test tree, never the
    # model or production Cycle. Every proposal still replaces ONLY the
    # explicitly reviewed source interval and never tests.
    gate=lambda text: run_case_test(root,case,runner,original,text)
    positive=gate(reference)
    if positive["exit_code"]!=0:
        raise RuntimeError("independent_reference_did_not_pass")
    text=original
    bounds=None
    if "symbol" in case:
        nodes=[node for node in ast.walk(ast.parse(original)) if isinstance(node,ast.FunctionDef)
               and node.name==case["symbol"]]
        if len(nodes)!=1:
            raise RuntimeError("reviewed_function_not_unique")
        node=nodes[0]
        bounds=(node.lineno-1,node.end_lineno)
        lines=original.splitlines(keepends=True)
        text=textwrap.dedent("".join(lines[bounds[0]:bounds[1]]))
    first,last=case["window"]
    item=make_span({"id":case["id"],"input":text,"goal":case["goal"],
                    "split":"asterion_functional"},first-1,last)
    write(out/("reference-"+case["id"]+".json"),{"original":base,"test_revision":evaluation,
        "reference":case["fixed"],"window":case["window"],"baseline_receipt":before,
        "reference_receipt":positive,"original_sha256":digest(original.encode())})
    return item,root,runner,original,bounds


def run_case_test(root,case,runner,original,updated):
    destination=root/case["path"]
    if destination.is_symlink() or not destination.resolve().is_relative_to(root.resolve()):
        raise RuntimeError("unsafe_reviewed_case_target")
    ast.parse(updated)
    try:
        destination.write_bytes(updated.encode("utf-8"))
        git(root,"add","--",case["path"])
        return runner(root,case["id"])
    finally:
        destination.write_bytes(original.encode("utf-8"))
        git(root,"add","--",case["path"])


def evaluate(args):
    out=args.out.resolve()
    out.mkdir(parents=True,exist_ok=True)
    scratch=args.scratch.resolve()
    scratch.mkdir(parents=True,exist_ok=True)
    rows=[] if args.mobile_probe else json.loads(args.holdout.read_text(encoding="utf-8"))
    cases=CASES[:1] if args.mobile_probe else CASES
    if not args.mobile_probe and (not rows or any(row["split"]!="holdout" for row in rows)):
        raise RuntimeError("expected_independent_holdout_only")
    prepared=[prepare_case(c,Path.cwd(),scratch,args.image,out) for c in cases]
    records=[]
    for item in [*rows,*(v[0] for v in prepared)]:
        row={"id":item.get("id"),"project":item.get("project"),"bug":item.get("bug"),
             "symbol":item.get("symbol"),"prompt":prompt(item),"verified":False}
        try:
            response,elapsed=infer(item)
            row.update(response=response,elapsed_seconds=elapsed)
            choice=response["choices"][0]
            if choice.get("finish_reason")!="stop":
                raise ValueError("incomplete_native_generation")
            replacement=parse_response(choice["message"]["content"])
            updated=splice(item,replacement)
            ast.parse(updated)
            row["candidate_sha256"]=digest(updated.encode("utf-8"))
            if item.get("project"):
                row["reference_exact"]=updated==item["target"]
                row["reference_ast"]=ast_equal(updated,item["target"])
            else:
                index=next(i for i,c in enumerate(cases) if c["id"]==item["id"])
                case=cases[index]
                _,root,runner,original,bounds=prepared[index]
                if bounds is not None:
                    lines=original.splitlines(keepends=True)
                    first,last=bounds
                    indent=lines[first][:len(lines[first])-len(lines[first].lstrip(" \t"))]
                    updated="".join(lines[:first])+textwrap.indent(updated,indent)+"".join(lines[last:])
                receipt=run_case_test(root,case,runner,original,updated)
                row["actual_test_receipt"]=receipt
                row["verified"]=receipt["exit_code"]==0
        except (ValueError,SyntaxError,KeyError,TypeError,OSError) as exc:
            row["error"]=f"{type(exc).__name__}: {exc}"
        records.append(row)
        write(out/"native-results.json",records)
        print("native_case",row["id"] or row["project"]+":"+row["bug"]+":"+row["symbol"],
              "functional",row["verified"],"reference_ast",row.get("reference_ast",False),flush=True)
    write(out/"metrics.json",{"external_cases":len(rows),
        "external_exact":sum(r.get("reference_exact",False) for r in records),
        "external_ast":sum(r.get("reference_ast",False) for r in records),
        "functional_cases":len(cases),
        "functional_passes":sum(r["verified"] for r in records),
        "physical_phone_verified":False,"production_promoted":False})


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--out",type=Path,required=True)
    parser.add_argument("--scratch",type=Path,required=True)
    parser.add_argument("--holdout",type=Path)
    parser.add_argument("--mobile-probe",action="store_true")
    parser.add_argument("--image",required=True)
    evaluate(parser.parse_args())
