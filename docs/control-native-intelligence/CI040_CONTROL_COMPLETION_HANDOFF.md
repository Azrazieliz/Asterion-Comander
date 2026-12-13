# Control completion campaign — integration and runnable handoff

## Product decision

The human transcription gate is **not passed**. A real, original native
acoustic-to-symbol producer, whole-utterance CTC fitter, artifact admission and
PCM-only Java/JNI evaluation now execute. The frozen English pilot is inaccurate
and stays `fitted_unaccepted`; ordinary recognition is unavailable by default.
Consequently human audio → transcript → grounded response → synthesized and
played output is still unavailable. This source checkpoint is not a finished
application, an Android build, a release or physical-device acceptance.

The isolated branch is `pro/control-completion-20261213`. Its preserved parent is
`c252be5c2d1b2ea899e6fccc714f4a948f25b64d` on
`pro/control-native-voice-20261213`. The original `0b01fcafe...` compiled source,
receipts, fixtures, grants and history remain intact. Owner addendum
`002701ec12f24a37ae6bcbccf5bfd87094381eb6` is retained in history and `AGENTS.md`.
Ordered published checkpoints and the local-source-to-published-tree mapping
are retained in `SOURCE_CHECKPOINTS.md` and the adjacent publication JSON.
Local and published commit IDs differ where the GitHub object API created the
commit; every published tree was required to equal its local tree before the
branch advanced, with an expected-head lease and without force.

Dot integration was checked live, rather than inferred from the old base. The
latest read-only audit is in `reports/control-completion/integration-audit/`.
The integration head was `e23e96d292dcd1ce04f41d523327f91621e472e6`; it is an
ancestor of the preserved voice source. The separate Dot language experiment
was also compared by changed paths. Dot's audio-host seam, language fixes, Work,
packaging and Nexus access remain its integration responsibilities. No merge to
Dot/main, WP09 change, Nexus provider change or device operation was performed.

## Human speech: exact result and minimum remaining work

The owner-authorized public CC BY 4.0 LibriSpeech acquisition used pinned
per-item sources, not earlier transport/listening fixtures. Fitting and
development were disjoint in speaker and source work; the independent evaluator
sealed three different test speakers and works before fitting. The source
adapter verified original FLAC 16 kHz/mono/PCM16 metadata, lossless decoded PCM
MD5 and exact sample extent. Corpus audio, literal references and hypotheses
remain outside Git. The learned model, attribution, source hashes and redacted
receipts are committed. The retrieval remained within the authorized 100 MiB
campaign ceiling; separate managed byte counters are not presented as an exact
combined browsing total.

The native producer uses causal log-Mel context, an original tanh network,
Unicode-scalar CTC scores and native forward/backward fitting over legal
monotonic paths. Whole-utterance text was never converted into invented uniform
20 ms frame labels. The raw-waveform phone model is not used as a substitute.
Front end, 16 kHz/320-sample score clock, vocabulary, original evidence, fitting
mechanism, model and decoder contract are bound by version and hash. Wrong
language, vocabulary, clock, hash or purpose is refused. This establishes an
executable mechanism; it is not independent human phonetic timing evidence.

| Partition | Scope | Final outcomes | Exact word errors | Exact character errors |
| --- | --- | --- | --- | --- |
| English development | 4 different-source utterances, native CLI PCM | 4 abstentions; 0 exact matches | 130/130 = 100%; S0/D130/I0 | 654/654 = 100%; S0/D654/I0 |
| English held-out | 3 original human recordings, actual Java/JNI PCM, 3 speakers/works | 2 abstentions, 1 incorrect final candidate; 0 exact matches | 31/31 = 100%; S1/D30/I0 | 161/168 = 95.833333%; S0/D161/I0 |
| French | No compatible original source/model admitted | Not executed | Unavailable | Unavailable |

