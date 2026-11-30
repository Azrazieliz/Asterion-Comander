"""Train a code-to-code repair expert on real, licensed, pinned defect repairs.

This is a candidate specialist, not a central reasoning model. External history
is read as data only. Model-generated Asterion code is tested exclusively by the
existing network-isolated test runner with immutable trusted tests.
"""
from __future__ import annotations

import argparse
import ast
import hashlib
import json
import os
from pathlib import Path
import random
import re
import subprocess
import textwrap

from asterion_remote.isolated_test_runner import IsolatedContainerTests

METADATA = "11c5f1eea954a42132cfd06bf257766a7963e0fd"
MODEL = "Salesforce/codet5p-220m"
REVISION = "bf083cfd2992d3c59db0f16cdcba4670b9e72ebc"
PROJECTS = {
    "black": ("https://github.com/psf/black", "train"),
    "scrapy": ("https://github.com/scrapy/scrapy", "train"),
    "httpie": ("https://github.com/httpie/cli", "train"),
    "cookiecutter": ("https://github.com/cookiecutter/cookiecutter", "train"),
    "tornado": ("https://github.com/tornadoweb/tornado", "validation"),
    "fastapi": ("https://github.com/fastapi/fastapi", "holdout"),
}
CASES = (
    {"id": "staging_atomicity", "fixed": "d75b9d323030b2b42bf1a504a63a6dfaae64f731",
     "baseline": "d75b9d323030b2b42bf1a504a63a6dfaae64f731^",
     "path": "scripts/control_ai_android_requirements.py", "symbol": None,
     "tests": ["tests/test_control_android_requirements_staging.py"],
     "goal": "Do not create any staged destination until the complete snapshot has been serialized and encoded as UTF-8. Preserve exclusive creation, schema, newline and existing destination protection."},
    {"id": "parser_repair_feedback", "fixed": "02bf277475bb51ac15e2f68a61ccc87ab0e3ba62",
     "baseline": "c8c2788d72fee708250ab349703eec71e7ac652f",
     "path": "asterion_remote/independent_dev_executor.py",
     "symbol": "CandidateExecutor._check_file",
     "tests": ["tests/test_control_ai_executor.py"],
     "goal": "On static Python or JSON parse failure preserve the reviewed relative filename, one-based parser line and column and bounded real parser message in CandidateRejected.diagnostic; preserve its original reason, all validation and authorization guards, and do not execute candidate source."},
)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    pending = path.with_suffix(path.suffix + ".pending")
    pending.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    pending.replace(path)


def git(root, *args, timeout=180):
    return subprocess.run(["git", "-C", str(root), *args], check=True,
                          capture_output=True, timeout=timeout,
                          env={**os.environ, "GIT_TERMINAL_PROMPT": "0"}).stdout


def setup_repo(root, url):
    root.mkdir(parents=True, exist_ok=True)
    git(root, "init", "-q")
    git(root, "remote", "add", "origin", url)


def source(root, revision, path):
    return git(root, "show", revision + ":" + path)


def licensed(root, revision, out):
    for path in ("LICENSE", "LICENSE.txt", "LICENSE.rst", "COPYING"):
        try:
            raw = source(root, revision, path)
        except subprocess.CalledProcessError:
            continue
        low = raw.decode("utf-8").lower()
        if "permission is hereby granted, free of charge" in low:
            kind = "MIT"
        elif "redistribution and use in source and binary forms" in low:
            kind = "BSD-family"
        elif "apache license" in low and "version 2.0" in low:
            kind = "Apache-2.0"
        else:
            continue
        digest = sha(raw)
        destination = out / "licenses" / (digest + ".txt")
        destination.parent.mkdir(exist_ok=True)
        destination.write_bytes(raw)
        return {"path": path, "sha256": digest, "kind": kind}
    raise ValueError("no_admitted_permissive_license_at_exact_revision")


