"""Export exact owner-approved, multi-file Control repair pairs for later specialist training."""
from __future__ import annotations

import argparse
import hashlib
import io
import json
from pathlib import Path
import re
import subprocess
from tempfile import TemporaryDirectory

JAVA = "android/app/src/main/java/com/asterion/control/"
REPAIRS = (
    ("transfer-resume", "42a8d1554858c0b3831598d31deca73b17b9cb5a", 46081830785, "source-and-regression",
     "Resume a retained Windows-to-Android transfer using its existing transfer identity. Verify the selected original, send only the uncommitted suffix and preserve the receipt if the response is uncertain.",
     ("asterion_remote/native_routes.py", "asterion_remote/native_transfer.py",
      "tests/test_v6_native_transfer_finalization.py")),
    ("browser-insets-order", "2235b80498d922907e73107f5daac9c4b257af65", 46258775568, "android-emulator-runtime",
     "Repair the native Browser startup where requesting window insets before attaching the activity content crashes navigation. Retain the address-field, real WebView loopback navigation and tab assertions.",
     (JAVA + "BrowserActivity.java", "scripts/accept_control_isolated_android_runtime.py")),
    ("exact-research-source-selection", "2488dad6e795e6851f77a60504e645a5ea0b9428", 46128442874, "source-and-android",
     "Persist a reviewed research selection with original capture identities and exact content digests. Restore that selection for the same project and report a missing or changed source before using it.",
     (JAVA + "AssistantResearchSelection.java", JAVA + "ControlAssistantMemory.java",
      "tests/java/com/asterion/control/AssistantResearchSelectionTest.java")),
    ("multilingual-speech-policy", "2c3e9a1fab6e915fa0726c0b3fb179c78a8e94c9", 46128879557, "source-and-android",
     "Apply the saved recognition language to speech responses and wake terms. Preserve valid custom locale tags, ordinary English compatibility and turn-level selection.",
     (JAVA + "VoiceLanguageSettings.java", JAVA + "VoiceReplyPolicy.java",
      JAVA + "VoiceWakeWords.java", "tests/java/com/asterion/control/VoiceWakeWordsTest.java")),
)
PROJECT = "https://github.com/Azrazieliz/Asterion-Comander"
EXCLUDED = {"scripts/control_ai_android_requirements.py", JAVA + "AssistantMemorySearch.java"}


def git(repo, *args):
    return subprocess.check_output(["git", "-C", str(repo), *args], timeout=60)


def source(repo, sha, path):
    entry = git(repo, "ls-tree", sha, "--", path)
    if not entry:
        return None
    if not entry.startswith((b"100644 blob ", b"100755 blob ")):
        raise ValueError(f"reviewed_path_is_not_a_regular_blob:{path}")
    return git(repo, "show", f"{sha}:{path}")


def digest(data):
    return hashlib.sha256(data).hexdigest()


def original_context(repo, parent, merged, evidence):
    spans = []
    for _, path, before, _ in evidence:
        header = f"Original committed source {path}"
        if before is None:
            spans.append(header + " did not exist at the reviewed revision.")
            continue
        lines = io.BytesIO(before).readlines()
        changes = git(repo, "diff", "--no-ext-diff", "--unified=3", parent, merged, "--", path)
        ranges = re.findall(rb"^@@ -(\d+)(?:,(\d+))? \+\d+(?:,\d+)? @@", changes, re.M)
        for raw_first, raw_count in ranges:
            first = int(raw_first)
            count = int(raw_count) if raw_count else 1
            if count == 0:
                continue
            start = first - 1
            text = b"".join(lines[start:start + count])
            spans.append(f"{header}, lines {first}–{first + count - 1}, SHA-256 {digest(text)}\n" +
                         text.decode("utf-8"))
    return "\n\n".join(spans)


def make_example(repo, record):
    family, merged, run, coverage, objective, paths = record
    parent = git(repo, "rev-parse", merged + "^1").decode("ascii").strip()
    if EXCLUDED.intersection(paths):
        raise ValueError("active_holdout_target_in_training_scope")
    codec = ("diff", "--no-ext-diff", "--no-renames", "--unified=3", parent, merged, "--", *paths)
    patch = git(repo, *codec)
    if not patch or len(patch) > 50000:
        raise ValueError(f"reviewed_patch_outside_curriculum_bound:{family}")
    evidence = []
    with TemporaryDirectory(prefix="asterion-repair-pair-") as temp:
        root = Path(temp)
        for name in paths:
            before, after = source(repo, parent, name), source(repo, merged, name)
            if before == after:
                raise ValueError(f"reviewed_file_unchanged:{name}")
            target = root / name
            if before is not None:
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(before)
            evidence.append((target, name, before, after))
        subprocess.run(["git", "apply", "--check", "-"], input=patch, cwd=root,
                       check=True, timeout=30, capture_output=True)
        subprocess.run(["git", "apply", "-"], input=patch, cwd=root,
                       check=True, timeout=30, capture_output=True)
        for target, name, _, after in evidence:
            actual = target.read_bytes() if target.is_file() else None
            if actual != after:
                raise ValueError(f"reviewed_patch_does_not_reconstruct_git_blob:{name}")
    references = [{"path": name, "before_sha256": None if before is None else digest(before),
                   "after_sha256": None if after is None else digest(after)}
                  for _, name, before, after in evidence]
    authored = objective + "\n\nReview these exact files from Git revision " + parent + ":\n"
    authored += "\n".join(f"- {p}" for p in paths)
    authored += "\n\n" + original_context(repo, parent, merged, evidence)
    authored += "\n\nReturn the patch for the reviewed scope."
    return {"workflow_family": family, "domain": "coding", "source": PROJECT + "/commit/" + merged,
            "rights_verified": True, "original_project": "Asterion Control owner-authorized public repository",
            "provenance": {"before": parent, "after": merged, "files": references,
                            "patch_sha256": digest(patch), "verified_run": PROJECT + "/actions/runs/" + str(run),
                            "verification_scope": coverage},
            "messages": [
                {"role": "system", "content": "Use approved original sources and preserve existing behavior. A passing build or test must have an actual receipt."},
                {"role": "user", "content": authored},
                {"role": "assistant", "content": patch.decode("utf-8")},
            ]}


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--repo", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    records = [make_example(args.repo, record) for record in REPAIRS]
    if len({record["provenance"]["patch_sha256"] for record in records}) != len(records):
        raise ValueError("duplicate_project_repair_patch")
    data = "".join(json.dumps(record, ensure_ascii=False, sort_keys=True) + "\n" for record in records).encode()
    with args.out.open("xb") as out:
        out.write(data)
    print(json.dumps({"records": len(records), "files": sum(len(r["provenance"]["files"]) for r in records),
                      "sha256": digest(data), "weights_updated": False}))
