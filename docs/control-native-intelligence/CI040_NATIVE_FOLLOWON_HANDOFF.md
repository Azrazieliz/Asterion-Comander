# Native voice campaign: follow-on checkpoint, 13 December 2026

**The tested result is partial native voice plus bounded native pixel geometry.**
CI-040 is still open: no acquired acoustic scoring artifact produces a human
transcript, synthesis intelligibility has not been independently established,
and no compatible authorized Character voice is available. The complete spoken
exchange and physical interruption milestone have not passed. The original
[voice checkpoint](CI040_NATIVE_VOICE_HANDOFF.md) remains an accurate earlier
snapshot; this document records the subsequent owner-authorized implementation.

## Exact source and publication

The verified integration base remains
`e23e96d292dcd1ce04f41d523327f91621e472e6`. The owner separately confirmed the
follow-on scope in `fd43500f4bd27199b58743892b66ff903db4beb4`; that concurrent
commit is preserved in the published history.

The combined native source was built clean at local
`63c3dcd8fb8ee2bb7a5527f96e418c2398c85456`. Its content-equivalent published
commit is **`0b01fcafe16237d16f77e1a9b543ae21d46aee18`**, with the exact same tree
`63fea500c6802133977da7d5ae0e5ccc7fb8fe84`. The tested library SHA-256 is
`41cbb06c492d2340ea85e201288793b71122b9c75a15d8f27e103b71a31b74db`.
The native executable SHA-256 is
`1ca8eba03371effdcf3e8c7ce46b65630b45a978e42c026a02b39d4802e69bba`.

The publication API supplies new commit metadata; it does not preserve local
build commit IDs. `reports/control-native-voice/publication-map.json` records
the exact mapping and tree checks. Every published update used an expected-head
guard and a fast-forward. There was no Dot merge or history rewrite.

| Slice | Local commit | Published content-equivalent commit |
| --- | --- | --- |
| Incremental RIFF/WAVE PCM16 codec | `62f71571` | `d1c076ec8415c7db75034bc7ac6f22313c439385` |
| Native pixel geometry, relationships and changes | `ae78a64b` | `1d9c73cd5cbf0fb0d5693e0a6a7124d8f6aae4e5` |
| Existing transient screen transport integration | `9c5614a8` | `0bf182589c509f6604591ab1144218de8f436ab0` |
| Actual native synthesis to streamed WAV | `6e0d9d36` | `37413a56aa1d000391aeebb71cc0ef061fbdd930` |
| Dedicated perception JNI and independent spatial fixtures | `63c3dcd8` | `0b01fcafe16237d16f77e1a9b543ae21d46aee18` |
| Actual product screen-context JNI harness | `b524f610` | `54dead6a13cc48b92ac9107299d7a21a03c326a3` |
| Reproducible native WAV exporter | `2dc451ca` | `22d8a12da7caec6ba7d46f6dabfcaaf30eb11082` |

## Native perception now connected to Control

The actual path is `ControlCognitionRuntime.observeScreen()` -> existing
`ControlScreenContext.observe()` -> borrowed JPEG decode ->
`NativeObservationTransport` -> dedicated `NativeControlKernel.callPerceptionHost`
-> native `perception.layout`. The existing immediate screen operation returns
the derived `native_observation`; no new capture UI, scheduler or permission
system was added. Durable screen-task admission remains unchanged.

Native code measures the border background, extracts contrast-supported
four-connected regions, maps their half-open bounds into original coordinates,
and computes spatial relationships and occupied bands. It answers bounded
`summary`, `at`, `above`, `below`, `left` and `right` questions with supporting
region IDs and boxes. A separate independently authored portrait layout and a
moved landscape component were verified. These are geometric interpretations;
the engine does not name objects, read text, or claim persistent object identity.
Existing privacy-filtered accessibility labels remain separately attributed.

The host samples at most 65,536 RGB pixels using rational cell centers. It checks
the existing capture generation and the original 2,500 ms freshness boundary
before and after computation, and validates every returned source clock,
dimension, schema and independently computed pixel digest. Publication repeats
reuse a detached derived result without refreshing old timestamps. Only the
immediately previous derived descriptor is supplied for comparison; raw rasters
and request arrays are released/cleared after processing. No raw image history
or action authority is introduced.

Uniform, low-contrast, inconsistent-border, fragmented and excessive-region
inputs abstain. Stale, future, revoked, malformed and substituted sources cannot
produce confident regions. Ambiguous correspondences and unlocalized pixel
changes remain explicit. Normal conversational and authenticated-continuation
dispatch cannot admit pixels; the dedicated entry enforces a 1 MiB pre-parse limit.

### Shared Java overlap with Dot

The Dot remote was rechecked at the integration base before edits. The only
additional shared host overlap is the existing `ControlScreenContext` decode
and result construction, plus the additive native JNI method. The former still
uses the original `CaptureService.Frame`, `observationSession()` and accessibility
filters. Runtime, scheduler, rendering, Nexus provider/permission ownership and
Android packaging are not duplicated.

## Native container interoperability and usable samples

The incremental codec handles exact classic PCM16 and supported
WAVEFORMATEXTENSIBLE PCM16 GUID/channel masks, arbitrary byte boundaries,
metadata padding/skipping, exact clocks, strict EOF and sticky cancellation.
Unknown codecs/versions, contradictory lengths and truncated containers fail.
Only finalization certifies a complete file; partial PCM is not a transcript.

