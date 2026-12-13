# Frozen human speech pilot: actual Java/JNI result

## Decision

The human transcription hard gate **failed**. The first native utterance-fitted
English acoustic candidate reached actual Java/JNI PCM acquisition and the native
front end/scorer/CTC decoder, but did not transcribe any of the three independently
held-out originals exactly. It abstained on two and emitted one incorrect final
candidate. Product `Recognition` remained unavailable for every case: no acquired
transcript, no final recognition segment, and no response/synthesis activation.

This is a failed, reproducible development qualification result. It does not
qualify human recognition, a conversational voice loop, French speech, Android
startup, microphone acquisition, physical echo, barge-in, or synthesis quality.

## Frozen execution identity

| Item | Exact identity |
| --- | --- |
| Inference native source | `f1a0b0aaa981e2d45186da936944422686533f7b` |
| Inference source tree | `9ea09b1d4c5fcedb513535f698a34ef377c2bc9c` |
| Native library SHA-256 | `2fb704fdbaec59bb0a6187b02d371dfe2aa09c46155be1041ca027e19d827f18` |
| Native input digest, 103 files | `8cd23bb60593ad2af8d36a94df3a3033570185c51d151f9b13d90b9949c398f3` |
| Java/harness source | `bb014d1787b0a6ddbaeca2794304c74605bedb72` |
| Frozen candidate SHA-256 | `81fb725539093908663c79fc5d3298e340914944c439f840b89b1c86f8b0a735` |
| Fitting/front-end/decoding contract SHA-256 | `4bd8a9a93acc52ea5151d899eca99e5e3ca54d11e83bf2d0160c15c968bcefa8` |
| Corrective freeze SHA-256 | `f29d1c75fff56e87e61073d84957f636e981d3aef237864583e2a083d616d806` |
| Input-only manifest SHA-256 | `4a9baafc39c0310a013ad6630eec4c84672190b2c1d5aeac75c79d2ffa96d6b2` |

The candidate remains `fitted_unaccepted` and is bound for
`development_evaluation`. The model, front end, vocabulary, original human
evidence, source clocks, and uncalibrated engineering decoder thresholds were
frozen before held-out inference. No held-out reference text was supplied to the
JVM or native library. No model fitting, threshold change, or decoder change
followed held-out exposure.

An initial run on library `a72436a690f87f28f0d6efc1b9c8c5d91ca8d5011955ec90005db1f8189b10d3`
was rejected **before reference comparison** because its JNI metadata reported
stale revision `d1ce6d445ae9d438b69004500dbebe8e8e12ed9f`, inconsistent with the
declared compiled source. Independent tiny-worktree reproduction identified
shared Cargo cache reuse of build-script provenance. The original freeze,
library, run, and red receipt remain unchanged and unscored.

The correction changed build inputs and `foundation.inspect` provenance only.
The entire `src/voice` tree and frozen Java/harness file hashes remained equal.
The corrected CLI and actual JNI library independently passed a no-audio identity
probe for clean revision, tree, native input digest, and explicit source pins.
An additive freeze was committed before the necessary corrective replay. The
replay added **zero independent evaluation samples**; the human denominator is
three, not six. Input file caches were not reset.

## Exact English errors

The evaluation used original lossless FLAC audio decoded to byte-verified
16 kHz, mono, signed PCM16 WAV. Actual Java decoded the WAV to `short[]`, then
passed only PCM and the declared language through JNI. All native input chunk
clocks were contiguous and matched the original sample extent.

References were scored literally: no case folding, punctuation removal, or
Unicode normalization. Words use Unicode whitespace splitting; characters are
Unicode scalar values including whitespace and punctuation. Abstention means an
empty hypothesis, so every nonempty reference unit is a deletion.

| Sealed case | Duration | Final result | Word S / D / I | WER | Character S / D / I | CER |
| --- | ---: | --- | ---: | ---: | ---: | ---: |
| `en-original-1` | 3.505 s | Abstained: `unsupported_unscored_tail` | 0 / 8 / 0 | 8/8 = 100% | 0 / 46 / 0 | 46/46 = 100% |
| `en-original-2` | 7.735 s | Incorrect nonempty candidate | 1 / 16 / 0 | 17/17 = 100% | 0 / 92 / 0 | 92/99 = 92.929293% |
| `en-original-3` | 1.980 s | Abstained: `ambiguous_acoustics` | 0 / 6 / 0 | 6/6 = 100% | 0 / 23 / 0 | 23/23 = 100% |
| **Combined English originals** | **13.220 s** | **2 abstentions; 0 exact matches / 3** | **1 / 30 / 0** | **31/31 = 100%** | **0 / 161 / 0** | **161/168 = 95.833333%** |

