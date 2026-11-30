"""Pin and run model comparisons against the reviewed Cycle task fixture."""
from __future__ import annotations

import argparse
from contextlib import contextmanager
import hashlib
import json
from pathlib import Path
import socket
import subprocess
import sys
import threading
import time
from urllib.request import ProxyHandler, build_opener

import psutil

from scripts.control_ai_compound import NativeModel

CANDIDATES = {
    "coder": (
        "Qwen/Qwen2.5-Coder-1.5B-Instruct", "2e1fd397ee46e1388853d2af2c993145b0f1098a",
        "Qwen/Qwen2.5-Coder-1.5B-Instruct-GGUF", "f86cb2c1fa58255f8052cc32aeede1b7482d4361",
        "qwen2.5-coder-1.5b-instruct-q5_k_m.gguf", 1285494336,
        "f15d02e8e51a5c6f9448b972819acfa66aee4d8bb7d881a8b8ba3d90da08ef09",
    ),
    "ministral": (
        "mistralai/Ministral-3-3B-Instruct-2512-BF16", "ef287ce8b4b5f858eaf679e9d6402265beb8624f",
        "bartowski/mistralai_Ministral-3-3B-Instruct-2512-GGUF", "0a9035302dea19872c96076896304552890a73c2",
        "mistralai_Ministral-3-3B-Instruct-2512-Q4_K_M.gguf", 2146498528,
        "fec9d28c7f8dab7c6857d54b56c8264cce57d6f6d9003bd4110f6457f071c65a",
    ),
    "qwen35": (
        "Qwen/Qwen3.5-4B", "851bf6e806efd8d0a36b00ddf55e13ccb7b8cd0a",
        "ggml-org/Qwen3.5-4B-GGUF", "8d43d974efc48399cb58957ad49c8b26bf5a109c",
        "Qwen3.5-4B-Q4_K_M.gguf", 3032091584,
        "217002fa8008ef4fc6d548353a3aebef055a96e6ff8e0e2c0953ef8254a89c14",
    ),
    "lfm3": (
        "LiquidAI/LFM3-1.7B", "1da06bec6a819da10b54c67e5c90972b46d81871",
        "LiquidAI/LFM3-1.7B-GGUF", "cd0c74c575b5c416f3011b5b4c298077f26ca8c2",
        "LFM3-1.7B-Q5_K_M.gguf", 1258663200,
        "41e51fb0be5f472d323055f2734d986d5a2429570973508fa6322f3f07f6d7f3",
    ),
    "gemma4": (
        "google/gemma-4-E2B-it", "4adf15748de9e1a0097b6274cee9c15836c41c37",
        "ggml-org/gemma-4-E2B-it-GGUF", "2a8538c2e2d4687953a86c422c7c623cfd022880",
        "gemma-4-E2B-it-Q4_0.gguf", 2841481184,
        "8e30dff3ac4c8434c49a7036fa15564bdbb6044e42bf04550bf1a096ad7e6a52",
    ),
    "coder7": (
        "Qwen/Qwen2.5-Coder-7B-Instruct", "c03e6d358207e414f1eca0bb1891e29f1db0e242",
        "Qwen/Qwen2.5-Coder-7B-Instruct-GGUF", "13fb94bfda8c8cf22497dc57b78f391a9acb426a",
        "qwen2.5-coder-7b-instruct-q4_k_m.gguf", 4683073536,
        "509287f78cb4d4cf6b3843734733b914b2c158e43e22a7f4bf5e963800894d3c",
    ),
    "swe7": (
        "SWE-bench/SWE-agent-LM-7B", "a44fce0216647696a7437126e82fc1eaa34008d7",
        "mradermacher/SWE-agent-LM-7B-GGUF", "eb7aaf78639f3b21df4870d8dbae1ece6107229c",
        "SWE-agent-LM-7B.Q4_K_M.gguf", 4683074432,
        "3b452cd43aba0a5c8b53da372bd959fa038a095417d50c14dc0812653412895a",
    ),
    "fim7": (
        "TIGER-Lab/FIM-7B", "5a1d4294185e4fa0bbd40750c87d0beab7e67a3a",
        "mradermacher/FIM-7B-GGUF", "c6b2f7a4b7462c1c74a892b27325e2e34e09f07d",
        "FIM-7B.Q4_K_M.gguf", 4683074304,
        "c977a5e45a86517b02a64c13efba0aaf1ae4137f1bbc1190e439b97ec7c2e42e",
    ),
    "qwen9": (
        "Qwen/Qwen3.5-9B", "c202236235762e1c871ad0ccb60c8ee5ba337b9a",
        "unsloth/Qwen3.5-9B-GGUF", "3885219b6810b007914f3a7950a8d1b469d598a5",
        "Qwen3.5-9B-Q4_K_M.gguf", 5680522464,
        "03b74727a860a56338e042c4420bb3f04b2fec5734175f4cb9fa853daf52b7e8",
    ),
}
CONFIGURATIONS = {
    "olmo-base": ("olmo",), "olmo-adapted": ("olmo",),
    "coder": ("coder",), "ministral": ("ministral",), "qwen35": ("qwen35",), "lfm3": ("lfm3",),
    "gemma4": ("gemma4",),
    "shared": ("olmo",), "heterogeneous": ("ministral", "coder"),
    "hybrid": ("coder", "qwen35"),
    "coder7": ("coder7",), "swe7": ("swe7",), "fim7": ("fim7",), "qwen9": ("qwen9",),
    "swe7-restart": ("swe7",), "swe7-fim7": ("swe7", "fim7"),
}
CASES = ("requirements_asset_staging", "japanese_project_recall")
OLMO = ("Asterion-OLMo3-7B-Q3_K_S.gguf", 3301759008,
        "551dc458122e53881589d9094de5084a6eec9963920c7c485e7f25d423a98b71")
