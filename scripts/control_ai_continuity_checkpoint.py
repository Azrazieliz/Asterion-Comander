"""Verify and restore the retained 124-update OLMo checkpoint without deserialization."""
from __future__ import annotations

import argparse
import json
from pathlib import Path
import shutil
import tempfile
from zipfile import ZipFile

from scripts.control_ai_adaptation import digest, file_hash, read_examples
from scripts.control_ai_applied_candidate import MANIFEST_SHA as PARENT_MANIFEST
from scripts.control_ai_native_adapter_export import canonical_paths, verified_file
from scripts.control_ai_retained_candidate import REVISION

ARTIFACT = 15310704918
ARCHIVE_SIZE = 110906498
ARCHIVE_SHA = "6a06f1292146526ac18f645b32a04a95f173f036b702f6ec136a1719b61a44f2"
ADAPTER_SHA = "dc9cbc7ca8fff17f773cdd3ab8241235291c5879bfa65037c866021ac910fe3b"
ORIGINAL_REVISION = "6e5971d9eba42665f5bd5a0fcf047f299ce1dccc"
STATE_FILES = {
    "adapter_config.json", "adapter_model.safetensors", "optimizer.pt",
    "rng_state.pth", "scheduler.pt", "trainer_state.json",
}


def copy_member(bundle, root, name, limit=64 << 20):
    member = bundle.getinfo(name)
    if member.file_size > limit or member.is_dir():
        raise ValueError("invalid_checkpoint_member_size")
    target = root / name
    target.parent.mkdir(parents=True, exist_ok=True)
    with bundle.open(member) as source, target.open("xb") as output:
        shutil.copyfileobj(source, output)
    return target


def read(path):
    return json.loads(path.read_text(encoding="utf-8"))


def restore(archive, output):
    archive, output = Path(archive), Path(output)
    if archive.stat().st_size != ARCHIVE_SIZE or file_hash(archive) != ARCHIVE_SHA:
        raise ValueError("continuity_archive_identity_mismatch")
    output.parent.mkdir(parents=True, exist_ok=True)
    if output.exists():
        raise FileExistsError(output)
    with tempfile.TemporaryDirectory(prefix=".olmo-checkpoint-", dir=output.parent) as temp:
        root = Path(temp) / "restored"
        with ZipFile(archive) as bundle:
            if len(set(bundle.namelist())) != len(bundle.namelist()):
                raise ValueError("duplicate_checkpoint_member")
            candidate = root / "next-candidate"
            manifest = read(copy_member(bundle, root, "next-candidate/candidate.json"))
            plan = read(copy_member(bundle, root, "next-candidate/training-plan.json"))
            parent = read(copy_member(bundle, root, "retained/retained-lineage.json"))
            plan_sha = digest(plan)
            if (manifest.get("training_plan_sha256") != plan_sha
                    or manifest["base_revision_declared"] != REVISION
                    or parent["original_base_revision"] != ORIGINAL_REVISION
                    or parent["training_record_sha256"] != PARENT_MANIFEST
                    or manifest["parent_adapter"]["parent_candidate_manifest_sha256"] != PARENT_MANIFEST
                    or manifest["training_metrics"]["supervised_updates"] != 48
                    or manifest["training_metrics"]["epoch"] != 1.0):
                raise ValueError("continuity_lineage_mismatch")
            for name, sha in canonical_paths(manifest["artifact_sha256"]).items():
                if not name.startswith("adapter/"):
                    raise ValueError("invalid_continuity_artifact_path")
                copy_member(bundle, root, "next-candidate/" + name)
                verified_file(candidate, name, sha)
            if file_hash(candidate / "adapter/adapter_model.safetensors") != ADAPTER_SHA:
                raise ValueError("continuity_merged_adapter_mismatch")
            checkpoints = {}
            for step in (40, 48):
                path = f"next-candidate/checkpoints/checkpoint-{step}"
                receipt = read(copy_member(bundle, root, path + "/checkpoint-receipt.json"))
                files = receipt["files"]
                if receipt["step"] != step or receipt["plan_sha256"] != plan_sha or set(files) != STATE_FILES:
                    raise ValueError("continuity_checkpoint_receipt_mismatch")
                for name, sha in files.items():
                    copy_member(bundle, root, f"{path}/{name}")
                    verified_file(root / path, name, sha)
                if read(root / path / "trainer_state.json")["global_step"] != step:
                    raise ValueError("continuity_trainer_step_mismatch")
                checkpoints[str(step)] = files
            if checkpoints["48"]["adapter_model.safetensors"] != ADAPTER_SHA:
                raise ValueError("final_checkpoint_adapter_mismatch")
            for name in ("train", "holdout"):
                rows = read_examples(copy_member(bundle, root, f"continuity/{name}.jsonl"))
                if digest([row for _, row in rows]) != manifest["training" if name == "train" else name]["sha256"]:
                    raise ValueError("continuity_corpus_identity_mismatch")
            copy_member(bundle, root, "continuity/manifest.json")
        evidence = {
            "archive_id": ARTIFACT, "archive_sha256": ARCHIVE_SHA,
            "base_revision": ORIGINAL_REVISION, "training_storage_revision": REVISION,
            "parent_manifest_sha256": PARENT_MANIFEST, "adapter_sha256": ADAPTER_SHA,
            "cumulative_supervised_updates": 124, "cumulative_preference_updates": 2,
            "checkpoint_hashes": checkpoints, "training_plan_sha256": plan_sha,
        }
        (root / "verified-checkpoint.json").write_text(json.dumps(evidence, indent=2) + "\n", encoding="utf-8")
        root.rename(output)
    return evidence


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("archive", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    print(json.dumps(restore(args.archive, args.output), indent=2))
