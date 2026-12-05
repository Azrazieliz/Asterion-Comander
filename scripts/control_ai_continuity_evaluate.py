"""Measure real base and adapter generations on the public disjoint split."""
from __future__ import annotations

import argparse
from contextlib import nullcontext
import json
import os
from pathlib import Path
import resource
import time

from scripts.control_ai_adaptation import digest, file_hash, read_examples
from scripts.control_ai_application_evaluate import compile_probe, judge
from scripts.control_ai_native_adapter_export import admit


def compare(base, parent, adapted, holdout, out):
    os.environ.update(HF_HUB_OFFLINE="1", TRANSFORMERS_OFFLINE="1")
    import torch
    from peft import PeftModel
    from transformers import AutoModelForCausalLM, AutoTokenizer, StoppingCriteria, StoppingCriteriaList

    rows = read_examples(holdout)
    selected = [(key, row) for key, row in rows if
                row["source"].startswith("original_public_continuity_v4:")]
    if len(selected) != 16:
        raise ValueError("expected_public_continuity_holdout")
    identities = {name: admit(path, base) for name, path in
                  (("parent", parent), ("adapted", adapted))}
    lineage = json.loads((adapted / "candidate.json").read_text(encoding="utf-8"))
    if (lineage.get("parent_adapter", {}).get("parent_candidate_manifest_sha256")
            != file_hash(parent / "candidate.json")
            or lineage.get("holdout", {}).get("sha256") != digest([row for _, row in rows])
            or lineage.get("training_metrics", {}).get("supervised_updates") != 48):
        raise ValueError("evaluation_candidate_lineage_mismatch")
    out.mkdir(parents=True, exist_ok=False)
    classes = out.parent / (out.name + "-parser-classes")
    compile_probe(classes)
    torch.set_num_threads(4)
    tokenizer = AutoTokenizer.from_pretrained(base, local_files_only=True,
                                               trust_remote_code=False)
    model = AutoModelForCausalLM.from_pretrained(base, local_files_only=True,
        trust_remote_code=False, use_safetensors=True, torch_dtype=torch.float32,
        device_map={"": "cpu"})
    if not getattr(model, "is_loaded_in_4bit", False):
        raise RuntimeError("evaluation_foundation_must_match_training_precision")
    model = PeftModel.from_pretrained(model, parent / "adapter",
        adapter_name="parent", is_trainable=False, local_files_only=True)
    model.load_adapter(adapted / "adapter", adapter_name="adapted",
                       is_trainable=False, local_files_only=True)
    model.eval()
    prompt_policy = ("Answer directly and completely. Observe the requested language "
        "and format. Explain the evidence used and avoid inventing actions or results.")

    class FirstToken(StoppingCriteria):
        def __init__(self, start):
            self.start = start
            self.elapsed = None

        def __call__(self, input_ids, scores, **kwargs):
            if self.elapsed is None:
                self.elapsed = time.perf_counter() - self.start
            return torch.zeros(input_ids.shape[0], dtype=torch.bool, device=input_ids.device)

    exact = {
        "signed-notes-filter": ("asterion_action", {
            "package": "org.example.index", "action": "search.title",
            "payload": {"query": "thermals", "max_results": 6}}),
        "quality-control-matrix": ("csv", [["site", "observed", "expected", "gap"],
            ["Dock, east", "9", "11", "2"], ["Rail", "13", "13", "0"]]),
    }
    scores = {}
    with (out / "generations.jsonl").open("x", encoding="utf-8") as evidence:
        for variant in ("base", "parent", "adapted"):
            model.set_adapter("parent" if variant == "base" else variant)
            variant_scores = []
            for key, row in selected:
                inputs = [{"role": "system", "content": prompt_policy}, *row["messages"][:-1]]
                prompt = tokenizer.apply_chat_template(inputs, tokenize=False,
                                                        add_generation_prompt=True)
                encoded = tokenizer(prompt, add_special_tokens=False, return_tensors="pt")
                prompt_tokens = encoded["input_ids"].shape[-1]
                start = time.perf_counter()
                first = FirstToken(start)
                with torch.inference_mode(), (model.disable_adapter() if variant == "base" else nullcontext()):
                    output = model.generate(**encoded, max_new_tokens=160,
                        do_sample=False, use_cache=True,
                        pad_token_id=tokenizer.pad_token_id or tokenizer.eos_token_id,
                        stopping_criteria=StoppingCriteriaList([first]))
                elapsed = time.perf_counter() - start
                generated = output[0, prompt_tokens:]
                response = tokenizer.decode(generated, skip_special_tokens=True).strip()
                family = row["workflow_family"]
                result = {"variant": variant, "case": family, "domain": row["domain"],
                    "prompt_sha256": key, "prompt": prompt, "expected": row["messages"][-1]["content"],
                    "response": response, "prompt_tokens": prompt_tokens,
                    "generation_tokens": generated.numel(), "time_to_first_token_s": first.elapsed,
                    "elapsed_s": elapsed, "process_peak_rss_kib": resource.getrusage(resource.RUSAGE_SELF).ru_maxrss,
                    "output_limit_reached": generated.numel() == 160}
                if family in exact:
                    category, expected = exact[family]
                    result["application_parser"] = judge(classes, {"id": family,
                        "category": category, "expected": expected}, response)
                    variant_scores.append(result["application_parser"]["passed"])
                evidence.write(json.dumps(result, ensure_ascii=False) + "\n")
                evidence.flush()
                os.fsync(evidence.fileno())
                print(json.dumps({key: result[key] for key in ("variant", "case",
                    "generation_tokens", "time_to_first_token_s", "elapsed_s")}), flush=True)
            scores[variant] = {"cases": len(selected), "application_parser_cases": len(variant_scores),
                               "application_parser_passed": sum(variant_scores)}
    (out / "comparison.json").write_text(json.dumps({
        "foundation_precision": "nf4", "device": "runner_cpu", "identities": identities,
        "holdout_sha256": file_hash(holdout), "variants": scores,
        "semantic_review_completed": False, "native_verified": False,
        "phone_verified": False, "production_promoted": False,
    }, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    for field in ("base", "parent", "adapted", "holdout", "out"):
        parser.add_argument(f"--{field}", type=Path, required=True)
    compare(**vars(parser.parse_args()))
