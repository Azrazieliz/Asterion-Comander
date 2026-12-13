# CI040 — cumulative learning, source profiles and calibration follow-on

Date: 2026-12-13. Branch: `work/control-speech-learning-recovery-20261213`. Parent campaign: `ad344f349609c3f63c594fb23c1a01f0b2795266`. The previous [recovery handoff](CI040_SPEECH_LEARNING_RECOVERY_HANDOFF.md) remains the historical record; use the amended commands below for this revision.

**Disposition: source implementation only, with limited local Python engineering checks. CI040 is NOT complete.** The current shell still has no Rust/Cargo, no direct repository/corpus network access, no private corpus, and no evaluator-controlled fresh seal. No model was fitted, no new human evaluation was run, no corpus was downloaded, no production authority was installed, no CI was launched, and no phone, physical sensor or protected branch was operated. New source has not been compiled. Do not equate the commits or engineering fixtures with human competence.

## Exact continuation checkpoints

| Commit | Parent | Implemented behavior |
|---|---|---|
| `5a0df454b80fac993ff0b2247cfdddfe6a3c8896` | `ad344f349609c3f63c594fb23c1a01f0b2795266` | Explicit cumulative plan and symbol extension, retained tensors/Adam moments, per-output birth clock. |
| `6eebf25ce6948034d59e425b4434568636a4a7d3` | `5a0df454b80fac993ff0b2247cfdddfe6a3c8896` | Prior fit/development identity continuity, bounded epoch scheduler, exact resume offsets and full fit coverage at freeze. |
| `512ee1e5edd41c63614f18ef9e64e1e681d3b744` | `6eebf25ce6948034d59e425b4434568636a4a7d3` | No preliminary recognized transcript before confirmation; exact transcript hash at dispatch, clean pinned build requirement. |
| `ba8456d809d30d8a2427cc0b1f5147ef5cda625d` | `512ee1e5edd41c63614f18ef9e64e1e681d3b744` | Explicit native 16/44.1/48 kHz mono/stereo source bridge, rational clock receipts, chunk invariance and cancellation source tests. |
| `2c0a794aeb74436ca7f2cdd4f86506169cca58eb` | `ba8456d809d30d8a2427cc0b1f5147ef5cda625d` | Separate converted-source evidence; recompute native conversion during fitting; binary PCM references; fit-only profile. |
| `0effa88df3712bcfb197dc253625a2286e97b081` | `2c0a794aeb74436ca7f2cdd4f86506169cca58eb` | Shared source conversion in accepted native sessions; exact signed profile in Java/JNI; explicit TTS separate. |
| `d30fdd722f77cb1725cfdd0f5b443c710ec86352` | `0effa88df3712bcfb197dc253625a2286e97b081` | Deterministic development-only rejection threshold selection with exact abstention accounting. |
| `4c3d258a3e993a8a8e505da5b202ad9d6bb28482` | `d30fdd722f77cb1725cfdd0f5b443c710ec86352` | Typed rejection features, immutable calibrated inference artifact, training/acceptance separation. |
| `edb456153ebfd57d6bd3ece0ff5980e5bf2951c6` | `4c3d258a3e993a8a8e505da5b202ad9d6bb28482` | Separate calibration source admission, native replay, calibrated development rescore and evaluation exclusion. |
| `aceb404b2bc4a6999a9339952406a42117e81875` | `edb456153ebfd57d6bd3ece0ff5980e5bf2951c6` | Offline reviewed French MLS Opus source preparation with native analysis receipts. |

The handoff/test commit follows the last row. All commits isolated, no force push, skip-ci. Pro and both Dot branch heads were rechecked unchanged: `253ea11b279ea9d6bc12c26947a12dca26526254`, `e23e96d292dcd1ce04f41d523327f91621e472e6`, `e70ca7809ae140da9951aef3d1ee856645c266fa`. Compare them again before integration.

## Mechanisms and engineering decisions