def function_spans(code):
    """Return unique qualified declarations and complete original line intervals."""
    found = {}

    class Visitor(ast.NodeVisitor):
        def __init__(self):
            self.scope = []

        def visit_ClassDef(self, node):
            self.scope.append(node.name)
            self.generic_visit(node)
            self.scope.pop()

        def visit_FunctionDef(self, node):
            name = ".".join([*self.scope, node.name])
            start = min([node.lineno, *(d.lineno for d in node.decorator_list)])
            interval = (start, node.end_lineno, ast.dump(node, include_attributes=False))
            found[name] = interval if name not in found else None
            self.scope.append(node.name)
            self.generic_visit(node)
            self.scope.pop()

        visit_AsyncFunctionDef = visit_FunctionDef

    Visitor().visit(ast.parse(code))
    return {name: span for name, span in found.items() if span is not None}


def region(code, interval):
    first, last = interval[:2]
    return textwrap.dedent("".join(code.splitlines(keepends=True)[first-1:last]))


def gather(root, out):
    metadata = root / "metadata"
    setup_repo(metadata, "https://github.com/soarsmu/BugsInPy")
    git(metadata, "fetch", "--depth=1", "origin", METADATA)
    git(metadata, "checkout", "--detach", METADATA)
    rows, skipped, seen, input_splits = [], [], set(), {}
    for project, (url, split) in PROJECTS.items():
        repo = root / project
        try:
            setup_repo(repo, url)
            bugs = []
            folder = metadata / "projects" / project / "bugs"
            for item in sorted(folder.glob("*/bug.info"), key=lambda p: int(p.parent.name))[:24]:
                fields = dict(re.findall(r'^(\w+)="([^"\n]*)"', item.read_text(), re.M))
                before, after = fields.get("buggy_commit_id", ""), fields.get("fixed_commit_id", "")
                if not all(re.fullmatch(r"[a-f0-9]{40}", v) for v in (before, after)):
                    continue
                bugs.append((item.parent.name, before, after, fields.get("test_file", "")))
            git(repo, "fetch", "--depth=1", "--filter=blob:none", "origin",
                *sorted({v for _, a, b, _ in bugs for v in (a, b)}), timeout=300)
        except (OSError, ValueError, subprocess.SubprocessError) as error:
            skipped.append({"project": project, "reason": type(error).__name__})
            continue
        for bug, before, after, test in bugs:
            try:
                licenses = [licensed(repo, rev, out) for rev in (before, after)]
                goal = git(repo, "show", "-s", "--format=%s", after).decode("utf-8").strip()
                changed = git(repo, "diff", "--name-only", "-z", "--diff-filter=M", before, after)
                for path in changed.decode("utf-8").strip("\0").split("\0"):
                    if not path.endswith(".py") or any(p in {"test", "tests"} for p in Path(path).parts) or Path(path).name.startswith("test_"):
                        continue
                    old, new = source(repo, before, path), source(repo, after, path)
                    if max(len(old), len(new)) > 250000:
                        continue
                    a, b = old.decode("utf-8"), new.decode("utf-8")
                    left, right = function_spans(a), function_spans(b)
                    for name in sorted(left.keys() & right.keys()):
                        if left[name][2] == right[name][2]:
                            continue
                        x, y = region(a, left[name]), region(b, right[name])
                        if max(len(x), len(y)) > 6000 or min(len(x), len(y)) < 20:
                            continue
                        identity = (sha(x.encode()), sha(y.encode()))
                        if identity in seen or input_splits.get(identity[0], split) != split:
                            continue
                        seen.add(identity)
                        input_splits[identity[0]] = split
                        rows.append({"project": project, "url": url, "split": split, "bug": bug,
                                     "before": before, "after": after, "path": path, "symbol": name,
                                     "before_file_sha256": sha(old), "after_file_sha256": sha(new),
                                     "before_region_sha256": identity[0], "after_region_sha256": identity[1],
                                     "licenses": licenses, "test_reference": test, "goal": goal,
                                     "input": x, "target": y})
            except (OSError, ValueError, SyntaxError, UnicodeError, subprocess.SubprocessError) as error:
                skipped.append({"project": project, "bug": bug, "reason": type(error).__name__})
    write_json(out / "corpus.json", rows)
    write_json(out / "corpus-provenance.json", {"metadata_revision": METADATA, "projects": PROJECTS,
              "counts": {s: sum(r["split"] == s for r in rows) for s in ("train", "validation", "holdout")},
              "corpus_sha256": sha((out / "corpus.json").read_bytes()), "skipped": skipped,
              "qualification": "Historical curated defect pairs; upstream historical tests not independently replayed by this collector."})
    return rows


