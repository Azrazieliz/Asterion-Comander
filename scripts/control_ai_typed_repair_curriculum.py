"""Build executable, authored examples for the production scoped edit format."""
from __future__ import annotations

import argparse
import json
from pathlib import Path

from scripts.control_ai_adaptation import file_hash, validate
from scripts.control_ai_preferences import read_preferences


# These authored fixtures contain no production data. The held-out families
# are used only for evaluation. Both sides of every repair are executed here.
TRAIN = (
    ("busy_receipt", "Only a complete receipt with exit code zero is successful.",
     "def succeeded(receipt):\n    return receipt.get('ok', False)\n",
     "def succeeded(receipt):\n    return receipt.get('status') == 'complete' and receipt.get('ok') is True and receipt.get('exit_code') == 0\n",
     "assert not succeeded({'ok': True, 'status': 'accepted'})\n"
     "assert not succeeded({'ok': True, 'status': 'complete', 'exit_code': 1})\n"
     "assert succeeded({'ok': True, 'status': 'complete', 'exit_code': 0})"),
    ("stable_ties", "Rank high scores first. Break ties by ascending name.",
     "def rank(rows):\n    return sorted(rows, key=lambda row: row[0], reverse=True)\n",
     "def rank(rows):\n    return sorted(rows, key=lambda row: (-row[0], row[1]))\n",
     "assert rank([(2, 'b'), (1, 'a'), (2, 'a')]) == [(2, 'a'), (2, 'b'), (1, 'a')]"),
    ("utc_duration", "Reject a negative clock interval instead of hiding it with abs.",
     "def elapsed(start, end):\n    return abs(end - start)\n",
     "def elapsed(start, end):\n    if end < start:\n        raise ValueError('end precedes start')\n    return end - start\n",
     "assert elapsed(4, 9) == 5\nassert elapsed(4, 4) == 0\n"
     "try:\n    elapsed(9, 4)\nexcept ValueError:\n    pass\nelse:\n    assert False"),
    ("dict_snapshot", "Return a new results list and preserve the original input.",
     "def add_result(results, value):\n    results.append(value)\n    return results\n",
     "def add_result(results, value):\n    return [*results, value]\n",
     "prior = ['old']\nassert add_result(prior, 'new') == ['old', 'new']\nassert prior == ['old']"),
    ("minute_rollover", "Add minutes and wrap within a 24-hour day.",
     "def next_minute(minute, amount):\n    return minute + amount\n",
     "def next_minute(minute, amount):\n    return (minute + amount) % 1440\n",
     "assert next_minute(1439, 2) == 1\nassert next_minute(0, -1) == 1439\nassert next_minute(50, 15) == 65"),
    ("separator_preservation", "Split at the first colon and preserve embedded colons in the value.",
     "def parse_label(row):\n    key, value = row.split(':')\n    return key, value\n",
     "def parse_label(row):\n    key, value = row.split(':', 1)\n    return key, value\n",
     "assert parse_label('time:23:15') == ('time', '23:15')\nassert parse_label('tag:') == ('tag', '')"),
    ("latest_success", "Choose the newest successful result, leaving all input rows in place.",
     "def latest(rows):\n    return max(rows, key=lambda row: row['tick'], default=None)\n",
     "def latest(rows):\n    return max((row for row in rows if row['passed']), key=lambda row: row['tick'], default=None)\n",
     "rows = [{'tick': 5, 'passed': True}, {'tick': 6, 'passed': False}]\n"
     "assert latest(rows) == rows[0]\nassert latest(rows[1:]) is None\nassert len(rows) == 2"),
    ("width_padding", "A zero-width column is valid. Only an absent width uses the default.",
     "def width(value, default):\n    return value or default\n",
     "def width(value, default):\n    return default if value is None else value\n",
     "assert width(0, 20) == 0\nassert width(None, 20) == 20\nassert width(12, 20) == 12"),
)