Exact scoring preserves case, punctuation, whitespace characters and Unicode
scalars. Abstention on nonempty speech counts deletions. The held-out total is
13.220 seconds, not a population-wide quality estimate. The fitting pilot used
23 of 24 original sources, 3 speakers and 3 works, with 92 visits/368 native
updates under the predeclared four-epoch schedule. One original was explicitly
refused for a non-silent incomplete final frame; it was not trimmed or relabeled.
The frozen model is
`81fb725539093908663c79fc5d3298e340914944c439f840b89b1c86f8b0a735` at
`reports/control-native-completion/human-acoustic-pilot/english-sequence-candidate.json`.

Five prespecified controls reached their expected **final** disposition:
synthetic silence, synthetic noise, a controlled two-talker mixture, explicitly
cropped input, and English-model/French-declaration rejection. Silence and other
abstaining cases could still emit unqualified partial candidates; none acquired
`Recognition` authority. The mixture is not natural acoustic ambiguity, and the
language-binding negative is not genuine unsupported-language speech. No unique
reference was invented for mixed/cropped input. Zero-reference rates are null.

The English accuracy blocker is now acoustic quality and coverage, not missing
permission or a missing producer. There is also an explicit remaining production
code boundary: the implemented artifact path accepts only
`development_evaluation` candidates and always withholds product `Recognition`.
It does not implement a production accepted-model promotion transition. An
accurate candidate will still need that transition implemented and qualified
against its actual acceptance evidence, together with the real audio-host
binding. Ordinary recognition cannot be enabled by merely loading this model or
changing a setting. No weights, vocabulary, decoder or thresholds were changed
after held-out exposure. Further fitting must use a separate development plan
and a newly sealed independent evaluation; these three tested originals remain
excluded from fitting and tuning. The observed French per-item route provided
Ogg/Opus without the admitted original lossless source provenance, so no French
audio was downloaded or silently converted into this frozen contract. The next
French run needs an authorized compatible source/transcript collection with
independent speakers/works, or a separately implemented and verified source/front
end contract; no extra owner permission is needed for evidence already covered
by the existing addendum.

Detailed evidence and runnable acquisition/fitting commands:

- `CI040_HUMAN_UTTERANCE_PILOT.md`.
- `reports/control-completion/qualification/HUMAN_SPEECH_JNI_QUALIFICATION.md`.
- `reports/control-completion/qualification/human-speech-jni-score.json`.
- `reports/control-native-completion/human-acoustic-pilot/`.

## Build provenance: real red, correction and exact exercised source

The first held-out execution was rejected before reference comparison because
library `a72436...` reported stale `d1ce6d...` source metadata. An independent
two-worktree Cargo experiment reproduced changed source with a cached old
build-script stamp. Neither a compile-time manifest directory nor watching
Cargo's own manifest-dir variable corrected it. Complete externally watched
source pins, verified against actual files, did.

`with_control_native_identity.py` now supplies the clean checkout, revision,
tree, native-input digest and dirty state. `build.rs` refuses partial or false
pins. `verify_control_native_identity.py` separately checks CLI and actual JNI
with no audio/model/text input. Raw unpinned Cargo output is explicitly
unqualified. Historical receipts are preserved; intended-source associations
are not silently relabeled as corrected builds.

| Corrected execution pin | Value |
| --- | --- |
| Exact local native source | `f1a0b0aaa981e2d45186da936944422686533f7b` |
| Published equivalent, identical tree | `488c9cc763bf185cfb3fe83abe1e9d097cfcf2b3` |
| Source tree | `9ea09b1d4c5fcedb513535f698a34ef377c2bc9c` |
| 103-file native input digest | `8cd23bb60593ad2af8d36a94df3a3033570185c51d151f9b13d90b9949c398f3` |
| JNI library SHA-256 | `2fb704fdbaec59bb0a6187b02d371dfe2aa09c46155be1041ca027e19d827f18` |
| Native executable SHA-256 | `0c244b39d5af9784c550c828358b1dc1960711f18ade0b05655179a4a3c88ee7` |