- Model plan extension requires unchanged numerical profile and the SAME unopened evaluator seal; no symbols removed. Existing encoder and old output logits preserved exactly by symbol identity; probabilities can change with the expanded vocabulary. Newly added output weights begin at zero, bias -4, moments zero and independent Adam age. Preserve global optimizer state and provenance. A previously evaluated/exposed seal cannot be reused. No cross-native-build checkpoint migration is implemented.
- Source profiles explicitly bind native original 16 kHz PCM or converted stereo/44.1/48 kHz PCM. Conversion uses the existing bounded rational Blackman-windowed sinc filter, radius 96 when resampling, downmix, rounded PCM16, reject clipping/gaps. Only filter-supported samples are emitted; omissions and rational source clock accounted separately. No fake original-lossless declaration. Offline and accepted native sessions use the same converted-source bridge.
- Confidence selection is a deterministic bounded empirical threshold grid over sequence margin, active-frame fraction, greedy nonblank fraction, mean best sequence log mass and posterior entropy. These are engineering rejection features, NOT posterior probability calibration. Thresholds must satisfy explicit positive coverage, error and negative false-acceptance limits. Hard refusals never become candidates. Gate is bound to the exact base artifact, calibration evidence, manifest and policy; weights unchanged. Selector is replayed through actual native inference before freeze; the calibrated candidate must still satisfy separate development readiness.
- Current English source adapter admits genuine English positives and separately classified engineering negative fixtures for calibration. It cannot authenticate genuine unsupported-language human audio. Do not mislabel English or synthetic speech to fill the missing category. The current independent English scorer refuses that unproven category and cannot return a full qualification pass until a genuine independently admitted source adapter and actual negative data exist. French local preparation requires externally reviewed source mapping; it is not an implemented automatic French publisher acquisition or independent evaluation runner.
- Production install now requires a bound confidence gate as well as an independently signed exact artifact/profile and clean pinned native build. No trust root, production policy, accepted model, character voice, or product activation was installed. Preliminary finish returns confirmationPending only; confirm is one-use and returns exact transcript digest, and later dispatch rechecks that digest and signed recognition lease.

## Verified execution boundary

Exact Python selector blob `33145356a9ffc0118c33691682699587eb0fe81d`, SHA-256 `4f1773ff7f4cd3913bf896d458f023b9c742b6974f9a99ab9569db6b1c7192df`. Local py_compile passed. Seven engineering fixture tests passed (0.004 s in the local test invocation): deterministic selection and refusal deletion counts; duplicate original refusal; missing human unsupported category refusal; impossible quality refusal; inconsistent edit counts; all-abstention policy refusal; nonfinite score refusal. Test blob `4f8074f84725eed2be99d0bb1ec806adab949a80`, SHA-256 `7ab77bc8ca1d07b0c3ae28ac6bf0712a0ebcb47c192529cdc2f08e496213b20d`. Fixtures are fabricated schema records only, NOT human speech or model measurements. Exact French preparation blob `8fcbfd4369a946cec036708ed8369fbeef4638ce`, SHA-256 `93750b1c3dfb2de9489de214f1aed5fc6f0d981aba0fd695bcb485c80cd6e95b` passed Python syntax compilation only. Other new Python integration paths and Rust/Java/JNI changes are unexecuted. Historical engineering results remain in the previous handoff.

New retrieval: 0 bytes; keep prior historical ledger separate and the additional continuation cap 104857600 bytes shared among all permitted retrieval, including metadata and failed transfers. Actual French publisher metadata observation: `reports/control-completion/qualification/french-per-item-admission.json`; revision `2e83e61823b4c47dcbcb1980bb88601274127609`, French test row `1406_1028_000000` was previously exposed at metadata level and is excluded conservatively. No actual new French audio or official reviewed work map available.

## Resume on a host with the required tools (no CI)

Use a clean detached exact published continuation head, not main or Dot's branch. Repair any compilation/regression defects on an isolated branch before training. In the clean clone:

```sh
git fetch origin work/control-speech-learning-recovery-20261213
git switch --detach origin/work/control-speech-learning-recovery-20261213
export PRIVATE=/absolute/private/ci040-continuation
mkdir -p "$PRIVATE"
export CARGO_TARGET_DIR="$PRIVATE/target" PYTHONPYCACHEPREFIX="$PRIVATE/pycache"
python3 tests/native_control/test_control_temporal_confidence.py -v
python3 -m py_compile scripts/control_temporal_{evidence,confidence,calibrate,freeze,evaluate}.py scripts/control_french_temporal_source.py scripts/control_opus_source.py
for module in prefix_beam temporal temporal_artifact temporal_admission temporal_confidence source_profile temporal_evidence; do
  python3 scripts/with_control_native_identity.py -- cargo test --locked --manifest-path native/control-intelligence/Cargo.toml --lib "voice::$module" || exit 1
done
python3 scripts/with_control_native_identity.py -- cargo build --locked --release --manifest-path native/control-intelligence/Cargo.toml --bin control-speech-learn --bin control-kernel --lib
export LEARNER="$CARGO_TARGET_DIR/release/control-speech-learn"
"$LEARNER" profile
sha() { sha256sum "$1" | cut -d' ' -f1; }
```