def prompt(row):
    return ("Repair the following Python source. Return the corrected source only.\n"
            "Required behavior: " + row["goal"] + "\nRegression reference: " +
            row.get("test_reference", "") + "\nOriginal source:\n" + row["input"])


def prepare_case(case, repo, root, image):
    case = dict(case)
    baseline = git(repo, "rev-parse", case["baseline"]).decode().strip()
    case["baseline"] = baseline
    path = case["path"]
    original = source(repo, baseline, path)
    reference = source(repo, case["fixed"], path)
    a, b = original.decode("utf-8"), reference.decode("utf-8")
    case["original"] = a
    if case["symbol"]:
        left, right = function_spans(a), function_spans(b)
        case["interval"] = left[case["symbol"]][:2]
        case["input"] = region(a, left[case["symbol"]])
        case["target"] = region(b, right[case["symbol"]])
    else:
        case["input"], case["target"] = a, b
    case["test_reference"] = "; ".join(case["tests"])
    case["worktree"] = root / case["id"]
    git(repo, "worktree", "add", "--detach", str(case["worktree"]), baseline)
    for name in case["tests"]:
        destination = case["worktree"] / name
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(source(repo, case["fixed"], name))
        git(case["worktree"], "add", "--", name)
    runner = IsolatedContainerTests(image, {case["id"]: case["tests"]})
    case["runner"] = runner
    def gate(data):
        (case["worktree"] / path).write_bytes(data)
        git(case["worktree"], "add", "--", path)
        return runner(case["worktree"], case["id"])
    case["baseline_receipt"] = gate(original)
    case["reference_receipt"] = gate(reference)
    gate_original = case["worktree"] / path
    gate_original.write_bytes(original)
    git(case["worktree"], "add", "--", path)
    return case


def verify_generated(case, generated):
    if not generated.strip():
        return {"error": "empty_generation", "verified": False}
    try:
        tree = ast.parse(generated)
        if case["symbol"]:
            expected = case["symbol"].split(".")[-1]
            if len(tree.body) != 1 or not isinstance(tree.body[0], (ast.FunctionDef, ast.AsyncFunctionDef)) or tree.body[0].name != expected:
                return {"error": "wrong_reviewed_declaration", "verified": False}
            lines = case["original"].splitlines(keepends=True)
            first, last = case["interval"]
            indent = re.match(r"[ \t]*", lines[first-1])[0]
            replacement = textwrap.indent(generated.rstrip() + "\n", indent)
            updated = "".join(lines[:first-1]) + replacement + "".join(lines[last:])
        else:
            updated = generated.rstrip() + "\n"
        ast.parse(updated)
    except SyntaxError as exc:
        return {"error": "candidate_source_syntax_failed", "line": exc.lineno,
                "column": exc.offset, "detail": exc.msg, "verified": False}
    worktree = case["worktree"]
    (worktree / case["path"]).write_text(updated, encoding="utf-8", newline="")
    git(worktree, "add", "--", case["path"])
    try:
        result = case["runner"](worktree, case["id"])
    finally:
        (worktree / case["path"]).write_text(case["original"], encoding="utf-8", newline="")
        git(worktree, "add", "--", case["path"])
    return {"verified": result["exit_code"] == 0, "test": result,
            "candidate_sha256": sha(updated.encode())}


