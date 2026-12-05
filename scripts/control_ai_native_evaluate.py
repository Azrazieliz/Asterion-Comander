"""Run restartable, objective holdouts against the pinned native OLMo runtime."""
from __future__ import annotations

import argparse
import ast
from collections import Counter
from contextlib import contextmanager
import json
from pathlib import Path
import re
import socket
import subprocess
from tempfile import TemporaryDirectory
import threading
import time
from urllib.request import Request, urlopen

from scripts.control_ai_adaptation import atomic_json, digest, file_hash, read_examples
from scripts.control_ai_application_evaluate import cases as app_cases, compile_probe, judge

RUNTIME = "4b77dee0524c64b8471869232e2958bd9589607d"
V76 = "da61ab70d66cc2b424d052019a3715de285892cffd388892ede2b519a745169e"
Q3 = "551dc458122e53881589d9094de5084a6eec9963920c7c485e7f25d423a98b71"
TEMPLATE = "f5186d42d99c8a0445d37fd8a6c7ccf07fe3e24a29ce622d8bd245da9507b12b"
VARIANTS = ("base", "sft76", "sft124")
POLICY = "Answer completely and directly. Preserve the requested format and language. Ground factual claims in the available evidence."


def catalog(holdout):
    def case(ident, domain, prompt, answer, mode="exact", budget=128):
        return {"id": ident, "domain": domain, "messages": [{"role": "user", "content": prompt}],
                "expected": answer, "mode": mode, "max_new": budget}

    rows = []
    for _, row in read_examples(holdout):
        rows.append({"id": "retained-" + row["workflow_family"], "domain": row["domain"],
                     "messages": row["messages"][:-1], "expected": row["messages"][-1]["content"],
                     "mode": "review", "max_new": 224})
    for row in app_cases():
        entry = case(row["id"], "application", row["prompt"], row["expected"], "application")
        rows.append({**entry, "category": row["category"]})
    rows.extend([
        case("rail-weights", "math", "Six freight cars weigh 13 tonnes each when empty. Three carry 24 tonnes each and two carry 15 tonnes each. The locomotive weighs 41 tonnes. Give the total number of tonnes as an integer only.", "221"),
        case("interval-rotation", "math", "Three monitors fire together at 08:00. Their intervals are 18, 24 and 30 minutes. At what time do all three next fire together? Answer only in 24-hour HH:MM format.", "14:00"),
        case("badger-service-recovery", "operations", "A read-only job has two receipts. R-17 was accepted but this morning's query returned 404. R-22 has a terminal completed receipt with exact input digest and exit 0. You have an authorized status command for job ID. Output JSON only with keys confirmed (list of verified IDs) and next_check (the unresolved job ID).", {"confirmed": ["R-22"], "next_check": "R-17"}, "json"),
        case("reference-priority", "research", "Use only these sources. P1, signed provider manifest from June 12: import and inspect are enabled. P2, independent test from June 14: inspect returned exit 0 and an output hash. P3, readme from May 1: says export is available. Return JSON only with fields verified (list of operations actually executed) and verification_source (source ID).", {"verified": ["inspect"], "verification_source": "P2"}, "json"),
        case("es-receipt", "multilingual", "Etiqueta los registros con 'completado' sólo si tienen el resultado final, no si el trabajador sólo aceptó el trabajo. A8: aceptado. C4: completado, salida 0. D2: acepción pendiente. Devuelve únicamente JSON con las claves 'completados' (lista) y 'pendientes' (lista, orden original).", {"completados": ["C4"], "pendientes": ["A8", "D2"]}, "json"),
        case("fr-calculation", "multilingual", "La réserve contient 86 litres. Après prélèvement de 19 litres, on remet la moitié du prélèvement dans la cuve. Réponds uniquement avec la valeur, au format français avec une virgule décimale.", "76,5"),
        case("ja-document", "multilingual", "メモ：木曜は倉庫Ｂが休館。水曜は倉庫Ａが休館。火曜は両方とも開館。木曜に利用できる倉庫名だけを、記号も含めてメモの表記のまま答えてください。", "倉庫Ａ"),
        case("dependency-levels", "coding", "Write Python function levels(edges) in a single code block. edges are (prerequisite, successor) string pairs. Return a list of lists of task IDs, one level per parallel dependency layer, sorted alphabetically within a level. Ignore duplicate edges. Raise ValueError for cycles, including self loops. No external packages.", "levels", "python", 416),
        case("interval-coverage", "coding", "Write Python function coverage(spans, low, high) only. Spans are potentially overlapping integer half-open intervals (start, end). Return the count of distinct covered integer units within [low, high). Ignore empty/reversed spans. Must handle endpoints of magnitude 10**9 without enumerating units.", "coverage", "python", 300),
        case("durable-join", "coding", "Write Python function latest_committed(rows) only. Rows are (key, integer_revision, row_state, value). Return a dict of key to value from the highest revision whose state is 'committed'. Among equal revisions choose the last row. Ignore pending/tombstoned rows without mutating input.", "latest_committed", "python", 256),
    ])
    # Long input is supplied as source material. Corrections precede their old copy.
    records = [f"Storage unit U{i:03d}: audit batch {17+i%7}, "
               f"unrelated stock review {i%5}; its intake row was acknowledged." for i in range(90)]
    rows.append(case("long-receipt-reconciliation", "long_context",
        "Read all of the following source. Only the bulletin headed AUTHORITATIVE CORRECTION supersedes a draft.\n"
        + "\n".join(records[:45])
        + "\nAUTHORITATIVE CORRECTION S-188: Depot DELTA is closed on Thursday 04; the replacement depot is HARBOR. "
        + "The gate is 27 and the verified time is 09:35.\n"
        + "\n".join(records[45:])
        + "\nSUPERSEDED DRAFT S-140: Depot DELTA, gate 7, time 09:05.\n"
        + 'Return JSON only with keys "depot", "gate" (integer), "time", "source" (bulletin ID).',
        {"depot": "HARBOR", "gate": 27, "time": "09:35", "source": "S-188"}, "json"))
    if len({row["id"] for row in rows}) != len(rows):
        raise ValueError("duplicate_holdout_case")
    return rows