An additive independent freeze preceded one necessary replay of the same model
and eight inputs. It added zero independent samples. The entire voice subtree
and all exercised Java/harness files were unchanged. The signed Character motion,
PNG and document gates also repeated only to repair source association, with the
same fixtures and nonadditive counts. Document comparison now additionally
requires the original fixture-manifest hash and complete, unchanged case sets;
its former empty-directory false pass is fixed with inert regression evidence.
See `reports/control-completion/build-identity/` and `build-identity-probe/`.
Later integration changes retain the exact exercised production input hashes;
the final audit records that comparison. New builds must generate their own
identity receipt, not reuse this historical freeze.

## Implemented and exercised product slices

| Slice | Implemented behavior | Evidence and explicit boundary |
| --- | --- | --- |
| Voice session and cancellation | Default unbound recognition; explicit development artifact binding; callback rejection cannot skip Stop/revoke/route cleanup; mute retires an in-flight turn; stale/wrong-language/null/truncated finals refuse | 11 independent controlled Java lifecycle cases; retained 117 host checks and 80 actual voice-JNI checks. Controlled text replies and synthetic score fixtures are not human speech acceptance. |
| Acoustic producer and fitting | Native aligned producer plus whole-utterance CTC producer, exact artifact/clock/evidence admission, bounded fitting route, separate input-only JNI evaluator | 46 full-native CTC/scorer/session tests including independent path enumeration and gradient checks; 59 synthetic actual-JNI scorer checks; failed real human qualification above. No outside pretrained intelligence. |
| Pixel document structure | Fresh source-linked ruled tables, rows/columns, rectangular merged cells, occupancy, native-coordinate cell query and annotation; stale/revoked/ambiguous inputs refuse | 7 independently authored layouts: 4 positives with 5 tables/29 cells, 3 abstentions; 48 actual-JNI transport checks. No OCR, header/label inference or accessibility-derived text in pixel results. |
| PNG interoperability | Real bounded PNG decode/encode/transcode, preserved supported metadata, exact straight RGBA samples, native hash and corruption/refusal checks | 19 extracted native codec tests; 31 actual-JNI calls; 8 images matched independent Pillow and round trips; 11 negative cases. Unsupported 16-bit, interlaced, animated or color-profile inputs refuse. |
| Signed Character motion | Plays the selected authored GLB clip on its source clock; atomically pairs 2D/3D views with same individual/revision/pose/time; Stop retains accepted pose; revoke/background clears; exact reserved handles close the pre-entry cancellation race | Corrected actual JNI passes retained signed synthetic fixture and same 79 motion/clock/lifecycle checks; 4 focused native reservation tests at the original stage. No actual Elysium asset, Character voice or signed contextual behavior policy was available. |
| Build identity and compatibility | Complete source pins plus independent CLI/JNI check; supplemental readelf gate for 9 required exported JNI contracts | Reproduced three stale-cache alternatives, then watched-pin green; wrong pins/dirty source refuse. Old voice library fails the new ABI surface. Host evidence only. |

Counts describe their individual suites and are not additive completion metrics.
Earlier extracted-module tests remain labeled separately from full native crate,
actual JNI, Android compilation and physical-device evidence. No sensor was
activated or external application controlled.

Generic native synthesis still emits streaming PCM and has technical transport
evidence. The independent audio-only evaluator could not consume the supplied
audio in this environment, so intelligibility remains unmeasured. Expected text
was not used as a substitute listening score. Generic synthesis is not Elysium's
voice. There was no qualified human-input end-to-end voice run, physical echo,
barge-in, microphone-route replacement or audible device playback measurement.

## Measured host performance

English held-out original sessions took 261.567, 366.016 and 116.028 ms for
3.505, 7.735 and 1.980 s of original audio respectively: processing RTF
0.074627, 0.047319 and 0.058600. First **unqualified candidate** observations
were 81.229, 52.461 and 49.601 ms, after the first 640 samples/40 ms of input.
These are Linux x86-64/OpenJDK 21/Rust-debug offline PCM measurements; caches were
not reset. The first session follows library inspection; subsequent sessions do
not establish mobile cold/warm startup.