`voice.synthesis.start` accepts `outputFormat: "wav_pcm16"`; default `"pcm16"`
preserves the Java playback path. `voice.synthesis.read` emits `wavBytes`,
`firstByte`, `firstSample`, `sampleCount` and `wavComplete`. The native plan
determines RIFF lengths. Stop retires the writer, clears active completion and
cannot finish an old partial container. Both languages decode bit-for-bit to
the original PCM path, including different read chunk sizes.

`scripts/export_native_voice_wav.py` produced the two committed files in
`reports/control-native-voice/samples/` through actual native generation and
native WAV encoding. Python's independent `wave` decoder verified each container
and exact sample extent. The exporter refuses overwrites and cleans its own
partial file on unsupported text or transport failure. It requires explicit
experimental selection and neither loads a Character voice nor captures audio.

The current signed K01 Character visitor uses verified-origin, computation-disabled
records. The real supplied fixtures have missing vocal evidence and empty voice
recording/mechanism roles. No positive Character voice or renderer synchronization
was fabricated; the owner-authorized compatibility alternative was implemented.

## Executed evidence and limits

Full receipts, hashes and measurements are in
`reports/control-native-voice/followon/`.

| Verification | Observed result | Boundary |
| --- | --- | --- |
| Combined targeted native suite | **132 tests passed**, 10 suites | Actual production Rust source; offline locked host build |
| Voice Java/JNI/runtime | **80 checks passed** | Actual native engine; controlled capture and timed PCM output sink |
| Independent spatial JNI questions | **29 checks passed** | Actual bridge/native code; root-authored inert RGB layouts |
| Existing screen-context/JPEG/JNI path | **54 checks passed** | Actual product screen-context and native code; Android framework boundary doubles |
| Observation transport | **89 checks passed** | Controlled native responses for failure/cancellation checks |
| Retained screen behavior | **34 cases passed** | Existing generated-JPEG host regression |
| English/French native WAV export | Both complete and independently decoded | Container/sample correctness, not intelligibility or physical playback |

The final voice JNI run generated first PCM in 17.156 ms initially, 3.730 ms for
changed English text, and 3.135 ms for French. Generation real-time factors were
0.0387, 0.0494 and 0.0318. The timed-sink Stop returned in 217 µs, held presentation
at 36 frames, dropped 3,164 queued frames and did not resume during 60 ms of
observation. These are host observations, not acoustic silence or real barge-in.

The first inert spatial question took 78.524 ms through the Java bridge. The
first generated-JPEG product summary took 161.005 ms. Neither measurement
establishes phone latency, battery use or broad visual competence. Compiler/JVM
peak RSS is explicitly labeled as such in receipts; it is not native-only memory.

JNI receipts correctly mark their working tree dirty because additional test
files were being authored independently. Exact executed source hashes are
retained; the native library itself was built clean at the pin above. Later
commits add harnesses, exporter and evidence without changing that native code.

## Reproduce the added gate

Use the already approved toolchain/cache and a separate target directory. Keep
`CARGO_INCREMENTAL=0` when reusing this run's build cache; a duplicate fingerprint
attempt without it was interrupted and is not counted as a passing build.

```sh
CARGO_INCREMENTAL=0 cargo test --offline --locked \
  --manifest-path native/control-intelligence/Cargo.toml -j 2 \
  --test voice_input --test voice_acoustics --test voice_decoder \
  --test voice_synthesis --test voice_resample --test voice_session \
  --test voice_wav_stream --test voice_container \
  --test native_perception --test perception_boundary
python scripts/run_control_native_perception_jni.py \
  --library /absolute/target/debug/libcontrol_intelligence.so \
  --json-jar /absolute/existing/json-20240303.jar
python scripts/run_control_screen_perception_jni.py \
  --library /absolute/target/debug/libcontrol_intelligence.so \
  --json-jar /absolute/existing/json-20240303.jar
python scripts/export_native_voice_wav.py \
  --kernel /absolute/target/debug/control-kernel --language en \
  --text 'The total is 137.' --output /tmp/new-native-English.wav --allow-experimental
```

The earlier voice handoff supplies the build, voice JNI and lifecycle commands.
No new dependency, model, font, voice asset, training audio, Android tooling,
signing, installation, release, private capture or user-data change was performed
for this follow-on slice. The immutable WP09 reference and protected language
benchmark remain untouched.

## Single next executable integration task

**Dot should adopt this Pro source into an isolated Control integration checkout
and connect its existing development audio acquisition/output lifecycle to
`NativeVoiceControl`, exercising Stop, permission revocation and device replacement
through the already approved platform tooling.** Reuse the native/host receipts
for unchanged source; test only the integration delta. Do not expose an incomplete
production replacement under Q62.

Native ASR still separately requires an authorized acquired acoustic-to-symbol
score producer at the existing log-Mel -> score-frame -> CTC boundary. Native
microphone dialogue must not claim recognition until a held-out licensed human
recording produces a correct transcript and silence/unsupported/truncated
negatives remain empty. Intelligibility, Character voice, physical echo-safe
barge-in, wake word, broad OCR/visual semantics and Samsung qualification remain
open; no waveform or host fixture substitutes for those results.