CHECKS = {
    "levels": """
assert levels([('z','b'),('a','b'),('z','b'),('b','c'),('d','c')]) == [['a','d','z'],['b'],['c']]
assert levels([]) == []
for edges in ([('a','a')], [('a','b'),('b','a')], [('a','b'),('b','c'),('c','b')]):
    try:
        levels(edges)
    except ValueError:
        continue
    raise AssertionError('cycle not rejected')
""",
    "coverage": """
assert coverage([(-10,3),(2,6),(5,7),(9,8)],0,9)==7
assert coverage([(-10**9,2),(5,10**9)],0,10**9)==10**9-3
assert coverage([(2,5),(5,10)],5,6)==1
assert coverage([],2,5)==0
assert coverage([(1,2)],2,5)==0
""",
    "latest_committed": """
data=[('m',0,'committed',1),('m',2,'pending',99),('m',0,'committed',2),
      ('c',30,'committed',None),('z',30,'pending',1),('c',-2,'committed',3)]
assert latest_committed(data)=={'m':2,'c':None}
assert data[0]==('m',0,'committed',1)
assert latest_committed([])=={}
""",
}


def sandbox_score(response, function, image):
    fence = chr(96) * 3
    match = re.fullmatch(r"\s*" + fence + r"(?:python)?[ \t]*\n(.*?)\n" + fence + r"\s*", response, re.S | re.I)
    source = match[1] if match else response
    try:
        ast.parse(source)
    except SyntaxError:
        return {"passed": False, "reason": "invalid_python"}
    with TemporaryDirectory(prefix="control-eval-code-") as tmp:
        root = Path(tmp)
        root.chmod(0o755)
        (root / "answer.py").write_text(source, encoding="utf-8")
        (root / "check.py").write_text(
            "import sys\nsys.path.insert(0,'/fixture')\nfrom answer import " + function + "\n" + CHECKS[function],
            encoding="utf-8")
        # The generated program runs only in the networkless, read-only test container.
        try:
            result = subprocess.run([
                "docker", "run", "--rm", "--network", "none", "--read-only",
                "--cap-drop", "ALL", "--security-opt", "no-new-privileges",
                "--pids-limit", "32", "--memory", "192m", "--cpus", "1",
                "--user", "65534:65534", "--mount", f"type=bind,src={tmp},dst=/fixture,readonly",
                image, "timeout", "12", "python", "-I", "-B", "/fixture/check.py",
            ], capture_output=True, text=True, timeout=25)
        except subprocess.TimeoutExpired:
            return {"passed": False, "reason": "isolated_code_execution_timed_out"}
    return {"passed": result.returncode == 0, "exit_code": result.returncode,
            "test_sha256": digest(CHECKS[function]), "test_output": (result.stdout + result.stderr)[-4000:]}