Library load was 9.706 ms; the eight-case JVM process took 2.080 s. Peak
compiler/JVM-child RSS was 210,560 KiB, not isolated native or app memory.
Corrective signed-motion pre-entry close was 214,344 ns, a host signal
observation rather than render completion or physical cancellation latency.
Historical generic synthesis/host-sink timings retain their limited attribution
in their own receipts. No end-to-end human voice timing is claimed.

## Shared contracts Dot must integrate together

1. `NativeVoiceKernelEngine` keeps its default unbound constructor. The explicit
   artifact-plus-hash constructor is for development evaluation. Candidate
   observers validate session/epoch/purpose/hash and never grant `Recognition`.
   Preserve this fence when wiring Dot's actual audio host. The separately
   verified promotion of an accepted acoustic model to production Recognition
   remains unimplemented; this campaign does not make that transition implicit.
2. `voice.sequence.fit`/`profile` use dedicated `--acoustic-fit-host` requests up
   to 4 MiB. Live voice/JNI ingress remains 1 MiB and artifacts remain bounded.
   Sequence artifact schema is `asterion.control.acoustic-ctc-sequence/1`;
   aligned-statistics and raw-waveform/phone artifacts are different contracts.
3. `NativeObservationTransport` admits `table_summary`, one-based `cell` with
   zero-based `tableIndex`, and native-coordinate `cell_at`. Result
   `asterion.control.ruled-document/1` is additive to pixel-layout/1 and does not
   grant action authority or OCR competence.
4. `NativeControlKernel.callArtifactHost` and `--artifact-host` provide bounded
   PNG exchange through `asterion.control.artifact-request/1` (8 MiB request
   cap). Public/continuation routes do not inherit that capability.
5. Character projection now reserves an exact native handle before queuing;
   `reserveProjection()` / `releaseProjection(long)` and `renderSelected` must
   ship together. Java generation numbers are not native reservation handles.
   Old compiled libraries do not provide this ABI. Use the supplemental checker
   below before Dot packaging; its existing delivery scripts were not replaced.
6. Wrap any qualifying Cargo/native packaging invocation with
   `with_control_native_identity.py`, and verify actual output identity before
   scoring. The wrapper does not supply missing SDKs or accept licenses.

## Runnable host gates

Use a clean checkout, existing offline dependencies and fresh output paths
outside it. Keep outputs outside the checkout so source identity remains clean.
The exercised host has Rust/Cargo 1.100.1, Linux x86-64, Python 3.12,
OpenJDK 21 with compiler modules, JSON-java 20240303 and Pillow 13.0.0.

```bash
python -B scripts/with_control_native_identity.py -- \
  cargo build --offline --locked --manifest-path native/control-intelligence/Cargo.toml \
  -j 1 --lib --bin control-kernel
python -B scripts/verify_control_native_identity.py \
  --kernel /absolute/target/debug/control-kernel \
  --library /absolute/target/debug/libcontrol_intelligence.so \
  --json-jar /absolute/deps/json-20240303.jar \
  --receipt /absolute/external-output/native-identity.json
python -B scripts/with_control_native_identity.py -- \
  cargo test --offline --locked --manifest-path native/control-intelligence/Cargo.toml \
  -j 1 --test voice_sequence --test voice_sequence_independent \
  --test voice_sequence_boundary --test voice_scorer \
  --test voice_scorer_independent --test voice_session
python -B scripts/run_independent_voice_lifecycle.py \
  --report /absolute/external-output/voice-lifecycle.json
python -B tests/native_control/test_control_speech_score_identity.py -v
python -B tests/native_control/test_control_speech_acquisition.py -v
python -B tests/native_control/test_control_sequence_evidence.py -v
python -B tests/native_control/test_independent_table_checker.py
python -B scripts/check_control_completion_abi.py \
  --library /absolute/target/debug/libcontrol_intelligence.so \
  --sha256 ACTUAL_BUILT_LIBRARY_SHA256 --abi x86_64 \
  --receipt /absolute/external-output/native-abi.json
python -B scripts/run_control_native_png.py \
  --library /absolute/target/debug/libcontrol_intelligence.so \
  --json-jar /absolute/deps/json-20240303.jar \
  --report /absolute/external-output/png-jni.json
python -B tests/native_control/test_elysium_character.py \
  /absolute/target/debug/libcontrol_intelligence.so glb-channels \
  < reports/control-completion/character-motion/fixtures/signed-glb-channels.asterion
```

