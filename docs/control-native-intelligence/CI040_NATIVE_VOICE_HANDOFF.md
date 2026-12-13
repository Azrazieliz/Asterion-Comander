# CI-040 native voice: tested partial checkpoint, 13 December 2026

Subsequent executed native WAV/perception integration is recorded in
[the follow-on handoff](CI040_NATIVE_FOLLOWON_HANDOFF.md); this file preserves the
earlier voice checkpoint and its exact evidence.

**CI-040 and the first complete spoken exchange remain open.** This branch now
contains executed native PCM ingestion, acoustics, score decoding, original
experimental synthesis, rational resampling, and a real Java/JNI session and
playback lifecycle. Human recordings do **not** produce transcripts. Generated
speech has **not** passed independent intelligibility review. No Android build,
physical microphone/speaker, Character fidelity, wake word, or real echo-safe
barge-in is qualified.

## Source and adoption

- Branch: `pro/control-native-voice-20261213`.
- Verified available Control integration base and rechecked remote Dot head:
  `e23e96d292dcd1ce04f41d523327f91621e472e6` on
  `dot/control-integration-20261212`. Its parents are
  `5393aafe68665b4ef194aa2b9a58c4db18cee7e3` and
  `b15c7809e876ffa62273e59327c7d85066989dcc`.
- Final voice native build: clean local
  `6937ca7916a275c8c63aa5488fdc6fe62fad139d`. Actual JNI execution snapshot:
  `f8648acc2936d6d988658a92acb9a498a77e76f8`, tree
  `07aafdd5b77e798cebb401f3c52d35c1e22b5599`; its only subsequent difference
  from the native build is the confirmed owner `AGENTS.md`.
- Executed shared library SHA-256:
  `6fdcf47d925de714e0189c5752d06a80356e9824edf51370b4379f4f4bb8e548`.
- GitHub publication uses content-equivalent commits because the available
  authenticated API supplies commit metadata. Compare exact file/tree hashes,
  not local build SHA equality. The concurrent owner authorization commit
  `fd43500f4bd27199b58743892b66ff903db4beb4` was preserved; its follow-on scope
  was explicitly confirmed in chat. No force push, Dot merge, history rewrite,
  immutable WP09 modification, or protected 12-case benchmark change occurred.

Adopt the ordered Pro commits into an isolated integration worktree. The source
interfaces below are additive; keep the existing production path until the
missing speech competence and actual device lifecycle are qualified. Reverting
the Pro slices removes the added entry points without changing WP09 or signing.

## What executes

| Component | Implemented behavior | Evidence boundary |
| --- | --- | --- |
| Native input | PCM16/f32 validation, stereo downmix, exact source clocks, bounded framing, gaps, silence/activity, truncation, sticky cancellation | Audio ingestion/activity, not recognition |
| Native acoustics | DC removal, Hann window, FFT/power/log-Mel and spectral measurements | Independent DFT/reference vectors and licensed human recordings |
| Native decoder | Streaming best-path CTC scores, Unicode partial/final segments, language declarations, ambiguity/gap/truncation rejection | Supplied score vectors; no acoustic-to-symbol score producer |
| Native synthesis | Original EN/FR pronunciation/number rules and formant/consonant DSP, exact phoneme/sample timing, bounded chunks and cancellation | Experimental generic voice; strict unsupported words; no copied samples or outside speech service |
| Native resampling | Rational sample clocks, anti-aliasing, chunk invariance, declared omitted unsupported edge samples, gap reset and bounded memory | Actual 44.1 kHz human recording normalized through production JNI to 16 kHz; no edge zero-padding |
| Host lifecycle | Separate permission/mute/capture state, bounded queues, stale epoch rejection, single-use replies, capture/output failure handling, Stop/permission/device/replacement cancellation | Java host execution, controlled acquisition, timed instrumented PCM sink |
| Android adapters | Existing `VoiceNativeAssistant` dialogue bridge and PCM `AudioTrack` adapter | Source-only. Existing Android speech/TTS service is untouched and is not evidence for native competence |

## Interfaces shared with Dot

`NativeControlKernel.callVoiceHost(JSONObject)` is a package-private dedicated
JNI boundary. The ordinary native dispatcher exposes only voice inspection;
JSON flags and authenticated continuation calls cannot authorize voice sessions.
`control-kernel --voice-host` uses the same native entry for isolated host probes.

`voice.open` returns a unique handle/epoch. `voice.input.firstSample` remains the
original **per-channel source-rate** clock. Optional `targetSampleRate` enables
native conversion; the production Java adapter requests 16 kHz. Analysis clocks
and omitted resampling edge samples are reported separately. `voice.finish`
reports `transcript: null` and an explicit acquisition/activity status.

`voice.synthesis.start/read` is distinct from playback, requires explicit
`allowExperimental: true` and `asterion.experimental.formant`, and rejects
Character/speaker identity substitution. Reads contain exact `firstSample`,
sample format and phoneme timing. The Java runtime verifies every chunk's
contiguous sample clock before playback. Stop signals native cancellation before
waiting for workers, stops/flushes the sink, clears queued PCM, and rejects late
opens, replies, chunks and callback deliveries. Failed sink/capture teardown is
reported and cannot silently reopen a microphone or old utterance.

