# Automatic adaptive native resource renewal

The application enables automatic resource renewal in its durable task host.
Native computation still yields ordinary advancing quanta to the existing
scheduler. When it cannot advance, the host distinguishes actionable work or
memory admission from interruption, fixed native profiles, missing competence,
and missing evidence.

Renewal requires a retained authenticated replay-safe native continuation and an
explicit larger resource request from the native blocker. Exact retained-memory
minima remain distinct from adaptive memory-growth requests. The policy changes
only physical grant fields; the program, input, candidate, evidence, objective,
permissions and private native cursor remain unchanged. The receipt binds the
old cursor and records the old/resulting grants. There is no cumulative objective
allowance and no fixed number of permissible renewals.

The host reassesses fresh observed device memory, reserved memory, thermal state,
battery and normal scheduler admission. A physically impossible allocation
remains suspended with its cursor intact. Repeated health updates under the same
insufficient conditions do not execute the blocked quantum again. Resource
recovery retries admission automatically. Stale telemetry, absent actionable
native hints and a diagnosis that does not request an increased relevant grant
remain explicit investigation/admission states; the host does not repeatedly
retry unchanged zero-progress work. Fixed profile limits and interruption carry
no automatic primitive-grant renewal authority.

Manual physical renewal remains available. The reusable scheduler's automatic
policy is host-configurable; the production application enables it on every
construction, including encrypted-state reconstruction. This is independent of
the current model, a candidate's claimed status, and caller-supplied settings.

`ControlCognitiveAdaptiveResourcesTest` executed actual Rust JNI, production host
continuations, encrypted task state and the actual scheduler. Its 17 behavioral
checks passed: genuine memory admission failure; no retry under unchanged
physical denial; encrypted reconstruction with the exact native prefix; automatic
recovery on sufficient memory; retained/native result equality with fresh
execution; no completed-step replay; adaptive indivisible-primitive work;
retention of the native work accounting boundary; no missing-evidence retry;
and no revival after source deletion. The exact library and source fingerprints
are in `reports/control-native-intelligence/pro02-adaptive-resources-jni.json`.

Device telemetry in that test is supplied explicitly to exercise real scheduler
decisions. It is not a measurement of Android hardware. Native memory admission
is a conservative representation estimate rather than allocator peak RSS.
General algorithm selection, every unsupported primitive profile, and arbitrary
large-objective resource optimization remain separate implementation work.
