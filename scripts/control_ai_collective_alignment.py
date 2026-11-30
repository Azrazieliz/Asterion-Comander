"""Train a contextual cross-expert adapter on licensed code, held out by repository."""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import subprocess

import numpy as np

from asterion_remote.independent_dev_executor import verified_commit
from scripts.control_ai_contextual_alignment import extract, repository_corpus
from scripts.control_ai_representation_alignment import metrics, normalized

TRAINING_REPOSITORIES = (
    ("click", "pallets/click", "fd183b2ced1cb5857784fe7fb22f4982f671f098", "src/click", "LICENSE.txt"),
    ("requests", "psf/requests", "b25c87d7cb8d6a18a37fa12442b5f883f9e41741", "src/requests", "LICENSE"),
    ("flask", "pallets/flask", "2c1b30d0503cfb064f1cb252e6614a06915a362a", "src/flask", "LICENSE.txt"),
)


def corpus(control, assets):
    train, licenses = [], {}
    for local, repo, commit, prefix, license_path in TRAINING_REPOSITORIES:
        checkout = assets / ("corpus-" + local)
        version = verified_commit(checkout)
        if version != commit:
            raise ValueError("training_repository_revision_mismatch:" + repo)
        license_text = subprocess.check_output(["git", "-C", str(checkout), "show", version + ":" + license_path])
        licenses[repo] = {"revision": version, "path": license_path,
                          "sha256": hashlib.sha256(license_text).hexdigest(), "text": license_text.decode("utf-8")}
        curated = repository_corpus(checkout, version, None, 0, roots=(prefix,))
        train.extend({"repository": repo, **entry} for entry in curated["train"])
    by_text = {row["excerpt_sha256"]: row for row in train}
    balanced = sorted(by_text.values(), key=lambda row: row["excerpt_sha256"])
    if len(balanced) < 75:
        raise ValueError("insufficient_independent_upstream_examples")
    version = verified_commit(control)
    held = repository_corpus(control, version, 0, 32)["holdout"]
    return {"baseline": version, "licenses": licenses, "train": balanced[:128],
            "holdout": [{"repository": "Azrazieliz/Asterion-Comander", **entry} for entry in held]}


def fit(query, targets, *, seed=410, steps=240):
    """A learned bottleneck projection optimized for retrieval, with full-batch Adam."""
    rng = np.random.default_rng(seed)
    first = (rng.standard_normal((query.shape[1], 64)) * 0.05).astype(np.float32)
    second = (rng.standard_normal((64, targets.shape[1])) * 0.02).astype(np.float32)
    parameters = (first, second)
    average = [np.zeros_like(item) for item in parameters]
    square = [np.zeros_like(item) for item in parameters]
    labels = np.arange(len(query))
    losses = []
    for turn in range(1, steps + 1):
        hidden = np.tanh(query @ first)
        scores = (hidden @ second) @ targets.T * 9
        scores -= scores.max(axis=1, keepdims=True)
        probs = np.exp(scores)
        probs /= probs.sum(axis=1, keepdims=True)
        if turn in {1, steps}:
            losses.append(float(-np.log(probs[labels, labels]).mean()))
        probs[labels, labels] -= 1
        delta = (probs @ targets) * (9 / len(query))
        gradients = (query.T @ ((delta @ second.T) * (1 - hidden ** 2)), hidden.T @ delta)
        for weight, grad, m, v in zip(parameters, gradients, average, square):
            grad += 0.001 * weight
            m[:] = 0.9 * m + 0.1 * grad
            v[:] = 0.999 * v + 0.001 * grad ** 2
            weight -= 0.003 * (m / (1 - 0.9 ** turn)) / (np.sqrt(v / (1 - 0.999 ** turn)) + 1e-8)
    return first, second, losses


