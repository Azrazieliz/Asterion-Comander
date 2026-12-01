"""Controlled repair-objective ablation using the retained 96-step CodeT5+ adapter.

External reference diffs provide oracle locations ONLY for the localized
competence diagnostic, not autonomous repository localization. Asterion
locations are independently reviewed original source intervals. No candidate
edits outside those intervals or trusted test changes are possible.
"""
from __future__ import annotations

import argparse
import ast
import difflib
import hashlib
import json
from pathlib import Path
import random
import textwrap

from scripts import control_ai_localized_repair_training as original

PARENT_ARTIFACT = 15435761829
PARENT_CORPUS = "288d5b66199766ecb9a22bb5d2c11d2c8c0b3ec8e9ef6fd701d9de175195ed98"
PARENT_TRAINABLE = "07a7dba8dc0742f51a1e8b31f25a2605c562b911ef2b7edebd05cbee85ab72a6"
WINDOWS = {"staging_atomicity": (28, 31), "parser_repair_feedback": (24, 30)}


def digest(data):
    return hashlib.sha256(data).hexdigest()


def span(row, first, last):
    lines = row["input"].splitlines(keepends=True)
    if not 1 <= first <= last <= len(lines):
        raise ValueError("reviewed_edit_window_out_of_bounds")
    old = "".join(lines[first-1:last])
    if not old.strip():
        raise ValueError("empty_reviewed_edit_window")
    # Keep indentation literal: only the chosen region can be replaced.
    return {**row, "first": first, "last": last, "old": old,
            "prefix": "".join(lines[max(0, first-5):first-1]),
            "suffix": "".join(lines[last:last+4])}


def derive(row):
    """One bounded interval containing all actual changed lines, with anchors."""
    old, new = row["input"].splitlines(keepends=True), row["target"].splitlines(keepends=True)
    edits = [op for op in difflib.SequenceMatcher(a=old, b=new, autojunk=False).get_opcodes() if op[0] != "equal"]
    if not edits:
        raise ValueError("unchanged_training_example")
    a, b = edits[0][1], edits[-1][2]
    c, d = edits[0][3], edits[-1][4]
    # Include one unchanged neighboring line when an insertion or deletion
    # would otherwise require an empty interval or empty target.
    if a == b or c == d:
        if a > 0 and c > 0:
            a, c = a-1, c-1
        elif b < len(old) and d < len(new):
            b, d = b+1, d+1
        else:
            raise ValueError("unanchorable_training_edit")
    item = span(row, a+1, b)
    item["replacement"] = "".join(new[c:d])
    if splice(item, item["replacement"]) != row["target"]:
        raise ValueError("edit_projection_not_exact")
    return item


def splice(item, generated):
    if not isinstance(generated, str) or not generated.strip() or "\0" in generated:
        raise ValueError("empty_or_invalid_replacement")
    if len(generated.encode("utf-8")) > 16000:
        raise ValueError("replacement_too_large")
    original_source = item["input"]
    lines = original_source.splitlines(keepends=True)
    first, last = item["first"], item["last"]
    if "".join(lines[first-1:last]) != item["old"]:
        raise ValueError("original_edit_preimage_changed")
    # Do not strip indentation. Decoder outputs often omit only the final LF.
    if item["old"].endswith("\n") and not generated.endswith("\n"):
        generated += "\n"
    return "".join(lines[:first-1]) + generated + "".join(lines[last:])


def request(item):
    return ("Repair the following Python source. Return ONLY the replacement for EDIT, "
            "preserving literal indentation. The surrounding source is read-only.\n"
            "Required behavior: " + item["goal"] + "\n"
            "BEFORE:\n" + item["prefix"] + "EDIT:\n" + item["old"] +
            "AFTER:\n" + item["suffix"] + "REPLACEMENT:\n")


def ast_equal(a, b):
    try:
        return ast.dump(ast.parse(a), include_attributes=False) == ast.dump(ast.parse(b), include_attributes=False)
    except SyntaxError:
        return False


def verify_parent(root):
    for line in (root / "SHA256SUMS").read_text().splitlines():
        expected, name = line.split("  ", 1)
        file = (root / name).resolve()
        if not file.is_relative_to(root.resolve()) or digest(file.read_bytes()) != expected:
            raise ValueError("parent_archive_integrity_failure")
    state = json.loads((root / "checkpoint-096/training-state.json").read_text())
    if (state["step"] != 96 or state["trainable_sha256"] != PARENT_TRAINABLE or
            digest((root / "corpus.json").read_bytes()) != PARENT_CORPUS):
        raise ValueError("unexpected_parent_training_state")


