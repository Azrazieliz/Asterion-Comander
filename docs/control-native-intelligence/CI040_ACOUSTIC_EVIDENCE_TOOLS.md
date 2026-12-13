# Explicit acoustic evidence fitting and evaluation

`scripts/control_acoustic_evidence.py` runs the real native acoustic producer
through `control-kernel --voice-host`. Source begins at `2451379c8`; the separately
reviewed language/timeout correction and executable tests are `a2622e162`.
It performs no acquisition, resampling, automatic alignment, permission creation,
platform recognition, external-model call or production activation.

The final candidate is always `fitted_unaccepted` and its binding purpose is
`development_evaluation`. Intermediate checkpoint artifacts can be
`accumulating_unaccepted`; they cannot recognize. A successful fit is a
parameter/evidence-admission result, not useful or qualified human speech.

## Existing aligned producer: minimum compatible evidence

For this first tool version, supply all of the following explicitly:

1. Original source WAV files already containing **16,000 Hz, mono, signed PCM16**
   in classic RIFF/WAVE PCM format. The tool checks the original file hash and
   exact RIFF/data extents; it neither trims automatically nor converts formats.
2. Exact original-source window boundaries and a SHA-256 for each window's
   little-endian PCM bytes. Windows start on the 320-sample clock. Fit windows
   also end on that clock and contain at most 128,000 samples (eight seconds).
3. Literal UTF-8 transcriptions and genuine **one-Unicode-scalar-CTC-label per
   320-sample frame** alignments, with original file hashes. Blank is index zero;
   consecutive repeated labels collapse according to CTC. The collapse must
   equal the complete literal transcription. Phone labels, another frame clock,
   inferred equal-duration character positions and utterance-only transcripts
   do not satisfy this aligned contract.
4. An explicit supplied permission record identifying original source hash/root,
   source group, speaker, evidence kind, permitted use, and the precise sample
   window plus transcription/alignment hashes. The tool validates supplied
   attestations; it does not authenticate legal ownership or manufacture consent.
5. Separate evaluation recordings and references from held-back originals,
   source roots/groups and speakers. Exact duplicate PCM is also refused. All
   evaluation partitions are checked before any evaluation PCM is sent to native
   code. Evaluation references never enter the native session.

Blank and each vocabulary scalar must have at least two aligned fit frames.
This is only the native statistics' numerical coverage minimum. It is not a
claim that two frames per character are enough to learn speech. Actual useful
acquisition requires varied authorized acoustic evidence and independent results.

**Later owner authorization:** the public LibriSpeech/MLS addendum at
`002701ec12f24a37ae6bcbccf5bfd87094381eb6` permits a bounded paired-human-speech
pilot. Those labels are utterance-level. They must use the separately implemented
native sequence/CTC fitting path; this aligned tool must not turn them into fake
20 ms alignments. Acquisition/sequence support is a subsequent source checkpoint.

## Manifest and permission formats

Obtain the exact native front-end hash from the same candidate kernel:

```sh
printf '%s\n' '{"operation":"voice.scorer.profile"}' | /absolute/control-kernel --voice-host
```

A fit manifest uses the following structure. Angle-bracket placeholders are
intentionally invalid; they must be replaced with actual admitted evidence.

```json
{
  "schema": "asterion.control.acoustic-evidence-manifest/1",
  "purpose": "fit",
  "language": "en",
  "evidenceKind": "human",
  "frontendSha256": "<exact-native-front-end-sha256>",
  "vocabulary": ["", "a", "b"],
  "cases": [{
    "id": "<immutable-evidence-window-id>",
    "audioPath": "original.wav",
    "sourceRoot": "<original-source-identity>",
    "sourceSha256": "<sha256-of-entire-original-wav>",
    "sourceGroup": "<independent-original-work-group>",
    "speakerId": "<documented-speaker-id>",
    "permissionId": "<explicit-grant-id>",
    "startSample": 0,
    "endSample": 3200,
    "pcmSha256": "<sha256-of-only-the-window-pcm16le-bytes>",
    "transcriptPath": "window.txt",
    "transcriptSha256": "<exact-utf8-file-sha256>",
    "alignmentPath": "window.alignment.json",
    "alignmentSha256": "<exact-alignment-file-sha256>"
  }]
}
```

The alignment object contains exactly `schema` set to
`asterion.control.acoustic-frame-labels/1`, `sampleRate:16000`,
`frameSamples:320`, `hopSamples:320`, `frameOriginSample` equal to the original
window start, `vocabularySha256`, `transcriptSha256`, and integer `labels`.
The vocabulary hash covers its compact JSON UTF-8 array with no ASCII escaping
or optional spaces. The tool separately retains the alignment **file** hash and
the native compact **labels-array** hash; they are different bindings.