Replace path placeholders and the library hash with the actual new build;
do not reuse a historical binary hash. Native target defaults to
`native/control-intelligence/target` unless `CARGO_TARGET_DIR` is set. The exact
campaign environment paths are in the host-capability receipt. The corpus-free
cache regression and strict PCM-only human evaluator have their own runnable
handoffs/receipts.
No human reference is admitted by the JNI runner. A deliberate reproducibility
replay retains the same sample denominator and must use fresh output paths.

For document layout, regenerate the unchanged independent fixtures into a fresh
directory, pass only `inputs.json` to Java, then compare against the original
manifest pin. The manifest and all 14 sealed request/expected files reproduce
byte-for-byte. The generated wrapper has identical parsed values but a different
serialization from the historical wrapper; the checker verifies those values
and records the exact wrapper hash actually exercised.

```bash
python -B tests/native_control/author_table_evaluation.py \
  --output /absolute/external-output/table-fixtures
python -B scripts/run_control_document_jni.py \
  --library /absolute/target/debug/libcontrol_intelligence.so \
  --json-jar /absolute/deps/json-20240303.jar \
  --inputs /absolute/external-output/table-fixtures/inputs.json \
  --report /absolute/external-output/table-jni.json
python -B scripts/check_independent_table_evaluation.py \
  --fixtures /absolute/external-output/table-fixtures \
  --fixture-manifest-sha256 b562031efe62099df4ffa40478d4d6437bc1d4fed75bbc668fff18a78a62233f \
  --observations /absolute/external-output/table-jni.json \
  --report /absolute/external-output/table-comparison.json \
  --source-revision ACTUAL_VERIFIED_NATIVE_SOURCE_SHA \
  --scope 'Actual Java/JNI, inert sealed layout fixtures; no physical capture'
```

The corrected exact-source document run is retained in
`reports/control-completion/document-identity/`; its seven cases and 48 transport
checks are the same original checks, not additions to the accuracy denominator.
The checker itself has 12 inert admission regression methods, separate from
detector accuracy. PNG's exact-source replay is retained beside its unchanged
historical receipt. No new native build, model fitting or human replay was done
for either image/document correction.

## Android/product blockers and exact next build

The actual supported native build preflight passed source verification then
failed with `Installed JDK with javac and jar required for WP09 host SDK`.
This host has the Java compiler module but not those command-line tools. It
also lacks SDK 37, the required Android NDK tools/headers, Android Rust target,
Gradle, Vulkan compiler dependencies and the licensed QAIRT 2.50.40.260831
installation/owner acknowledgment required by the existing build contract.
No license was accepted and no path was silently disabled to manufacture a
build. Exact observations are in `qualification/host-capabilities.json`.

On an already provisioned approved build host, from a clean checkout:

```bash
python -B scripts/with_control_native_identity.py -- \
  python -B scripts/build_control_native.py /absolute/new/native-stage \
  --abis arm64-v8a --offline
ASTERION_CONTROL_NATIVE_DELIVERY_ROOT=/absolute/new/native-stage \
  gradle -p android :app:compileDebugJavaWithJavac --offline --no-daemon --console=plain
```

The second command is an application Java compile gate, not APK installation,
startup or physical acceptance. Package/startup validation of Chat/Elysium,
Work pause/restart, approved Library access and permissions still belongs to the
actual integrated candidate on an authorized nonproduction device. Physical
echo/barge-in and route behavior require that device. A real signed Elysium
Character/Voice asset and independent audio-only intelligibility evidence remain
missing. There is no production-phone action, signing change, release or CI job
in this campaign.
