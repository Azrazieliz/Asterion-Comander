# CI040 — native speech learning recovery handoff

Date: 2026-12-13. Base: `253ea11b279ea9d6bc12c26947a12dca26526254`. Branch: `work/control-speech-learning-recovery-20261213`.

**Disposition: substantial implementation, not recognition qualification.** This checkpoint contains new source, not a verified native executable, fitted /2 model, independently accepted candidate, or deployable production configuration. Do not mark CI040 complete. Keep the historical candidate and all existing qualification receipts intact. No phone/device operations, training, corpus downloads, CI invocation, protected-branch merge, or WP09 replacement occurred.

## Ordered implementation history

| Commit | Change |
|---|---|
| `76d3ce7bc2823779e1a08af8c65660cb4c9ef7a0` | Bounded incremental CTC prefix beam, alignment alternatives and source extents. |
| `71f008892a2139fdea9896d95140ea2e4359f12f` | Versioned trainable recurrent acoustic encoder, features, BPTT, batch CTC and diagnostics. |
| `461a2c2e61ce0d6bad54f97f2173beb6623443dc` | Binary inference, separate optimizer/lineage, local learner executable. |
| `81b6060479d6f508b49d52dad4ab13f75c8378e3` | Permission-checked deterministic sharded training, continuation and development selection. |
| `f944439bed5fce941b9a7dfef90c8435401e8206` | Independent signed acceptance, revocations and recognition leases. |
| `9511636ec611368cbc3725d5da4b7b2b48d9fc2a` | Conditional native/Java/JNI accepted-recognition route. |
| `f7ac85d2e7506f0ed6ddae5d756cfa141d1933c1` | Dispatch/reply/synthesis lease checks and shared beam alignment traces. |
| `cd5b60b67009819fadfe09daf4aa353c3a83c594` | Separate Ogg/Opus source provenance and decoded-clock adapter. |
| `6653811ad5b6ca39318923c45301424d4f221402` | Development-gated candidate freeze and evaluator-only PCM scoring. |
| `f23592e705a9b250e2efc8184103b6e11a478ef8` | Diverse English clip discovery, bounded acquisition and reservations. |
| `beec0c08aea2764376f8142ca260a90439455003` | Shared continuation ledger and vocabulary verification at freeze. |

Each row is parented by its preceding row; first parent is the exact base above. This document commit is the subsequent handoff. No force push. All implementation checkpoints carry skip-ci messages.

## Evidence and diagnosis

The untouched old English candidate is `81fb725539093908663c79fc5d3298e340914944c439f840b89b1c86f8b0a735` (fitted_unaccepted). Historical development: 4/4 abstentions, WER 130/130 = 100%, CER 654/654 = 100%. Independent English pilot: 3 utterances, 2 abstentions, 1 wrong output, WER 31/31 = 100%, CER 161/168 = 95.833333%; no exact matches. French: no admitted human qualification case.

Reanalysis of the authorized public fitting/development receipts (not held-out reference text): 23 fit examples, 4 epochs, 4 updates per visit, 368 updates. Frame-weighted CTC loss before first and last updates per visit, by epoch: 1.158267 -> 1.078659; 0.997622 -> 0.971592; 0.960420 -> 0.930475; 0.947321 -> 0.915651. Mean minimum target-state posterior peak across visits increased from 0.027842 to 0.100748. Three development utterances were rejected for ambiguity with 3/788, 5/692, 6/584 uncertain frames; the fourth had 240 nonsilent terminal samples outside the old score clock (238320 samples total). Mean maximum posterior values were 0.72042, 0.73055, 0.74189, 0.75631. Lower loss was not evidence of intelligible recognition. Historical blank occupancy and token discrimination cannot be established from those receipts alone.

The /2 mechanism responds with 48-band overlapping causal analysis, 320-sample score hops, recurrent gated learned context, complete-utterance CTC BPTT, averaged batch updates, bounded prefix search with alternatives, and terminal extent handling. These are engineering choices, not demonstrated accuracy improvements. Further empirical architecture and hyperparameter correction is required on fit/dev evidence only.

## Executed checks and limitations