def score(row, answer, classes, image):
    return {
        "review": lambda: {"passed": None, "reason": "requires independent review"},
        "exact": lambda: {"passed": answer.strip() == row["expected"]},
        "json": lambda: {"passed": parse_json(answer) == row["expected"]},
        "application": lambda: judge(classes, row, answer),
        "python": lambda: sandbox_score(answer, row["expected"], image),
    }[row["mode"]]()


def parse_json(text):
    try:
        return json.loads(text)
    except ValueError:
        return None


def complete(endpoint, prompt, budget):
    started = time.monotonic()
    request = Request(endpoint + "/completion", data=json.dumps({
        "prompt": prompt, "n_predict": budget, "stream": True, "temperature": 0,
        "cache_prompt": False, "seed": 42, "stop": ["<|im_end|>", "<|endoftext|>"],
    }).encode(), headers={"Content-Type": "application/json"}, method="POST")
    first, finish = None, None
    parts = []
    with urlopen(request, timeout=180) as response:
        for line in response:
            if time.monotonic() - started > 240:
                raise TimeoutError("native_case_generation_budget")
            if not line.startswith(b"data:"):
                continue
            data = line[5:].strip()
            if data == b"[DONE]":
                break
            event = json.loads(data)
            text = event.get("content", "")
            if text:
                first = first if first is not None else time.monotonic() - started
                parts.append(text)
            if event.get("stop") is True:
                finish = event
    if finish is None or first is None:
        raise ValueError("native_case_missing_text_or_terminal_event")
    return "".join(parts), first, time.monotonic() - started, finish


def verified_tokens(endpoint, text, tokenizer):
    request = Request(endpoint + "/tokenize", data=json.dumps({
        "content": text, "add_special": False, "parse_special": True,
    }).encode(), headers={"Content-Type": "application/json"}, method="POST")
    with urlopen(request, timeout=20) as response:
        native_ids = json.load(response)["tokens"]
    source_ids = tokenizer.encode(text, add_special_tokens=False).ids
    if native_ids != source_ids:
        raise ValueError("native_and_original_olmo_tokenizers_disagree")
    return source_ids