def run(args):
    import torch
    from huggingface_hub import snapshot_download
    from peft import PeftModel
    from transformers import AutoModelForSeq2SeqLM, AutoTokenizer

    out, root, parent = args.out.resolve(), args.scratch.resolve(), args.parent.resolve()
    out.mkdir(parents=True, exist_ok=True)
    root.mkdir(parents=True, exist_ok=True)
    verify_parent(parent)
    torch.manual_seed(20261202)
    torch.set_num_threads(4)
    torch.set_num_interop_threads(1)
    rng = random.Random(20261202)
    base_path = Path(snapshot_download(original.MODEL, revision=original.REVISION, token=False,
                     allow_patterns=["*.json", "*.txt", "*.model", "pytorch_model.bin", "*.safetensors"]))
    foundation = json.loads((parent / "foundation.json").read_text())
    for name, expected in foundation["files"].items():
        with (base_path / name).open("rb") as stream:
            if hashlib.file_digest(stream, "sha256").hexdigest() != expected:
                raise RuntimeError("foundation_changed_since_parent")
    tokenizer = AutoTokenizer.from_pretrained(base_path, local_files_only=True, trust_remote_code=False)
    foundation_model = AutoModelForSeq2SeqLM.from_pretrained(base_path, local_files_only=True, trust_remote_code=False)
    model = PeftModel.from_pretrained(foundation_model, parent / "checkpoint-096/adapter",
                                      is_trainable=True)
    rows = json.loads((parent / "corpus.json").read_text())
    admitted = {key: [] for key in ("train", "validation", "holdout")}
    exclusions = []
    for row in rows:
        try:
            item = derive(row)
            # Match parent corpus admission, and never truncate the scoped prompt.
            if (len(tokenizer(original.prompt(row)).input_ids) > 512 or
                    len(tokenizer(row["target"]).input_ids) > 512 or
                    len(tokenizer(request(item)).input_ids) > 768 or
                    len(tokenizer(item["replacement"]).input_ids) > 512):
                raise ValueError("sequence_exceeds_admission")
            admitted[row["split"]].append(item)
        except ValueError as exc:
            exclusions.append({"project": row["project"], "bug": row["bug"], "symbol": row["symbol"],
                               "reason": str(exc)})
    original.write_json(out / "admission.json", {"counts": {s: len(v) for s,v in admitted.items()},
                        "exclusions": exclusions, "parent": PARENT_ARTIFACT,
                        "parent_corpus_sha256": PARENT_CORPUS, "objective": "localized replacement",
                        "localization": "reference diff for external diagnostic; reviewed windows for Asterion"})
    if any(len(admitted[s]) < n for s,n in {"train":24,"validation":4,"holdout":4}.items()):
        raise RuntimeError("insufficient_independent_scoped_examples")
    # Preserve the exact train/validation examples and edit ranges.
    original.write_json(out / "scoped-corpus.json", [item for split in admitted.values() for item in split])
    prepared = []
    for case in original.CASES:
        item = original.prepare_case(case, Path.cwd(), root, args.test_image)
        if item["baseline_receipt"]["exit_code"] != 1 or item["reference_receipt"]["exit_code"] != 0:
            raise RuntimeError("reference_gate_not_reproduced")
        prepared.append(span(item, *WINDOWS[item["id"]]))
    original.write_json(out / "reference-gates.json", [
        {key: item[key] for key in ("id","baseline","fixed","first","last","baseline_receipt","reference_receipt")}
        for item in prepared])

    held = admitted["holdout"]
    model.config.use_cache = True
    def evaluate(label):
        model.eval()
        records = []
        for item in [*held, *prepared]:
            inputs = tokenizer(request(item), return_tensors="pt")
            if inputs.input_ids.shape[1] > 768:
                records.append({"id": item.get("id"), "error": "scope_prompt_too_long", "verified": False})
                continue
            with torch.inference_mode():
                result = model.generate(**inputs, max_new_tokens=512, do_sample=False, num_beams=1)[0]
            text = tokenizer.decode(result, skip_special_tokens=True, clean_up_tokenization_spaces=False)
            entry = {"id": item.get("id"), "project": item.get("project"), "bug": item.get("bug"),
                     "symbol": item.get("symbol"), "prompt": request(item), "generated": text,
                     "tokens": len(result)-1, "eos": tokenizer.eos_token_id in result[1:].tolist()}
            try:
                updated = splice(item, text)
                entry["unchanged_ast"] = ast_equal(updated, item["input"])
                entry["reference_ast"] = ast_equal(updated, item["target"])
                entry["exact_match"] = updated == item["target"]
                entry["candidate_sha256"] = digest(updated.encode())
                if not entry["eos"]:
                    entry["verified"] = False
                    entry["error"] = "output_budget_exhausted"
                elif entry["unchanged_ast"]:
                    entry["verified"] = False
                    entry["error"] = "no_semantic_change"
                elif item.get("id"):
                    entry.update(original.verify_generated(item, updated))
            except ValueError as exc:
                entry.update(error=str(exc), verified=False)
            records.append(entry)
            original.write_json(out / (label + ".json"), records)
        return records

    # Same prompts and same decoding; only the additional learned adapter differs.
    before = evaluate("parent")
    model.config.use_cache = False
    parameters = [p for p in model.parameters() if p.requires_grad]
    optimizer = torch.optim.AdamW(parameters, lr=1e-4)
    order = list(range(len(admitted["train"]))) * 3
    rng.shuffle(order)
    steps = min(96, len(order))
    scheduler = torch.optim.lr_scheduler.LambdaLR(optimizer, lambda i: max(.1, 1-i/steps))
    def weight_digest():
        h = hashlib.sha256()
        for name, value in model.named_parameters():
            if value.requires_grad:
                h.update(name.encode())
                h.update(value.detach().cpu().contiguous().numpy().tobytes())
        return h.hexdigest()
    initial = weight_digest()
    original.write_json(out / "training-start.json", {"parent": PARENT_ARTIFACT,
                        "parent_weight_sha256": PARENT_TRAINABLE, "initial_trainable_sha256": initial,
                        "steps": steps, "optimizer": "new AdamW for changed objective", "lr": 1e-4})
    def loss(item):
        inputs = tokenizer(request(item), return_tensors="pt")
        labels = tokenizer(item["replacement"], return_tensors="pt").input_ids
        return model(**inputs, labels=labels).loss
    losses, validation, best = [], [], None
    for step, index in enumerate(order[:steps], 1):
        model.train()
        optimizer.zero_grad(set_to_none=True)
        objective = loss(admitted["train"][index])
        if not torch.isfinite(objective):
            raise RuntimeError("nonfinite_training_loss")
        objective.backward()
        torch.nn.utils.clip_grad_norm_(parameters, 1.0)
        optimizer.step()
        scheduler.step()
        losses.append(float(objective.detach()))
        if step == 8 or step % 16 == 0 or step == steps:
            model.eval()
            with torch.inference_mode():
                val = sum(float(loss(item)) for item in admitted["validation"]) / len(admitted["validation"])
            validation.append({"step": step, "loss": val})
            checkpoint = out / ("checkpoint-%03d" % step)
            pending = checkpoint.with_name(checkpoint.name + ".pending")
            pending.mkdir()
            model.save_pretrained(pending / "adapter", safe_serialization=True)
            torch.save({"optimizer": optimizer.state_dict(), "scheduler": scheduler.state_dict(),
                        "order": order, "completed_steps": step, "torch_rng": torch.get_rng_state(),
                        "python_rng": rng.getstate()}, pending / "resume.pt")
            original.write_json(pending / "training-state.json", {"step": step, "losses": losses,
                                "validation": validation, "trainable_sha256": weight_digest(),
                                "parent": PARENT_ARTIFACT})
            pending.replace(checkpoint)
            if best is None or val < best[0]:
                best = (val, checkpoint)
            print("completed_scoped_updates", step, "validation_loss", val, flush=True)
    if weight_digest() == initial:
        raise RuntimeError("unchanged_scoped_weights")
    model.config.use_cache = True
    model.load_adapter(best[1] / "adapter", adapter_name="selected", is_trainable=False)
    model.set_adapter("selected")
    after = evaluate("trained")
    def metrics(records):
        external = [r for r in records if r.get("project")]
        asterion = [r for r in records if r.get("id")]
        return {"external_count": len(external), "external_exact": sum(r.get("exact_match",False) for r in external),
                "external_reference_ast": sum(r.get("reference_ast",False) for r in external),
                "external_unchanged": sum(r.get("unchanged_ast",False) for r in external),
                "asterion_count": len(asterion), "asterion_verified": sum(r.get("verified",False) for r in asterion)}
    original.write_json(out / "result.json", {"completed_updates": steps, "selected_checkpoint": best[1].name,
                        "parent": metrics(before), "trained": metrics(after), "validation": validation,
                        "production_promoted": False, "localization_not_qualified": True})


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--scratch", type=Path, required=True)
    parser.add_argument("--parent", type=Path, required=True)
    parser.add_argument("--test-image", required=True)
    run(parser.parse_args())