Run existing affected source-pinned voice lifecycle, decoder, resampling, JNI and build-identity tests using their established host commands. This is a checklist of unexecuted work, not a result. Verify actual new source build identities and rerun any stale engineering evidence.

### English fitting and cumulative extension

Follow sections 2 and 3 of the previous handoff for authorized English acquisition and fitting, with an evaluator-controlled **new unopened seal**, source/work map, exact budget and independent partitions. Build and pin the new learner and runner bytes; no earlier executable is compatible by assertion. The updated runner supports optional `extension` in a NEW immutable plan: `parentPlan`, `parentPlanSha256`, `parentCheckpoint`, `parentCheckpointSha256`. Use absolute private paths or paths relative to the new plan. The new fit/development manifests retain all old identities and their separate permissions; add disjoint new sources only; same learner, runner, unopened seal, hidden size, seed and decoder profile. Never mutate the prior plan. The same normal command initializes the extension automatically; `--resume` applies to the exact new plan and its own manifest hash. Use the runner's receipts rather than assuming an update count is epoch-local.

### English calibrated freeze

After meaningful base development competence, create a private calibration plan `asterion.control.temporal-calibration-plan/1` with `language: en`, `audioProfile: pcm-s16le-mono-16000/1`, `exclusionsSha256`, `shards` (manifest/permissions paths and SHA-256 pins). Separate exact development-purpose grants and source identities from fit, tuning-dev, all historical and newly sealed evaluator sources. Calibration policy `asterion.control.temporal-calibration-policy/1` requires language, audioProfile, minimumPositiveCases, minimumNegativeCases, minimumPositiveSpeakers, minimumPositiveWorks, minimumCoverage, maximumWer, maximumCer, maximumNegativeFalseAcceptance, requiredNegativeCategories, requireHumanUnsupportedSpeech. Obtain real evidence and agree quantitative targets before exposure. No numerical production criteria have been approved. The current adapter refuses genuine unsupported-language human claims; an owner/evaluator requirement for that category cannot be waived to mark competence. An engineering-only calibration may be used for development, but not a qualification pass.

```sh
python3 scripts/control_temporal_freeze.py --plan "$PLAN" --plan-sha256 "$(sha "$PLAN")" \
  --checkpoint "$CHECKPOINT" --manifest-sha256 "$(sha "$CHECKPOINT/manifest.json")" --learner "$LEARNER" \
  --policy "$POLICY" --policy-sha256 "$(sha "$POLICY")" \
  --development-report "$DEV_REPORT" --development-report-sha256 "$(sha "$DEV_REPORT")" \
  --calibration-plan "$CAL_PLAN" --calibration-plan-sha256 "$(sha "$CAL_PLAN")" \
  --calibration-policy "$CAL_POLICY" --calibration-policy-sha256 "$(sha "$CAL_POLICY")" \
  --output-dir "$PRIVATE/frozen-candidate"
```

Only the evaluator can use `control_temporal_evaluate.py` with the exact frozen SHA and previously sealed evaluator plan (previous handoff section 4). It checks calibration evidence and identity exclusion before inference. Its current source admission is English-only; full qualification is blocked by genuine unsupported human speech, broader negative/source admission, JNI, actual runtime measurements and device acceptance. Do not expose a failed candidate, tune after exposure or sign based solely on a frozen marker.

### French original-source preparation and first native learning step

The offline adapter cannot substitute for authentic publisher access. Obtain the actual public authorized French train rows and original compressed audio, literal transcripts, reviewed speaker/chapter/LibriVox/Gutenberg identities with source attribution, explicit fit/development grants, and fresh evaluator-controlled metadata-only French seal. All retrieval must be counted under the shared ledger. Preserve the observed historical French test exclusion and original English exclusion hash. Do not read private evaluator references in the learner. The adapter defines the strict PLAN/MAP/SEAL schemas and fields in `scripts/control_french_temporal_source.py`; they require independently reviewed mapping/receipt bytes and exact source pins. No automatic French download, external-review authentication, or fabricated source mapping is supplied. Its profile is explicitly decoded mono 48 kHz PCM then native rational 16 kHz analysis, NOT original lossless 16 kHz.