The first original contains a non-silent incomplete final analysis frame, which
the frozen no-padding policy refuses. That is retained as a failed original
speech trial; the source was not trimmed, padded, relabeled, or dropped from the
denominator. A CTC lattice proof is an algorithmic proof, not an independently
annotated human phonetic alignment or a speech-quality pass.

## Prespecified negative controls

| Case | Evidence type | Final observed disposition | Interpretation |
| --- | --- | --- | --- |
| Silence | Synthetic zero PCM | `no_acoustic_activity` abstention | Expected final abstention |
| Noise | Synthetic deterministic broadband PCM | `low_acoustic_support` abstention | Expected final abstention; not a natural noisy-room recording |
| Ambiguity | Controlled mixture of two sealed human clips | `low_acoustic_support` abstention | No unique reference was invented; disposition only |
| Truncation | Explicitly cropped original human clip, declared EOF truncation | `unsupported_unscored_tail` abstention | No gold partial transcript available; disposition only |
| Language binding | Original English PCM declared French against English artifact | `E_CTC_PROFILE` refusal before PCM input | Profile admission test; not genuine unsupported-language speech |

Five of five final dispositions matched their prespecified expectation.
Silence and several other abstaining inputs produced unqualified partial
candidates before final abstention. This is **not** evidence of zero false partial
output. All such candidates stayed outside product `Recognition`.

Silence and noise have zero reference units, so WER/CER rates are `null`, not
zero-error percentages. The mixture, truncation, and profile-refusal cases have
no valid unique reference and are scored only for disposition. They are never
added to the original-human WER/CER denominator.

## Measured host performance and its boundary

Environment: Linux x86-64, existing OpenJDK 21, Rust debug native library. PCM was
read from files and submitted in 640-sample chunks as quickly as the offline host
could process them. A fresh JVM loaded the pinned library; file caches were not
reset. These are measured host processing times, not acoustic or end-to-end voice
latencies, and the reported partials are unqualified candidates.

| Original | JVM session class | Engine session | Processing real-time factor | First candidate observed | Input through first candidate |
| --- | --- | ---: | ---: | ---: | ---: |
| 1 | First voice session after library inspection | 261.567 ms | 0.074627 | 81.229 ms | 640 samples / 40 ms |
| 2 | Subsequent voice session | 366.016 ms | 0.047319 | 52.461 ms | 640 samples / 40 ms |
| 3 | Subsequent voice session | 116.028 ms | 0.058600 | 49.601 ms | 640 samples / 40 ms |

Library load was 9.706 ms. The eight-case JVM process took 2.080 s. The measured
peak RSS of compiler/JVM children was 210,560 KiB; it is not isolated native
memory, retained app memory, or device memory. No first synthesized audio,
physical cancellation latency, physical echo, or barge-in timing was exercised.
Do not treat the profile-refusal row's raw duration ratio as speech-processing
throughput: zero PCM chunks were admitted in that case.

## Evidence authority and remaining blockers

The owner addendum at `002701ec12f24a37ae6bcbccf5bfd87094381eb6` authorized the
bounded public CC BY 4.0 LibriSpeech pilot. The dataset revision was
`71cacbfb7e2354c4226d01e70d77d5fca3d04ba1`. The evaluator sealed three test clips
from three speakers and three source works before fitting. Speaker, Gutenberg
work, original source, decoded PCM, and source-root exclusions were checked
against all 23 actual fitted sources. The public receipts contain provenance,
hashes, counts, and metrics; no corpus audio, reference text, or hypotheses were
committed. The original protected 12 and earlier sealed listening fixtures were
not used for fitting or inspected in this lane.

