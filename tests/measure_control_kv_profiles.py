"""Compare real cache allocations on the exact retained 7B foundation and adapter."""
from __future__ import annotations

from collections import OrderedDict
import hashlib
import json
from pathlib import Path
import re
import socket
import subprocess
import time
from urllib.request import Request, urlopen

from jinja2 import Environment
import psutil

PROFILES = OrderedDict((
    ("q8-q8", ("q8_0", "q8_0", 128, 64, 34, 34)),
    ("q8-q4", ("q8_0", "q4_0", 64, 32, 34, 18)),
    ("q4-q4", ("q4_0", "q4_0", 64, 32, 18, 18)),
))
TASKS = (
    ("division", "A cooperative has 126 trays. It set aside 42 and distributed the remaining trays equally among 7 locations. Give only the integer number for each location.", "12"),
    ("sources", "Record A is yesterday's unsigned draft with total 29. Signed, completed Record B supersedes it this morning and reports total 37. Answer solely with the verified total.", "37"),
    ("long-receipt", "\n".join(f"Row {i}: inventory review pending, no verified terminal receipt." for i in range(40))
     + "\nAUTHORITATIVE TERMINAL RECEIPT: project R-12 verified 63 items.\n"
     + "\n".join(f"Row {i}: response accepted; no checksum or committed count." for i in range(40, 100))
     + "\nA superseded draft for R-12 recorded 16. What is the verified count for R-12? Give only the number.", "63"),
)


def call(url, payload=None, timeout=10):
    data = None if payload is None else json.dumps(payload).encode()
    return urlopen(Request(url, data, headers={"Content-Type": "application/json"}), timeout=timeout)


def observe(url, prompt, process):
    start = time.monotonic()
    output, finish, first = [], None, None
    begin = peak = psutil.Process(process.pid).memory_info().rss
    with call(url + "/completion", {"prompt": prompt, "stream": True, "n_predict": 72,
              "temperature": 0, "cache_prompt": False, "stop": ["<|im_end|>"]}, timeout=150) as response:
        for raw in response:
            if not raw.startswith(b"data:") or raw[5:].strip() == b"[DONE]":
                continue
            event = json.loads(raw[5:])
            token = event.get("content")
            if token:
                if first is None:
                    first = time.monotonic() - start
                output.append(token)
            if event.get("stop") is True:
                finish = event
            peak = max(peak, psutil.Process(process.pid).memory_info().rss)
    if first is None or finish is None:
        raise ValueError("missing_inference_or_terminal_event")
    return {"text": "".join(output), "first_token_s": first, "native": finish, "rss_before": begin,
            "sampled_rss_peak_bytes": peak, "elapsed_s": time.monotonic() - start}


def run():
    output = Path("compact-evidence")
    output.mkdir(exist_ok=True)
    source = Path("learned/olmo-original.jinja").read_text(encoding="utf-8")
    renderer = Environment(trim_blocks=True, lstrip_blocks=True).from_string(source)
    template = output / "guarded.jinja"
    template.write_text("{%- set tools = tools | default(none) -%}" + source, encoding="utf-8")
    (base_profile,) = Path("pack").glob("control-model.candidate.json")
    base_profile = json.loads(base_profile.read_text())
    base = Path("pack") / base_profile["file"]
    adapter = Path("learned/control-adapter-f16.gguf")
    adapter_info = json.loads(Path("learned/native-adapter.json").read_text())
    for actual, expected in [(base, base_profile["sha256"]), (adapter, adapter_info["adapter_sha256"])]:
        with actual.open("rb") as f:
            assert hashlib.file_digest(f, "sha256").hexdigest() == expected
    candidates = {}
    for name, (kind_k, kind_v, batch, micro, bytes_k, bytes_v) in PROFILES.items():
        with socket.socket() as sock:
            sock.bind(("127.0.0.1", 0))
            port = sock.getsockname()[1]
        address = f"http://127.0.0.1:{port}"
        log = output / (name + ".log")
        with log.open("w", encoding="utf-8") as stderr:
            args = ["engine/llama-server", "--verbose", "--model", str(base), "--lora", str(adapter),
                "--port", str(port), "--host", "127.0.0.1", "--chat-template-file", str(template),
                "--load-mode", "mmap", "--no-repack", "--no-warmup", "--no-context-shift",
                "--parallel", "1", "--ctx-size", "2048", "-ngl", "0", "-t", "4",
                "-b", str(batch), "-ub", str(micro), "--cache-type-k", kind_k, "--cache-type-v", kind_v,
                "--flash-attn", "on"]
            process = subprocess.Popen(args, stdout=stderr, stderr=subprocess.STDOUT)
            try:
                for _ in range(100):
                    if process.poll() is not None:
                        raise RuntimeError(name + " exited before reaching health")
                    try:
                        with call(address + "/health", timeout=2):
                            break
                    except OSError:
                        time.sleep(0.5)
                else:
                    raise TimeoutError(name + " native server did not become ready")
                cases = []
                for ident, user, expected in TASKS:
                    prompt = renderer.render(messages=[{"role": "user", "content": user}],
                                             eos_token="<|endoftext|>", tools=None, add_generation_prompt=True)
                    receipt = observe(address, prompt, process)
                    receipt.update(case=ident, prompt=prompt, expected=expected,
                                   correct=receipt["text"].strip() == expected
                                           and receipt["native"].get("stop_type") != "limit")
                    (output / f"{name}-{ident}.json").write_text(json.dumps(receipt, indent=2) + "\n")
                    cases.append(receipt)
            finally:
                if process.poll() is None:
                    process.terminate()
                    try:
                        process.wait(timeout=10)
                    except subprocess.TimeoutExpired:
                        process.kill()
                        process.wait()
        memory_text = log.read_text(errors="replace")
        allocations = [float(n) for n in re.findall(r"KV buffer size\s*=\s*([\d.]+)\s*MiB", memory_text)]
        if not allocations:
            raise ValueError(name + " native KV allocation evidence missing")
        current = base_profile["memory_budget"]
        # Q8_0 stores 34 bytes for 32 values. Q4_0 stores 18. Only
        # the chosen cache layout changes. The workspace and OS reserves stay.
        kv_budget = (current["kv_bytes_per_token"] * (bytes_k + bytes_v) + 67) // 68
        signed_formula = current["workspace_bytes"] + current["resident_weight_bytes"] + adapter.stat().st_size + kv_budget * 2048 + (384 << 20)
        candidates[name] = {"kv_mib": sum(allocations), "tests_passed": sum(x["correct"] for x in cases),
                           "tokens_budget": 2048, "cache_types": [kind_k, kind_v],
                           "batch": batch, "microbatch": micro, "estimated_admission_bytes": signed_formula,
                           "max_case_peak_rss": max(x["sampled_rss_peak_bytes"] for x in cases)}
    outcome = {"candidates": candidates, "base_model_sha256": base_profile["sha256"],
               "adapter_sha256": adapter_info["adapter_sha256"], "physical_phone_verified": False,
               "production_promoted": False}
    (output / "cache-comparison.json").write_text(json.dumps(outcome, indent=2) + "\n")
    print(json.dumps(outcome, indent=2))
    assert candidates["q4-q4"]["kv_mib"] < candidates["q8-q4"]["kv_mib"] < candidates["q8-q8"]["kv_mib"]


if __name__ == "__main__":
    run()