```sh
python3 scripts/control_french_temporal_source.py --plan "$FR_PLAN" --plan-sha256 "$(sha "$FR_PLAN")" \
  --reviewed-map "$FR_REVIEWED_MAP" --reviewed-map-sha256 "$(sha "$FR_REVIEWED_MAP")" \
  --review-receipt "$FR_REVIEW_RECEIPT" --exclusions "$FR_EXCL" --exclusions-sha256 "$(sha "$FR_EXCL")" \
  --learner "$LEARNER" --output-dir "$PRIVATE/french-prepared"
```

Only after successful exact preparation, create a separate private French spec from `prepared.json` fit-only vocabulary, e.g. hidden 64, seed 20261213, beamWidth 8, maximumTokens 1024, minimumSequenceMargin 1.0, language fr, audioProfile `pcm-s16le-mono-48000-rational16k/1`. These are unvalidated starting engineering settings. Construct <=4 recording private batch files from `fit-source-refs.json`; never pass development rows to fit. Retain the prepared summary, its exact SHA, all original provenance and fit refs as the immutable learning plan identity. For a first bounded batch:

```sh
export FR_PREPARED="$PRIVATE/french-prepared"
python3 - <<'PY'
import hashlib,json,os
from pathlib import Path
d=Path(os.environ['FR_PREPARED']); p=json.loads((d/'prepared.json').read_bytes())
raw=(d/'fit-source-refs.json').read_bytes()
assert hashlib.sha256(raw).hexdigest()==p['fitRefsSha256']
spec=dict(language='fr', vocabulary=p['vocabulary'], hidden=64, seed=20261213, beamWidth=8, maximumTokens=1024, minimumSequenceMargin=1.0, audioProfile=p['audioProfile'])
for name,value in [('spec.json',spec),('first-private-batch.json',json.loads(raw)[:4])]:
    with (d/name).open('x',encoding='utf-8') as f: json.dump(value,f,ensure_ascii=False)
PY
"$LEARNER" init "$FR_PREPARED/spec.json" "$(sha "$FR_PREPARED/prepared.json")" "$(sha "$FR_EXCL")" "$PRIVATE/fr-0000"
"$LEARNER" fit-source "$PRIVATE/fr-0000" "$(sha "$PRIVATE/fr-0000/manifest.json")" "$FR_PREPARED/first-private-batch.json" 0.001 "$PRIVATE/fr-0001"
# Continue with separate reviewed fit batches, exact preceding manifest SHA and a new checkpoint directory.
# Evaluate only development-source-refs.json recordings by supplying PCM, not transcripts, to the native CLI:
"$LEARNER" infer "$PRIVATE/fr-0001/inference.bin" "$(sha "$PRIVATE/fr-0001/inference.bin")" "$FR_DEV_PCM" 2048 complete
```

Do not mistake this first update or a CLI observation for actual useful French competence. Complete the French balanced multi-epoch runner, separate calibration/freeze and evaluator source admission, exact WER/CER and actual JNI before qualification. The current English runner intentionally rejects French manifests; the native /2 mechanism and source preparation are shared, but the full French orchestration and independent negative adapter are outstanding.

## Integration and release boundary

Use the exact profile string and exact signed artifact ID in `NativeVoiceKernelEngine.forAcceptedModel`. The overload accepts explicitly scoped 16/44.1/48 kHz mono/stereo profiles; it does not authorize them without independent acceptance. The old overload remains original 16 kHz. Preserve host authority, epoch/cancellation lifecycle, trusted registry and actual transcript hash. JNI must match the new native confirmation protocol; compile and regress together. Dot owns final integration, not source branch publication. Maintain prior signed revocation/clock high-water state, independently provision evaluator/owner keys and approved quantitative policy, verify accepted scope and frozen artifacts; keep passive diagnostics and explicit TTS separate. A lease check cannot undo already dispatched work or queued physical audio: integrate actual cancellation/permission loss fences and device measurements. Character voice and real grounded conversational response still require actual integration and verification.

Historical English development WER/CER 100%/100%, independent WER 100%, CER 95.833333%; frozen original candidate `81fb725539093908663c79fc5d3298e340914944c439f840b89b1c86f8b0a735` unchanged. New /2 inference/optimizer/calibration artifacts: none created. New training updates: 0. New human WER/CER: unavailable for both languages. Accepted model: absent. Native/JNI, speech competence, independent human evaluation, scoped acceptance, integrated conversation and physical acceptance remain outstanding. No production release or CI040 completion.
