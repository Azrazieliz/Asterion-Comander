# Signed Character motion mechanism

This slice plays an explicitly selected motion clip from signed K01 model data. It does not supply an Elysium Character asset, a Character voice, an emotional policy, or a semantic context-to-motion mapping. The inspected repository contained signed **synthetic geometry** fixtures and explicit missing voice evidence; no authorized Elysium representation or signed context cues were found. Existing owner requirements, identity fields, native signature checks, and WP09 code remain unchanged.

## Behavior

After selecting a supported model clip, **Play motion** starts at that clip's actual source start time and ends at its source endpoint. A monotonic foreground clock maps elapsed nanoseconds onto the existing renderer's explicit 0–1000 phase contract. The source rig/GLB transformations drive the pixels. Camera turns remain independent of those transformations.

When two views are present, both are sampled at the same signed identity, revision, representation, clip, and source phase; the UI publishes their completed frames together. A failed view clears the pair rather than showing a partial update. Playback does not loop or resume automatically. **Stop motion** retains the last accepted pose and rejects pending callbacks. Revocation, clearing, or backgrounding ends playback and clears the document and views.

The current renderer still verifies and renders each pair sequentially. This campaign does not claim an Android frame rate or real-time animation performance. Host validation uses real JNI/native rendering and doubled Android services.

## Cancellation contract

`ElysiumCharacter.Projection` obtains an exact native reservation before queued work or its cancellation callback is exposed. `reserveProjection()` returns a process-unique handle that is separate from Java view epochs. Native entry requires that exact reservation to remain present and uncanceled. `releaseProjection(handle)` removes and stops it; the existing render guard keeps the single-flight allocation occupied until native work actually exits. An unrelated older reservation remains valid when a newer one is retired.

Reservations are bounded to 64 pending entries and explicitly released. Their identifiers increase monotonically and are never reissued after release. There is no global retirement floor and no unbounded cancellation tombstone set. The private `cancel(handle)` method accepts only a native reservation handle. Existing Java convenience `project(descriptor, request)` reserves and closes internally; the picker retains one reservation across its paired-view render or camera fallback.

The Character Java host and native library must be deployed together: the host now requires `reserveProjection()` and `releaseProjection(long)`, and native `renderSelected` requires a live reservation handle instead of a Java view epoch. A mixed old/new build refuses the unsupported path. The original source and compiled checkpoints remain historical evidence, not interchangeable runtime components.

The review counterexample was a Stop between the Java cancellation check and native registration. The original implementation could then begin new native work despite Stop. The correction registers first and makes both pre-entry and active cancellation sticky for that exact handle. Timer and worker rejection now end playback with an explicit unavailable state.

## Reproduction

Build the exact combined candidate's host library first. Use the same checkout for the Java sources and recorded source hashes. A current offline Rust cache, a JDK with the Java compiler module, and a Linux host with `/proc/self/fd` are required. No Android SDK, Android service, phone, sensor, cloud speech service, or external model is involved in this gate.

```sh
cargo build --offline --locked --manifest-path native/control-intelligence/Cargo.toml --lib
cargo test --offline --locked --manifest-path native/control-intelligence/Cargo.toml --lib projection_reservation_ -- --nocapture
CONTROL_CHARACTER_TEST_LIBRARY=/absolute/path/libcontrol_intelligence.so \
CONTROL_CHARACTER_FIXTURE_ARCHIVE=/absolute/path/signed-glb-channels.asterion \
cargo test --offline --locked --manifest-path native/control-intelligence/Cargo.toml \
  --lib character::tests::jni_projects_authored_glb_rotation_and_scale -- --ignored --nocapture
```

The last command constructs the existing synthetic GLB fixture with WP09's signed constructor and passes only its read-only descriptor to the real Java/JNI renderer. The GLB has source times 4, 5, and 6 seconds, changing X scale and Z rotation. The source and test signing seed are in `native/control-intelligence/src/character/tests.rs`; this is reproducible test provenance, not publisher or identity evidence for Elysium.

`CONTROL_CHARACTER_FIXTURE_ARCHIVE` retains the exact generated K01 bytes before Rust deletes its temporary directory. The harness prints the fixture and native library hashes and verifies the input bytes are unchanged after all reads. With a recorded fixture, the Java/JNI path can also be rerun directly:

```sh
python tests/native_control/test_elysium_character.py \
  /absolute/path/libcontrol_intelligence.so glb-channels \
  < reports/control-completion/character-motion/fixtures/signed-glb-channels.asterion
```

The clock-only gate is `python tests/native_control/test_elysium_character.py` without a library. Its result must not be reported as native rendering or Android acceptance. `clock-checkpoint.json` and `reservation-source-checkpoint.json` preserve those earlier source-stage boundaries; later qualification receipts record the exact executable tests separately.

## Recorded qualification

`actual-jni.json` and the adjacent full logs record the successful host run. The actual native library was built from combined source `c660473267708a6ef4f139871f2e3e630d973136`, with SHA-256 `8ea1143bad2a03057a2d058d7c55466175393be3dc37859ce1919d340519a919`. The four Character production source files exercised by the Java harness were independently hash-compared with that revision.

All four focused native reservation tests passed. The signed GLB JNI run passed its existing source-clock, changed-pixel and picker tests, plus 79 motion/clock/lifecycle assertions. Those 79 include the 11 clock assertions already reported at the source stage; they are not 79 additional independent environments. The retained 16,999-byte synthetic signed fixture has SHA-256 `d36beabc8b608103320229c4bef059968d3cc16c7f44585547696b7f23a9e370` and was byte-identical after the reads.

The host measured a 7,411 ns registry retirement while an active synthetic worker was held, and a 255,586 ns Java/JNI reservation close before controlled native entry. These are individual host signal observations. They are not measurements of Android Stop latency, expensive native parse/render completion, or physical interaction. No animation frame-rate, real-time factor, or memory-performance claim is made from these tests.

## Remaining acceptance

An actual authorized signed Character representation with supported authored motion is still required for Elysium asset and expression acceptance. Signed semantic cues are required before any context-driven behavior can be attributed to that Character. Character voice remains unavailable. Android compile/startup, actual rendering performance, lifecycle behavior on a supported device, and simultaneous physical manifestations are not established by this host fixture.
