"""Compare matched latent-recurrence budgets on independently checked implementation choices."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import resource
import time


MODEL = "ByteDance/Ouro-2.6B@1ed04250da1a9936042725d302e81c8fa2ab5abd"
WEIGHTS = {
    "config.json": "23b5c6942a9f0ca8619fb15acfaca93e02c169cdc4e03dbceb4d8a2df145697a",
    "configuration_ouro.py": "950443e32929047aa08d02abad2e1888bc1914b3db988d3d675f70787f65dafb",
    "modeling_ouro.py": "c5c68fbb368ce2909c257ae2afc50719be8c91539333d3295e19312c4316f413",
    "model.safetensors": "2fdf9805a3510b7dc82959a2db4872ef767a5bdc55520c6a1b54fc3e463c1bba",
    "tokenizer.json": "fcb808fe5e7642f5299be28aea07fc7f6d4f4364c3ac5e408e15a772cbc8fa8d",
    "tokenizer_config.json": "7e010da95d71b0fa1aa809552922c74cc1dd98d628f21ba39ca6c35aa18d5d91",
    "special_tokens_map.json": "55087bb8409060d9cb0f80495e34f4e0d8a84f68a799a6b0cab3132be0aae319",
}

# Options derive from actual changes and executed regressions. All cases
# are evaluation-only. This test measures selection of fixes, not invention.
CASES = (
    {
        "id": "optional_asset_digest",
        "objective": ("The Android asset must carry source_set_sha256 when the verified snapshot provides it. "
                      "A legacy snapshot omits that field. Its Android asset must keep exactly the older keys."),
        "accepted": ('if "source_set_sha256" in snapshot:\n'
                     '    asset["source_set_sha256"] = snapshot["source_set_sha256"]'),
        "rejected": 'asset["source_set_sha256"] = snapshot.get("source_set_sha256")',
        "evidence": "Control #74 and Actions 46476202812 compatibility replay",
    },
    {
        "id": "exclusive_asset_staging",
        "objective": ("Export a JSON requirements asset. If serialization or UTF-8 conversion fails, "
                      "the staging file must remain absent. Preserve an existing destination."),
        "accepted": ('rendered = (json.dumps(asset, ensure_ascii=False) + "\\n").encode("utf-8")\n'
                     'with output.open("xb") as file:\n    file.write(rendered)'),
        "rejected": ('with output.open("x", encoding="utf-8") as file:\n'
                     '    json.dump(asset, file, ensure_ascii=False)\n    file.write("\\n")'),
        "evidence": "Control d75b9d323030b2b42bf1a504a63a6dfaae64f731 and Android staging tests",
    },
    {
        "id": "reviewed_revision",
        "objective": ("The inspected file must be byte-exact at the approved Git revision. "
                      "A developer may have local uncommitted edits. The reviewed entry already supplies its Git blob ID."),
        "accepted": 'return git("cat-file", "blob", entry["blob"]).decode("utf-8")',
        "rejected": 'return (root / path).read_text(encoding="utf-8")',
        "evidence": "Control #73 pinned source and reopened original tests",
    },
    {
        "id": "candidate_tree_receipt",
        "objective": ("The independent test runner returns the digest of the exact staged Git tree it exercised. "
                      "The resulting commit may differ from that tree due to a staging mistake. "
                      "Reject the candidate if it differs."),
        "accepted": ('tree = git("rev-parse", commit + "^{tree}")\n'
                     'if test_receipt["tree_sha"] != tree:\n'
                     '    raise RuntimeError("candidate_commit_differs_from_tested_tree")'),
        "rejected": ('if test_receipt["exit_code"] != 0:\n'
                     '    raise RuntimeError("candidate_tests_failed")'),
        "evidence": "Control #72 exact-tree evidence gate and scoped executor regressions",
    },
)


def verify_weights(directory):
    observed = {}
    for name in sorted(WEIGHTS):
        with (directory / name).open("rb") as source:
            observed[name] = hashlib.file_digest(source, "sha256").hexdigest()
        if observed[name] != WEIGHTS[name]:
            raise RuntimeError(f"unverified_recurrent_model_file: {name}")
    return observed


def run(model_directory, output, threads):
    os.environ["HF_HUB_OFFLINE"] = "1"
    os.environ["TRANSFORMERS_OFFLINE"] = "1"
    import torch
    import transformers

    provenance = verify_weights(model_directory)
    torch.set_num_threads(threads)
    torch.set_num_interop_threads(1)
    tokenizer = transformers.AutoTokenizer.from_pretrained(
        model_directory, local_files_only=True, trust_remote_code=False)
    model = transformers.AutoModelForCausalLM.from_pretrained(
        model_directory, local_files_only=True, trust_remote_code=True,
        torch_dtype=torch.bfloat16, low_cpu_mem_usage=True).eval()
    answer_ids = [tokenizer.encode(option, add_special_tokens=False) for option in ("A", "B")]
    if any(len(ids) != 1 for ids in answer_ids):
        raise RuntimeError("option_labels_must_be_single_tokens")
    answer_ids = [ids[0] for ids in answer_ids]
    output.mkdir(parents=True, exist_ok=True)
    scores = []
    with (output / "raw.jsonl").open("x", encoding="utf-8") as log, torch.inference_mode():
        for loops in (1, 2, 4):
            model.model.total_ut_steps = loops
            for case in CASES:
                for position in (0, 1):
                    options = [case["accepted"], case["rejected"]]
                    if position == 1:
                        options.reverse()
                    prompt = (case["objective"] + "\n\nChoose the implementation that fulfills the objective. "
                              "Answer with A or B.\n\nA\n" + options[0] + "\n\nB\n" + options[1])
                    ids = tokenizer.apply_chat_template([{"role": "user", "content": prompt}],
                        tokenize=True, add_generation_prompt=True, return_tensors="pt")
                    started = time.monotonic()
                    out = model(ids, use_cache=False, logits_to_keep=1, exit_at_step=loops-1)
                    logits = out.logits[0, -1].float()
                    values = logits[answer_ids].tolist()
                    margin = values[position] - values[1-position]
                    row = {"id": case["id"], "evidence": case["evidence"], "passes": loops,
                           "correct_option": "AB"[position], "prompt": prompt,
                           "input_tokens": ids.shape[-1], "answer_logits": values,
                           "accepted_minus_rejected": margin, "duration_seconds": time.monotonic()-started,
                           "peak_rss_kib": resource.getrusage(resource.RUSAGE_SELF).ru_maxrss}
                    scores.append(row)
                    log.write(json.dumps(row) + "\n")
                    log.flush()
    summary = {}
    for loops in (1, 2, 4):
        filtered = [row for row in scores if row["passes"] == loops]
        margins = {case["id"]: sum(row["accepted_minus_rejected"] for row in filtered
                                  if row["id"] == case["id"]) / 2 for case in CASES}
        summary[str(loops)] = {"correct_unbiased": sum(value > 0 for value in margins.values()),
            "cases": len(CASES), "correct_presentations": sum(row["accepted_minus_rejected"] > 0 for row in filtered),
            "presentations": len(filtered), "per_case_margin": margins,
            "mean_seconds": sum(row["duration_seconds"] for row in filtered) / len(filtered)}
    result = {"model": MODEL, "files": provenance, "threads": threads, "torch": torch.__version__,
              "transformers": transformers.__version__, "peak_rss_kib": scores[-1]["peak_rss_kib"],
              "summary": summary}
    (output / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result, indent=2))


if __name__ == "__main__":
    cli = argparse.ArgumentParser()
    cli.add_argument("--model-directory", type=Path, required=True)
    cli.add_argument("--output", type=Path, required=True)
    cli.add_argument("--threads", type=int, default=6)
    args = cli.parse_args()
    run(args.model_directory, args.output, args.threads)
