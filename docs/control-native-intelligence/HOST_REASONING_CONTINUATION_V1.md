# Control host continuation v1

This is the Control host contract for bounded grounded deduction, not a new
native reasoning architecture. Pro Campaign 01 can extend the native protocol
independently. The first compatible producer is the native implementation in
Control checkpoint 42 (`dbe1e5338e7bcc868d18c19aca43ca8e6aa51ec3`).

## Two receipts, different meanings

- The native `asterion.control.grounded-reasoning/1` result is either
  `checkpointed` or `complete`. A checkpoint has its native input digest and
  ordered derivations; proof replay and the query digest bind it to the native
  receipt. A checkpoint does not attest a fixed point, task completion,
  persistence, or success.
- The host `asterion.control.reasoning-continuation/1` envelope exists only
  under the admitted durable task's `checkpoint.continuation`. It carries
  `operation`, `taskId`, exact worker `attempt`, `requestSha256`, `queryDigest`,
  `completedWork`, and the original `kernelCheckpoint`. The request digest
  binds the task store's immutable request, not the invocation ID or transient
  device health. `completedWork` equals the count of verified derivations,
  not elapsed time, lifetime budget, or a percentage of the objective.

## Lifecycle

The host persists an advancing, unchanged-prefix proof with the same input
and query bindings before acknowledging continuation. On scheduling it uses
the original task and parameters plus the last accepted native checkpoint,
under fresh health and working-memory admission. A new invocation ID must not
be confused with a new objective. Individual slices may end at a round or
resource boundary; neither is a lifetime work ceiling.

Pause, cancellation, unavailable execution, and persistence failure are not
completion. A retained valid checkpoint is kept for authorized recovery.
Inconsistent proofs and zero progress are visible blockers rather than
permission to retry the same state repeatedly. At the pinned native revision,
counterfactual processing can return partial evidence but cannot resume its
branch reliably; the host reports that limitation without replaying the
first slice or treating it as success.

Exhaustion can happen before the first derivation. A recognized native
work or memory exhaustion receipt blocks the unfinished objective without
inventing a checkpoint or repeating the same grant. Invalid grant fields,
unsupported proof depth, and unknown error strings are not exhaustion
receipts. If an earlier slice was already sealed, its proof remains visible
and bound to the task. Control exposes Pause and Resume for genuine pending
continuations, not for returned results that have no resumable state.

An explicit durable Java `maximumWork` or `memory_bytes` is a per-slice
input, not a lifetime ceiling. The host accepts only exact positive JSON
integers representable by both supported JSON implementations (through
`Long.MAX_VALUE`), and rejects any value changed by copying the request.
The host reserves physical working memory independently, passing no more
than that reservation and no more than an explicit smaller native memory
grant. Further verified slices reuse the same pinned request and are not
charged against a lifetime quota.

Only a replay-verified fixed point, with no pending checkpoint and no
incomplete-round flag, can close this supported deduction objective. Progress
may not receive successful affective appraisal. A direct, unscheduled
checkpoint is shown as unfinished and is not described as durable.

## Integration boundary

Control owns task identity, admission, persistence, lifecycle and presentation.
Native code owns derivation replay and closure semantics. A changed native
checkpoint format, supported operation or resume semantics must be checked
explicitly and integrated with a new contract version when incompatible. A
host receipt alone does not establish independent competence qualification,
Android target execution or approval to replace the installed app.

For integration, the Dot branch adds the signed Character Knowledge
foreground renderer in `character.rs` and registers that module in
`native/control-intelligence/src/lib.rs`. Pro Campaign 01 has separate
native cognition and dispatch work touching that same module root.
Preserve both registrations and their distinct entry paths. Verify
continuation and Character JNI behavior against the same pinned build
before accepting any shared commit. This note is not a review or merge
approval for the Pro branch.
