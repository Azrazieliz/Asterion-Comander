# PNG JNI exact-source qualification correction

Use `identity-corrected-jni.json` for the PNG gate's qualified exact compiled-source association. The earlier `actual-jni.json` is preserved byte-for-byte, with its old library, image, RGBA and output hashes retained. Its association with source `83716bb727919183338894571379a51d2b5f4382` **is not accepted as exact compiled-source proof**: that association used the intended source checkout/build without an independent post-build actual-JNI identity gate. The reproduced shared-Cargo-target build-script defect can retain an earlier checkout's metadata while compiling changed source. Historical execution results are not retroactively relabelled.

## Corrective execution

The unchanged existing PNG runner was executed from the integration checkout against the already verified native library:

| Identity | Value |
|---|---|
| Clean native source | `f1a0b0aaa981e2d45186da936944422686533f7b` |
| Source tree | `9ea09b1d4c5fcedb513535f698a34ef377c2bc9c` |
| Library SHA-256 | `2fb704fdbaec59bb0a6187b02d371dfe2aa09c46155be1041ca027e19d827f18` |
| Native input digest, 103 files | `8cd23bb60593ad2af8d36a94df3a3033570185c51d151f9b13d90b9949c398f3` |
| No-audio JNI/CLI identity receipt SHA-256 | `1a936bcf072d7753759bf77e84dbaef71065c1477dc39fa6ecf6c29a274c9dc4` |

Actual JNI and CLI independently reported the expected source revision/tree, shared tree, clean state, complete native input digest and explicit source pin. The additive PNG receipt retains the relevant observed fields and the full identity receipt's hash. Every exercised production/harness file and retained PNG fixture was independently hash-compared with that exact source revision, before and after the gate as applicable.

**The same 31 JNI calls, eight images and 11 negative cases passed. These counts are nonadditive.** Every image's original PNG hash, independent RGBA hash and native reencoded output hash exactly matches the historical run. There were no new cases and no Rust codec test rerun.

The gate still establishes exact native decode/encode/transcode samples against independent Pillow decoding, the direct RGBA encode round trip, canonical byte-exact reencoding, supported metadata retention, malformed/unsupported/hash refusals and public/continuation denial. It does not establish Android compilation, device behavior, sensor capture, visual understanding or Character competence.

No Cargo build occurred and the shared native target was not mutated. No human audio, model, Character, or document evaluation was repeated. `identity-corrected-jni-raw.json` preserves the runner's complete new output; its recorded checkout is the **Java/test checkout observation**, not an inferred native compiled-source identity. `identity-corrected-jni.json` supplies the exact source association through the separately verified library identity.

## Reproduce after a qualified build

From a clean combined source checkout, use `scripts/with_control_native_identity.py` to wrap the existing native build command and run `scripts/verify_control_native_identity.py` against both the actual CLI and JNI library before qualification. Then execute:

```sh
python scripts/run_control_native_png.py \
  --library /absolute/path/libcontrol_intelligence.so \
  --json-jar /absolute/path/json-20240303.jar \
  --report /absolute/fresh/path/outside-checkout/png-jni.json
```

Keep the identity receipt, complete PNG output and their hashes together. A checkout SHA recorded by the test driver alone is not proof of the selected library's compiled source.