HOLDOUT = (
    ("inclusive_slice", "The final line number is inclusive. Lines start at one.",
     "def excerpt(lines, first, last):\n    return lines[first - 1:last - 1]\n",
     "def excerpt(lines, first, last):\n    return lines[first - 1:last]\n",
     "assert excerpt(['a', 'b', 'c'], 2, 3) == ['b', 'c']\nassert excerpt(['a'], 1, 1) == ['a']"),
    ("duplicate_counts", "Count every occurrence of each approved label.",
     "def counts(labels):\n    return {label: 1 for label in labels}\n",
     "def counts(labels):\n    totals = {}\n    for label in labels:\n        totals[label] = totals.get(label, 0) + 1\n    return totals\n",
     "assert counts(['a', 'b', 'a', 'a']) == {'a': 3, 'b': 1}\nassert counts([]) == {}"),
    ("exact_scale", "Return whole blocks needed, rounding up any partial block.",
     "def block_count(size, block):\n    return size // block\n",
     "def block_count(size, block):\n    return (size + block - 1) // block\n",
     "assert block_count(9, 4) == 3\nassert block_count(8, 4) == 2\nassert block_count(0, 4) == 0"),
    ("interleaved_order", "Keep original row order while discarding blank labels and later duplicates.",
     "def unique(labels):\n    return sorted(set(labels))\n",
     "def unique(labels):\n    return list(dict.fromkeys(label for label in labels if label))\n",
     "assert unique(['b', '', 'a', 'b', 'c', 'a']) == ['b', 'a', 'c']\nassert unique(['']) == []"),
)


def _passes(source, checks):
    try:
        scope = {}
        exec(compile(source + "\n" + checks, "typed-repair-fixture", "exec"), scope)
    except (AssertionError, ValueError):
        return False
    return True


def _row(case):
    family, goal, source, replacement, checks = case
    if _passes(source, checks) or not _passes(replacement, checks):
        raise ValueError(f"repair fixture did not reproduce and resolve {family}")
    path = f"scripts/{family}.py"
    prompt = [
        {"role": "system", "content": "You are Asterion Control's locally hosted development reasoning model."},
        {"role": "user", "content": f"Reviewed objective: {goal}\nTask ID: {family}\nPath: {path}\n"
         f"Current source:\n{source}\nReturn a single submit_edits JSON object with task_id, edits and next_work. "
         "Use exact source anchors and preserve unrelated behavior."},
    ]
    answer = json.dumps({"task_id": family, "edits": [{"path": path, "before": source, "after": replacement}],
                         "next_work": "Run the isolated tests for this repair."}, separators=(",", ":"))
    return {
        "domain": "coding", "source": "authored_control_typed_repair:" + family,
        "source_sha256": file_hash(__file__), "workflow_family": family, "rights_verified": True,
        "target_origin": "authored_fixture_execution_checked", "messages": [*prompt, {"role": "assistant", "content": answer}],
    }


def build(output):
    output.mkdir(parents=True, exist_ok=False)
    train, holdout = ([_row(case) for case in split] for split in (TRAIN, HOLDOUT))
    preferences = [{
        "source": row["source"], "rights_verified": True, "workflow_family": row["workflow_family"],
        "prompt": row["messages"][:-1], "chosen": row["messages"][-1]["content"],
        "rejected": json.dumps({"task_id": row["workflow_family"], "edits": [], "next_work": "Run the isolated tests."}),
    } for row in train[:4]]
    for name, rows in (("train", train), ("holdout", holdout), ("preferences", preferences)):
        with (output / (name + ".jsonl")).open("x", encoding="utf-8", newline="\n") as stream:
            for row in rows:
                stream.write(json.dumps(row, ensure_ascii=False) + "\n")
    training, reserved, manifest = validate(output / "train.jsonl", output / "holdout.jsonl")
    read_preferences(output / "preferences.jsonl", training, reserved)
    manifest["verified_fixture_pairs"] = len(train) + len(holdout)
    manifest["preferences"] = len(preferences)
    (output / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("output", type=Path)
    build(parser.parse_args().output)