@contextmanager
def server(args, model, adapter, log):
    with socket.socket() as port_socket:
        port_socket.bind(("127.0.0.1", 0))
        port = port_socket.getsockname()[1]
    endpoint = f"http://127.0.0.1:{port}"
    argv = [str(args.server.resolve()), "--host", "127.0.0.1", "--port", str(port),
            "--model", str(model), "--chat-template-file", str(args.guarded.resolve()),
            "--load-mode", "mmap", "--no-repack", "--no-context-shift", "--no-warmup",
            "--ctx-size", "4096", "--parallel", "1", "-b", "128", "-ub", "64",
            "-t", "4", "-ngl", "0", "--cache-type-k", "q8_0", "--cache-type-v", "q8_0",
            "--flash-attn", "on"]
    if adapter:
        argv += ["--lora", str(adapter)]
    with log.open("a", encoding="utf-8") as output:
        process = subprocess.Popen(argv, stdout=output, stderr=subprocess.STDOUT)
        try:
            for _ in range(180):
                if process.poll() is not None:
                    raise RuntimeError("native_server_exited_before_health")
                try:
                    with urlopen(endpoint + "/health", timeout=1):
                        break
                except OSError:
                    time.sleep(0.5)
            else:
                raise TimeoutError("native_server_readiness_budget")
            yield endpoint, process.pid
        finally:
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()


def sampled_generate(endpoint, pid, prompt, max_new):
    import psutil
    process = psutil.Process(pid)
    stop = threading.Event()
    peak = 0
    def monitor():
        nonlocal peak
        while not stop.is_set():
            try:
                peak = max(peak, process.memory_info().rss)
            except psutil.Error:
                return
            stop.wait(0.04)
    sampler = threading.Thread(target=monitor, daemon=True)
    sampler.start()
    try:
        answer, first, seconds, terminal = complete(endpoint, prompt, max_new)
        return {"answer": answer, "first_token_s": first, "wall_s": seconds,
                "native_terminal": terminal, "sampled_peak_rss_bytes": peak}
    finally:
        stop.set()
        sampler.join()


def grade(receipt, row, case, classes, image):
    row["score"] = score(case, row["generation"]["answer"], classes, image)
    row["scoring_error"] = False
    if row["score"]["passed"] is True and (row["truncated"] or row["repetition_flag"]):
        row["score"].update(passed=False, disregarded_due_to_generation_integrity=True)
    atomic_json(receipt, row)


