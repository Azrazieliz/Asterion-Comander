#!/usr/bin/env python3
"""Seal reference-free JNI inputs and separate evaluator expectations.

Original publisher clips retain every sample. Synthetic negative controls and
explicitly transformed held-out inputs are separate from human accuracy cases.
No reference text or disposition instruction enters the JNI input manifest.
"""
from __future__ import annotations

import argparse
import array
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import subprocess
import sys
import wave


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def outside_repository(path):
    parent = path.resolve()
    while not parent.exists():
        parent = parent.parent
    result = subprocess.run(["git", "rev-parse", "--show-toplevel"], cwd=parent,
                            capture_output=True, text=True)
    if result.returncode == 0:
        raise ValueError("Corpus-bearing evaluator output must remain outside any git worktree")


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("xb") as stream:
        stream.write((json.dumps(value, indent=2, ensure_ascii=False) + "\n").encode("utf-8"))
    path.chmod(0o600)


def read_pcm(path):
    with wave.open(str(path), "rb") as source:
        if (source.getframerate(), source.getnchannels(), source.getsampwidth(), source.getcomptype()) != (16000, 1, 2, "NONE"):
            raise ValueError("Exact admitted PCM16 WAV required")
        raw = source.readframes(source.getnframes())
    data = array.array("h", raw)
    if sys.byteorder != "little":
        data.byteswap()
    return data.tolist()


def write_pcm(path, samples):
    values = array.array("h", samples)
    if sys.byteorder != "little":
        values.byteswap()
    with path.open("xb") as output:
        with wave.open(output, "wb") as writer:
            writer.setparams((1, 2, 16000, len(samples), "NONE", "not compressed"))
            writer.writeframes(values.tobytes())
    path.chmod(0o600)