ADAPTER = ("control-adapter-f16.gguf", 8397888,
           "59b8c4c90dd374422af07545365ee123d8e436b2e1c33e1490d1dd4f2cdca703")
CONTEXT = 6144


def verified(directory, asset):
    filename, length, expected = asset
    path = directory / filename
    if path.stat().st_size != length:
        raise ValueError("incorrect_model_size:" + filename)
    with path.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != expected:
            raise ValueError("incorrect_model_digest:" + filename)
    return path.resolve()


def prepare(args):
    from huggingface_hub import HfApi, hf_hub_download
    api = HfApi(token=False)
    records = {}
    for name in CONFIGURATIONS[args.configuration]:
        if name == "olmo":
            path = verified(args.models, OLMO)
            adapter = verified(args.models, ADAPTER)
            records[name] = {"source": "allenai/Olmo-3-7B-Instruct@6e5971d9eba42665f5bd5a0fcf047f299ce1dccc",
                             "file": path.name, "bytes": OLMO[1], "sha256": OLMO[2],
                             "native_adapter_124": adapter.name, "adapter_sha256": ADAPTER[2]}
            continue
        original, original_revision, repo, revision, filename, length, sha = CANDIDATES[name]
        original_meta = api.model_info(original, revision=original_revision)
        source = api.model_info(repo, revision=revision, files_metadata=True)
        license_tag = "other" if name == "lfm3" else "apache-2.0"
        if any((item.card_data or {}).get("license") != license_tag for item in (original_meta, source)):
            raise ValueError("candidate_license_mismatch")
        license_name = license_tag
        if name == "lfm3":
            license_hash = "4d28ca14dedc0b3d0fcc2b3339f0e79931faa33874f3d24f522183a8fc70068c"
            for model_repo, model_revision in ((original, original_revision), (repo, revision)):
                license_file = Path(hf_hub_download(model_repo, "LICENSE", revision=model_revision, token=False))
                if hashlib.sha256(license_file.read_bytes()).hexdigest() != license_hash:
                    raise ValueError("lfm_research_license_integrity_failed")
            license_name = "LFM Open License v1.0 (research evaluation)"
        metadata = {f.rfilename: f for f in source.siblings}[filename]
        if metadata.size != length or metadata.lfs.sha256 != sha:
            raise ValueError("pinned_candidate_file_metadata_mismatch")
        hf_hub_download(repo, filename, revision=revision, local_dir=args.models, token=False)
        path = verified(args.models, (filename, length, sha))
        records[name] = {"source": original + "@" + original_revision, "conversion": repo + "@" + revision,
                         "file": path.name, "bytes": length, "sha256": sha, "license": license_name}
    args.out.mkdir(parents=True, exist_ok=True)
    (args.out / "model-provenance.json").write_text(json.dumps(records, indent=2) + "\n")


