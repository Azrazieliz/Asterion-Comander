# Pro Campaign 02 — shared explicit execution and durable runtime

## Implementation and authority

The existing Control explicit-frame interpreter now lives in the integrated WP09
source at `shared/asterion-files/native/src/native_program_continuation.rs`.
Control's `cognition::continuation::{start,resume,run}` delegates to it. This is
one implementation of the existing `asterion.program/1` control flow, not a
new universal program format or a model dependency.

The ordinary WP09 `native_program::execute` selects this same core before
execution for pure function programs entirely within its supported instruction
profile. Each function call, lexical binding, conditional, collection cursor
and operand is retained in explicit state. Function recursion no longer adds a
Rust interpreter stack frame in this profile. Primitive numerical, comparison,
ordering, text, identity and pattern behavior still executes in the existing
WP09 primitive implementation. The direct entry constructs fresh state; it
accepts no supplied continuation and grants no capability to file code.

The enclosing `Budget` remains active, including consumed work, branch
admission, logical evaluation depth, parent cancellation, transient memory and
final output admission. An intermediate primitive result is not counted as a
second public output. Failed primitive work remains settled. A program is not
retried with another engine after an execution failure. Effectful and
unsupported extension profiles keep their original evaluator; this change does
not assert elimination of every extension's internal recursion.

## Why the previous path was expensive

The continuation loop cloned the complete expression subtree on each visit,
cloned lexical maps for rollback and child frames, cloned the checkpoint JSON
before deserializing, and made redundant complete-state copies while sealing
and constructing replies. Its canonical state digest also walked the complete
state repeatedly. Repeated grants multiplied these costs even though the
actual source program and most bindings were immutable.

The shared core uses reference-counted immutable program/input trees and
copy-on-write lexical scopes, borrows syntax from the immutable source,
deserializes directly from the received state, moves completed checkpoint trees
into envelopes, and streams an exact ordered-JSON state seal without a second
canonical-state tree. The one-grant `run` path constructs live state directly
instead of serializing and immediately restoring its initial checkpoint.
Source and input identities are still independently checked when restoring a
checkpoint. No verification, cancellation, ownership or deletion gate is
removed. No live state is hidden in a global cache that could outlive source
revocation.

After the first measured comparison still showed full-snapshot costs dominating,
the next change releases each consumed collection item's payload after its
output or accumulator has committed. Its slot and cursor remain in place, so
indices, unvisited input and restart behavior are unchanged. Immutable original
input remains available and independently verified. Frame fields whose values
already have documented deserialization defaults are omitted from snapshots.
Required lexical-scope fields remain present, preserving version-3 readers.
This compacts self-contained snapshots; it does not introduce an external page
store, untracked cache or retained-source authorization exception.

A larger source-constructor experiment exposed another cost: admission walked
every immutable lexical value after every transition. Private scope objects now
cache the same conservative byte total at insertion and recompute it on restore.
Copy-on-write maps carry that total with their immutable bindings. The serialized
scope remains the original name-to-value object; cached numbers are neither
accepted from the host nor serialized as trusted memory claims.

## Continuation compatibility

The producer schema is `asterion.control.program-continuation/3`. Its envelope
records `digestEncoding: ordered-json-sha256/1`; the domain-separated SHA-256
covers the exact JSON state, including distinctions between canonically
equivalent Unicode strings. Tagged null slots preserve actual null results.

Existing version-2 canonical seals remain accepted and migrate on restore,
retaining committed work, completed children, collection cursors and exact
source/input identities. The old schema had no logical-depth field; migrated
frames start that additional accounting field at zero. This migration affects
only Control's renewable adapter: public direct WP09 execution always starts
fresh, and therefore enforces its complete logical-depth grant from the root.
Older producers cannot consume the new schema. New state requires the new
native library; this is not an installed-data migration or release.

Hashes still detect corruption and revision changes; they do not grant
continuation authority. The unchanged authenticated host route owns durable
snapshots. Public callers cannot gain that authority through request JSON.

## Renewal classification

A cancellation raised inside an indivisible primitive now reports interruption,
with no resource-renewal request. Fixed native extent/overflow/depth/profile
boundaries retain the checkpoint and explicitly declare
`policyBoundary.renewableByPrimitiveGrant:false`. They are not repeatedly retried
by doubling arbitrary allowances. Known work and memory admission failures
request only the affected resource. The native budget's exact consumed and
rejected request fields are parsed when available. Otherwise the response labels
adaptive growth explicitly: `requestedPrimitiveWork` or `requestedMemoryBytes`
is a proposed next grant, while `minimumMemoryBytes` is reserved for an observed
lower-bound calculation. The generic scheduler must still establish actual
physical availability and authority before admitting any request.