- Independent local NumPy reproduction of the recurrent gradient equations: 42 parameters compared with finite differences using enumerated CTC paths; maximum absolute discrepancy 9.515e-12. Unpruned prefix probability recurrence: 81 exhaustive CTC paths, maximum absolute discrepancy 2.776e-17. These were mathematical reproductions, not execution of compiled repository Rust or learning from speech.
- Exact published `scripts/control_opus_source.py` blob `c70d1d2276b644ac0fed8914231d6629adb351a7` was Python-compiled and exercised locally using existing FFmpeg 7.1.5-0+deb13u1. Script SHA-256 `920f43bac454f55188bcf7b2c93b6832d99e9f4f9c79d0a4d02da987f7958a80`. Synthetic 1.137 s 440 Hz tone: 5707 compressed bytes, 312-sample pre-skip, final granule 54888, 54576 decoded samples at 48 kHz. Truncation, trailing junk, checksum corruption and concatenated stream rejected. No human French audio, lossless claim, conversion qualification, or learning.
- Rust/Cargo absent; direct Git transport from the shell unavailable; repository publication used GitHub connector. No retained previous Work checkout or private corpus. No compiled native tests, Java/JNI tests, end-to-end /2 training, device qualification, or new independent human evaluation. The source tests added to the Rust modules remain UNRUN. No claim of compilation success.
- New continuation corpus retrieval: 0 bytes. No fresh evaluator-controlled seal, independently provisioned trust keys, or owner-approved production policy available. No /2 inference/optimizer artifact, frozen candidate, signed acceptance ID, or production-ready model exists.
- Remaining engineering gaps include empirical posterior/abstention calibration, corpus and vocabulary extension across changed plans, multilingual source admission, realistic negative collection and evaluation, device/native resampling qualification, complete real-time resource benchmarks, and integration-level cancellation/queue semantics.

## 1. Obtain and validate source locally

Run from a clean authorized development clone; make any repairs on an isolated continuation branch. Use the existing source-identity wrapper. No CI or release deployment.

```sh
git fetch origin work/control-speech-learning-recovery-20261213
git switch --detach origin/work/control-speech-learning-recovery-20261213
export PRIVATE=/absolute/private/ci040-continuation
mkdir -p "$PRIVATE"
export CARGO_TARGET_DIR="$PRIVATE/target"
export PYTHONPYCACHEPREFIX="$PRIVATE/pycache"
for module in prefix_beam temporal temporal_artifact temporal_admission; do
  python3 scripts/with_control_native_identity.py -- cargo test --locked --manifest-path native/control-intelligence/Cargo.toml --lib "voice::$module" || exit 1
done
python3 scripts/with_control_native_identity.py -- cargo build --locked --release --manifest-path native/control-intelligence/Cargo.toml --bin control-speech-learn --bin control-kernel --lib
export LEARNER="$CARGO_TARGET_DIR/release/control-speech-learn"
"$LEARNER" profile
python3 -m py_compile scripts/acquire_control_temporal_campaign.py scripts/control_temporal_evidence.py scripts/control_temporal_freeze.py scripts/control_temporal_evaluate.py scripts/control_opus_source.py
```

These are continuation commands, not executed receipts. Inspect actual build output and test counts; fix compile/runtime defects before fitting. Run affected existing native/Java/JNI tests using the original repository qualification commands, retaining their previous classifications. The old JNI harness does not itself qualify /2.

## 2. Independent seal and acquisition

Independent evaluator must acquire/seal new material before fitting, preserve all historical exclusions and prevent overlap across speaker, original work, chapter, source and PCM identity. Do not provide private references to the learner. Publish only the allowed identity exclusions and sealed manifest hash. The existing original pilot remains exposed and prohibited as new independent evaluation. New English adapter requires the same lossless LibriSpeech provenance and per-item grants; use original French MLS only when its separate source/rights and conversion profile are implemented.

Use one external ledger for ALL additional continuation retrieval, including evaluator, French, English metadata and failed transfers. The user authorized at most 104857600 bytes; prior historical campaign is separate. Reserve the English portion BEFORE network access; never reset ledger on interruption. The new planner requires prior/reserved bytes and an explicit English allocation. These are caller assertions backed by the external custody ledger, not proof of its authenticity. No automatic retry. Planned 96 fit /16 development examples each with distinct speaker/work are a target, not an acquired corpus; stop if diversity is infeasible rather than relaxing exclusions silently.

