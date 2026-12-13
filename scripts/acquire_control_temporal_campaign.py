#!/usr/bin/env python3
"""Deterministic clip-level English acquisition, separate 100 MiB campaign.

Requires a genuinely new evaluator-controlled exclusion seal. Reuses the
original lossless per-item adapter and its unchanged per-invocation cap.
No bulk archives, evaluation input, model training, account or license actions.
"""
from __future__ import annotations
import argparse
from pathlib import Path
import json
import re
import subprocess
import sys
import urllib.parse
from collections import Counter
import acquire_control_speech_evidence as acquisition
import control_acoustic_evidence as common
from control_temporal_evidence import exact_fresh_exclusions

MIB = 1024 * 1024
CAMPAIGN = 100 * MIB
DISCOVERY = 8 * MIB
SHARDS = 4
ROOT = common.ROOT
HISTORY = ROOT / "reports/control-native-completion/human-acoustic-pilot"
FIELDS = ("speakerId", "librivoxProjectId", "gutenbergBookId")


def ranked(seed, index):
    return int(common.sha(common.encoded(["asterion.control.temporal-campaign/1", seed, index])), 16)


def discover(a, fetcher, exclusions, work_map):
    previous = {field: set() for field in FIELDS}
    for path in (HISTORY / "fit-public-provenance.json", HISTORY / "development-public-provenance.json"):
        for row in common.parse_json(path.read_bytes())["cases"]:
            for field in FIELDS:
                previous[field].add(row[field])
    candidates = []
    # Spread discovery over the entire admitted training partition instead of
    # taking consecutive clips. Exact revision and row identity precede audio.
    total = 28539
    for bin_index in range(a.discovery_rows):
        low = bin_index * total // a.discovery_rows
        high = (bin_index + 1) * total // a.discovery_rows
        index = low + ranked(a.seed, bin_index) % (high - low)
        url = "https://datasets-server.huggingface.co/rows?" + urllib.parse.urlencode({
            "dataset": acquisition.DATASET, "config": "clean", "split": "train.100", "offset": index, "length": 1})
        response = common.parse_json(fetcher.get(url, 512 * 1024, acquisition.REVISION))
        if not isinstance(response.get("rows"), list) or len(response["rows"]) != 1 or response["rows"][0]["row_idx"] != index:
            common.fail("Publisher row identity changed")
        row = response["rows"][0]["row"]
        clip = row.get("id", "")
        if not re.fullmatch(r"[0-9]+-[0-9]+-[0-9]+", clip) or clip.split("-")[:2] != [str(row.get("speaker_id")), str(row.get("chapter_id"))]:
            common.fail("Publisher clip identity disagrees")
        work = work_map["mapping"].get(str(row["chapter_id"]))
        if not work or work.get("subset") != "train-clean-100" or work.get("speakerId") != str(row["speaker_id"]):
            common.fail("Unmapped official training chapter")
        if any(work[field] in previous[field] for field in FIELDS):
            continue
        try:
            acquisition.excluded(row, work, exclusions)
        except common.EvidenceError:
            continue
        acquisition.asset_url(row, index)
        literal = row.get("text")
        if not isinstance(literal, str) or not literal or len(literal) > 1024 or any(ord(c) < 32 or 0xd800 <= ord(c) <= 0xdfff for c in literal):
            continue
        candidates.append({"row": index, "clipId": clip, "chapterId": str(row["chapter_id"]),
                           **{field: work[field] for field in FIELDS}, "literal": literal})
    return candidates


