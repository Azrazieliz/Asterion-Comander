"""Train and ablate a shared neural retrieval representation on frozen native experts."""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path

import numpy as np


RANK = 48
VALIDATION_REPO = "psf/requests"
TEMPERATURE = 16
LATENT_SCALE = 8 / np.sqrt(RANK)


def unit(values):
    return values / np.maximum(np.linalg.norm(values, axis=1, keepdims=True), 1e-12)


def vectors(path, kind, count):
    with np.load(path, allow_pickle=False) as data:
        matrix = np.stack([data[f"{index}_{kind}"] for index in range(count)]).astype(np.float32)
    if not np.isfinite(matrix).all():
        raise ValueError("nonfinite_native_embedding")
    return unit(matrix)


def metrics(scores):
    orders = np.argsort(-scores, axis=1, kind="stable")
    ranks = np.argmax(orders == np.arange(len(scores))[:, None], axis=1) + 1
    return {"rank_one": int(np.sum(ranks == 1)), "rank_five": int(np.sum(ranks <= 5)),
            "mrr": round(float(np.mean(1 / ranks)), 6), "case_ranks": ranks.tolist()}


def latent(queries, sources, weights):
    return np.tanh(queries @ weights) @ np.tanh(sources @ weights).T * LATENT_SCALE


def fit(queries, sources, base, validation, seed, *, permute=False):
    """Jointly optimize both expert projections with one original-source ranking loss."""
    rng = np.random.default_rng(seed)
    weights = rng.normal(0, 0.10, size=(queries.shape[1], RANK)).astype(np.float32)
    gradient_mean = np.zeros_like(weights)
    gradient_square = np.zeros_like(weights)
    labels = rng.permutation(len(queries)) if permute else np.arange(len(queries))
    trace = []
    best = None
    for step in range(1, 161):
        query_latent, source_latent = np.tanh(queries @ weights), np.tanh(sources @ weights)
        logits = base + query_latent @ source_latent.T * LATENT_SCALE
        exponent = np.exp(logits - logits.max(axis=1, keepdims=True))
        probabilities = exponent / exponent.sum(axis=1, keepdims=True)
        loss = -np.log(probabilities[np.arange(len(queries)), labels] + 1e-20).mean()
        gradient = probabilities
        gradient[np.arange(len(queries)), labels] -= 1
        gradient *= LATENT_SCALE / len(queries)
        query_gradient = (gradient @ source_latent) * (1 - query_latent ** 2)
        source_gradient = (gradient.T @ query_latent) * (1 - source_latent ** 2)
        combined = queries.T @ query_gradient + sources.T @ source_gradient + 0.003 * weights
        gradient_mean = 0.9 * gradient_mean + 0.1 * combined
        gradient_square = 0.999 * gradient_square + 0.001 * combined ** 2
        weights -= 0.003 * (gradient_mean / (1 - 0.9 ** step)) / (
            np.sqrt(gradient_square / (1 - 0.999 ** step)) + 1e-8)
        if step % 10 == 0:
            q, s, starting = validation
            result = metrics(starting + latent(q, s, weights))
            trace.append({"step": step, "train_nll": float(loss), "validation": result})
            if best is None or result["mrr"] > best[0]["validation"]["mrr"]:
                best = trace[-1], weights.copy()
    return best[1], best[0]["step"], trace


def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def run(corpus_path, retriever_path, code_path, out):
    corpus = json.loads(corpus_path.read_text(encoding="utf-8"))
    train, test = corpus["train"], corpus["holdout"]
    assert not {row["repository"] for row in train} & {row["repository"] for row in test}
    fitted = np.array([i for i, row in enumerate(train) if row["repository"] != VALIDATION_REPO])
    validation = np.array([i for i, row in enumerate(train) if row["repository"] == VALIDATION_REPO])
    heldout = np.arange(len(train), len(train) + len(test))
    count = len(train) + len(test)
    rq, rs = [vectors(retriever_path, kind, count) for kind in ("query", "source")]
    cq, cs = [vectors(code_path, kind, count) for kind in ("query", "source")]
    raw_neural = TEMPERATURE * (rq @ rs.T)
    # Match the previously measured 21/32 configuration. Domain means are
    # fixed using the previously public training sources, with no holdout inputs.
    retrieval_center = rs[:len(train)].mean(axis=0)
    code_center = cs[:len(train)].mean(axis=0)
    rq, rs = unit(rq - retrieval_center), unit(rs - retrieval_center)
    cq, cs = unit(cq - code_center), unit(cs - code_center)
    base, code = TEMPERATURE * (rq @ rs.T), TEMPERATURE * (cq @ cs.T)
    joint_q, joint_s = np.concatenate((rq, cq), axis=1), np.concatenate((rs, cs), axis=1)
    report = {"corpus_sha256": digest(corpus_path), "retriever_latents_sha256": digest(retriever_path),
              "coder_latents_sha256": digest(code_path), "train": len(fitted),
              "validation": len(validation), "validation_repository": VALIDATION_REPO,
              "sealed_test": len(test), "parameters": {}, "seeds": {}}
    heldout_index = np.ix_(heldout, heldout)
    observed = {"retriever": base[heldout_index], "retriever_uncentered": raw_neural[heldout_index],
                "coder": code[heldout_index],
                "equal_score_fusion": ((base + code) / 2)[heldout_index]}
    report["baseline"] = {name: metrics(scores) for name, scores in observed.items()}
    arrays = dict(observed)
    for seed in (101, 203, 307):
        arms = {}
        for name, q, s, shuffled in (
                ("joint", joint_q, joint_s, False), ("retriever_only_trained", rq, rs, False),
                ("joint_shuffled_targets", joint_q, joint_s, True)):
            weights, step, trace = fit(q[fitted], s[fitted], base[np.ix_(fitted, fitted)],
                                      (q[validation], s[validation], base[np.ix_(validation, validation)]),
                                      seed, permute=shuffled)
            scores = base[heldout_index] + latent(q[heldout], s[heldout], weights)
            arrays[f"{name}_{seed}_parameters"] = weights
            arrays[f"{name}_{seed}_scores"] = scores
            arms[name] = {"validation_selected_step": step, "training_trace": trace, "test": metrics(scores)}
            report["parameters"][name] = int(weights.size)
            if name == "joint":
                ablated = base[heldout_index] + latent(rq[heldout], rs[heldout], weights[:rq.shape[1]])
                arrays[f"joint_coder_masked_{seed}_scores"] = ablated
                arms["joint_coder_masked"] = {"test": metrics(ablated)}
        report["seeds"][str(seed)] = arms
    out.mkdir(parents=True, exist_ok=True)
    np.savez_compressed(out / "trained-representations-and-scores.npz", **arrays)
    report["weights_and_scores_sha256"] = digest(out / "trained-representations-and-scores.npz")
    (out / "study.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")
    print(json.dumps({"baseline": {key: val["rank_one"] for key, val in report["baseline"].items()},
          "trained": {seed: {key: value["test"]["rank_one"] for key, value in arms.items()}
                      for seed, arms in report["seeds"].items()}}, indent=2))


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--corpus", type=Path, required=True)
    parser.add_argument("--retriever", type=Path, required=True)
    parser.add_argument("--coder", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    run(args.corpus, args.retriever, args.coder, args.out)
