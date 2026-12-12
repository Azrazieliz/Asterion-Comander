# Native operational acquisition and host continuation

## Implemented behavior

`cognition.induction.start/resume/refine` builds ordinary strict WP09 programs
from typed productions acquired from original executable sources. It evaluates
compositions against attributed fitting observations. Candidate programs receive
only the actual input; expected outputs and the evaluator remain outside their
execution scope. Observationally equivalent terms share expansion, but tried
syntactic alternatives remain available when additional observations split their
behavior classes. This is finite observational equivalence, not a proof of
universal program equivalence.

Counterexamples extend the same sealed computation. Previous observations are
not executed again merely because fitting evidence grew. Adding a previously
missing function invalidates only cached observations with a direct or transitive
dependency on that function. Old source identity and provenance cannot be
replaced through refinement. A source deletion invalidates dependent derived
state. Exact repeated inputs with contradictory outputs are reported as a reason
to investigate missing variables, state, uncertainty or conflicting evidence.
Explicit numeric observation tolerances are supported; unprovided tolerances do
not silently change the equality criterion.

`cognition.acquire.*` connects source acquisition, behavioral construction,
alternative construction, experimental discrimination, fresh observations,
independent assessment and reusable procedure extraction. Additional sources can
resolve an actual construction gap without discarding the retained term archive.
Constructed programs can enter the existing scientific measurement engine through
`cognition.acquire.scientific_models`; hypotheses need not all be supplied as
finished programs by the caller. Proposed experimental inputs remain proposals;
predictions do not become measurements.

The connected controller selects between the existing behavioral composition
engine for closed direct-output terms and the scope-directed construction engine
for acquired lexical bindings or staged constructor observations. It examines
the actual grammar requirements and observation inventory. The same choice is
made when newly supplied observations introduce staged execution, using the
combined old and new inventory rather than the previous strategy alone.

A transition to scoped construction retains the earlier behavioral checkpoint
exactly and records why the strategy changed. It does not claim that the second
engine inherits the first engine's execution cache: the construction history
explicitly states that existing fit inputs may execute under the new strategy.
Additional source can extend a scoped grammar without new observations. Existing
production semantics, function bodies, original source digests and prior source
roots must remain present. Frozen fitting candidates and their completed output
rows remain retained; only newly supplied observations require their retesting.

One source-extension limitation remains explicit. The scoped engine rejects a
term with missing function definitions during closed-program admission, before
executing it. It does not archive every such inadmissible term for reactivation
when a later source supplies the missing function. Its report states that prior
rejected trials are not revisited. The behavioral engine's dependency-specific
cache invalidation is broader in this respect. Neither admission failure is
evidence that an executed scientific hypothesis was refuted.

Source discovery, physical experimental execution, broad scientific model
invention, independent proof of unrestricted behavior, and autonomous acquisition
across every modality remain open.

## Actual application integration

The encrypted task host accepts fresh acquisition evidence through
`work.acquire.advance` with an existing task `id` and an `advance` object. The
actions are `sources`, `observe`, `assess`, `alternative`, `experiment`,
`scientific_models`, and `reuse`. Their fields are stage-specific. The host
retrieves the retained private native cursor; callers cannot replace it, replace
the frozen candidate, grant execution authority, change an objective, or turn a
protected assessment into fitting evidence. The application adds its transitive
source/record dependency closure to new evidence. Normal task ownership,
device admission, cancellation and deletion continue to apply.

For example, `{"operation":"work.acquire.advance","id":"existing-task",
"advance":{"action":"assess","cases":[...]}}` assesses the previously frozen
candidate. It does not construct an assessment candidate from the expected
answers. `reuse` acquires actual source productions from a successfully assessed
candidate and retains its fitting and assessment lineage. It is dependent task
state, not an independently authorized permanent Knowledge file or source
activation. A finite accepted computation is not declared completion of a
broader intelligence objective.

## Executed evidence

The native behavioral tests construct a new composition, check it on disjoint
observations, distinguish observational aliases with a counterexample, preserve
results across different grants, reject tampered/public cursors, and invalidate
source-dependent state. The added-function regression verifies that a genuine
execution gap changes only when its missing source becomes available.

The actual application/JNI test independently traverses: missing source -> fresh
source acquired into the encrypted application store -> construction -> frozen
candidate -> reconstructed application/store/task objects -> disjoint assessment
-> source production reuse -> source-dependent deletion. Its 13 behavioral
checks first passed against the development binary identified in
`reports/control-native-intelligence/pro02-intellectual-acquisition-jni.json`.
Android services and KeyStore are explicit host doubles. The observed relations
are computational regression evidence, not physical scientific measurements.

The final corrective native source at
`8739ff88c7763cf4545ef5fde1c3c4428c99944d` passed 344 ordinary tests, including
seven scoped-acquisition regressions, plus three signed Character JNI cases.
The final application replay uses native library SHA-256
`7f8eb1baa7108a9408dd243ec2c5d29bcec4d8c5a108417f43904019221921bd`.
All five actual-JNI harnesses pass 223 assertions in
`reports/control-native-intelligence/pro02-corrective-host-jni-gate.json`,
including the 13-check connected acquisition trace and 17-check automatic
resource-renewal trace. The other 193 assertions preserve the existing runtime,
continuation and physical-renewal contracts. These are host observations with
explicit Android service doubles; no phone deployment or device acceptance is
implied. The earlier development trace remains retained with its own identity.

Generic algorithms, runtime, host, grammar machinery and verification apparatus
are externally developed. Native authorship in this lane is the actual typed
composition and behavior-dependent resulting procedure. Novelty is not inferred
from successful search: the novel-composition regression builds a procedure absent
from its original arithmetic sources, while the source-gap/application fixture
deliberately supplies a missing addition procedure and tests integration and
provenance rather than algorithmic invention. No external language model supplies
the native search answer. Finite tests do not establish general invention,
general understanding, autonomous engineering or device qualification.