The permissions file has schema
`asterion.control.acoustic-evidence-permissions/1` and a `grants` array. Every
grant requires `id`, `authority`, `explicitAuthorization:true`, `sourceRoot`,
`sourceSha256`, `sourceGroup`, `speakerId`, `evidenceKind`, `permittedUses` (an
explicit subset of `fit`/`evaluation`), and `windows`. Each window contains exact
`startSample`, `endSample`, `transcriptSha256`, `alignmentSha256`. Evaluation
windows use `alignmentSha256:null`, because an expected transcript does not
provide time alignment. Both source identity and purpose must match the manifest.

Evaluation manifests use the same schema with `purpose:"evaluation"` and omit
`vocabulary`, `alignmentPath` and `alignmentSha256`. Each case instead includes:

- `category`: `speech`, `silence`, `unsupported_speech`, `ambiguity`, `noise` or
  `truncated`.
- `spokenLanguage`: `en`, `fr`, `other`, `none` or `unknown`. Ordinary speech must
  match the separate artifact language; silence/noise must use `none`.
- `expectedDisposition`: `transcript` for ordinary speech, `abstain` for negatives.
- `truncated`: true exactly for the `truncated` category.

Reference text is literal: there is no case folding, Unicode normalization,
punctuation removal or trailing-newline stripping. Silence/noise have an explicit
empty reference file. A negative with a known nonempty reference still receives
deletion errors when the recognizer abstains.

## Commands and reproducible artifacts

```sh
python scripts/control_acoustic_evidence.py fit \
  --manifest /absolute/fit.manifest.json \
  --permissions /absolute/permissions.json \
  --kernel /absolute/control-kernel \
  --output-dir /absolute/new-fit-run

python scripts/control_acoustic_evidence.py evaluate \
  --manifest /absolute/evaluation.manifest.json \
  --permissions /absolute/permissions.json \
  --kernel /absolute/control-kernel \
  --artifact /absolute/new-fit-run/candidate.json \
  --artifact-sha256 <exact-hash-from-fit-receipt> \
  --output-dir /absolute/new-evaluation-run
```

Output directories must be new. Every incremental native fit call writes an
exact artifact checkpoint and a receipt linking its parent artifact, original
window, source permissions and derived hashes. A request never exceeds 1 MiB;
larger requests split only at explicitly aligned transitions whose concatenated
CTC collapses preserve the original complete transcript. Duplicate PCM/overlap
protections remain active. If no such split fits, the tool refuses the corpus.
Failures retain completed checkpoints and a failure receipt; nothing is activated.

Each explicit evaluation window becomes a fresh zero-origin native session.
The receipt preserves `originalSourceSample = sessionSample + startSample`;
no origin adjustment or window selection is hidden. Native requests contain only
artifact binding, language/format, contiguous PCM clocks and truncation/close.
The expected text and expected disposition remain in the Python evaluator.

WER and CER include exact S/D/I counts and reference/hypothesis denominators.
CER counts Unicode scalars, including whitespace and punctuation. Words use
Unicode-whitespace splitting with exact token contents. Null hypotheses are
explicit abstentions; nonempty references become full deletion errors. Empty
reference denominators yield `rate:null`, not a fabricated zero-error rate.
English and French are never pooled: primary totals use the artifact's language;
other spoken languages and non-speech cases retain separate metric groups.

Receipts bind kernel/script/native source, artifact, manifest, permission and
input hashes. They record compiled native source identity separately from the
working checkout. Timings cover the exercised host pipe/session path, with
first/subsequent process order, first partial, processing real-time factor and
Linux native-process VmHWM where available. They are not phone/acoustic timings.

## Executed engineering verification

Run the retained original synthetic fixtures with:

```sh
python tests/native_control/test_control_acoustic_evidence.py \
  --kernel /absolute/control-kernel \
  --output-dir /absolute/new-acoustic-engineering-run
```

The test authors its own oscillator/noise bytes and explicit **synthetic-only**
permissions. It supplies no human voices or real-speaker identity. Separate EN
and FR fit/evaluation runs produced the changed-order symbol candidate `éba`
from PCM and abstained on silence, unsupported-frequency, noise and truncation.
The first run explicitly lacked an ambiguity case; it is not concealed by a
combined test count. All human speech, broad language and physical/JNI acquisition
claims remain false. Exact receipts are retained under
`reports/control-native-completion/acoustic-tools/`.
