# Shared-target build identity counterexample

This independent probe reproduced a stale build-stamp defect without accessing human audio, model artifacts, held-out hypotheses, references, or production source edits. Every Git revision in `qualification.json`'s probe results identifies a **disposable tiny test repository**, not an Asterion Control commit.

The original fixture is byte-identical to `native/control-intelligence/build.rs` at preserved Control source `c252be5c2d1b2ea899e6fccc714f4a948f25b64d`. A dependency-free Rust program prints its own compiled body marker alongside the environment stamp emitted by that build script. Two isolated Git worktrees share only a disposable Cargo target directory.

## Observed red and green results

On Rust 1.100.1 / Cargo 1.100.1, the original script can remain cached after switching worktrees. The next worktree's changed Rust body compiles while `CONTROL_BUILD_REVISION` and `CONTROL_BUILD_DIRTY` retain the preceding worktree's values. The retained verbose Cargo log shows that only `src/main.rs` invalidated, with no build-script rerun. This establishes a metadata mismatch; it does not imply a recognizer result, model parameter, or corpus partition changed.

The same defect reproduced with each of these isolated proposed changes:

- `env!("CARGO_MANIFEST_DIR")` in the build script. The generated dependency file records the earlier manifest path, but this Cargo still reused the script across worktrees.
- `cargo:rerun-if-env-changed=CARGO_MANIFEST_DIR` while retaining the runtime manifest read. Cargo-generated variables did not provide the required external invalidation in this test.

The tested green mechanism uses the runtime manifest directory plus complete **externally supplied, watched pins** for the selected checkout root, actual Git revision, source digest and dirty state. The probe recomputes each value and refuses an override that differs. Its digest covers one synthetic Rust input so the Cargo invalidation mechanism can be isolated; the production fix's complete source digest and actual JNI/CLI metadata are qualified separately.

The externally watched pin fixture passed all of these conditions:

- A stable worktree A cache followed by changed/committed B source reports B's actual revision and actual source digest.
- Uncommitted B source with the same HEAD changes the emitted digest and reports `dirty=true`.
- The qualification wrapper refuses dirty source before invoking Cargo.
- Wrong expected revision, wrong checkout root and wrong source digest each refuse, and the compiled test program does not run.
- Raw Cargo with no pins reports `pinned=false`; it does not acquire qualification.

The probe sets `GIT_OPTIONAL_LOCKS=0` to keep read-only status checks from refreshing the watched Git index and accidentally masking the stale-cache condition. Earlier exploratory runs also reproduced the original bug with the default Git setting after the index had stabilized. No file timestamps were forged.

## Reproduce

```sh
python scripts/test_control_build_identity_worktrees.py \
  --work /absolute/fresh/path/build-identity-probe \
  --report /absolute/fresh/path/build-identity-probe.json
```

An existing Rust/Cargo toolchain, Git and `sha256sum` are required. The fixture has no Rust dependencies, runs offline, uses an isolated target and never modifies a production checkout. It writes its synthetic repositories and verbose logs only into the explicit fresh work directory. All results, script/fixture hashes, toolchain versions and the exact command exercised here are retained in `qualification.json`; decisive raw logs are adjacent.

This receipt supports the build-identity repair. It does not repair or rewrite earlier receipts. An actual library must still pass the production post-build JNI/CLI identity verifier before any identity-dependent qualification replay, with the original library, freeze and results preserved separately.
