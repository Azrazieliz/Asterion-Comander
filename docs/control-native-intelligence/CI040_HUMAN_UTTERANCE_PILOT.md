# CI-040: bounded human utterance acquisition and native CTC pilot

## Scope and authority

This adds a runnable acquisition and fitting path for **whole human utterances** under the owner's `AGENTS.md` addendum at `002701ec12f24a37ae6bcbccf5bfd87094381eb6`. The exact authorization document SHA-256 is `69d9aad766f781d37bc1b7bbbfa4ee0ae3c5723b84f6d88ac0dd6dcb0a1b8320`. It does not activate recognition or qualify the app. A successful fit creates only a `fitted_unaccepted` candidate for `development_evaluation`.

The paired labels are publisher utterance transcripts. They are never represented as gold frame labels, distributed evenly across the audio, or supplied alongside inference PCM. Native `voice.sequence.fit` computes the CTC forward/backward objective over legal monotonic paths. Its posterior normalization and gradient checks are mathematical evidence; they do not supply independent gold human phonetic timing.

Sources and attribution:

- [OpenSLR SLR12 LibriSpeech](https://www.openslr.org/12/), prepared by Vassil Panayotov, Daniel Povey, Guoguo Chen and Sanjeev Khudanpur from LibriVox recordings; [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
- [Publisher per-item distribution](https://huggingface.co/datasets/openslr/librispeech_asr), dataset revision `71cacbfb7e2354c4226d01e70d77d5fca3d04ba1`, configuration `clean`, partition `train.100` (publisher `train-clean-100`).
- [Documented dataset-viewer row API](https://huggingface.co/docs/dataset-viewer/rows). The response's `x-revision` and each exact revision/config/split/row/audio path must agree with the plan. A changed or unavailable revision is refused.

No account, paid service, terms acceptance, pretrained model, platform recognizer or cloud inference is used. There is no bulk archive download. The acquisition tool caps its entire invocation at 32 MiB, including failed response bytes and metadata, within the campaign's 100 MiB limit. Corpus recordings and transcripts remain outside the repository. Public receipts retain original clip IDs, exact source and text hashes, stable source URLs, attribution, and pseudonymous corpus speaker/work/chapter IDs. Public signed asset queries are represented by their exact URL hash; the private acquisition receipt retains their complete URLs.

## Acquired partitions and exact pins

The deterministic plan is `tests/native_control/librispeech_fit_pilot_plan.json`. It selects 24 training clips from publisher rows `0..7`, `10000..10007`, `20000..20007`, and four development clips from rows `25000..25003`. Selection used row indices, not held-out text or recognition results.

| Partition | Original clips | Speakers | Gutenberg source works | Original samples |
| --- | ---: | --- | --- | ---: |
| Fit | 24 | 374, 909, 730 | 1608, 1404, 84 | 4,932,160 |
| Development | 4 | 2092 | 640 | 899,200 |

The evaluator sealed independent publisher `test-clean` sources before fitting. Fitting checks source hashes, PCM hashes, source roots, speaker IDs, chapter IDs, Gutenberg works and LibriVox projects against the exclusion manifest. Development is also disjoint from fitting in speaker, book and LibriVox project. A chapter ID alone is not treated as an independent work.

The official corpus chapter/work mapping was independently extracted from a bounded 524,288-byte HTTP range of the publisher archive header, with no archive audio used. Its complete pseudonymous map is retained at `reports/control-native-completion/human-acoustic-pilot/librispeech-chapter-work-map.json`, SHA-256 `d12aca7d6ef57b096047b374ecb1da9e8ebd9c3a10e22d7b6388b3094bc3c345`. It contains no reader names, book titles or transcripts. The map records the exact official source URL, range response, compressed prefix digest and extracted `CHAPTERS.TXT` digest.

| Input | SHA-256 |
| --- | --- |
| Private fit manifest | `a97dfa0928a1515f7bb3ad0c74e8f65e2442774afa986b73767274bfbb0f7969` |
| Private development manifest | `ef40d54d8aa53a91e991f5c70eaf9dad1c7fa28a1dc2d055be192e5bde9b51c8` |
| Explicit original-source permissions | `20d4b93e3a0209cc8dbd61e0178f4c0df58c5c0362ad93a0bf3b7dcbbd0df916` |
| Sealed evaluator exclusions | `580c1a6cfecadae31cc2c6f263d7f594d326b68e0890faeb4c09c8d53b5e65d6` |
| Original evaluator source/reference seal | `796152fc8712dc457520df82e7d223d74d2aec72332df7bb762cb99eae50e040` |

Managed fit/development acquisition received **6,581,650 bytes**. The acquisition receipt records every response's bytes and digest. The independent evaluator reported 859,234 bytes including official mapping retrieval. Earlier small metadata discovery was outside these managed counters; no claim combines those counters into an exact total for all browsing. The managed retrieval caps and small bounded metadata requests remain below the campaign limit. A redundant later French dataset-metadata probe received 241,215 bytes; it fetched no French row audio or evaluation text. French acquisition/clock admission is reported separately by qualification, and this adapter refuses unsupported sources.

## Lossless source admission and ownership

Each source is an original publisher FLAC. The tool requires its original STREAMINFO to declare 16 kHz, one channel, 16-bit samples, an exact positive sample count no longer than 30 seconds, and a decoded-PCM MD5. Existing `ffmpeg` decodes to signed little-endian PCM without `-ar`, `-ac`, trimming or padding. The decoded byte count and MD5 must equal STREAMINFO before a WAV wrapper is written. Native evidence preserves the **original FLAC SHA-256** as `sourceSha256`; separate fields pin the WAV bytes and exact PCM. The literal UTF-8 publisher transcript is written without normalization or an added newline and pinned independently.

Acquisition grants cite the exact owner instruction, dataset revision, license, original source, speaker, work, full sample extent, PCM and text hashes. A fit grant does not authorize evaluation; a development grant does not authorize fitting. The CLI verifies supplied grants against evidence and the pinned owner instruction. It does not infer a new permission from publicly accessible audio or authenticate a third party's assertion of ownership.

Ownership is limited to the acquisition/evidence scripts, their tests and receipts. Native sequence/CTC implementation belongs to the coordinating lane. This change does not alter Java acquisition, Android permissions, Dot packaging, Nexus, immutable WP09, any protected language benchmark, or physical-device state.

## Reproduce acquisition

Use the integrated repository containing the committed public work map and qualification exclusion manifest. Choose a new output directory outside every repository checkout. Existing outputs are refused; keep failed receipts when retrying, and include their received bytes in the campaign budget. Do not fetch evaluator reference transcripts through this fitter.

```bash
python scripts/acquire_control_speech_evidence.py \
  --plan tests/native_control/librispeech_fit_pilot_plan.json \
  --work-map reports/control-native-completion/human-acoustic-pilot/librispeech-chapter-work-map.json \
  --work-map-sha256 d12aca7d6ef57b096047b374ecb1da9e8ebd9c3a10e22d7b6388b3094bc3c345 \
  --exclusions reports/control-completion/qualification/human-speech-evaluation-exclusions.json \
  --exclusions-sha256 580c1a6cfecadae31cc2c6f263d7f594d326b68e0890faeb4c09c8d53b5e65d6 \
  --output-dir /absolute/private/asterion-human-corpus-new
```

The command creates `fit-manifest.json`, `development-manifest.json`, `permissions.json`, `acquisition-receipt.json`, original FLAC, verified WAV and literal text files. Original paths are relative to the manifest. The same pinned rows reproduce the private evidence manifests when publisher audio and labels are unchanged. Public signed download URLs may expire; the tool requests fresh ordinary row responses, checks revision and row identity, and refuses an unavailable route instead of bypassing it.

## Fit and checkpoint

Required native source includes `voice.sequence.fit`, `voice.sequence.profile` and the dedicated `--acoustic-fit-host` CLI boundary. Fitting permits requests up to 4 MiB there only; ordinary voice/JNI ingress remains capped at 1 MiB. No native fit request is silently split or truncated. Whole utterances above the clock, sample or request bound are refused.

The source executed here used a frozen native kernel with SHA-256 `dd3b3cfa179d16daf7d9bbf844af3c05c42668a6de566a4400599e29c28cc6a9`, reporting clean source `7ca7b01102d9e98d6280d92fbba44387c442d9df`, Linux x86-64. The exact fitting contract SHA-256 is `4bd8a9a93acc52ea5151d899eca99e5e3ca54d11e83bf2d0160c15c968bcefa8`. The fitter binds the native front end, 16 kHz / 320-sample score clock, fit-only Unicode scalar inventory, architecture/objective/optimizer, evidence and artifact by their actual hashes. The 29-entry vocabulary, including blank, was computed from fitting utterances alone.

```bash
python scripts/control_sequence_evidence.py profile \
  --kernel /absolute/path/control-kernel

python scripts/control_sequence_evidence.py fit \
  --manifest /absolute/private/asterion-human-corpus-new/fit-manifest.json \
  --permissions /absolute/private/asterion-human-corpus-new/permissions.json \
  --kernel /absolute/path/control-kernel \
  --profile-sha256 4bd8a9a93acc52ea5151d899eca99e5e3ca54d11e83bf2d0160c15c968bcefa8 \
  --exclusions reports/control-completion/qualification/human-speech-evaluation-exclusions.json \
  --work-map reports/control-native-completion/human-acoustic-pilot/librispeech-chapter-work-map.json \
  --work-map-sha256 d12aca7d6ef57b096047b374ecb1da9e8ebd9c3a10e22d7b6388b3094bc3c345 \
  --epochs 4 --steps 4 --learning-rate 0.003 \
  --output-dir /absolute/private/asterion-human-fit-new
```

Every accepted native visit writes an artifact checkpoint and a receipt linking its exact parent hash, original evidence, pre-update losses, posterior proof, elapsed time and native update count. Repeated epochs retain the same source identity and evidence hashes. Unsupported final partial frames, clipped fitting PCM and unsupported CTC alignments are explicit refusals with their original IDs. They are never repaired by trimming or text redistribution. Terminal partial frames are admitted only when native code verifies its declared silence bound; original sample extents remain intact.

After fitting, `candidate.json` is frozen by SHA-256 before evaluation input or references are released. Training loss is not a recognition score. Existing or changed artifacts, clocks, languages, vocabularies, grants and source files are revalidated before use and final receipt publication.

## Observed English pilot result

The frozen candidate is `81fb725539093908663c79fc5d3298e340914944c439f840b89b1c86f8b0a735` (431,595 bytes), retained as `reports/control-native-completion/human-acoustic-pilot/english-sequence-candidate.json`. It contains native learned parameters, optimizer state, a scalar vocabulary and hash-bound source provenance, with no recording or utterance text. It is not accepted for production recognition.

The predeclared four epochs with four updates per accepted utterance visit and learning rate 0.003 completed 92 visits / 368 updates. Native code admitted 23 of the 24 original fit sources from all three speakers and source works. Original `909-131045-0041` was refused with `E_CTC_TAIL` because its final incomplete frame contained unsupported unscored activity; its audio and reference were not altered or replaced. Every vocabulary scalar was also present in the 23 admitted sources. Fitting took 94.857 seconds in the exercised Linux x86-64 host process, with observed native VmHWM 83,208 KiB excluding Python.

The frozen model then processed all four whole development recordings through real native `voice.open` / PCM input / `voice.finish` sessions, with references withheld from the native path. **All four abstained.** Three reported `ambiguous_acoustics`; one reported `unsupported_unscored_tail`. English development WER is **130 / 130 = 100%**, and exact scalar CER is **654 / 654 = 100%**. All errors are deletions caused by abstention; substitutions and insertions are zero. This demonstrates that acquisition, native from-scratch utterance fitting, artifact binding and PCM-only evaluation execute, while this bounded model has not demonstrated a usable human transcript.

| Development source | Final outcome | Word S/D/I | Character S/D/I | Audio seconds | Host processing seconds |
| --- | --- | --- | --- | ---: | ---: |
| 2092-145709-0005 | Ambiguous acoustics; abstain | 0 / 34 / 0 | 0 / 168 / 0 | 15.770 | 0.3950 |
| 2092-145709-0006 | Ambiguous acoustics; abstain | 0 / 33 / 0 | 0 / 157 / 0 | 13.855 | 0.3647 |
| 2092-145709-0007 | Ambiguous acoustics; abstain | 0 / 28 / 0 | 0 / 147 / 0 | 11.680 | 0.3044 |
| 2092-145709-0008 | Unsupported unscored tail; abstain | 0 / 35 / 0 | 0 / 182 / 0 | 14.895 | 0.3549 |

The native host development process reached VmHWM 59,312 KiB excluding Python. Per-session processing real-time factors were 0.0238–0.0263; tentative candidate partials were first observed by the Python host at 62.4–84.3 ms. These are batch-fed host process/pipe measurements, not live microphone, acoustic, Android, valid transcript or audio playback latencies. No synthesis or human conversational end-to-end pass follows from them. Exact values and source pins are retained in `english-development-public-receipt.json`; literal references and hypotheses remain private. Independent qualification owns the separately sealed Java/JNI held-out measurement and its negatives; it is not pooled with development.

## Develop and evaluate without reference text in inference

```bash
python scripts/control_sequence_evidence.py develop \
  --manifest /absolute/private/asterion-human-corpus-new/development-manifest.json \
  --permissions /absolute/private/asterion-human-corpus-new/permissions.json \
  --artifact /absolute/private/asterion-human-fit-new/candidate.json \
  --artifact-sha256 81fb725539093908663c79fc5d3298e340914944c439f840b89b1c86f8b0a735 \
  --kernel /absolute/path/control-kernel \
  --exclusions reports/control-completion/qualification/human-speech-evaluation-exclusions.json \
  --work-map reports/control-native-completion/human-acoustic-pilot/librispeech-chapter-work-map.json \
  --work-map-sha256 d12aca7d6ef57b096047b374ecb1da9e8ebd9c3a10e22d7b6388b3094bc3c345 \
  --output-dir /absolute/private/asterion-human-development-new
```

`evaluate` uses the same arguments for artifact/kernel/output with an independently held manifest whose purpose and grants explicitly say `evaluation`; the evaluator owns those references. It requires explicit category, spoken language, expected disposition and truncation metadata. All cases are checked against every fitted source, source root, source work, speaker and PCM hash before any inference PCM is sent.

Inference opens the actual `--voice-host` session with a candidate binding, sends only PCM in source-ordered chunks, then finishes and closes. Expected text remains in the Python evaluator. Private evaluation receipts contain references and hypotheses and must remain outside source checkouts; public reports redact both texts while retaining their hashes, error counts, source attribution and native receipts. Exact WER uses Unicode-whitespace words; exact CER uses Unicode scalar values with no normalization, including whitespace and punctuation. S/D/I counts and numerator/denominator are retained. Abstention on nonempty speech counts all reference units as deletions. A zero-reference rate is null, not a perfect recognition score. Language totals remain separate.

The CLI path is a real native host path, without Java/JNI acquisition or physical playback. Independent qualification owns the actual Java/JNI acceptance measurement. Device echo, barge-in, microphone routing and Android startup require their own authorized environment; no host result here asserts them.

## Tool qualification and source checkpoints

Run the focused tool tests without network access:

```bash
python tests/native_control/test_control_speech_acquisition.py -v
python tests/native_control/test_control_sequence_evidence.py -v
python tests/native_control/test_control_acoustic_evidence.py
```

The acquisition suite exercises exact publisher-row binding, revision/public-route rejection, retrieval caps including failed bytes, all sealed identity dimensions, plan overlap/bulk refusal, original clock/channel/bit-depth admission and a synthetic lossless codec round trip with MD5 corruption rejection. Sequence tests cover exact original-source preservation, no implicit trimming, text/PCM mutation, undeclared vocabulary, wrong-purpose grants, duplicate originals, fabricated human provenance and the dedicated fit-only request limit. These synthetic tests are engineering evidence, not human ASR qualification.

Ordered source checkpoints: `66dc23e24` acquisition; `8db4e77af` exact-row source binding after independent review; `01d8d2d91` whole-utterance fitting/evaluation tool and source admission. The acquisition execution began at `66dc23e24`; all 28 observed asset URLs were independently audited against the stricter `8db4e77af` rule before fitting, with 28/28 exact row matches. Qualification independently reviewed the sequence evidence boundaries before the held-out input release.

Follow-up source checkpoints `92a2a1a0d` and `d49e9970d` require human outputs outside source checkouts and an exact integer sample-zero origin. Each added boundary has its own targeted green test. The acquisition and fitting runs predate these guard-only changes; their executed source hashes remain explicit in the retained receipts. The development run exercised `92a2a1a0d`. All original fit checkpoints and private corpus files remain in the campaign's private host workspace; the repository retains the final model, the ordered checkpoint/parent hashes, source grants, public provenance, execution receipts and runnable commands.