@contextmanager
def resident(args, name, label, *, lora=None):
    with socket.socket() as available:
        available.bind(("127.0.0.1", 0))
        port = available.getsockname()[1]
    endpoint = f"http://127.0.0.1:{port}"
    model = OLMO[0] if name == "olmo" else CANDIDATES[name][4]
    command = [str(args.server.resolve()), "--model", str((args.models / model).resolve()),
               "--host", "127.0.0.1", "--port", str(port), "--ctx-size", str(CONTEXT),
               "--parallel", "1", "--no-context-shift", "--no-warmup", "--load-mode", "mmap",
               "--no-repack", "--flash-attn", "on", "--cache-type-k", "q8_0", "--cache-type-v", "q8_0",
               "-b", "128", "-ub", "64", "-ngl", "0", "-t", "4"]
    if name == "olmo":
        command.extend(["--chat-template-file", str((args.models / "olmo-guarded.jinja").resolve())])
    if lora:
        command.extend(["--lora", str((args.models / ADAPTER[0]).resolve())])
        if lora == "switch":
            command.append("--lora-init-without-apply")
    path = args.out / (label + ".log")
    stats = {"actor": name, "native_pid": None, "peak_sampled_process_rss_bytes": 0, "ready_seconds": None}
    stop = threading.Event()
    start = time.monotonic()
    with path.open("w", encoding="utf-8") as output:
        process = subprocess.Popen(command, stdout=output, stderr=subprocess.STDOUT)
        stats["native_pid"] = process.pid

        def sample():
            native = psutil.Process(process.pid)
            while not stop.is_set():
                try:
                    amount = native.memory_info().rss
                except psutil.Error:
                    return
                stats["peak_sampled_process_rss_bytes"] = max(stats["peak_sampled_process_rss_bytes"], amount)
                stop.wait(0.08)

        poller = threading.Thread(target=sample, daemon=True)
        poller.start()
        try:
            client = build_opener(ProxyHandler({}))
            while time.monotonic() - start < 90:
                if process.poll() is not None:
                    raise RuntimeError("pinned_native_engine_failed_to_load:" + label)
                try:
                    with client.open(endpoint + "/health", timeout=2):
                        break
                except OSError:
                    time.sleep(0.6)
            else:
                raise TimeoutError("model_load_timeout:" + label)
            stats["ready_seconds"] = round(time.monotonic() - start, 3)
            yield endpoint
        finally:
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=12)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()
            stop.set()
            poller.join(2)
            stats["process_exited"] = process.poll() is not None
            (args.out / (label + "-resources.json")).write_text(json.dumps(stats, indent=2) + "\n")


def execute(args, case, actor, endpoint, steps, *flags):
    out = args.out / (case + ".json")
    cmd = [sys.executable, "-m", "scripts.control_ai_compound", "--repo", ".",
           "--baseline", args.baseline, "--case", case, "--trial", "tri-" + case.replace("_", "-"),
           "--actor", actor, "--endpoint", endpoint, "--image", args.image, "--context", str(CONTEXT),
           "--isolated", str(args.isolated.resolve()), "--steps", str(steps), "--evidence", str(out),
           *(("--anchored",) if args.anchored else ()), *flags]
    subprocess.run(cmd, check=True, timeout=1500)
    return json.loads(out.read_text(encoding="utf-8"))