def choose(candidates, seed):
    ranked_rows = sorted(candidates, key=lambda row: ranked(seed, row["row"]))
    occupied = {field: set() for field in FIELDS}
    dev = []
    # Reserve distinct development groups before inspecting fit text coverage.
    for row in ranked_rows:
        if any(row[field] in occupied[field] for field in FIELDS):
            continue
        dev.append(row)
        for field in FIELDS: occupied[field].add(row[field])
        if len(dev) == 4 * SHARDS: break
    fit = []
    covered = set()
    length_bins = Counter()
    while len(fit) < 24 * SHARDS:
        available = [row for row in ranked_rows if not any(row[field] in occupied[field] for field in FIELDS)]
        if not available:
            break
        def score(row):
            text = row["literal"]
            pairs = set(zip(text, text[1:]))
            length_bin = min(7, len(text) // 32)
            return (len(pairs - covered), -length_bins[length_bin], -ranked(seed, row["row"]))
        row = max(available, key=score)
        fit.append(row)
        covered.update(zip(row["literal"], row["literal"][1:]))
        length_bins[min(7, len(row["literal"]) // 32)] += 1
        for field in FIELDS: occupied[field].add(row[field])
    if len(dev) != 4 * SHARDS or len(fit) != 24 * SHARDS:
        common.fail("Discovery did not yield the planned independent speaker/work diversity; no audio acquisition performed")
    return fit, dev


def campaign(a):
    acquisition.ensure_outside_checkout(a.output_dir)
    exclusions = exact_fresh_exclusions(a.exclusions, a.exclusions_sha256)
    work_map = acquisition.pinned_json(a.work_map, a.work_map_sha256)
    if work_map.get("schema") != "asterion.control.librispeech-chapter-work-map/1" or work_map.get("license") != "CC BY4.0":
        common.fail("Exact official source-work mapping required")
    owner = subprocess.check_output(["git", "show", acquisition.AUTHORIZATION + ":AGENTS.md"], cwd=ROOT)
    if common.sha(owner) != acquisition.AUTHORIZATION_SHA:
        common.fail("Pinned corpus authority changed")
    common.integer(a.discovery_rows, "metadata discovery count", 112, 512)
    common.integer(a.seed, "deterministic seed", 1, 2**63 - 1)
    common.integer(a.already_received_or_reserved_bytes, "prior continuation ledger", 0, CAMPAIGN)
    common.integer(a.english_reservation_bytes, "English acquisition reservation", 1, CAMPAIGN)
    if a.already_received_or_reserved_bytes + a.english_reservation_bytes > CAMPAIGN:
        common.fail("Shared continuation retrieval budget exceeded; include evaluator, French and failed transfers")
    discovery_budget = min(DISCOVERY, a.english_reservation_bytes // 10)
    shard_budget = (a.english_reservation_bytes - discovery_budget) // SHARDS
    if not discovery_budget or not shard_budget or shard_budget > acquisition.MAX_RETRIEVAL:
        common.fail("Invalid shard/discovery reservation")
    allocation = discovery_budget + shard_budget * SHARDS
    a.output_dir.mkdir(parents=True, exist_ok=False)
    acquisition.write_json(a.output_dir / "budget-reservation.json", {
        "schema": "asterion.control.acquisition-campaign-reservation/1", "maximumReceivedBytes": allocation,
        "sharedContinuationMaximumBytes": CAMPAIGN,
        "priorContinuationReceivedOrReservedBytes": a.already_received_or_reserved_bytes,
        "englishReservationBytes": a.english_reservation_bytes,
        "discoveryReservedBytes": discovery_budget, "shardReservedBytes": [shard_budget] * SHARDS,
        "previousCampaignSeparate": True, "exclusionsSha256": a.exclusions_sha256,
        "workMapSha256": a.work_map_sha256, "seed": a.seed, "discoveryRows": a.discovery_rows,
        "interruptedReservationMustNotBeReset": True})
    fetcher = acquisition.Fetcher(discovery_budget)
    try:
        fit, dev = choose(discover(a, fetcher, exclusions, work_map), a.seed)
    finally:
        acquisition.write_json(a.output_dir / "discovery-receipt.json", {
            "receivedBytes": fetcher.received, "maximumReceivedBytes": discovery_budget, "requests": fetcher.requests,
            "noAudioAcquired": True, "noLiteralTextPublished": True})
    selection = []
    reports = []
    for shard in range(SHARDS):
        fitting = fit[24*shard:24*(shard+1)]
        development = dev[4*shard:4*(shard+1)]
        plan = {"schema": acquisition.PLAN_SCHEMA, "dataset": acquisition.DATASET,
                "datasetRevision": acquisition.REVISION, "config": "clean", "split": "train.100",
                "language": "en", "fitRows": [row["row"] for row in fitting],
                "developmentRows": [row["row"] for row in development], "authorizationCommit": acquisition.AUTHORIZATION}
        plan_path = a.output_dir / f"shard-{shard+1:02d}-plan.json"
        acquisition.write_json(plan_path, plan)
        for purpose, rows in (("fit", fitting), ("development", development)):
            for row in rows:
                selection.append({"partition": purpose, "shard": shard+1, **{k: v for k,v in row.items() if k != "literal"}})
    acquisition.write_json(a.output_dir / "selected-identities.json", selection)
    # Fetch each complete shard using the historical exact FLAC source/grant
    # adapter. A failure leaves its private receipt and stops the campaign.
    for shard in range(SHARDS):
        out = a.output_dir / f"shard-{shard+1:02d}"
        try:
            report = acquisition.acquire(argparse.Namespace(
                output_dir=out, plan=a.output_dir / f"shard-{shard+1:02d}-plan.json",
                work_map=a.work_map, work_map_sha256=a.work_map_sha256,
                exclusions=a.exclusions, exclusions_sha256=a.exclusions_sha256,
                max_download_bytes=shard_budget, ffmpeg=a.ffmpeg))
            reports.append({"shard": shard+1, "receivedBytes": report["receivedBytes"],
                            "manifestSha256": report["manifestSha256"], "permissionsSha256": report["permissionsSha256"]})
        except Exception:
            receipt = out / "acquisition-receipt.json"
            # Without a completed receipt, conservatively retain the entire
            # reservation; no retry or automatic budget reset.
            charged = common.parse_json(receipt.read_bytes())["receivedBytes"] if receipt.is_file() else shard_budget
            acquisition.write_json(a.output_dir / "campaign-receipt.json", {
                "status": "incomplete", "metadataReceivedBytes": fetcher.received,
                "completedShards": reports, "failedShard": shard+1, "failedShardChargedBytes": charged,
                "maximumReceivedBytes": allocation, "noAutomaticRetry": True})
            raise
    receipt = {"status": "acquired_unfitted_utterances", "metadataReceivedBytes": fetcher.received,
               "completedShards": reports, "receivedBytes": fetcher.received + sum(r["receivedBytes"] for r in reports),
               "maximumReceivedBytes": allocation, "fitSources": len(fit), "developmentSources": len(dev),
               "noModelFit": True, "recognitionAcquired": False}
    acquisition.write_json(a.output_dir / "campaign-receipt.json", receipt)
    return receipt


def main():
    p = argparse.ArgumentParser(description=__doc__)
    for name in ("work-map", "exclusions", "output-dir"):
        p.add_argument("--"+name, required=True, type=Path)
    p.add_argument("--work-map-sha256", required=True)
    p.add_argument("--exclusions-sha256", required=True)
    p.add_argument("--already-received-or-reserved-bytes", type=int, required=True)
    p.add_argument("--english-reservation-bytes", type=int, required=True)
    p.add_argument("--seed", type=int, default=20261213)
    p.add_argument("--discovery-rows", type=int, default=384)
    p.add_argument("--ffmpeg", default="ffmpeg")
    try:
        print(json.dumps(campaign(p.parse_args())))
    except (common.EvidenceError, OSError, TypeError, KeyError, subprocess.SubprocessError) as error:
        print(json.dumps({"error": str(error), "recognitionAcquired": False}), file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