def run(args):
    import torch
    from huggingface_hub import HfApi, snapshot_download
    from peft import LoraConfig, TaskType, get_peft_model
    from transformers import AutoModelForSeq2SeqLM, AutoTokenizer

    out, root, repo = args.out.resolve(), args.scratch.resolve(), Path.cwd()
    out.mkdir(parents=True, exist_ok=True)
    root.mkdir(parents=True, exist_ok=True)
    torch.manual_seed(20261201)
    rng = random.Random(20261201)
    torch.set_num_threads(4)
    torch.set_num_interop_threads(1)
    rows = gather(root, out)
    info = HfApi(token=False).model_info(MODEL, revision=REVISION)
    if info.sha != REVISION or (info.card_data or {}).get("license") != "bsd-3-clause":
        raise RuntimeError("model_revision_or_license_mismatch")
    weights = Path(snapshot_download(MODEL, revision=REVISION, token=False,
                   allow_patterns=["*.json", "*.txt", "*.model", "pytorch_model.bin", "*.safetensors"]))
    manifest = {}
    for file in weights.rglob("*"):
        if file.is_file():
            with file.open("rb") as stream:
                manifest[str(file.relative_to(weights))] = hashlib.file_digest(stream, "sha256").hexdigest()
    write_json(out / "foundation.json", {"model": MODEL, "revision": REVISION, "license": "bsd-3-clause",
               "files": manifest, "torch": torch.__version__, "device": "cpu"})
    tokenizer = AutoTokenizer.from_pretrained(weights, local_files_only=True, trust_remote_code=False)
    model = AutoModelForSeq2SeqLM.from_pretrained(weights, local_files_only=True, trust_remote_code=False)
    admitted = {s: [] for s in ("train", "validation", "holdout")}
    excluded = {s: 0 for s in admitted}
    for row in rows:
        n, m = len(tokenizer(prompt(row)).input_ids), len(tokenizer(row["target"]).input_ids)
        if n > 512 or m > 512:
            excluded[row["split"]] += 1
            continue
        admitted[row["split"]].append(row)
    write_json(out / "admission.json", {"counts": {s: len(v) for s, v in admitted.items()},
               "excluded_for_length": excluded, "input_limit": 512, "target_limit": 512,
               "scope": "localized code repair only; no source or target truncation"})
    if any(len(admitted[s]) < n for s, n in {"train": 24, "validation": 4, "holdout": 4}.items()):
        raise RuntimeError("insufficient_independent_admitted_corpus")
    prepared = [prepare_case(c, repo, root, args.test_image) for c in CASES]
    write_json(out / "asterion-reference-gates.json", [
        {k: c[k] for k in ("id", "baseline", "fixed", "path", "tests", "baseline_receipt", "reference_receipt")}
        for c in prepared])
    if any(c["baseline_receipt"]["exit_code"] != 1 or c["reference_receipt"]["exit_code"] != 0 for c in prepared):
        raise RuntimeError("actual_asterion_reference_gate_not_reproduced")

    def generation(row):
        model.eval()
        inputs = tokenizer(prompt(row), return_tensors="pt")
        budget = min(1024, max(256, inputs.input_ids.shape[1] + 384))
        with torch.inference_mode():
            result = model.generate(**inputs, max_new_tokens=budget, do_sample=False, num_beams=1)[0]
        generated = tokenizer.decode(result, skip_special_tokens=True, clean_up_tokenization_spaces=False)
        return generated, {"generated_tokens": len(result)-1, "budget": budget,
                           "eos": tokenizer.eos_token_id in result[1:].tolist()}

    held = admitted["holdout"][:8]

    def evaluate(label):
        result = {"external": [], "asterion": []}
        for row in held:
            generated, info = generation(row)
            result["external"].append({"project": row["project"], "bug": row["bug"], "symbol": row["symbol"],
                                       "input": row["input"], "reference": row["target"], "generated": generated,
                                       "exact_match": generated.strip() == row["target"].strip(), **info})
        for case in prepared:
            generated, info = generation(case)
            result["asterion"].append({"id": case["id"], "input": case["input"], "generated": generated,
                                      **info, **verify_generated(case, generated)})
        write_json(out / (label + ".json"), result)
        return result

    model = get_peft_model(model, LoraConfig(task_type=TaskType.SEQ_2_SEQ_LM, r=8,
                          lora_alpha=16, lora_dropout=0.05, target_modules=["q", "v"]))
    model.config.use_cache = False
    parameters = [p for p in model.parameters() if p.requires_grad]
    optimizer = torch.optim.AdamW(parameters, lr=2e-4)
    train = admitted["train"]
    order = list(range(len(train))) * 3
    rng.shuffle(order)
    steps = min(96, len(order))
    scheduler = torch.optim.lr_scheduler.LambdaLR(optimizer, lambda i: max(0.1, 1-i/steps))
    losses, validation, best = [], [], None

    def digest():
        h = hashlib.sha256()
        for name, value in model.named_parameters():
            if value.requires_grad:
                h.update(name.encode())
                h.update(value.detach().cpu().contiguous().numpy().tobytes())
        return h.hexdigest()

    initial = digest()
    write_json(out / "training-start.json", {"steps": steps, "trainable_parameters": sum(p.numel() for p in parameters),
               "initial_trainable_sha256": initial, "training_examples": len(train),
               "optimizer": "AdamW", "learning_rate": 2e-4, "objective": "teacher-forced fixed-source token likelihood"})

    def loss(row):
        x = tokenizer(prompt(row), return_tensors="pt")
        y = tokenizer(row["target"], return_tensors="pt").input_ids
        return model(**x, labels=y).loss

    for step, index in enumerate(order[:steps], 1):
        model.train()
        optimizer.zero_grad(set_to_none=True)
        value = loss(train[index])
        if not torch.isfinite(value):
            raise RuntimeError("nonfinite_training_loss")
        value.backward()
        torch.nn.utils.clip_grad_norm_(parameters, 1.0)
        optimizer.step()
        scheduler.step()
        losses.append(float(value.detach()))
        if step % 16 == 0 or step == 8 or step == steps:
            model.eval()
            with torch.inference_mode():
                score = sum(float(loss(row)) for row in admitted["validation"][:12]) / min(12, len(admitted["validation"]))
            validation.append({"step": step, "loss": score})
            checkpoint = out / ("checkpoint-%03d" % step)
            pending = checkpoint.with_name(checkpoint.name + ".pending")
            pending.mkdir()
            model.save_pretrained(pending / "adapter", safe_serialization=True)
            torch.save({"optimizer": optimizer.state_dict(), "scheduler": scheduler.state_dict(),
                        "torch_rng": torch.get_rng_state(), "python_rng": rng.getstate(),
                        "order": order, "completed_steps": step}, pending / "resume.pt")
            write_json(pending / "training-state.json", {"step": step, "losses": losses,
                       "validation": validation, "trainable_sha256": digest(),
                       "corpus_sha256": sha((out / "corpus.json").read_bytes())})
            pending.replace(checkpoint)
            if best is None or score < best[0]:
                best = (score, checkpoint)
            print("completed_updates", step, "validation_loss", score, flush=True)
    if digest() == initial:
        raise RuntimeError("trainable_weights_unchanged")
    model.config.use_cache = True
    with model.disable_adapter():
        base = evaluate("base")
    model.load_adapter(best[1] / "adapter", adapter_name="selected", is_trainable=False)
    model.set_adapter("selected")
    trained = evaluate("trained")
    write_json(out / "result.json", {"completed_updates": steps, "selected_checkpoint": best[1].name,
               "validation": validation, "base_external_exact": sum(x["exact_match"] for x in base["external"]),
               "trained_external_exact": sum(x["exact_match"] for x in trained["external"]),
               "external_count": len(held), "base_asterion_verified": sum(x["verified"] for x in base["asterion"]),
               "trained_asterion_verified": sum(x["verified"] for x in trained["asterion"]),
               "asterion_count": len(prepared), "production_promoted": False})


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--scratch", type=Path, required=True)
    parser.add_argument("--test-image", required=True)
    run(parser.parse_args())