No shared scheduler, Nexus permission/provider, existing renderer, signing,
Android provisioning, or user data was changed for this checkpoint.

## Executed verification and performance

Machine-readable evidence is in `reports/control-native-voice/` with exact
source, fixture, library and dependency hashes. The native suite passed **82
tests**; the actual production JNI harness passed **80 checks**. The separate
controlled lifecycle suite passed **117 checks** and is deliberately not counted
as native speech recognition or physical output.

Actual JNI observations on this Linux x86-64 host:

- First generated PCM: 16.623 ms on the first synthesis request, 3.027 ms for
  changed unseen English text, 2.386 ms for French. Generation real-time factors
  0.0525, 0.0394 and 0.0382 respectively. These include the tested JSON/JNI
  exchanges; they are not device latency or intelligibility measurements.
- The runtime used the existing `foundation.evaluate` operation for `7 * 6 = 42`.
  The reply was an **authored sentence containing that computed result**, from
  explicit text input. It was not recognized speech or general dialogue.
- First PCM presented to the timed host sink: 8.241 ms. Stop returned in 140 µs,
  froze the sink at 34 presented frames, dropped 3,166 queued frames, and produced
  no resumption during the 60 ms observation window. This measures the test sink,
  not acoustic interruption-to-silence on hardware.
- Independently recorded 44.1 kHz English: 21,504 source frames -> 7,733 supported
  16 kHz samples, with 35 initial and 34 tail slots explicitly omitted. No padding,
  gap, or invented transcript. Processing: 64.040 ms in this JNI run.
- Native process probe: 0.305406 user + 0.070542 system CPU seconds and 59,072 KiB
  maximum RSS across its native subprocesses. JNI receipt's 204,372 KiB peak is
  across compiler/JVM children, **not** isolated native-engine memory.

English and French input provenance and licenses are retained in
`native/control-intelligence/tests/fixtures/voice/README.md`. The concatenated
EN/FR input is explicitly a synthetic test concatenation, not an independent
bilingual speaker recording. Silence, empty/truncated input, unknown language,
wrong voice identity, late callbacks, permission revocation, source gaps,
malformed PCM and stale sessions fail without inventing recognized text.

The independent listening endpoint reported that it could not accept audio.
Consequently it yielded no intelligibility score. Do not retry or train on those
sealed listening clips. The reproducible native probe emits three WAV files and
their hashes for later authorized human listening; changed text changes the
generated waveform, which alone is insufficient to establish understandable speech.

## Reproduce with already installed tooling

Use the existing Rust/Cargo toolchain and dependency cache; no acquisition is
part of these commands. This run used Rust/Cargo 1.100.1, a separate target
directory, `CARGO_INCREMENTAL=0`, and offline locked builds.

```sh
cargo test --offline --locked --manifest-path native/control-intelligence/Cargo.toml -j 2 \
  --test voice_input --test voice_acoustics --test voice_decoder \
  --test voice_synthesis --test voice_resample --test voice_session
cargo build --offline --locked --manifest-path native/control-intelligence/Cargo.toml -j 2 \
  --lib --bin control-kernel
python scripts/run_native_voice_host.py
python scripts/run_control_native_voice_jni.py \
  --library /absolute/target/debug/libcontrol_intelligence.so \
  --json-jar /absolute/existing/json-20240303.jar --report /tmp/voice-jni.json
python scripts/probe_native_voice.py \
  --kernel /absolute/target/debug/control-kernel --output /tmp/native-voice-samples
```

The generic JSON-java jar used for host verification has SHA-256
`3cf6cd6892e32e2b4c1c39e0f52f5248a2f5b37646fdfbb79a66b46b618414ed`.
It is a host test dependency, not a speech model or Android replacement. No
Android build command was executed; its required approved tooling was not
available to this run.

## Exact blockers and next executable voice task

The required **native acoustic-to-symbol scoring producer** and its authorized
acquired evidence are absent. `shared/asterion-files/asterion/owned/speech.py`
and `voice_native.py` require acquired acoustic-context/transcription assets;
the checked source provides no usable instance. A CTC decoder cannot manufacture
those scores from feature vectors. Independently verified synthesis
intelligibility and genuine compatible Character Voice Knowledge are also absent.

**Next executable task for Dot:** integrate one owner-authorized native acoustic
scoring implementation/artifact at the existing log-Mel -> score-frame -> CTC
boundary, and require a correct transcript from a separately held-out licensed
recording, with silence/unsupported/truncated negatives, before enabling the
native microphone conversation route. Do not replace it with a phrase lookup,
platform speech API, external model, or text supplied beside a recording.

The owner-confirmed follow-on perception/compatibility work proceeds separately
after this tested voice checkpoint; it does not change any of these voice claims.
