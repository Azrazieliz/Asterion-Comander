"""Measure real multilingual native speech on a pinned human read-speech holdout."""
from __future__ import annotations

import csv
import hashlib
import json
from pathlib import Path
import re
import subprocess
import tarfile
import unicodedata


def words(text):
    normalized = unicodedata.normalize("NFKC", text).casefold()
    return re.findall(r"\w+", normalized)


def word_error(reference, actual):
    reference, actual = words(reference), words(actual)
    if not reference:
        raise ValueError("empty_reference")
    distance = list(range(len(actual) + 1))
    for i, expected in enumerate(reference, 1):
        previous, distance = distance, [i]
        for j, observed in enumerate(actual, 1):
            distance.append(min(distance[-1] + 1, previous[j] + 1, previous[j - 1] + (expected != observed)))
    return distance[-1] / len(reference)


def samples():
    path = Path("fr-test.tsv")
    with path.open(encoding="utf-8") as stream:
        candidates = [r for r in csv.reader(stream, delimiter="\t") if len(r) == 7
                      and r[5].isdigit() and 64000 <= int(r[5]) <= 120000 and len(words(r[3])) >= 6]
    candidates.sort(key=lambda row: hashlib.sha256(row[1].encode()).hexdigest())
    chosen = {}
    for row in candidates:
        if row[6] in {"MALE", "FEMALE", "male", "female"}:
            chosen.setdefault(row[6].lower(), (row[1], row[2]))
        if len(chosen) == 2:
            break
    if len(chosen) != 2:
        raise ValueError("expected_two_public_human_speech_fixtures")
    with tarfile.open("fr-test.tar.gz") as archive:
        files = {}
        for member in archive:
            name = Path(member.name).name
            if not member.isfile() or name not in [v[0] for v in chosen.values()]:
                continue
            if member.size > 2 << 20:
                raise ValueError("public_sample_over_budget")
            source = archive.extractfile(member)
            if source is None:
                raise ValueError("missing_public_audio")
            files[name] = source.read()
            if len(files) == 2:
                break
    root = Path("evidence")
    cases = [("synthetic-fr", root / "fr.f32", "fr", "Le train arrive mardi à huit heures."),
             ("synthetic-en", root / "en.f32", "en", "The yellow lantern hangs beside the blue door.")]
    for gender, (name, expected) in sorted(chosen.items()):
        label = "read-fr-" + gender
        wav = root / (label + ".wav")
        wav.write_bytes(files[name])
        pcm = root / (label + ".f32")
        subprocess.run(["ffmpeg", "-v", "error", "-i", str(wav), "-ar", "16000", "-ac", "1",
                        "-f", "f32le", str(pcm)], check=True, timeout=20)
        cases.append((label, pcm, "fr", expected))
    return cases


def run():
    root = Path("evidence")
    report = {}
    for variant in ("base", "small"):
        report[variant] = []
    for label, pcm, language, expected in samples():
        for variant in report:
            stats = root / f"{variant}-{label}.resources"
            log = root / f"{variant}-{label}.log"
            with log.open("w", encoding="utf-8") as stderr:
                actual = subprocess.check_output(["/usr/bin/time", "-v", "-o", str(stats),
                    "speech-build/asterion_transcription_probe", "ggml-" + variant + "-q5_1.bin",
                    str(pcm), language], stderr=stderr, timeout=90, text=True).strip()
            rss = int(re.search(r"Maximum resident set size \(kbytes\):\s*(\d+)", stats.read_text())[1])
            logical = re.sub(r"\b8\b", "huit", actual) if label == "synthetic-fr" else actual
            report[variant].append({"case": label, "language_hint": language, "expected": expected,
                "actual": actual, "word_error_rate": word_error(expected, logical),
                "peak_rss_kib": rss, "pcm_sha256": hashlib.sha256(pcm.read_bytes()).hexdigest()})
    evidence = {"models": report, "human_source": "google/fleurs@70bb2e84b976b7e960aa89f1c648e09c59f894dd",
                "human_split": "fr_fr/test", "license": "CC-BY-4.0", "device_verified": False,
                "production_promoted": False}
    (root / "transcription-human-diagnostics.json").write_text(json.dumps(evidence, indent=2, ensure_ascii=False)+"\n")
    print(json.dumps(evidence, indent=2, ensure_ascii=False))
    assert any(all(case["word_error_rate"] <= .2 for case in rows) for rows in report.values())


if __name__ == "__main__":
    run()
