# Pro 01 + Dot 79 integration handoff — 12 December 2026

**Development checkpoint; native build, cognition/reasoning JNI, Java and retained application tests passed; signed Character JNI retry pending.** This is an actual history-preserving integration, followed by source reconciliation and isolated verification. Do not equate historical Pro/Dot results with current execution. All CI-001–CI-059, Q01–Q64, C01–C15 and prior corrective obligations remain controlling.

## Immutable identities

| Object | Commit | Tree |
|---|---|---|
| Dot input | `93ba4b3f7d68c64cea1019770283c7e644752e0b` | `0850d5002603fd96e62b88530f1e8857607cdf9f` |
| Pro input | `ae002b20c8f695bf26f4b24371c0217c8e0ecd61` | `b26fb4ab1f3df012ce1091b2289ed38b403ae887` |
| Common ancestor | `dbe1e5338e7bcc868d18c19aca43ca8e6aa51ec3` | `d309ac340affa41336f5b64ab5e6c262f5b65a32` |
| Two-parent merge | `7152b30a909819d717460e669a35297e46bfc853` | `ef143954a9df6a46f0960dcd9e2c5794ed247de4` |
| Combined source checkpoint | `4bc8b1897d083db13902fe9e99870b0b0244e702` | `3b5c5280ebbf5612f8a3ed07ae3a31ac9fb1616d` |

The merge's ordered parents are exactly Dot input, then Pro input. The combined source descends from the merge. This handoff and evidence/register update are documentation-only descendants; their published commit/tree identities are determined from Git, not embedded self-referential hashes.

## Reconciled source

- `android/app/src/main/java/com/asterion/control/AssistantActivity.java`
- `android/app/src/main/java/com/asterion/control/ControlCognitionRuntime.java`
- `android/app/src/main/java/com/asterion/control/ControlCognitiveResult.java`
- `android/app/src/main/java/com/asterion/control/ControlCognitiveStore.java`
- `android/app/src/main/java/com/asterion/control/ControlCognitiveTasks.java`
- `native/control-intelligence/src/lib.rs`
- `tests/native_control/test_ControlRuntimeIntegration.py`

Both changesets were compared with the common ancestor. All 183 distinct changed paths are retained, with 7 overlaps resolved; no unexpected blob/mode discrepancies among 2,736 tracked leaf paths. Additional deliberate changes: `ControlNativeCognition.java` and the WP09 integration manifest. All 43 Pro evidence paths examined remain byte-identical by Git blob identity. Owner requirements/clarifications/campaign specification remain unchanged.

Runtime, memory and scheduling retain the grounded-reasoning proof path, fair admission/dispatch, native cognitive adapter, encrypted continuation ownership, explicit resource renewal and deletion fencing. The native adapter saves progressing quanta and returns them through the same scheduler instead of monopolizing a worker, with a separate host-owned pending cursor flag (not a Horn-proof envelope). A returned partial slice does not become a completed objective or a successful appraisal. Genuine resource blockers do not irreversibly block dependent tasks while awaiting a valid renewal. Source deletion tracks active-worker acknowledgements across repeated requests, and stale evidence references are rejected before durable result/checkpoint writes. Application landing Character Knowledge functionality and native conversation recovery are both retained.

One native crate has `character`, `cognition`, existing foundation/reasoning/evolution, rendering JNI, public dispatch, and a distinct authenticated continuation entry. The first combined native binary passed cognition, reasoning and renewal JNI; the Character JNI entry correctly rejected an inputless test invocation. Same-library signed Character fixture verification requires the corrected run below.

## WP09

All 1,666 reference files are present, 1,658 exactly match upstream blobs, 8 match the recorded explicit corrections, no missing/additional file. Combined corrected subtree equals Pro's `40631092f9c4e773e91b75d5c6307e0aa8b30c6e`. All eight integrated SHA-256 values were independently recomputed and matched. Native-generated resolver: `2eddaacba99a12fc9bbc65bf59deb97ec5233b5b2b3122c069aae78704e4bda2`. Original reference remains immutable; historical counterexamples and failed experiments retained.

## Actual verification at evidence capture

- Production Java: **164/164 compiled**, exit 0, javac 25.0.5.1 / language release 17, installed Android API 36 and exact dependency digests. The first dependency retrieval returned HTTP 429; the isolated retry succeeded. [Run 49009417896](https://github.com/Azrazieliz/Asterion-Comander/actions/runs/49009417896).
- Combined independent host regressions: **5 passed, 0 failed, 0 skipped** (runtime, encrypted store, paging, task/grounded continuation, character selection). Explicit single-worker cognitive-quantum host fixture passed with order cognitive, cognitive, cognitive, ordinary, cognitive; kernel double, not JNI. [Run 49009537037](https://github.com/Azrazieliz/Asterion-Comander/actions/runs/49009537037).
- Native Cargo and build: **290 passed, 0 failed, 3 ignored** across 24 targets; native shared library SHA-256 `18a7a9655c108940e4c704f91a2146db21255b2db208e6930c7ac64a02df8420`. Actual JNI: 93 retained-runtime/grounded reasoning, 73 cognitive continuation/deletion, 27 renewal checks (193 total). The direct character harness invocation failed because no signed K01 file was supplied on stdin; the corrected run uses the three retained Rust fixtures and the same built library for both cognition and character. [First run 49009338702](https://github.com/Azrazieliz/Asterion-Comander/actions/runs/49009338702); [corrected run 49009882184](https://github.com/Azrazieliz/Asterion-Comander/actions/runs/49009882184) in progress at capture.
- Retained application/browser/transfer/capture/voice/presence regression: **946 passed, 0 failed, 0 skipped**, one warning. [Run 49009625542](https://github.com/Azrazieliz/Asterion-Comander/actions/runs/49009625542).

Exact workflow revisions and logs are indexed in `PRO01_DOT79_INTEGRATION_EVIDENCE.json`. The verification-only workflows live on the isolated CI branch, not the combined development branch. Local environment lacks Rust/Cargo, SDK and runnable org.json; direct Git transport cannot resolve github.com. GitHub Actions checked out the pinned combined source and used isolated host execution. No new SDK license accepted, APK built, device executed, installation, signing or production state changed.

## Continuation and qualification boundary

1. Inspect the exact source checkpoint and corrected Character JNI run. Record completed results and the exact binary digest; if a regression fails, reproduce and correct it, then repeat against the new pinned source. In particular run native Cargo, retained runtime/cognition/renewal JNI, same-library character rendering and authored motion sampling, and retained application tests; do not promote on source checks alone.
2. Keep the existing owner authority and previous corrective register. Pro's 0/12 held-out original-corpus interpretations and 104-grant performance overhead remain unresolved; the scoped native-produced resolver does not establish general autonomous engineering. Historical Pro 277 native tests, 59/73/27 JNI assertions and four host suites retain their original source/binary identity.
3. Pro 02 should take the hardest fundamental intelligence obligations from Pro 01 handoff, only after confirming the combined development checkpoint and any subsequent verified correction. Dot continues product integration and qualification; do not fork competing continuations or replace the existing application.

No general intelligence, broad natural-language competence, frontier parity, complete Elysium, phone qualification or product release is claimed.
