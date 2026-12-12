# Native construction, source repair and continuation evidence

## Current qualified source correction

`source-binder-hygiene.json` is the current experiment and integrated replay.
`resolver_native-hygienic.generated.py` is its exact native-emitted source
artifact. The integrated `shared/asterion-files/asterion/owned/resolver_native.py`
has exactly those bytes:

`2eddaacba99a12fc9bbc65bf59deb97ec5233b5b2b3122c069aae78704e4bda2`

The immutable original source has SHA256
`57f5c34b2ef5fc74738335620a27bbb5d89117d6c0375852e1ea6dcf999dfe76`.
It is obtained independently with `git show`, using Control base
`dbe1e5338e7bcc868d18c19aca43ca8e6aa51ec3`. The same bytes occur in immutable
upstream `0fdb60ae13975f1c1f4b2d9d5e711a82123082fe`. Neither upstream reference
was changed. The actual integration correction and its attribution are recorded
in `native/control-intelligence/wp09-integration.json`.

The defect concerns real Python constructors for the existing WP09 language.
When a caller chose `index` as the item name, the original constructor also used
WP09's default `index` ordinal binding. The later ordinal binding hid the actual
selected item. The original runtime semantics were preserved; the constructor
source was corrected.

The native source scanner inspected all 24 original function definitions,
admitted 11 within its explicit source profile, left 13 unresolved, and found
the conditional binding hazards in `map_` and `filter_`. Native source transfer
then acquired the sibling constructor policy from pinned original
`knowledge_providers.py`, inferred the `body`/`predicate` interface correspondence,
and tested source replacements. Corpus selection, CPython syntax parsing and
the behavioral oracle were external development/verification work.

### A failed predecessor is retained

The first native candidate used a fixed alternative ordinal name. Its original
finite tests passed, but an independent caller-scope counterexample showed that
this name could capture an existing free variable. It was withdrawn and the
integration restored before the successor was qualified.

The historical material is retained in:

- `source-binder-repair-candidate-01.json` and `resolver_native-candidate-01.py`;
- `capture-counterexamples-candidate-01.json`;
- the historical `source-binder-repair.json` and `resolver_native.generated.py`.

Those historical artifacts do **not** describe the currently accepted source
and must not be reapplied. Their original observations were not rewritten as
successful observations of the successor.

### Successor mechanism and measured result

The added generic native hygiene mechanism constructs ordinary
`asterion.program/1` functions. It collects a conservative superset of the
original body's variable reads, treats constants and match patterns as opaque
data, and includes effective sibling binding names. It retains existing ordinal
semantics and only treats a changed explicit ordinal binding with the original
body retained. If the proposed ordinal would capture a read, it doubles a string
until its character length exceeds every excluded name. No reserved variable
namespace is assumed; empty strings, NUL-containing strings and Unicode names
remain valid. Name growth has no source-level iteration ceiling.

This hygiene algorithm and the general compiler machinery were **externally
developed native capabilities**. Native Control executed the construction,
acquired the resulting source production, revised retained search state,
rejected each predecessor on its new capture counterexample, selected the
successor, and emitted the exact Python source. Autonomous invention of the
hygiene algorithm is not claimed. Generic runtime boilerplate in the emitted
source is also explicitly attributed to compiler infrastructure.

The final experiment freezes the successor before generating its new evaluation
cases. It records:

| Observation | Executed result |
| --- | --- |
| Original fit observations retained | 8 |
| New capture observations used for refinement | 2 |
| Earlier qualification cases replayed as retention | 193 passed |
| New cases generated after candidate selection | 90 passed |
| Exact emitted-Python/native-continuation constructor agreement, followed by original-WP09 execution of the generated program | 293 passed |
| Actual `motion.verify.spatial-snapshot` coordinate-selection subtree | 5 contexts passed; 3 improve over the pinned original |

The 90 new cases contain 80 newly seeded cases and 10 separate edge cases. They
exercise caller captures, nested binders, empty and unusual variable names,
long Unicode names, opaque literal/pattern data and a real record field named
`pattern`. Seeds, exact inputs, expected outputs, observed outputs, candidate
digests and native execution receipts remain in the machine-readable evidence.
Python equality does not serve as the source-agreement predicate: serialized
JSON representations are compared so that booleans and integers stay distinct.

