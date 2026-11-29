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
import time

from asterion_remote import dev_backlog, overnight_supervisor
from scripts import control_ai_independent_dev as cycle_dev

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
         "goal": "Modify only delay_ms. Start at 1000 ms for zero failures and double the delay for each failure. Treat negative counts as zero and cap the returned delay at 5000 ms. Preserve next_page unchanged.",
         "target_path": source, "depends_on": ["cursor_receipt"]}],
        "trusted_tests": {"cursor_receipt": ["tests/test_cursor.py"],
                          "delay_ceiling": ["tests/test_cursor.py", "tests/test_delays.py"]}}
    (repository / "docs/tasks.json").write_text(json.dumps(manifest), encoding="utf-8")
    run(repository, "git", "init", "-q")
    run(repository, "git", "add", ".")
    run(repository, "git", "-c", "user.name=Control Qualification", "-c",
        "user.email=control@example.invalid", "commit", "-m", "Create isolated Control fixture")
    return source


def recorded_worker(log_file, arguments):
    provider = cycle_dev.LocalModelProvider

    class RecordedProvider(provider):
        def __call__(self, prompt, request_id):
            started = time.monotonic()
            result = super().__call__(prompt, request_id)
            record = {"request_id": request_id, "prompt": prompt, "output": result["content"],
                      "provider_receipt": result["message_id"], "elapsed_s": time.monotonic()-started}
            with log_file.open("a", encoding="utf-8") as log:
                log.write(json.dumps(record, ensure_ascii=False) + "\n")
            return result

    cycle_dev.LocalModelProvider = RecordedProvider
    if os.environ.get("CONTROL_QUALIFICATION_INTERRUPT")=="before_receipt_commit":
        def interrupt(*args, **kwargs):
            raise SystemExit(74)
        overnight_supervisor.verify=interrupt
    return cycle_dev.main(arguments)


def qualify(endpoint, pack, image, out):
    identity = json.loads((pack / "pack-lineage.json").read_text(encoding="utf-8"))
    with tempfile.TemporaryDirectory(prefix="control-neural-cycle-") as area:
        root = Path(area)
        repository = root / "checkout"
        scratch = root / "candidates"
        source = fixture(repository)
        original = run(repository, "git", "rev-parse", "HEAD").strip()
        os.environ["ASTERION_OVERNIGHT_ROOT"] = str(root / "ledger")
        entry = [sys.executable, str(Path(__file__).resolve()), "--record-worker", str(out / "neural-turns.jsonl")]
        args = ["--repo", str(repository), "--tasks", "docs/tasks.json",
                "--cycle", CYCLE, "--isolated-root", str(scratch),
                "--endpoint", endpoint,
                "--model", "retained-olmo-3-7b-instruct", "--image", image]
        try:
            run(ROOT, *entry, "init", *args)
            interrupted=subprocess.run([*entry,"once",*args],cwd=ROOT,capture_output=True,
                timeout=900,text=True,env={**os.environ,"CONTROL_QUALIFICATION_INTERRUPT":"before_receipt_commit"})
            if interrupted.returncode!=74 or overnight_supervisor.status(CYCLE)["state"]!="awaiting_verification":
                raise RuntimeError("real_tested_candidate_did_not_reach_interruption_boundary")
            calls_before_restart=(out/"neural-turns.jsonl").read_bytes()
            for number in (1,2):
                output = run(ROOT, *entry, "once", *args)
                (out / f"worker-{number}.json").write_text(output, encoding="utf-8")
                state = overnight_supervisor.status(CYCLE)
                if state["verified_turns"] != number:
                    raise RuntimeError("isolated_neural_cycle_did_not_verify_turn")
                if number==1 and (not json.loads(output).get("recovered_verified_turn") or
                        (out/"neural-turns.jsonl").read_bytes()!=calls_before_restart):
                    raise RuntimeError("recovered_candidate_was_resubmitted")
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
        if (run(repository, "git", "rev-parse", head + "~2").strip() != original or
            run(repository, "git", "rev-parse", "HEAD").strip() != original or
            run(repository, "git", "status", "--porcelain").strip()):
            raise RuntimeError("verified_candidate_chain_or_baseline_changed")
        (out / "verified-source.py.txt").write_text(
            run(repository, "git", "show", f"{head}:{source}"), encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    if len(sys.argv)>2 and sys.argv[1]=="--record-worker":
        sys.exit(recorded_worker(Path(sys.argv[2]),sys.argv[3:]))
    parser.add_argument("--endpoint", required=True)
    parser.add_argument("--pack", type=Path, required=True)
    parser.add_argument("--image", required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    args.out.mkdir(parents=True,exist_ok=False)
    args.out=args.out.resolve()
    qualify(**vars(args))
