"""Matched pretrained reranker evaluation: no optimizer, no reference tuning."""
from __future__ import annotations

import argparse
import ast
import hashlib
import json
from pathlib import Path
import subprocess
import time

from asterion_remote.repository_retrieval import RepositoryEmbedding, _QUERY, _score, retrieve
from asterion_remote.repository_reranker import RepositoryReranker, fuse
from asterion_remote.repository_context import RepositoryContext

BASELINE = "f30a169aac796491df484ed6515777681366e750"


def git(*args):
    return subprocess.check_output(["git",*args],timeout=60)


def corpus():
    # Deterministic new source-only holdout at a pinned, pre-implementation
    # revision. Up to four functions per file; descriptions are actual docstrings,
    # never copied into the candidate source excerpts.
    rows=[]
    for path in git("ls-tree","-r","--name-only",BASELINE,"--","asterion_remote","scripts").decode().splitlines():
        if not path.endswith(".py"):
            continue
        raw=git("show",BASELINE+":"+path)
        source=raw.decode("utf-8")
        try:
            tree=ast.parse(source)
        except SyntaxError:
            continue
        candidates=[]
        lines=source.splitlines(keepends=True)
        for node in ast.walk(tree):
            if not isinstance(node,(ast.FunctionDef,ast.AsyncFunctionDef)) or len(node.body)<2:
                continue
            doc=ast.get_docstring(node)
            if doc is None or not 28<=len(doc)<=700:
                continue
            first=node.body[1].lineno
            excerpt="".join(lines[first-1:node.end_lineno])
            if not 80<=len(excerpt)<=1100 or doc in excerpt:
                continue
            candidates.append({"path":path,"first_line":first,"last_line":node.end_lineno,
                "sha256":hashlib.sha256(excerpt.encode()).hexdigest(),"query":doc,"content":excerpt})
        if candidates:
            rows.extend(sorted(candidates,key=lambda x:x["sha256"])[:4])
    ordered=sorted(rows,key=lambda x:hashlib.sha256(("fixed-pretrained-reranker-20261201:"+x["path"]+":"+x["sha256"]).encode()).hexdigest())
    seen=set()
    selected=[]
    for row in ordered:
        if row["sha256"] not in seen:
            selected.append(row);seen.add(row["sha256"])
    if len(selected)<32:
        raise RuntimeError(f"insufficient_independent_source_pairs:{len(selected)}")
    return selected[:32]


def write(path,value):
    path.write_text(json.dumps(value,ensure_ascii=False,indent=2)+"\n",encoding="utf-8")


def evaluate(args):
    import resource
    out=args.out.resolve()
    out.mkdir(parents=True,exist_ok=True)
    data=corpus()
    write(out/"corpus.json",{"revision":BASELINE,"cases":data})
    embed=RepositoryEmbedding(args.endpoint)
    start=time.monotonic()
    reranker=RepositoryReranker(args.directory,args.tokenizer_sha256)
    load_seconds=time.monotonic()-start
    vectors=[embed(row["content"]) for row in data]
    records=[]
    for i,query in enumerate(data):
        q=embed(_QUERY+query["query"])
        ranked=sorted([(_score(q,v),row) for row,v in zip(data,vectors)],key=lambda x:(-x[0],x[1]["path"],x[1]["sha256"]))
        begin=time.monotonic()
        result=fuse(query["query"],ranked,reranker)
        seconds=time.monotonic()-begin
        baseline_rank=next(j+1 for j,(_,p) in enumerate(ranked) if p["sha256"]==query["sha256"])
        reranked_rank=next((j+1 for j,row in enumerate(result) if row["page"]["sha256"]==query["sha256"]),None)
        records.append({"case":query["path"],"exact_span_sha256":query["sha256"],"embedding_rank":baseline_rank,"fusion_rank":reranked_rank,
            "elapsed_reranking_s":seconds,
            "ranking":[{"path":row["page"]["path"],"span_sha256":row["page"]["sha256"],"embedding_rank":row["embedding_rank"],
                        "cross_rank":row["cross_rank"],"score":row["score"],
                        "observation":row["cross_encoder"]} for row in result]})
        write(out/"observations.json",records)
        print("retrieval_case",i+1,baseline_rank,reranked_rank,round(seconds,3),flush=True)
    base=sum(r["embedding_rank"]==1 for r in records)
    compound=sum(r["fusion_rank"]==1 for r in records)
    top3=lambda key:sum(r[key] is not None and r[key]<=3 for r in records)
    # Exercise the actual production catalog path as well, not only
    # independent function excerpts. Preserve source evidence byte for byte.
    context=RepositoryContext(Path.cwd(),"AsterionControl",BASELINE,
        ["asterion_remote/dev_backlog.py","asterion_remote/overnight_supervisor.py"])
    request="Find atomic Cycle task reservation"
    evidence=retrieve(context,request,embed,reranker=reranker,limit=2)
    for row in evidence["semantic"]:
        page=row["page"]
        assert context.read(page["path"],page["first_line"],page["last_line"])==page
    write(out/"native_catalog.json",evidence)
    write(out/"comparison.json",{"revision":BASELINE,"cases":len(records),
        "distinct_source_files":len({row["path"] for row in data}),
        "embedding_top1":base,"compound_top1":compound,
        "embedding_top3":top3("embedding_rank"),"compound_top3":top3("fusion_rank"),
        "embedding_top12":sum(r["embedding_rank"]<=12 for r in records),
        "compound_mrr":sum(1/r["fusion_rank"] if r["fusion_rank"] else 0 for r in records)/len(records),
        "embedding_mrr":sum(1/r["embedding_rank"] for r in records)/len(records),
        "newly_correct":sum(r["fusion_rank"]==1 and r["embedding_rank"]!=1 for r in records),
        "regressions":sum(r["embedding_rank"]==1 and r["fusion_rank"]!=1 for r in records),
        "pretrained_model":reranker.provenance(),"load_seconds":load_seconds,
        "mean_rerank_seconds":sum(r["elapsed_reranking_s"] for r in records)/len(records),
        "process_peak_rss_kib":resource.getrusage(resource.RUSAGE_SELF).ru_maxrss,
        "catalog_exact_readback":True,"production_promoted":False})
    print((out/"comparison.json").read_text(),flush=True)


if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("--endpoint",required=True)
    p.add_argument("--directory",type=Path,required=True)
    p.add_argument("--tokenizer-sha256",required=True)
    p.add_argument("--out",type=Path,required=True)
    evaluate(p.parse_args())