No French model or compatible original French lossless PCM was admitted. The
observed publisher French item at revision
`2e83e61823b4c47dcbcb1980bb88601274127609` offered Ogg/Opus rather than an established
original 16 kHz PCM16 lossless source. Its audio was not downloaded or silently
converted into the English artifact contract. French metrics remain unavailable
and separate. Genuine same-front-end unsupported-language speech and natural
acoustic ambiguity are still missing evidence.

The remaining English blocker is native acoustic accuracy and coverage, not an
absent producer implementation or permission to fit the admitted pilot. This
frozen failed candidate must stay unavailable to ordinary recognition. A later
candidate requires a separately justified fit/development campaign and a newly
sealed independent evaluation; these three tested originals cannot become its
training or tuning data. The full human transcript-to-grounded-response-to-native
speech loop, intelligibility from audio alone, Character Voice Knowledge, Android
packaging/startup, and physical-device acceptance remain unqualified.

## Executed commands and replay requirements

The runner and scorer refuse to overwrite prior evidence. The following are the
exact executed commands; any deliberate reproducibility replay must use new
output paths and remains a replay of these same three samples. Corpus audio,
literal references and hypotheses remain outside Git. Their exact paths and
hashes are retained in the private evaluator workspace; a source-only checkout
does not contain or imply permission to republish that corpus. The frozen
learned-parameter candidate is intentionally public at
`reports/control-native-completion/human-acoustic-pilot/english-sequence-candidate.json`
with SHA-256 `81fb725539093908663c79fc5d3298e340914944c439f840b89b1c86f8b0a735`.
The private evaluator also retained an identical read-only copy of that model.

```bash
cd /workspace/scratch/2fdc4248e1d5/control-voice-eval
python -B scripts/run_control_pcm_candidate_jni.py \
  --library /workspace/scratch/2fdc4248e1d5/frozen-human-evaluation/source-verified-replay/libcontrol_intelligence.so \
  --library-sha256 2fb704fdbaec59bb0a6187b02d371dfe2aa09c46155be1041ca027e19d827f18 \
  --json-jar /workspace/scratch/41b2714024a1/host-deps/json-20240303.jar \
  --manifest /workspace/scratch/2fdc4248e1d5/sealed-speech-jni-inputs/jni-inputs.json \
  --artifact /workspace/scratch/2fdc4248e1d5/frozen-human-evaluation/candidate.json \
  --artifact-sha256 81fb725539093908663c79fc5d3298e340914944c439f840b89b1c86f8b0a735 \
  --report /workspace/scratch/2fdc4248e1d5/frozen-human-evaluation/source-verified-replay/heldout-jni-observations.json \
  --receipt /workspace/scratch/2fdc4248e1d5/control-qualification/reports/control-completion/qualification/human-speech-jni-corrective-execution.json

cd /workspace/scratch/2fdc4248e1d5/control-qualification
python -B scripts/score_control_speech_jni.py \
  --expectations /workspace/scratch/2fdc4248e1d5/sealed-speech-jni-inputs/private-expectations.json \
  --input-seal reports/control-completion/qualification/human-speech-jni-input-seal.json \
  --observations /workspace/scratch/2fdc4248e1d5/frozen-human-evaluation/source-verified-replay/heldout-jni-observations.json \
  --freeze /workspace/scratch/2fdc4248e1d5/frozen-human-evaluation/source-verified-replay/freeze.json \
  --artifact /workspace/scratch/2fdc4248e1d5/frozen-human-evaluation/candidate.json \
  --library /workspace/scratch/2fdc4248e1d5/frozen-human-evaluation/source-verified-replay/libcontrol_intelligence.so \
  --metric-tool /workspace/scratch/2fdc4248e1d5/control-acoustic-tools/scripts/control_acoustic_evidence.py \
  --private-report /workspace/scratch/2fdc4248e1d5/frozen-human-evaluation/source-verified-replay/heldout-private-score.json \
  --public-report reports/control-completion/qualification/human-speech-jni-score.json
```

The six metadata-only regression tests are independently rerunnable with
`python -B tests/native_control/test_control_speech_score_identity.py -v` and need
no speech corpus. The earlier red build receipt, original freeze, additive
freeze, actual corrective execution, and redacted score JSON are adjacent to
this document. The no-audio CLI/JNI identity probe and explicit-build wrapper are
part of the combined source checkpoint and must precede any newly compiled
library's qualification.
