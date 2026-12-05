"""Test the previously approved SmolLM3 candidate without changing the production model."""
from __future__ import annotations
from datetime import date
import argparse
import json
from pathlib import Path

from tokenizers import Tokenizer
from transformers.utils.chat_template_utils import render_jinja_template

from scripts.control_ai_adaptation import atomic_json, digest, file_hash
from scripts.control_ai_application_evaluate import compile_probe
from scripts.control_ai_native_evaluate import catalog, sampled_generate, score, server, verified_tokens

MODEL = "8334b850b7bd46238c16b0c550df2138f0889bf433809008cc17a8b05761863e"
TEMPLATE = "3e0e275a527f249670056e0078e474eadbdd007c134b4fdfae5a7b3089702814"
TOKENIZER = "7b6a500b662a34eb3f0374db856ba4ad7de4c81040571d78dc0d357238930005"
CASES = {
    "rail-weights", "fr-calculation", "interval-rotation", "badger-service-recovery", "reference-priority",
    "app-eval-action-advertised", "app-eval-action-missing", "app-eval-csv-calculation",
    "durable-join", "interval-coverage", "long-receipt-reconciliation", "ja-document",
}


def run(args):
    if any(file_hash(path) != sha for path, sha in ((args.model, MODEL), (args.template, TEMPLATE), (args.tokenizer, TOKENIZER))):
        raise ValueError("unverified_approved_mobile_candidate")
    args.out.mkdir(parents=True, exist_ok=False)
    args.guarded = args.template
    template = args.template.read_text(encoding="utf-8")
    tokenizer = Tokenizer.from_file(str(args.tokenizer))
    classes = args.out.parent / "smollm-parser"
    compile_probe(classes)
    results = []
    cases = [case for case in catalog(args.holdout) if case["id"] in CASES]
    assert {case["id"] for case in cases} == CASES
    with server(args,args.model,None,args.out/"server.log") as (endpoint,pid):
        for case in cases:
            messages = [{"role":"system","content":"Answer the requested task directly and preserve its format."},
                        *case["messages"]]
            rendered, _ = render_jinja_template(
                conversations=[messages],chat_template=template,enable_thinking=False,tools=None,
                add_generation_prompt=True,eos_token="<|im_end|>",
                strftime_now=lambda pattern:date(2026,11,29).strftime(pattern))
            prompt = rendered[0]
            tokens = verified_tokens(endpoint,prompt,tokenizer)
            generation = sampled_generate(endpoint,pid,tokens,case["max_new"])
            observation = {"case":case["id"],"prompt":prompt,"input_ids_sha256":digest(tokens),
                           "expected":case["expected"],"raw":generation}
            atomic_json(args.out/(case["id"]+".json"),observation)
            observation["score"] = score(case,generation["answer"],classes,args.image)
            if generation["native_terminal"].get("stop_type")=="limit":
                observation["score"].update(passed=False,truncated=True)
            atomic_json(args.out/(case["id"]+".json"),observation)
            results.append(observation)
    summary = {"objective_passes":sum(row["score"]["passed"] for row in results),"objective_cases":len(results),
               "peak_sampled_rss_bytes":max(row["raw"]["sampled_peak_rss_bytes"] for row in results),
               "model_sha256":MODEL,"prompt_mode":"original chat template, direct mode",
               "physical_phone_verified":False,"production_promoted":False}
    atomic_json(args.out/"summary.json",summary)
    print(json.dumps(summary,indent=2))


if __name__ == "__main__":
    p=argparse.ArgumentParser()
    for name in ("server","model","template","tokenizer","holdout","out"):
        p.add_argument("--"+name,type=Path,required=True)
    p.add_argument("--image",required=True)
    run(p.parse_args())
