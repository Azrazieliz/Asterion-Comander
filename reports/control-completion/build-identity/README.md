# Native build identity correction

## Observed defect and retained red evidence

The first held-out Java/JNI speech run loaded library
`a72436a690f87f28f0d6efc1b9c8c5d91ca8d5011955ec90005db1f8189b10d3`.
Its hash matched the freeze, but its live `foundation.inspect` stamp reported
`d1ce6d445ae9d438b69004500dbebe8e8e12ed9f`, not the intended compiled source
`81992c4be40fcf81c7aa69fdeb4c85e97dbdfc60`. That old source does not contain
the new sequence scorer. Qualification refused to compare references or publish
accuracy. The original freeze, bytes and unscored run are retained unchanged in
`../qualification/human-speech-jni-provenance-red.json` and adjacent receipts.

A dependency-free two-worktree experiment reproduced compilation of changed
Rust source while Cargo reused the earlier build-script stamp. Neither
`env!("CARGO_MANIFEST_DIR")` alone nor watching Cargo's generated manifest-dir
variable fixed it. The independent three-red/one-green experiment, exact logs,
and runnable probe are in `../build-identity-probe/`.

Historical behavioral receipts retain their executed file hashes and results.
An intended source revision attached to an affected old library is not verified
compilation provenance. In particular, do not relabel old `a72436...` JNI results
as the corrected build. The frozen fitting executable `dd3b3cfa...` retains its
bytes, live profile and self-report, but its pre-correction self-report alone
does not independently establish compilation provenance; see
`../../control-native-completion/human-acoustic-pilot/frozen-fit-identity-recheck.json`.

## Implemented correction

`scripts/with_control_native_identity.py` computes the actual clean checkout's
root, revision, full tree, shared-source tree and native input digest before an
existing build command. Five complete external pins are watched by `build.rs`:

- `ASTERION_CONTROL_SOURCE_ROOT`
- `ASTERION_CONTROL_SOURCE_REVISION`
- `ASTERION_CONTROL_SOURCE_TREE`
- `ASTERION_CONTROL_NATIVE_INPUTS_SHA256`
- `ASTERION_CONTROL_SOURCE_DIRTY`

The build script verifies every pin against the actual files; pins cannot
override observed provenance. Partial or wrong pins fail. A raw Cargo build
remains explicitly unpinned and cannot qualify held-out recognition. The wrapper
also refuses dirty source and any source change during the build. It adds no
toolchain, license, signing, packaging or device behavior.

The native digest schema is `asterion.control.native-inputs/1`: SHA-256 over the
UTF-8 schema followed by NUL, then lexically sorted relative paths and file
contents, each preceded by its unsigned 64-bit little-endian byte length. It
includes all Control Rust source, `build.rs`, manifests/lockfile, the WP09
integration receipt and the two owner/design documents compiled into the native
binary. Immutable shared machinery is separately pinned by its Git tree.

`scripts/verify_control_native_identity.py` separately invokes the actual CLI
and actual JNI library with `foundation.inspect`. No audio, model or transcript
is accepted. Both must match the clean checkout, all 103 input hashes and the
explicit-pin flag; source and artifact hashes are checked again afterward.

## Corrected host build and actual execution

| Item | Exact value |
| --- | --- |
| Local compiled source | `f1a0b0aaa981e2d45186da936944422686533f7b` |
| Source tree | `9ea09b1d4c5fcedb513535f698a34ef377c2bc9c` |
| Shared-source tree | `8b5b12bb2e7cd0ea59910c53cf0c6a84eff86cac` |
| 103-file native digest | `8cd23bb60593ad2af8d36a94df3a3033570185c51d151f9b13d90b9949c398f3` |
| JNI library | `2fb704fdbaec59bb0a6187b02d371dfe2aa09c46155be1041ca027e19d827f18` |
| Native executable | `0c244b39d5af9784c550c828358b1dc1960711f18ade0b05655179a4a3c88ee7` |
| No-audio identity receipt | `1a936bcf072d7753759bf77e84dbaef71065c1477dc39fa6ecf6c29a274c9dc4` |

The build output is retained in `pinned-build.log`; both
identity observations and every input hash are in `actual-cli-jni-green.json`.
Environment: Linux x86-64, Rust/Cargo 1.100.1, OpenJDK 21, existing dependencies,
offline locked build. This is a host native build, not an Android application
compile or physical-device result.

Only build identity and `foundation.inspect` metadata changed between the old
intended scorer source and this correction. The entire voice subtree remained
unchanged. An independently committed additive freeze preceded the corrective
human replay with the same model, decoder, thresholds, Java/harness files and
eight inputs. It added zero independent samples. The resulting three-original
English score failed: WER 31/31; CER 161/168; two abstentions and one incorrect
candidate. The failure is retained, and ordinary recognition stays unavailable.

The signed GLB motion, PNG and document gates were also repeated only to repair
source association. All original receipts remain intact. The same 79 motion
checks, 31 PNG calls/eight images and seven document layouts/48 transport checks
are nonadditive. No new native build, model fitting or human replay was done for
the image/document correction. Document comparison also verifies the original
manifest seal and exact complete case sets after its empty-directory false pass
was corrected. These are bounded source-association repairs, not larger
accuracy denominators.

## Reproduce the build and identity gate

From a clean source checkout, with the documented existing Rust and Java
dependencies and a fresh external output path:

```bash
python -B scripts/with_control_native_identity.py -- \
  cargo build --offline --locked --manifest-path native/control-intelligence/Cargo.toml \
  -j 1 --lib --bin control-kernel

python -B scripts/verify_control_native_identity.py \
  --kernel /absolute/target/debug/control-kernel \
  --library /absolute/target/debug/libcontrol_intelligence.so \
  --json-jar /absolute/deps/json-20240303.jar \
  --receipt /absolute/external-output/native-identity.json
```

Use the target directory selected for that build. A future checkout has its own
revision/tree and freshly computed expected identity; do not overwrite or reuse
the historical freeze to score a newly compiled library.
