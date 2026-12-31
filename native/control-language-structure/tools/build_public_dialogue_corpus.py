#!/usr/bin/env python3
"""Bind a human-authored, publicly licensed dialogue corpus to native Example rows.

The official validation file is deliberately not opened. A deterministic
whole-tree development split is frozen before row emission. Public human
quality receipts are *not* this Control owner's approval or world evidence.
No external model, generated answer, user identity or held answer enters fit.
"""
import argparse
import collections
import hashlib
import json
import struct
from pathlib import Path
import pyarrow.parquet as pq

REVISION = "56e16363c12104182b8ad8173591b4d1e31c1faa"
TRAIN_PIN = "bbfadf5ed1278ba2208c837fdcad865adf65f5df55d80abadab2745db13fcb5e"
SOURCE = f"https://huggingface.co/datasets/OpenAssistant/oasst1/tree/{REVISION}"
LANGUAGES = ("en", "fr", "de", "ja")
COLUMNS = ["message_id", "parent_id", "message_tree_id", "text", "role",
           "lang", "synthetic", "deleted", "review_result", "tree_state"]

def sha_bytes(data):
    return hashlib.sha256(data).hexdigest()

def sha_text(text):
    return sha_bytes(text.encode("utf-8"))

def write_json(path, data):
    raw = json.dumps(data, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    path.write_bytes(raw)
    return sha_bytes(raw)

def eligible(row):
    return (row["synthetic"] is False and row["deleted"] is False
            and row["review_result"] is True and row["tree_state"] == "ready_for_export"
            and row["role"] in ("prompter", "assistant")
            and isinstance(row["text"], str) and bool(row["text"].strip()))

def parent_chain(row, messages):
    tree = row["message_tree_id"]
    result, seen = [], {row["message_id"]}
    parent = row["parent_id"]
    while parent is not None:
        if parent in seen:
            return None
        seen.add(parent)
        ancestor = messages.get(parent)
        if ancestor is None or ancestor["message_tree_id"] != tree or not eligible(ancestor):
            return None
        result.append(ancestor)
        parent = ancestor["parent_id"]
    result.reverse()
    if any(a["role"] == b["role"] for a, b in zip(result, result[1:] + [row])):
        return None
    if row["role"] == "assistant" and not result:
        return None
    return result

def section(row):
    role = "user" if row["role"] == "prompter" else "assistant"
    return f"\n[{role}]\n{row['text']}\n"

def exact_prefix(chain, byte_budget):
    # Retain most recent complete observed turns, then an exact UTF-8 suffix
    # of the preceding turn if useful. No invented dialogue or summary.
    result = ""
    for msg in reversed(chain):
        candidate = section(msg)
        extent = len((candidate + result).encode("utf-8"))
        if extent <= byte_budget:
            result = candidate + result
            continue
        remaining = byte_budget - len(result.encode("utf-8"))
        if remaining > 0:
            raw = candidate.encode("utf-8")[-remaining:]
            # Keep role attribution when only a suffix is retained.
            role = "[user]" if msg["role"] == "prompter" else "[assistant]"
            head = f"\n{role}\n"
            suffix = raw.decode("utf-8", errors="ignore")
            while len((head + suffix + result).encode("utf-8")) > byte_budget and suffix:
                suffix = suffix[1:]
            if suffix:
                result = head + suffix + result
        break
    return result

def original_inventory(row):
    prefix, target = row["prefix"].encode("utf-8"), row["text"].encode("utf-8")
    keys = {sha_bytes(target), sha_bytes(struct.pack("<Q", len(prefix)) + prefix + struct.pack("<Q", len(target)) + target)}
    # The role delimiter alone is not preceding contextual evidence. Keep
    # the exact native Example::has_original_context semantics for this cohort.
    raw = row["prefix"]
    for marker in ("\n[assistant]\n", "\n[owner-language]\n"):
        if raw.endswith(marker):
            if raw[:-len(marker)].strip(): keys.add(sha_bytes(prefix))
            break
    return keys


def reopen_prior_studies(locations):
    if not locations:
        return None
    manifests, admitted_groups, inventories = [], set(), set()
    deferred = None
    for folder in locations:
        raw = (folder / "manifest.json").read_bytes(); manifest = json.loads(raw)
        if manifest["sourceSha256"] != TRAIN_PIN or manifest["source"] != SOURCE:
            raise ValueError("different original public dialogue source in retained ledger")
        if manifest.get("priorStudyManifestSha256", []) != manifests:
            raise ValueError("original ordered prior study ledger is incomplete or changed")
        manifests.append(sha_bytes(raw)); deferred = {}
        for partition in ("fit", "selection"):
            metadata = manifest["partitions"][partition]
            rows_raw = (folder / (partition + ".json")).read_bytes()
            deferred_raw = (folder / (partition + "-deferred-tree-identities.json")).read_bytes()
            if sha_bytes(rows_raw) != metadata["sha256"] or sha_bytes(deferred_raw) != metadata["deferredIdentitiesSha256"]:
                raise ValueError("retained immutable original study rows or deferred identities changed")
            rows = json.loads(rows_raw); groups = {r["source"] for r in rows}
            if admitted_groups.intersection(groups): raise ValueError("repeated original source component across acquired or selected cohorts")
            admitted_groups.update(groups)
            for row in rows: inventories.update(original_inventory(row))
            deferred[partition] = set(json.loads(deferred_raw))
    return manifests, admitted_groups, inventories, deferred


def build(source, output, target_budget, prefix_budget, langs, prior_studies=None):
    with source.open("rb") as f:
        pin = hashlib.file_digest(f, "sha256").hexdigest()
    if pin != TRAIN_PIN:
        raise ValueError("the exact official OASST1 training revision is required")
    values = pq.read_table(source, columns=COLUMNS).to_pylist()
    messages = {}
    for row in values:
        key = row["message_id"]
        if key in messages:
            raise ValueError("duplicate original public message identity")
        messages[key] = row
    partitions = {"fit": {}, "selection": {}}
    excluded = collections.Counter()
    for row in values:
        if not eligible(row):
            excluded["unreviewed-deleted-or-synthetic"] += 1
            continue
        if row["lang"] not in langs:
            excluded["outside-current-language-curriculum"] += 1
            continue
        if row["message_tree_id"] is None:
            excluded["missing-source-tree"] += 1
            continue
        chain = parent_chain(row, messages)
        if chain is None:
            excluded["unavailable-original-parent-chain"] += 1
            continue
        group = row["message_tree_id"]
        group_pin = sha_text(group)
        partition = "selection" if int(group_pin[:8], 16) % 17 == 0 else "fit"
        marker = "\n[assistant]\n" if row["role"] == "assistant" else "\n[owner-language]\n"
        prefix = exact_prefix(chain, prefix_budget) + marker
        record = {"source": f"oasst1:{REVISION}:{group}", "record": row["message_id"],
                  "text": row["text"], "prefix": prefix, "language": row["lang"],
                  "context_kind": "public-human-reviewed-dialogue|matched-current-role-baseline/1"}
        # The group's original whole tree remains indivisible across partitions.
        partitions[partition].setdefault(group, []).append(record)

    lineage = reopen_prior_studies(prior_studies)
    if lineage is not None:
        prior_manifests, admitted_groups, admitted_inventory, deferred = lineage
        for partition in ("fit", "selection"):
            for group in list(partitions[partition]):
                rows = partitions[partition][group]
                if group not in deferred[partition] or rows[0]["source"] in admitted_groups:
                    excluded["outside_exact_deferred_tree_inventory"] += len(rows); del partitions[partition][group]; continue
                if any(original_inventory(row) & admitted_inventory for row in rows):
                    # Reject any copied target, complete row or contextual
                    # prefix from earlier fit or protected selection groups.
                    # No previous assessment outcome is opened or consulted.
                    excluded["exact_prior_study_original_source_collision"] += len(rows); del partitions[partition][group]
    fit_text_pins = {sha_text(row["text"]) for rows in partitions["fit"].values() for row in rows}
    for group in list(partitions["selection"]):
        before = partitions["selection"][group]
        after = [r for r in before if sha_text(r["text"]) not in fit_text_pins]
        excluded["identical-target-in-fit-selection"] += len(before) - len(after)
        if after:
            partitions["selection"][group] = after
        else:
            del partitions["selection"][group]

    if lineage is not None:
        fit_inventory = set()
        for rows in partitions["fit"].values():
            for row in rows: fit_inventory.update(original_inventory(row))
        for group in list(partitions["selection"]):
            rows = partitions["selection"][group]
            if any(original_inventory(row) & fit_inventory for row in rows):
                excluded["exact_fitting_context_cross_partition_collision"] += len(rows); del partitions["selection"][group]

    def ordered_groups(groups):
        # Anchor tree order before training; distribute language and dialogue
        # depth while retaining entire groups. No target-dependent selection.
        by_lang = collections.defaultdict(collections.deque)
        for group, rows in sorted(groups.items(), key=lambda x: sha_text(x[0])):
            lang = collections.Counter(r["language"] for r in rows).most_common(1)[0][0]
            by_lang[lang].append((group, rows))
        order = collections.deque(sorted(by_lang))
        while order:
            lang = order.popleft()
            yield by_lang[lang].popleft()
            if by_lang[lang]:
                order.append(lang)

    output.mkdir(parents=True, exist_ok=True)
    metadata = {}
    for partition, groups in partitions.items():
        # This is an explicit renewable study budget, not the model's limit.
        # All omitted groups retain their exact identity for future acquisition.
        budget = target_budget if partition == "fit" else max(target_budget // 10, 65536)
        selected, deferred = [], []
        size = 0
        for group, rows in ordered_groups(groups):
            group_size = sum(len(r["text"].encode("utf-8")) for r in rows)
            if size > 0 and size + group_size > budget:
                deferred.append(group)
                continue
            selected.extend(rows)
            size += group_size
        # Reinterleave source language and tree without changing observations.
        queues = collections.defaultdict(collections.deque)
        for row in selected:
            queues[(row["language"], row["source"])].append(row)
        keys = collections.deque(sorted(queues, key=lambda x: sha_text("|".join(x))))
        ordered = []
        while keys:
            k = keys.popleft()
            ordered.append(queues[k].popleft())
            if queues[k]:
                keys.append(k)
        path = output / (partition + ".json")
        pin = write_json(path, ordered)
        deferred_pin = write_json(output / (partition + "-deferred-tree-identities.json"), deferred)
        metadata[partition] = {"sha256": pin, "rows": len(ordered), "targetBytes": size,
                               "contextRows": sum(bool(r["prefix"].strip().removesuffix("[assistant]").removesuffix("[owner-language]").strip()) for r in ordered),
                               "languages": dict(collections.Counter(r["language"] for r in ordered)),
                               "sourceTrees": len({r["source"] for r in ordered}),
                               "deferredTrees": len(deferred), "deferredIdentitiesSha256": deferred_pin}
    manifest = {"schema": "asterion.control.public-human-original-dialogue-study/1", "source": SOURCE,
                "sourceSha256": TRAIN_PIN, "license": "Apache-2.0", "originalRows": len(values),
                "sourceAuthority": "public human-authored and accepted demonstration, not owner approval or world truth",
                "syntheticExamplesAdmitted": False, "officialValidationOpened": False,
                "identicalTargetCrossPartitionExclusions": excluded["identical-target-in-fit-selection"],
                "excluded": dict(excluded), "partitions": metadata, "targetByteStudyBudget": target_budget,
                "prefixByteStudyBudget": prefix_budget}
    if lineage is not None:
        manifest["priorStudyManifestSha256"] = prior_manifests
        manifest["actualOnlyPreviouslyDeferredOriginalGroupsAcquired"] = True
        manifest["actualPriorFittingAndSelectionIdentitiesExcluded"] = True
        manifest["actualPriorEvaluationOutcomesOpened"] = False
    write_json(output / "manifest.json", manifest)
    print(json.dumps(manifest, indent=2))

if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("source", type=Path)
    p.add_argument("output", type=Path)
    p.add_argument("--target-bytes", type=int, required=True)
    p.add_argument("--prefix-bytes", type=int, default=2048)
    p.add_argument("--languages", nargs="+", default=LANGUAGES)
    p.add_argument("--prior-study", type=Path, action="append", default=[])
    args = p.parse_args()
    if args.target_bytes <= 0 or args.prefix_bytes <= 0:
        p.error("positive physical study budget required")
    build(args.source, args.output, args.target_bytes, args.prefix_bytes, args.languages, args.prior_study)