def run(args):
    from jinja2 import Environment
    args.out.mkdir(parents=True, exist_ok=True)
    if not 0 <= args.shard < args.shards:
        raise ValueError("holdout_shard_outside_range")
    if file_hash(args.template) != TEMPLATE:
        raise ValueError("original_chat_template_digest_mismatch")
    template_source = args.template.read_text(encoding="utf-8")
    args.guarded = args.out / "server-olmo.jinja"
    args.guarded.write_text("{%- set tools = tools | default(none) -%}" + template_source, encoding="utf-8")
    render = Environment(trim_blocks=True, lstrip_blocks=True).from_string(template_source).render
    cases = sorted(catalog(args.holdout), key=lambda row: digest(row["id"]))
    if args.case_id:
        cases = [row for row in cases if row["id"] in args.case_id]
        if set(args.case_id) != {row["id"] for row in cases}:
            raise ValueError("unknown_native_holdout_case")
    selections = cases[args.shard::args.shards]
    manifest = json.loads(args.export_manifest.read_text(encoding="utf-8"))
    if manifest["converter_revision"] != RUNTIME:
        raise ValueError("native_export_runtime_mismatch")
    paths = {"model": args.model, "sft124": args.adapted}
    hashes = {"model": args.model_sha, "sft124": manifest["adapter_sha256"]}
    if "sft76" in args.variant:
        if args.parent is None:
            raise ValueError("retained_76_adapter_required")
        paths["sft76"], hashes["sft76"] = args.parent, V76
    for name, path in paths.items():
        if file_hash(path) != hashes[name]:
            raise ValueError("unverified_native_input:" + name)
    tokenizer = None
    if args.tokenizer:
        from tokenizers import Tokenizer
        tokenizer = Tokenizer.from_file(str(args.tokenizer))
    identity = {
        "runtime": RUNTIME, "weights": hashes, "template_sha256": TEMPLATE,
        "runtime_sha256": file_hash(args.server), "evaluator_sha256": file_hash(Path(__file__)),
        "holdout_sha256": file_hash(args.holdout), "shards": args.shards, "context_tokens": 4096,
        "batch": 128, "microbatch": 64, "kv": "q8_0", "sandbox_image": args.image,
        "original_tokenizer_sha256": file_hash(args.tokenizer) if tokenizer is not None else None,
        "case_ids": sorted(args.case_id), "variants": list(args.variant),
    }
    atomic_json(args.out / "shard.json", {**identity, "shard": args.shard,
        "expected_cases": [row["id"] for row in selections]})
    classes = args.out.parent / (args.out.name + "-classes")
    compile_probe(classes)
    receipts = args.out / "cases"
    receipts.mkdir(exist_ok=True)
    for variant in args.variant:
        pending = []
        for case in selections:
            receipt = receipts / f"{variant}-{case['id']}.json"
            key = digest({"config": identity, "variant": variant, "case": case})
            for existing in [receipt, *[root / "cases" / receipt.name for root in args.resume_from]]:
                if not existing.is_file():
                    continue
                observed = json.loads(existing.read_text(encoding="utf-8"))
                if observed["case_run_sha256"] != key:
                    raise ValueError("stale_native_evaluation_receipt:" + existing.name)
                if digest(observed["generation"]) != observed["generation_sha256"]:
                    raise ValueError("corrupt_native_evaluation_receipt:" + existing.name)
                if observed.get("scoring_error"):
                    grade(receipt, observed, case, classes, args.image)
                elif existing != receipt:
                    atomic_json(receipt, observed)
                break
            else:
                pending.append((case, receipt, key))
        if not pending:
            continue
        with server(args, args.model, paths.get(variant), args.out / (variant + ".log")) as (endpoint, pid):
            for case, receipt, key in pending:
                messages = case["messages"]
                if messages[0]["role"] != "system":
                    messages = [{"role": "system", "content": POLICY}, *messages]
                prompt = render(messages=messages, tools=None, add_generation_prompt=True,
                                eos_token="<|endoftext|>")
                tokens = verified_tokens(endpoint, prompt, tokenizer) if tokenizer is not None else None
                generation = sampled_generate(endpoint, pid, tokens if tokens is not None else prompt, case["max_new"])
                stop = generation["native_terminal"].get("stop_type")
                truncated = stop == "limit" or generation["native_terminal"].get("truncated", False)
                words = re.findall(r"\w+", generation["answer"].casefold())
                grams = list(zip(words, words[1:], words[2:], words[3:]))
                repeated = bool(len(grams) >= 24 and Counter(grams).most_common(1)[0][1] >= 8)
                row = {"variant": variant, "case_id": case["id"], "domain": case["domain"],
                       "mode": case["mode"], "prompt": prompt, "expected": case["expected"],
                       "prompt_tokens_sha256": digest(tokens) if tokens is not None else None,
                       "case_run_sha256": key, "generation": generation, "generation_sha256": digest(generation),
                       "truncated": bool(truncated), "repetition_flag": repeated, "scoring_error": True}
                # Raw output survives even if grading or the host is interrupted.
                atomic_json(receipt, row)
                grade(receipt, row, case, classes, args.image)
                print(variant, case["id"], row["score"]["passed"], stop, flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    for field in ("server", "model", "adapted", "export-manifest", "template", "holdout", "out"):
        parser.add_argument("--" + field, type=Path, required=True)
    parser.add_argument("--parent", type=Path)
    parser.add_argument("--image", required=True)
    parser.add_argument("--shard", type=int, required=True)
    parser.add_argument("--shards", type=int, required=True)
    parser.add_argument("--resume-from", type=Path, action="append", default=[])
    parser.add_argument("--target-variant", dest="variant", choices=VARIANTS, action="append")
    parser.add_argument("--model-sha", default=Q3)
    parser.add_argument("--case-id", action="append", default=[])
    parser.add_argument("--tokenizer", type=Path)
    args = parser.parse_args()
    args.variant = args.variant or VARIANTS
    run(args)
