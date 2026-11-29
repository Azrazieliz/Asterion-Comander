"""Run the actual Control cycle against retained 7B weights and isolated tests."""
from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

from asterion_remote import dev_backlog, overnight_supervisor
from scripts.control_ai_native_adapter_export import admit

ROOT = Path(__file__).resolve().parents[1]
CYCLE = "control-neural-fixture"


def run(repository, *command):
    return subprocess.run(command, cwd=repository, capture_output=True,
                          timeout=900, text=True, check=True).stdout


def fixture(repository):
    (repository / "asterion_remote").mkdir(parents=True)
    (repository / "tests").mkdir()
    (repository / "docs").mkdir()
    source = "asterion_remote/cycle_policy.py"
    (repository / "asterion_remote/__init__.py").touch()
    (repository / source).write_text(
        "def next_page(receipt):\n    return receipt['page'] + 1\n\n"
        "def delay_ms(failures):\n    return 1000 * 2 ** failures\n", encoding="utf-8")
    (repository / "tests/test_cursor.py").write_text(
        "from asterion_remote.cycle_policy import next_page\n\n"
        "def test_durable_cursor():\n"
        "    assert next_page({'page': 3, 'committed': True}) == 4\n"
        "    assert next_page({'page': 3, 'committed': False}) is None\n"
        "    assert next_page({'page': 5}) is None\n", encoding="utf-8")
    (repository / "tests/test_delays.py").write_text(
        "from asterion_remote.cycle_policy import delay_ms\n\n"
        "def test_bounded_delays():\n"
        "    assert [delay_ms(x) for x in (-1, 0, 1, 2, 3, 100)] == [1000, 1000, 2000, 4000, 5000, 5000]\n",
        encoding="utf-8")
    manifest = {"tasks": [
        {"id": "cursor_receipt", "priority": 0, "component": "Transfer",
         "goal": "Fix next_page: return receipt['page']+1 only when committed is true. Return None for absent or false. Keep delay_ms unchanged.",
         "target_path": source, "depends_on": []},
        {"id": "delay_ceiling", "priority": 1, "component": "Transfer",
         "goal": "Fix delay_ms: when failures are below zero treat them as zero; after four seconds cap delay at 5000 ms. Preserve the accepted cursor fix.",
         "target_path": source, "depends_on": ["cursor_receipt"]}],
        "trusted_tests": {"cursor_receipt": ["tests/test_cursor.py"],
                          "delay_ceiling": ["tests/test_cursor.py", "tests/test_delays.py"]}}
    (repository / "docs/tasks.json").write_text(json.dumps(manifest), encoding="utf-8")
    run(repository, "git", "init", "-q")
    run(repository, "git", "add", ".")
    run(repository, "git", "-c", "user.name=Control Qualification", "-c",
        "user.email=control@example.invalid", "commit", "-m", "Create isolated Control fixture")
    return source


