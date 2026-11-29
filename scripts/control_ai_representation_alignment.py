"""Train a frozen-token embedding projection and test lexical transfer on disjoint words."""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import re

from gguf import GGUFReader
from gguf.quants import dequantize
import numpy as np

WORD = re.compile(rb"[A-Za-z][A-Za-z0-9_]{2,31}")


def lexical_index(reader):
    field = reader.fields["tokenizer.ggml.tokens"]
    result = {}
    for token, part in enumerate(field.data):
        raw = bytes(field.parts[part])
        if WORD.fullmatch(raw):
            result.setdefault(raw, token)
    return result


def vectors(reader, ids):
    tensor = next(t for t in reader.tensors if t.name == "token_embd.weight")
    subset = tensor.data[np.asarray(ids)]
    return dequantize(subset, tensor.tensor_type).astype(np.float32)


def describe(reader):
    arch = reader.fields["general.architecture"].contents()
    keys = ("embedding_length", "block_count", "attention.head_count",
            "attention.head_count_kv", "attention.key_length", "attention.value_length", "ssm.state_size")
    result = {"architecture": arch}
    for key in keys:
        field = reader.fields.get(f"{arch}.{key}")
        if field is not None:
            result[key] = field.contents()
    return result


def normalized(matrix):
    return matrix / np.maximum(np.linalg.norm(matrix, axis=1, keepdims=True), 1e-8)


def metrics(mapped, target):
    scores = normalized(mapped) @ normalized(target).T
    correct = scores.diagonal()
    rank = 1 + np.count_nonzero(scores > correct[:, None], axis=1)
    return {"top1": float(np.mean(rank == 1)), "top5": float(np.mean(rank <= 5)),
            "mean_reciprocal_rank": float(np.mean(1 / rank)), "mean_matched_cosine": float(correct.mean())}


def fit(source_path, target_path, out, train_size, test_size):
    if train_size < 100 or test_size < 50:
        raise ValueError("independent_fit_requires_nontrivial_splits")
    source, target = GGUFReader(source_path), GGUFReader(target_path)
    source_vocab, target_vocab = lexical_index(source), lexical_index(target)
    unique = {}
    for token in sorted(source_vocab.keys() & target_vocab.keys()):
        unique.setdefault(token.lower(), token)
    population = list(unique.values())
    if len(population) < train_size + test_size:
        raise ValueError("not_enough_exact_lexical_matches")
    rng = np.random.default_rng(731)
    words = [population[i] for i in rng.permutation(len(population))[:train_size + test_size]]
    x = vectors(source, [source_vocab[word] for word in words])
    y = vectors(target, [target_vocab[word] for word in words])
    xp, yp = x[:train_size].mean(axis=0), y[:train_size].mean(axis=0)
    x = normalized(x - xp)
    y = normalized(y - yp)
    train_x, train_y = x[:train_size], y[:train_size]
    alpha = 0.15
    cov = train_x.T @ train_x
    cov.flat[::cov.shape[0] + 1] += alpha
    fit_map = np.linalg.solve(cov, train_x.T @ train_y)
    shuffled_map = np.linalg.solve(cov, train_x.T @ train_y[rng.permutation(train_size)])
    measured = metrics(x[train_size:] @ fit_map, y[train_size:])
    shuffled = metrics(x[train_size:] @ shuffled_map, y[train_size:])
    out.mkdir(parents=True, exist_ok=True)
    parameters = out / "trained-projection.npz"
    np.savez(parameters, projection=fit_map, source_center=xp, target_center=yp)
    train = b"\n".join(words[:train_size]) + b"\n"
    heldout = b"\n".join(words[train_size:]) + b"\n"
    (out / "train-words.txt").write_bytes(train)
    (out / "heldout-words.txt").write_bytes(heldout)
    report = {"source_model": source_path.name, "target_model": target_path.name,
              "source_shape": describe(source), "target_shape": describe(target),
              "train_items": train_size, "heldout_items": test_size, "ridge_alpha": alpha,
              "inference_backend": "host CPU over pinned GGUF token embeddings",
              "training_split_sha256": hashlib.sha256(train).hexdigest(),
              "holdout_split_sha256": hashlib.sha256(heldout).hexdigest(),
              "trained_projection_sha256": hashlib.sha256(parameters.read_bytes()).hexdigest(),
              "trained": measured, "shuffled_labels": shuffled, "uniform_guess_top1": 1 / test_size,
              "token_embedding_retrieval_only": True, "kv_cache_transfer_tested": False,
              "downstream_quality_verified": False}
    (out / "comparison.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2), flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--target", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--train", type=int, default=3200)
    parser.add_argument("--holdout", type=int, default=512)
    args = parser.parse_args()
    fit(args.source, args.target, args.out, args.train, args.holdout)