## Independent verification and measurement

`tests/shared_iterative_runtime.rs` addresses default-thread non-tail recursion,
logical depth and consumed-work enforcement, legacy migration, exact Unicode
tamper rejection, once-only effect execution and the original hygiene
constructor through the actual WP09 entry. Existing continuation fidelity and
host deletion/renewal tests remain applicable.

`verify_runtime_comparison.py` retrieves the exact original continuation source
from combined checkpoint `074041ed67a37b863f933ee4f23de3627674423e`, compiles it
verbatim beside the current adapter, and compares both against the same strict
primitive runtime, compiler and unchanged 1,024/4,096/8,192-item workload. It
retains all grant transitions, persists checkpoints through disk, restarts the
native process, verifies the independent Python result and compares committed
steps/native work. The experiment separates measured Python encoding/decoding,
request parsing, native operation, disk recovery and process-start costs where
observable. The optional `grant.profile` flag additionally reports current-core
step execution, state encoding/decoding, sealing, checkpoint/source verification
and restored-state validation with a host monotonic clock. These observations
are outside the computational seal and have no behavioral or proof authority.
The immutable old component retains its whole-operation timer, since its source
is compiled verbatim. Missing internal old-component measurements are not
invented. Encrypted application task-store I/O is qualified by the independent
host suites and is outside this isolated timer.

The comparison is of continuation components with one linked strict primitive
runtime, not two complete product revisions. The linked direct evaluator for
the pinned function-free workload is unchanged. Generated test scaffolding is
temporary and is removed by the harness. Exact binary and source digests appear
in the resulting report. Actual outcomes must be read from executed reports;
the existence of this harness is not evidence that an experiment passed.

All mechanisms and tests in this runtime lane were externally implemented.
Runtime efficiency and stack safety do not establish native algorithmic
invention, acquired language competence, complete automatic health-based resource
renewal, phone execution or frontier intelligence. Full snapshot transport,
storage-backed paging and broader extension continuation remain outstanding.

## Executed host gates

The latest corrective source passed **344 ordinary native tests across 27
targets**, followed by **three signed Character JNI tests** against the rebuilt
library `7f8eb1baa7108a9408dd243ec2c5d29bcec4d8c5a108417f43904019221921bd`.
This includes the added staged-observation strategy transition and the acquired
language mixed-yield generation regression. The source remained unchanged across
the complete serial gate; its fingerprint is
`64c742b17f7ee671b8075cc8685a9d2fb5159b786d884a4569817d558d4e844a`.

`reports/control-native-intelligence/pro02-corrective-native-suite-host.json`
records complete coverage and hashes of the component reports, current kernel
and library, build log, source manifest and fingerprint verifier. The ordered
758-file manifest is
`reports/control-native-intelligence/pro02-corrective-source-manifest.json`.
It records each relative path, byte size and SHA-256. The aggregate hashes each
UTF-8 relative path, a NUL byte, the complete raw file bytes, and another NUL byte.
Rust paths use POSIX path-component ordering; four manifest/build inputs follow
in the historical fixed order. The exact procedure is repository-backed in
`native/control-intelligence/verify_source_snapshot.py`; its `--revision` and
`--expected` options independently map a published Git commit to the tested
source without rebuilding it. This verifier also reproduced the original
334-test source fingerprint directly from the published `74467d1e` tree.

The shared explicit-frame evaluator is unchanged by these final Control-only
corrections. Performance reports retain their original measured binaries and
source boundary. These tests are Linux host and actual JNI results; no Android
device execution is implied.

### Preserved earlier gates

The completed ordinary native suite at source checkpoint
`74467d1e50a66f9941c4afff0e4ed3a0f7926ce9` passed **334 tests across 26 unit and
integration targets**. Source snapshots remained identical for the entire
serial run. This includes all 27 retained shared WP09 integration regressions,
11 continuation fidelity cases, four authority cases and nine shared runtime
cases. The three explicitly ignored signed Character cases were then invoked
separately against the same actual native library and all passed. These are
Linux host and actual JNI results; no Android device execution is implied.

The complete target counts, commands, executable/log hashes and source-snapshot
identity are in `reports/control-native-intelligence/pro02-native-suite-host.json`.
The signed Character replay is in
`reports/control-native-intelligence/pro02-final-character-jni-host.json`.
The source snapshot was committed after compilation: `baseCommit` identifies
the build's repository ancestry, while `testedSourceCommit` maps the tested
source bytes to the published checkpoint. It does not relabel the binary's
earlier build-revision or dirty-tree marker.

