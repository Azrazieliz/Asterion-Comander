"""Probe whether a learned map transfers contextual repository query vectors."""
from __future__ import annotations

import argparse
import ast
import hashlib
import json
from pathlib import Path
import subprocess
import time

import numpy as np

from asterion_remote.independent_dev_executor import _committed_source, verified_commit
from scripts.control_ai_compound import NativeModel
from scripts.control_ai_representation_alignment import metrics, normalized


def repository_corpus(root, baseline, train_count, holdout_count, *, roots=("asterion_remote", "scripts")):
    """Use disjoint committed files for training and holdout and keep exact source handles."""
    raw = subprocess.check_output(["git", "-C", str(root), "ls-tree", "-r", "-z", "--name-only",
                                   baseline, "--", *roots])
    groups = {}
    for path in raw.decode().split("\0"):
        if not path.endswith(".py"):
            continue
        source = _committed_source(root, baseline, path)
        try:
            code = source.decode("utf-8")
            tree = ast.parse(code, filename=path)
        except (UnicodeError, SyntaxError):
            continue
        lines = code.splitlines(keepends=True)
        functions = []
        for node in ast.walk(tree):
            if not isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
                continue
            doc = ast.get_docstring(node)
            if not doc or not 28 <= len(doc) <= 700 or len(node.body) < 2:
                continue
            body = node.body[1].lineno
            text = "".join(lines[body - 1:node.end_lineno])
            if not 80 <= len(text) <= 1100:
                continue
            if doc.split()[0].lower() in {"todo", "deprecated"}:
                continue
            functions.append({"path": path, "first_line": body, "last_line": node.end_lineno,
                              "blob_sha256": hashlib.sha256(source).hexdigest(),
                              "excerpt_sha256": hashlib.sha256(text.encode()).hexdigest(),
                              "query": doc, "source": text})
        if functions:
            groups[path] = functions
    order = sorted(groups)
    rng = np.random.default_rng(311)
    order = [order[i] for i in rng.permutation(len(order))]
    holdout_paths = set()
    held = []
    for path in order:
        if len(held) >= holdout_count:
            break
        holdout_paths.add(path)
        held.extend(groups[path])
    train = [row for path in order if path not in holdout_paths for row in groups[path]]
    if (train_count is not None and len(train) < train_count) or len(held) < holdout_count:
        raise ValueError(f"insufficient_independent_source_examples:{len(train)}:{len(held)}")
    return {"baseline": baseline, "train": train[:train_count], "holdout": held[:holdout_count]}


def extract(endpoint, corpus, output, *, train_queries=False):
    model = NativeModel(endpoint, 6144)
    # Train on source-to-source pairs. Test separately on held-out descriptions to source.
    requests = [(index, kind, row[kind]) for index, row in enumerate(corpus["train"] + corpus["holdout"])
                for kind in ("source", "query") if kind == "source" or train_queries or index >= len(corpus["train"])]
    values = []
    started = time.monotonic()
    for begin in range(0, len(requests), 4):
        batch = requests[begin:begin+4]
        result = model.request("/v1/embeddings", {"input": [row[2] for row in batch], "encoding_format": "float"})
        ordered = sorted(result["data"], key=lambda item: item["index"])
        assert len(ordered) == len(batch)
        for (index, kind, _), entry in zip(batch, ordered):
            vector = entry["embedding"]
            if not vector or not isinstance(vector[0], (float, int)):
                raise ValueError("native_contextual_state_vector_invalid")
            values.append((index, kind, vector))
    rows = {f"{index}_{kind}": vector for index, kind, vector in values}
    with output.open("wb") as file:
        np.savez(file, **rows)
    print(f"{len(values)} measured contextual vectors in {time.monotonic() - started:.1f}s", flush=True)


def compare(corpus, source, target, out):
    train_count = len(corpus["train"])
    test_count = len(corpus["holdout"])
    indices = range(train_count + test_count)

    def stack(archive, rows, kind):
        return np.asarray([archive[f"{i}_{kind}"] for i in rows], dtype=np.float32)

    x, y = stack(source, indices, "source"), stack(target, indices, "source")
    mx, my = x[:train_count].mean(axis=0), y[:train_count].mean(axis=0)
    tx, ty = normalized(x[:train_count]-mx), normalized(y[:train_count]-my)
    ids = range(train_count, train_count + test_count)
    qx, qy = normalized(stack(source, ids, "query")-mx), normalized(stack(target, ids, "query")-my)
    wanted = y[train_count:]-my
    matrix = tx @ tx.T
    matrix.flat[::train_count+1] += 0.2
    weights = np.linalg.solve(matrix, ty)
    scrambled = np.linalg.solve(matrix, ty[np.random.default_rng(199).permutation(train_count)])
    learned = (qx @ tx.T) @ weights
    shuffled = (qx @ tx.T) @ scrambled
    report = {"baseline": corpus["baseline"], "train_contexts": train_count, "heldout_contexts": test_count,
              "file_disjoint": not ({x["path"] for x in corpus["train"]} & {x["path"] for x in corpus["holdout"]}),
              "mapped_query_to_target": metrics(learned,wanted), "shuffled": metrics(shuffled,wanted),
              "target_direct_query": metrics(qy,wanted), "source_direct_query": metrics(qx,x[train_count:]-mx),
              "uniform_guess_top1": 1/test_count, "kv_transfer_tested": False}
    out.write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("command", choices=("corpus","extract","compare"))
    parser.add_argument("--repo", type=Path, default=Path.cwd())
    parser.add_argument("--corpus", type=Path, required=True)
    parser.add_argument("--endpoint")
    parser.add_argument("--source", type=Path)
    parser.add_argument("--target", type=Path)
    parser.add_argument("--out", type=Path)
    parser.add_argument("--train", type=int, default=24)
    parser.add_argument("--holdout", type=int, default=16)
    args = parser.parse_args()
    if args.command=="corpus":
        corpus=repository_corpus(args.repo,verified_commit(args.repo),args.train,args.holdout)
        args.corpus.write_text(json.dumps(corpus,ensure_ascii=False,indent=2)+"\n",encoding="utf-8")
    else:
        corpus=json.loads(args.corpus.read_text(encoding="utf-8"))
        if args.command=="extract":
            extract(args.endpoint,corpus,args.out)
        else:
            with np.load(args.source,allow_pickle=False) as source,np.load(args.target,allow_pickle=False) as target:
                compare(corpus,source,target,args.out)