```sh
export EXCL=/absolute/private/evaluator/new-public-exclusions.json
export MAP="$PWD/reports/control-native-completion/human-acoustic-pilot/librispeech-chapter-work-map.json"
# Verify exact existing work-map location and authority before proceeding.
sha() { sha256sum "$1" | cut -d' ' -f1; }
# Set PRIOR_RESERVED and ENGLISH_RESERVED from independently recorded shared ledger.
: "${PRIOR_RESERVED:?evaluator/French/other reserved or received bytes required}"
: "${ENGLISH_RESERVED:?explicit English reservation bytes required}"
python3 scripts/acquire_control_temporal_campaign.py --work-map "$MAP" --work-map-sha256 "$(sha "$MAP")" \
  --exclusions "$EXCL" --exclusions-sha256 "$(sha "$EXCL")" --output-dir "$PRIVATE/acquisition" \
  --already-received-or-reserved-bytes "$PRIOR_RESERVED" --english-reservation-bytes "$ENGLISH_RESERVED" --seed 20261213 --discovery-rows 384
```

## 3. Learn, measure, resume

Only after native verification and authorized acquisition: create a private immutable plan. Example starting hyperparameters below are untested engineering choices, not calibrated acceptance settings. Start on manageable diverse shards and retain development evidence between epochs. A full plan's fixed schedule may resume but must not be mutated or extended in place. Model training artifacts, manifests containing literal references and audio stay outside the repository.

```sh
export PLAN="$PRIVATE/learning-plan.json"
python3 - <<'PY'
import hashlib, json, os
from pathlib import Path
def sha(p): return hashlib.sha256(Path(p).read_bytes()).hexdigest()
root = Path(os.environ['PRIVATE']) / 'acquisition'
def shards(purpose):
    result = []
    for d in sorted(root.glob('shard-[0-9][0-9]')):
        m = d / (purpose + '-manifest.json'); g = d / 'permissions.json'
        result.append(dict(manifest=str(m), permissions=str(g), manifestSha256=sha(m), permissionsSha256=sha(g)))
    if not result: raise RuntimeError('No admitted acquisition shards')
    return result
excl = os.environ['EXCL']; work = os.environ['MAP']; learner = os.environ['LEARNER']
plan = dict(schema='asterion.control.temporal-learning-plan/1', scheduler='sha256-ranked-speaker-work-round-robin-bounded-batches/1', language='en',
    fit=shards('fit'), development=shards('development'), exclusions=excl, exclusionsSha256=sha(excl),
    workMap=work, workMapSha256=sha(work), seed=20261213, epochs=8, batchSize=4, frameBudget=6000,
    hidden=64, beamWidth=8, maximumTokens=1024, minimumSequenceMargin=1.0, learningRate=0.001, epochDecay=0.9,
    learnerSha256=sha(learner), toolSha256=sha('scripts/control_temporal_evidence.py'))
with open(os.environ['PLAN'], 'x', encoding='utf-8') as f: json.dump(plan, f, ensure_ascii=False, indent=2)
PY
python3 scripts/control_temporal_evidence.py --plan "$PLAN" --plan-sha256 "$(sha "$PLAN")" \
  --learner "$LEARNER" --output-dir "$PRIVATE/fit-run-001" --max-updates 32
# Set CHECKPOINT to the exact selected committed checkpoint directory from run-summary.json.
python3 scripts/control_temporal_evidence.py --plan "$PLAN" --plan-sha256 "$(sha "$PLAN")" \
  --learner "$LEARNER" --output-dir "$PRIVATE/fit-run-002" --resume "$CHECKPOINT" \
  --resume-sha256 "$(sha "$CHECKPOINT/manifest.json")" --max-updates 32
```

Collect epoch WER/CER, coverage, substitutions/deletions/insertions, posterior/blank and gradient diagnostics, stability, per-speaker generalization and latency. Reject all-abstaining apparent improvements, collapse and memorization. Do not expose a failed development candidate to evaluation. Evaluate negative/ambiguous material and calibrate on separate authorized development data; implement missing mechanisms before claiming scope.

## 4. Freeze and independent qualification

Owner and evaluator must independently agree a quantitative policy before any evaluator release. Policy schema `asterion.control.speech-evaluation-policy/1`: language, intendedScope, developmentMaxWer, developmentMinCoverage, minimumSpeechCases, minimumSpeakers, minimumWorks, maximumWer, maximumCer, minimumCoverage, minimumNegativeCases, maximumNegativeFalseAcceptance, requiredNegativeCategories. No production numerical policy has been authorized. Adequate independent sample size, confidence intervals, task/domain and true negatives must be established; a small audiobook pilot cannot prove unrestricted conversation. Do not manufacture negatives or lower requirements after looking at held-out data.