After the subsequent Control-only acquisition, scoped-search and language proof
corrections, the complete ordinary suite passed **342 tests across 27 targets**.
The three signed Character JNI cases also passed against the rebuilt library
`3ac39c6481db518b4a50c749e8e023c239bc4c56df9d4e380fd18fbdae36ef3a`.
The source snapshot remained
`95162c122e8206bf80b347a981acef9c3953d30ba0d8185a6c359d07e061b9ec`
through both disjoint serial target sets and the explicit JNI replay. The full
coverage and underlying report hashes are in
`reports/control-native-intelligence/pro02-post-review-native-suite-host.json`;
the actual Character output is in
`reports/control-native-intelligence/pro02-post-review-character-jni-host.json`.
This later gate does not relabel or replace the earlier measured binaries. The
shared explicit-frame evaluator is unchanged between these two source snapshots.

Intermediate failures were retained during correction: an engineering target
ran against a stale library after its test changed; the new hygiene regression
initially used the wrong candidate envelope; a relational language rule lost
dependency identity and later ordering; one Character launch lacked `javac` on
PATH. Final consistent-source replays passed the original assertions. No failed
output was substituted for an expected result.

## Measured runtime outcomes

The final measurements ran after the other native evaluation processes stopped.
Each row is one descriptive host trial, with the same program, inputs, 2,048-step
grants, primitive allowance, checkpoint fsync policy and actual process restart.
They are not statistical significance or phone-performance claims.

| Pinned input size | Pro01 component, one grant | Current, one grant | Pro01 component, renewed | Current, renewed |
|---|---:|---:|---:|---:|
| 1,024 | 0.305 s | 0.236 s | 0.560 s | 0.577 s |
| 4,096 | 1.226 s | 0.889 s | 4.630 s | 2.722 s |
| 8,192 | 2.815 s | 2.008 s | 15.973 s | 8.664 s |

The 8,192-item run preserves **104 grants, 211,362 committed transitions,
4,110,712 completed native work units and the independent result 25,305**.
Renewed execution takes 45.8% less elapsed time (1.84 times as fast). Its observed
process peak RSS falls from 77.55 MB to 73.25 MB. This is a material constant-cost
improvement, not removal of the architectural overhead: renewed execution is
still 51.6 times the current 0.168-second direct route in this trial. The smallest
renewed row is slightly slower, so the evidence does not establish uniform
speedup. Results are in `reports/control-native-intelligence/pro02-runtime-comparison-host.json`.

The current 8,192-item renewed run directly measures 1.890 seconds of step
execution, 0.793 seconds of state encoding/decoding, 2.308 seconds of state
sealing/checkpoint verification, 0.462 seconds of source verification and 0.829
seconds of native request parsing. Python transport encoding/decoding, disk
roundtrips and restart are separately recorded. The remaining transport timer
also contains reply wrapping/serialization, pipe transfer and scheduling; it is
not mislabeled as algorithm execution. Full snapshot transport and verification
still dominate enough of the total to justify future paged or incremental state.

The additional real workload is the original resolver's `request_program`
constructor, frozen as a 19-function native program before the compiler's new
liveness correction. It constructs 33,540 bytes of structured program output.
Both native results match an independently executed original CPython function
exactly, retain **20,479 transitions and 7,739,091 native work units**, and cross
ten physical grants with fsync and process restart. The earlier Pro02 binary
takes **82.506 seconds**, while the current runtime takes **5.613 seconds**:
14.70 times as fast, or 93.2% less elapsed time. Peak RSS remains approximately
189 MB; this is principally a computation-cost correction. The current native
step phase takes 2.092 seconds and checkpoint encoding/decoding takes 0.653
seconds. The cached lexical-size calculation avoids rescanning immutable trees
on every transition while preserving the previous conservative count for each
lexical scope.

This second comparison is between two recorded whole Control binaries, not the
Pro01-component experiment above. It deliberately excludes compiler liveness
improvements by executing the same frozen program. The fixture, original source
hash, independent oracle and reproducible harness are retained in
`native/control-intelligence/evidence/runtime/request_program-pre-liveness.json`,
`native/control-intelligence/verify_runtime_source_workload.py` and
`reports/control-native-intelligence/pro02-runtime-source-workload-host.json`.
The initial exploratory comparison, which overlapped another evaluation, remains
separately labeled in `pro02-runtime-comparison-initial-host.json`; it is not the
qualified timing basis.