def qualify(base, candidate, image, out):
    os.environ.update(HF_HUB_OFFLINE="1", TRANSFORMERS_OFFLINE="1")
    import torch
    from peft import PeftModel
    from transformers import AutoModelForCausalLM, AutoTokenizer

    identity = admit(candidate, base)
    torch.set_num_threads(4)
    tokenizer = AutoTokenizer.from_pretrained(base, local_files_only=True, trust_remote_code=False)
    foundation = AutoModelForCausalLM.from_pretrained(base, local_files_only=True,
        trust_remote_code=False, use_safetensors=True, torch_dtype=torch.float32, device_map={"": "cpu"})
    if not getattr(foundation, "is_loaded_in_4bit", False):
        raise RuntimeError("qualification_model_not_loaded")
    model = PeftModel.from_pretrained(foundation, candidate / "adapter",
        is_trainable=False, local_files_only=True)
    model.eval()
    inference = threading.Lock()

    class InferenceEndpoint(BaseHTTPRequestHandler):
        def do_POST(self):
            if self.path != "/v1/chat/completions":
                self.send_error(404)
                return
            size = int(self.headers.get("Content-Length", "0"))
            if not 1 <= size <= 65536:
                self.send_error(400)
                return
            request = json.loads(self.rfile.read(size))
            ident = self.headers["X-Asterion-Request-ID"]
            prompt = tokenizer.apply_chat_template(request["messages"], tokenize=False,
                                                    add_generation_prompt=True)
            tokens = tokenizer(prompt, add_special_tokens=False, return_tensors="pt")
            started = time.monotonic()
            with inference, torch.inference_mode():
                output = model.generate(**tokens, max_new_tokens=480, do_sample=False,
                    pad_token_id=tokenizer.pad_token_id or tokenizer.eos_token_id)
            generated = output[0, tokens["input_ids"].shape[-1]:]
            answer = tokenizer.decode(generated, skip_special_tokens=True).strip()
            record = {"request_id": ident, "prompt": prompt, "output": answer,
                      "generated_tokens": generated.numel(), "elapsed_s": time.monotonic() - started}
            with (out / "neural-turns.jsonl").open("a", encoding="utf-8") as log:
                log.write(json.dumps(record,ensure_ascii=False) + "\n")
            data = json.dumps({"id": "retained-olmo-" + ident,
                "choices": [{"message": {"content": answer}}]}).encode()
            self.send_response(200)
            self.send_header("Content-Type","application/json")
            self.send_header("Content-Length",str(len(data)))
            self.end_headers()
            self.wfile.write(data)
        def log_message(self, format, *args):
            pass

    server = ThreadingHTTPServer(("127.0.0.1", 0), InferenceEndpoint)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    with tempfile.TemporaryDirectory(prefix="control-neural-cycle-") as area:
        root = Path(area)
        repository = root / "checkout"
        scratch = root / "candidates"
        source = fixture(repository)
        original = run(repository, "git", "rev-parse", "HEAD").strip()
        os.environ["ASTERION_OVERNIGHT_ROOT"] = str(root / "ledger")
        entry = [sys.executable, "-m", "scripts.control_ai_independent_dev"]
        args = ["--repo", str(repository), "--tasks", "docs/tasks.json",
                "--cycle", CYCLE, "--isolated-root", str(scratch),
                "--endpoint", f"http://127.0.0.1:{server.server_port}/v1/chat/completions",
                "--model", "retained-olmo-3-7b-instruct", "--image", image]
        try:
            run(ROOT, *entry, "init", *args)
            for number in (1,2):
                output = run(ROOT, *entry, "once", *args)
                (out / f"worker-{number}.json").write_text(output, encoding="utf-8")
                state = overnight_supervisor.status(CYCLE)
                if state["verified_turns"] != number:
                    raise RuntimeError("isolated_neural_cycle_did_not_verify_turn")
            head = dev_backlog.verified_candidate_head(CYCLE)
            if not head:
                raise RuntimeError("verified_candidate_head_missing")
        except subprocess.CalledProcessError as error:
            (out / "worker-error.txt").write_text(error.stderr, encoding="utf-8")
            raise
        finally:
            receipts = scratch / "cycle-receipts"
            if receipts.is_dir():
                shutil.copytree(receipts, out / "cycle-receipts")
            (out / "ledger.json").write_text(json.dumps({
                "state": overnight_supervisor.status(CYCLE), "backlog": dev_backlog.snapshot(CYCLE),
                "weights": identity, "physical_phone_verified": False,
            }, indent=2), encoding="utf-8")
            server.shutdown()
            server.server_close()
        if (run(repository, "git", "rev-parse", head + "~2").strip() != original or
            run(repository, "git", "rev-parse", "HEAD").strip() != original or
            run(repository, "git", "status", "--porcelain").strip()):
            raise RuntimeError("verified_candidate_chain_or_baseline_changed")
        (out / "verified-source.py.txt").write_text(
            run(repository, "git", "show", f"{head}:{source}"), encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--base", type=Path, required=True)
    parser.add_argument("--candidate", type=Path, required=True)
    parser.add_argument("--image", required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    args.out.mkdir(parents=True,exist_ok=False)
    qualify(**vars(args))
