# Input-only PCM candidate evaluation

This harness passes original mono 16 kHz signed PCM16 samples through the production `NativeVoiceKernelEngine.input` Java/JNI path. It observes the unqualified acoustic candidate separately from `NativeVoiceRuntime.Recognition`. It does not fit, transcribe by another service, convert audio, synthesize or play speech, activate a microphone, or qualify human recognition.

Freeze the exact artifact, decoder configuration and native library before the independent evaluator supplies input cases. The evaluator keeps references and comparison code outside the JVM. The artifact and library must each have an explicit SHA-256 pin. A source/checkpoint identifier alone is not a byte pin.

## Input manifest

The only accepted top-level fields are `schema` and `cases`. Each case requires `id`, `wavPath`, `wavSha256`, and `language`; `truncated` is the only optional field and must be a Boolean. Unknown fields, including reference/transcript fields, duplicate keys, duplicate identifiers and nonfinite JSON values refuse before evaluation. The JVM independently validates its manifest too.

```json
{
  "schema": "asterion.control.pcm-candidate-input/1",
  "cases": [
    {
      "id": "opaque-case-001",
      "wavPath": "/absolute/private/path/original.wav",
      "wavSha256": "EXACT_LOWERCASE_64_HEX_SHA256",
      "language": "en",
      "truncated": false
    }
  ]
}
```

The harness accepts one original RIFF/WAVE PCM format-1 mono 16 kHz, 16-bit data chunk, at most 480,000 samples (30 seconds). It verifies the complete WAV hash before decoding little-endian samples. It preserves those sample values exactly and reports a separate little-endian PCM SHA-256. It ignores supported ancillary chunks without passing their contents to the engine. Unsupported codecs/profiles, malformed chunks, duplicate data, partial samples, wrong hashes or oversized input refuse. There is no resampling, normalization, channel mixing, trimming or zero padding.

## Run

```sh
python scripts/run_control_pcm_candidate_jni.py \
  --library /absolute/path/libcontrol_intelligence.so \
  --library-sha256 "$EVAL_LIBRARY_SHA256" \
  --json-jar /absolute/path/json-20240303.jar \
  --artifact /absolute/private/path/frozen-artifact.json \
  --artifact-sha256 "$EVAL_ARTIFACT_SHA256" \
  --manifest /absolute/private/path/input-only.json \
  --report /absolute/private/path/candidates.json \
  --receipt /absolute/path/corpus-text-free-execution.json
```

`--report` must be a fresh path outside every Git checkout. It is created with mode 0600 and contains all candidate and raw final-session observations. `--receipt` is optional and contains only source/artifact/library/input/output hashes, execution scope and counts grouped by declared language. It contains no hypotheses, reference text, case identifiers or error text. Standard output also excludes corpus content.

The default chunk size is 640 original samples; `--chunk-samples` can select 160–32,768. Chunks go into the actual `engine.input(id, firstSample, short[])` path with contiguous original sample offsets. The runner verifies native accepted/expected sample totals, zero clock gaps and absence of resampling. The native source rates and channels must remain 16 kHz/mono.

Omitting both artifact arguments exercises the unbound production constructor as an explicit control. In that mode the candidate remains absent and Recognition remains unacquired. Supplying only one artifact argument refuses.

## Private output

The schema is `asterion.control.pcm-candidate-jni/1`, with exact top-level `artifactSha256`, `librarySha256`, `inputManifestSha256`, `startedAtUtc`, and `completedAtUtc`. UTC start is recorded before the first JNI call. Each input case produces one row, preserving its identifier and declared language even when WAV admission or native profile admission refuses.

Each row has `outcome` (`completed` or `refused`), `candidate` (the complete final `candidateObservation`, or null), `error` (class/message, or null), `recognition`, `nativeSession`, sample counts/hashes, chunk clocks, and timing. A candidate final is `candidate.finalHypothesis`; a partial hypothesis is not a final transcript. A refusal must remain a scored observation, not disappear from the evaluation denominator. Reference text never enters this report from the input manifest because that input is forbidden.

`recognition.acquired`, `recognition.finalSegment` and `recognition.transcript` remain false, false and null for these unqualified candidates. Violating that fence makes the harness result fail. A completed row may still abstain. A declared-language/profile refusal is compatibility evidence, not evidence that the recognizer detected unsupported spoken language.

Timing distinguishes the first voice session in one JVM from subsequent sessions; the native library has already been loaded and inspected, and file-system caches are not reset. It records library loading, artifact-engine construction, WAV hashing/decoding, Java/JNI input calls, native `firstPartialMicros`, observed first partial, finish, close, and offline processing real-time factor. It does not claim microphone latency, real-time capture, Android startup, acoustic echo, barge-in, or device performance. Child-process peak memory covers compiler/JVM children, not isolated native memory.

The wrapper pins a private copy of the exact selected native library for each execution and rechecks Java/harness source hashes. The native build receipt is retained in the private result. The host needs an installed JDK compiler module, the existing JSON JAR and a compatible Linux native library; it downloads nothing.

## Harness qualification

`scripts/test_control_pcm_candidate_jni.py` checks the harness using only authored engineering PCM and the existing synthetic oscillator fitter. Its artifact and complete candidate outputs remain outside Git. This is separate from any independently held human evaluation; generated audio never qualifies human recognition.

```sh
python scripts/test_control_pcm_candidate_jni.py \
  --library /absolute/path/libcontrol_intelligence.so \
  --library-sha256 "$EVAL_LIBRARY_SHA256" \
  --json-jar /absolute/path/json-20240303.jar \
  --work /absolute/private/path/fresh-engineering-test-directory \
  --report /absolute/path/engineering-qualification.json
```

The recorded host test passed 33 Java admission/bit-preservation checks and 33 Python/actual-JNI checks against the native library built from `81992c4be40fcf81c7aa69fdeb4c85e97dbdfc60`, SHA-256 `a72436a690f87f28f0d6efc1b9c8c5d91ca8d5011955ec90005db1f8189b10d3`. It covered signed PCM16 extrema, WAV/profile/hash/chunk negatives, strict JSON/reference exclusion, fresh engineering symbol order, silence and truncation, language binding refusal, original contiguous sample clocks, first-partial timing, private report permissions and public output exclusion. There were zero human recordings. The sanitized receipt is `reports/control-completion/pcm-evaluator/engineering-qualification.json`.

Protocol, source-clock or Recognition-fence failures mark the harness result unsuccessful. Close failures also populate the row's error, retain a separate close error, and fail the harness. These are execution failures, not successful recognition abstentions.