The generated source retains all 22 non-target original function definitions,
all non-function top-level statements and both original signatures. The two
return expressions call emitted private helpers. The compiler inserted 160
lines and 26 private function definitions; it added no imports. The larger
helper block is generated compiler output, not an externally supplied target
correction template.

## Independent execution and authority

Candidate programs see selected inputs only. Expected labels and caller
execution scope are kept in the evaluator's separate second-stage execution.
Acquired source lineage is carried through derived productions and candidate
training roots; this conservative dependency closure prevents an inherited
source root from being presented as an independent qualification root.

The evidence uses the controlled CLI process's `--host-continuation` authority.
This authority is outside candidate/request JSON. Checkpoint digests detect
corruption; they are not authentication and do not authorize a candidate to
resume, qualify or publish itself. Native receipts explicitly leave activation
and independent qualification authority with the trusted host.

`hygiene-legacy-executor-failure.json` and its raw `.log` preserve an actual
failed reference attempt: direct recursive constructor execution in the old
WP09 evaluator overflowed the default Rust test-thread stack and aborted.
No stack allowance was enlarged. **Original-WP09 constructor parity is not
qualified for this successor.** Production construction/search/evaluation uses
the explicit-stack native continuation engine. Constructor outputs were
independently checked against compiled Python in an isolated namespace, and
the generated collection programs still passed the unchanged original WP09
evaluator and independent expected behavior.

The admitted Python importer does not yet reimport all generated helper control
flow. The retained ordinary WP09 candidate program and exact emitted-source
correspondence are the available reconstruction source. Arbitrary Python
comprehension, general repository engineering, full spatial verification,
general self-evolution, frontier parity and Android/device qualification remain
unestablished.

## Continuation and physical work evidence

`continuation-workload.json` preserves the earlier measured run with its actual
historical kernel identity. `continuation-workload-host-authority.json` records
the separate replay using the recorded explicit host authority boundary and its
own binary identity. Neither artifact is relabeled as another binary's run.

The externally authored workload projects arrays into records, filters them and
folds the selected values. It executes 1,024, 4,096 and 8,192 deterministic
inputs against the original WP09 interpreter and an independent Python oracle.
Single-grant and renewed 2,048-step execution must agree on both result and
committed native work. Each renewed run restarts its actual kernel process after
three grants and restores the serialized state. Completion must release all
temporary collection handles.

The largest workload requires 211,362 committed steps across 104 grants. The
artifact records elapsed host time, process RSS/high-water observations,
checkpoint bytes and cumulative committed work. Repeated full JSON checkpoint
transport has substantial overhead; these are debug Linux-host observations,
not phone throughput or integrated-intelligence benchmarks. Failed indivisible
primitive attempts may consume physical work beyond committed-step receipts,
and unsupported legacy operations remain explicit blockers.

The differential suite in `tests/continuation_fidelity.rs` covers original-WP09
binding behavior, rational/byte/identity/linear primitives, lazy branches,
malformed source, explicit null pending/results, tracing, renewed resources,
interruption and a wider record pipeline. Engineering tests additionally check
scope identities, opaque pattern data, inherited-source isolation and generic
capture avoidance. The full native gate preceding this experiment passed 277 tests; that gate is
a regression result, not a general competence qualification.

## Reproduce from the repository root

```sh
cargo build --manifest-path native/control-intelligence/Cargo.toml --lib --bin control-kernel
python3 scripts/verify_control_wp09.py
python3 native/control-intelligence/verify_engineering_hygiene.py \
  --kernel native/control-intelligence/target/debug/control-kernel \
  --output /tmp/control-hygiene-replay.json \
  --candidate-source /tmp/resolver_native-hygienic.replayed.py \
  --prior-evidence native/control-intelligence/evidence/engineering/source-binder-repair-candidate-01.json \
  --replay-evidence native/control-intelligence/evidence/engineering/source-binder-hygiene.json \
  --require-integrated
python3 native/control-intelligence/verify_continuation_workload.py \
  --kernel native/control-intelligence/target/debug/control-kernel \
  --output /tmp/control-continuation-replay.json
```

The source experiment reads its baseline and donor corpus from the immutable
commit, writes a separate candidate artifact, and checks the integrated file
only when requested. It never silently treats the corrected file as its own
baseline and never applies a source change itself.