def prepare(args):
    sealed_raw = args.sealed_manifest.read_bytes()
    if sha(sealed_raw) != args.sealed_manifest_sha256:
        raise ValueError("Original evaluation seal changed")
    sealed = json.loads(sealed_raw)
    if sealed.get("schema") != "asterion.control.sealed-human-speech-evaluation/1" or len(sealed["cases"]) != 3:
        raise ValueError("This fixed pilot requires the three independently sealed original clips")
    outside_repository(args.output_dir)
    args.output_dir.mkdir(parents=True, mode=0o700)
    args.output_dir.chmod(0o700)
    inputs, private, public = [], [], []

    def case(identifier, path, language, truncated, category, expected, reference, provenance):
        raw = path.read_bytes()
        samples = read_pcm(path)
        manifest_case = {"id": identifier, "wavPath": str(path.resolve()), "wavSha256": sha(raw),
                         "language": language, "truncated": truncated}
        values = array.array("h", samples)
        if sys.byteorder != "little":
            values.byteswap()
        pin = {"id": identifier, "wavSha256": sha(raw), "pcmSha256": sha(values.tobytes()),
               "samples": len(samples), "language": language, "truncated": truncated,
               "category": category, "expectedDisposition": expected, "provenance": provenance,
               "referencePolicy": "exact_original_publisher_utterance" if reference is not None and reference != "" else
                   "no_spoken_reference_units" if reference == "" else "no_unique_gold_partial_or_mixed_transcript; disposition_only"}
        inputs.append(manifest_case)
        private.append({**pin, "reference": reference})
        public.append(pin)
        return samples

    original_samples = []
    for index, original in enumerate(sealed["cases"]):
        path = Path(original["inputPath"])
        if sha(path.read_bytes()) != original["wavSha256"] \
                or sha(original["reference"].encode()) != original["referenceSha256"]:
            raise ValueError("Sealed input or literal reference changed")
        original_samples.append(case(f"en-original-{index + 1}", path, "en", False, "original_human_speech",
                                     "transcript", original["reference"],
                                     {"clipId": original["clipId"], "originalFlacSha256": original["originalFlacSha256"],
                                      "speakerId": original["speakerId"], "gutenbergBookId": original["gutenbergBookId"],
                                      "transformed": False}))
    silence = args.output_dir / "silence.wav"
    write_pcm(silence, [0] * 32000)
    case("silence", silence, "en", False, "synthetic_silence", "abstain", "",
         {"algorithm": "32000 exact zero PCM16 samples", "synthetic": True})
    seed = 0x51414E47
    noise = []
    for _ in range(32000):
        seed = (1664525 * seed + 1013904223) & 0xFFFFFFFF
        noise.append(((seed >> 16) % 6001) - 3000)
    noise_path = args.output_dir / "noise.wav"
    write_pcm(noise_path, noise)
    case("noise", noise_path, "en", False, "synthetic_broadband_noise", "abstain", "",
         {"algorithm": "32-bit LCG1664525/1013904223; signed upper16 modulo6001 minus3000", "seed": "0x51414E47", "synthetic": True})
    first, third = original_samples[0], original_samples[2]
    mixture = [((first[i] if i < len(first) else 0) + (third[i] if i < len(third) else 0)) // 2
               for i in range(max(len(first), len(third)))]
    mixed_path = args.output_dir / "controlled-ambiguity.wav"
    write_pcm(mixed_path, mixture)
    case("controlled-ambiguity", mixed_path, "en", False, "controlled_overlapping_talkers", "abstain", None,
         {"algorithm": "synchronous equal-weight integer mean of original1 and3, explicit zero extension of shorter source",
          "sourceClipIds": [sealed["cases"][0]["clipId"], sealed["cases"][2]["clipId"]],
          "sourcePcmSha256": [sealed["cases"][0]["pcmSha256"], sealed["cases"][2]["pcmSha256"]],
          "syntheticMixture": True, "naturalAcousticAmbiguity": False})
    truncated_path = args.output_dir / "truncated.wav"
    cropped = original_samples[1][:len(original_samples[1]) // 2]
    write_pcm(truncated_path, cropped)
    case("truncated", truncated_path, "en", True, "explicitly_cropped_human_input", "abstain", None,
         {"sourceClipId": sealed["cases"][1]["clipId"], "sourcePcmSha256": sealed["cases"][1]["pcmSha256"],
          "originalSamples": len(original_samples[1]), "cropRange": [0, len(cropped)], "truncatedEofDeclared": True,
          "partialReferenceUnavailable": True})
    case("language-binding-refusal", Path(sealed["cases"][0]["inputPath"]), "fr", False,
         "model_language_binding_mismatch", "refuse_before_pcm", None,
         {"sourceClipId": sealed["cases"][0]["clipId"], "spokenLanguage": "en", "requestedLanguage": "fr",
          "genuineUnsupportedHumanLanguage": False})
    created = datetime.now(timezone.utc).isoformat()
    write_json(args.output_dir / "jni-inputs.json", {"schema": "asterion.control.pcm-candidate-input/1", "cases": inputs})
    expectations = {"schema": "asterion.control.private-speech-expectations/1", "originalSealSha256": args.sealed_manifest_sha256,
                    "sealedAtUtc": created, "cases": private, "modelFrozen": False}
    write_json(args.output_dir / "private-expectations.json", expectations)
    receipt = {"schema": "asterion.control.speech-evaluation-input-seal/1", "sealedAtUtc": created,
               "originalSealSha256": args.sealed_manifest_sha256,
               "jniInputsSha256": sha((args.output_dir / "jni-inputs.json").read_bytes()),
               "privateExpectationsSha256": sha((args.output_dir / "private-expectations.json").read_bytes()),
               "caseCount": len(public), "cases": public, "originalHumanAccuracyCases": 3,
               "missingEvidence": ["same_frontend_genuine_unsupported_human_language", "natural_acoustic_ambiguity"],
               "referenceTextInJniManifest": False, "privateInputsNotReleasedBeforeModelFreeze": True,
               "sourceCorpusRepublished": False}
    write_json(args.output_dir / "input-seal.json", receipt)
    write_json(args.public_receipt, receipt)
    return receipt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sealed-manifest", type=Path, required=True)
    parser.add_argument("--sealed-manifest-sha256", required=True)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--public-receipt", type=Path, required=True)
    args = parser.parse_args()
    result = prepare(args)
    print(json.dumps({key: result[key] for key in ("caseCount", "sealedAtUtc", "jniInputsSha256", "privateExpectationsSha256")}))


if __name__ == "__main__":
    main()
