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