def run(args):
    args.out.mkdir(parents=True, exist_ok=True)
    configuration = args.configuration
    trials = {}
    for case in args.case or CASES:
        if configuration in {"swe7-restart", "swe7-fim7"}:
            if not args.anchored:
                raise ValueError("matched_handoff_requires_anchored_protocol")
            with resident(args, "swe7", case + "-lead") as endpoint:
                events = execute(args, case, "swe7", endpoint, 4)
            remaining = 6 - sum(row["phase"] == "dispatched" for row in events)
            if events[-1]["phase"] != "verified" and remaining > 0:
                specialist = "fim7" if configuration == "swe7-fim7" else "swe7"
                with resident(args, specialist, case + "-resume") as endpoint:
                    events = execute(args, case, specialist, endpoint, remaining)
        elif configuration == "shared":
            with resident(args, "olmo", case + "-shared", lora="switch") as endpoint:
                events = execute(args, case, "olmo-base", endpoint, 2, "--yield-on-read")
                if events[-1]["phase"] == "observed":
                    native = NativeModel(endpoint, CONTEXT)
                    applied = native.request("/lora-adapters", [{"id": 0, "scale": 1.0}])
                    (args.out / (case + "-adapter-switch.json")).write_text(json.dumps(applied) + "\n")
                    events = execute(args, case, "olmo-adapted", endpoint, 5)
        elif configuration == "heterogeneous":
            with resident(args, "ministral", case + "-source") as endpoint:
                events = execute(args, case, "ministral", endpoint, 2, "--yield-on-read")
            if events[-1]["phase"] == "observed":
                with resident(args, "coder", case + "-edit") as endpoint:
                    events = execute(args, case, "coder", endpoint, 5)
        elif configuration == "hybrid":
            with resident(args, "coder", case + "-attempt") as endpoint:
                events = execute(args, case, "coder", endpoint, 6, "--yield-on-test-failure")
            if events[-1]["phase"] == "rejected":
                with resident(args, "qwen35", case + "-repair") as endpoint:
                    events = execute(args, case, "qwen35", endpoint, 3)
        else:
            name, = CONFIGURATIONS[configuration]
            with resident(args, name, case + "-single",
                          lora="active" if configuration == "olmo-adapted" else None) as endpoint:
                events = execute(args, case, configuration, endpoint, 6)
        successes = [r for r in events if r["phase"] == "verified"]
        sources = [r for r in events if r["phase"] == "observed"]
        trials[case] = {"verified": bool(successes), "last_phase": events[-1]["phase"],
                        "source_observers": sorted({r["actor"] for r in sources}),
                        "candidate_actor": successes[0]["actor"] if successes else None,
                        "complete_native_responses": sum(r["phase"] == "responded"
                                                         and r["finish_reason"] != "length" for r in events)}
        if successes:
            candidate = successes[0]["result"]["candidate_commit"]
            reviewed = subprocess.check_output(["git", "show", "--format=fuller", candidate])
            (args.out / (case + "-candidate.patch")).write_bytes(reviewed)
    report = {"configuration": configuration, "baseline": args.baseline, "cases": trials,
              "protocol": "anchored-v1" if args.anchored else "line-replacement",
              "environment": "isolated Linux host CPU", "physical_phone_verified": False,
              "production_promoted": False}
    (args.out / "summary.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2), flush=True)


def main():
    cli = argparse.ArgumentParser()
    cli.add_argument("operation", choices=("prepare", "run"))
    cli.add_argument("--configuration", required=True, choices=CONFIGURATIONS)
    cli.add_argument("--models", type=Path, required=True)
    cli.add_argument("--out", type=Path, required=True)
    cli.add_argument("--server", type=Path)
    cli.add_argument("--image")
    cli.add_argument("--case", action="append", choices=CASES)
    cli.add_argument("--baseline")
    cli.add_argument("--isolated", type=Path)
    cli.add_argument("--anchored", action="store_true")
    args = cli.parse_args()
    (prepare if args.operation == "prepare" else run)(args)


if __name__ == "__main__":
    main()