```sh
python3 scripts/control_temporal_freeze.py --plan "$PLAN" --plan-sha256 "$(sha "$PLAN")" \
  --checkpoint "$CHECKPOINT" --manifest-sha256 "$(sha "$CHECKPOINT/manifest.json")" --learner "$LEARNER" \
  --policy "$POLICY" --policy-sha256 "$(sha "$POLICY")" \
  --development-report "$DEV_REPORT" --development-report-sha256 "$(sha "$DEV_REPORT")" \
  --output-dir "$PRIVATE/frozen-candidate"
```

Evaluator custody only: evaluator-plan schema `asterion.control.temporal-evaluator-plan/1` with frozenSha256, sealedIdentityManifest, sealedIdentityManifestSha256, and shards (manifest, permissions, manifestSha256, permissionsSha256). Pre-fit sealed identity manifest schema `asterion.control.temporal-evaluator-seal/1` binds dataset, datasetRevision, language, cases. The new public exclusions hash binds this exact sealed manifest; preserve the full old exclusions. See evaluator source for exact case field contract. Neither evaluator plan nor literal references may be opened by the fitting process.

```sh
python3 scripts/control_temporal_evaluate.py --freeze-dir "$FROZEN" --frozen-sha256 "$(sha "$FROZEN/frozen.json")" \
  --evaluator-plan "$EVAL_PLAN" --evaluator-plan-sha256 "$(sha "$EVAL_PLAN")" \
  --learner "$LEARNER" --output-dir "$EVAL_PRIVATE/results"
```

Report this as standalone native PCM evaluation, not automatic production admission or JNI qualification. The adapter does not provide complete real-world negative sources or French corpus rights/clock admission. No acceptance signing capability is included in the evaluator. Actual evaluator custody, not the mere existence of a script, establishes independence. Requalification after candidate changes requires newly sealed, unexposed evaluation material.

## 5. Dot integration ownership and production admission

Do not merge into Dot's integration or language branches from this campaign. Last verified heads: `dot/control-integration-20261212` = `e23e96d292dcd1ce04f41d523327f91621e472e6`; `dot/control-language-training-experiment-20261212` = `e70ca7809ae140da9951aef3d1ee856645c266fa`. Compare latest heads before integration. No path overlap against their changes from base was observed in the last verification.

Dot retains native host lifecycle, capture/permissions, queues, transport, device qualification and final integration. Review `voice/temporal_admission.rs` and narrow changes to NativeVoiceKernelEngine/NativeVoiceRuntime. Independently provision evaluator and revocation authority keys, policy digest and scope through authorized host configuration (not caller JSON or a public boolean); persist and verify signed monotonic revocation state and clock high water. Construct TrustPolicy::new, Registry::new, install exact inference bytes and signed Acceptance, select exact acceptance ID, initialize_host_registry. Signatures bind the record domain, NUL separator and existing Asterion canonical JSON; see source for exact schema and constraints. Use `control-speech-learn describe INFERENCE_PATH ARTIFACT_SHA256` for exact model binding. No runtime default root or approved model exists.

Only after actual qualification and owner authorization use NativeVoiceKernelEngine.forAcceptedModel with exact accepted identity, artifact and language. This route currently accepts original 16 kHz mono PCM only. Development observations and legacy candidate cannot become product Recognition. Test absence of trust, changed artifact, forged authority, wrong language/source profile, stale epochs, expired and revoked acceptance, replay, stop/restart, interrupted capture and synthesis. Coordinate revocation with action authorization and physical audio queues; checking a lease just before a dispatch is not an atomic rollback of already queued hardware output or a tool action. Do not claim physical echo/barge-in, microphone routing or audible playback from these source changes. Integrate and independently verify the selected Character voice, actual meaning/cognition and contextual response, native synthesis and authorized output; no new conversational or synthesis-intelligibility result exists.

## Release boundary

Source implementation: published, uncompiled. Mathematical/codec checks: limited local engineering evidence only. Executable native learning: unverified. English development and independent human competence: still failed at the historical checkpoint, /2 unmeasured. French: unqualified. Accepted model: absent. Product readiness: not achieved. Physical/device acceptance: outstanding. Preserve old artifact/receipts and existing successful qualification; do not activate recognition or mark completion. Continue from this exact branch rather than recreate the acoustic mechanisms.