def compare(dataset, source_file, target_file, output):
    train_count = len(dataset["train"])
    all_rows = train_count + len(dataset["holdout"])
    with np.load(source_file, allow_pickle=False) as source, np.load(target_file, allow_pickle=False) as target:
        def stack(archive, kind, rows):
            return np.asarray([archive[f"{i}_{kind}"] for i in rows], dtype=np.float32)

        source_code = stack(source, "source", range(all_rows))
        target_code = stack(target, "source", range(all_rows))
        source_query = stack(source, "query", range(all_rows))
        target_query = stack(target, "query", range(train_count, all_rows))
    source_center = source_query[:train_count].mean(axis=0)
    target_center = target_code[:train_count].mean(axis=0)
    x = normalized(source_query - source_center)
    y = normalized(target_code - target_center)
    source_code_center = source_code[:train_count].mean(axis=0)
    sampled = np.random.default_rng(199).permutation(train_count)
    first, second, losses = fit(x[:train_count], y[:train_count])
    bad_first, bad_second, bad_losses = fit(x[:train_count], y[:train_count][sampled])
    q = x[train_count:]
    held = y[train_count:]
    learned = np.tanh(q @ first) @ second
    shuffled = np.tanh(q @ bad_first) @ bad_second
    source_code_train = normalized(source_code[:train_count] - source_code_center)
    gram = source_code_train @ source_code_train.T
    gram.flat[::train_count + 1] += 0.2
    ridge = (normalized(source_query[train_count:] - source_code_center) @ source_code_train.T) @ (
        np.linalg.solve(gram, y[:train_count]))
    direct_target = normalized(target_query - target_center)
    report = {
        "fit_examples": train_count, "held_out_asterion_examples": len(held),
        "training_repositories": sorted({row["repository"] for row in dataset["train"]}),
        "heldout_revision": dataset["baseline"],
        "first_and_last_train_loss": losses, "first_and_last_shuffled_train_loss": bad_losses,
        "learned_query_projection": metrics(learned, held), "shuffled_projection": metrics(shuffled, held),
        "source_code_to_target_code_ridge": metrics(ridge, held),
        "target_direct": metrics(direct_target, held),
        "source_direct": metrics(normalized(source_query[train_count:] - source_code_center),
                                 source_code[train_count:] - source_code_center),
        "generation_or_kv_transfer_verified": False,
    }
    output.mkdir(parents=True, exist_ok=True)
    np.savez_compressed(output / "trained-projection.npz", source_center=source_center,
                        target_center=target_center, first=first, second=second,
                        bad_first=bad_first, bad_second=bad_second)
    methods = {"learned": learned, "shuffled": shuffled, "ridge": ridge, "target": direct_target}
    scores = {name: normalized(matrix) @ held.T for name, matrix in methods.items()}
    np.savez_compressed(output / "heldout-scores.npz", **scores)
    (output / "alignment-report.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2), flush=True)


def route(dataset, output, paths):
    """Fit a confidence selector across experts and compare it on independent sources."""
    n = len(dataset["train"])
    size = n + len(dataset["holdout"])
    names = tuple(paths)
    all_scores = []
    for path in paths.values():
        with np.load(path, allow_pickle=False) as package:
            sources = np.asarray([package[f"{i}_source"] for i in range(size)], dtype=np.float32)
            queries = np.asarray([package[f"{i}_query"] for i in range(size)], dtype=np.float32)
        center = sources[:n].mean(axis=0)
        vectors = normalized(sources - center)
        requests = normalized(queries - center)
        all_scores.append((requests[:n] @ vectors[:n].T, requests[n:] @ vectors[n:].T))

    def observations(partition):
        scores = np.asarray([pair[partition] for pair in all_scores])
        first = np.argmax(scores, axis=2)
        correct = (first == np.arange(scores.shape[1])[None, :]).T.astype(np.float32)
        best_two = np.sort(np.partition(scores, -2, axis=2)[:, :, -2:], axis=2)
        absolute = best_two[:, :, 1]
        margin = absolute - best_two[:, :, 0]
        return correct, np.concatenate((absolute.T, margin.T), axis=1)

    training, x = observations(0)
    heldout, z = observations(1)
    center, scale = x.mean(axis=0), np.maximum(x.std(axis=0), 1e-5)
    x = (x - center) / scale
    z = (z - center) / scale
    w = np.zeros((x.shape[1], len(names)), dtype=np.float32)
    bias = np.zeros(len(names), dtype=np.float32)
    for _ in range(400):
        error = (1 / (1 + np.exp(-np.clip(x @ w + bias, -30, 30))) - training) / len(x)
        w -= 0.05 * (x.T @ error + 0.02 * w)
        bias -= 0.05 * error.sum(axis=0)
    chosen = np.argmax(z @ w + bias, axis=1)
    count = int(heldout[np.arange(len(heldout)), chosen].sum())
    report = {"fit_examples": n, "holdout_examples": len(heldout), "frozen_retrieval_experts": list(names),
              "fixed_expert_top1": {name: int(heldout[:, i].sum()) for i, name in enumerate(names)},
              "router_top1": count, "oracle_possible_top1": int(heldout.max(axis=1).sum()),
              "expert_chosen": {name: int((chosen == i).sum()) for i, name in enumerate(names)},
              "every_expert_was_queried": True}
    np.savez_compressed(output / "trained-router.npz", weights=w, bias=bias, center=center, scale=scale,
                        choices=chosen, heldout_correct=heldout)
    (output / "routing-report.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2), flush=True)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("operation", choices=("corpus", "extract", "compare"))
    parser.add_argument("--corpus", type=Path, required=True)
    parser.add_argument("--assets", type=Path)
    parser.add_argument("--endpoint")
    parser.add_argument("--source", type=Path)
    parser.add_argument("--target", type=Path)
    parser.add_argument("--out", type=Path)
    args = parser.parse_args()
    if args.operation == "corpus":
        data = corpus(Path.cwd(), args.assets)
        args.corpus.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
        print(len(data["train"]), "training examples;", len(data["holdout"]), "repository-held-out Asterion examples")
    else:
        data = json.loads(args.corpus.read_text(encoding="utf-8"))
        if args.operation == "extract":
            extract(args.endpoint, data, args.out, train_queries=True)
        else:
            compare(data, args.source, args.target, args.out)


if __name__ == "__main__":
    main()
