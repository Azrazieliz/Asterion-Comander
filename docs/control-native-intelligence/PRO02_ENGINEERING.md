# Pro Campaign 02: native engineering source semantics

## Scope and attribution

This work extends Control's native engineering implementation while preserving the original WP09 program format and the original source-selection denominator. The source qualification starts from all 24 top-level functions in the original `asterion/owned/resolver_native.py` at `0fdb60ae13975f1c1f4b2d9d5e711a82123082fe`. Pro Campaign 01 admitted 11 and left 13 unresolved. A successful source import remains a bounded source-profile result, not a declaration of complete Python support or general repository understanding.

The Rust compiler, independent CPython evaluator, test cases and test scripts were externally authored during this campaign. Native Control performs semantic lowering, source dependency resolution, source emission, reimport, and execution of ordinary `asterion.program/1` programs. The compiler implementation itself is not a native invention. An emitted constructor may produce host-effect terms as data; construction does not execute those effects or confer authority to execute them.

## Executable semantic mechanisms

The Python frontend now lowers statement bodies into lexically scoped WP09 terms. Local assignments use fresh bindings; finite collection loops carry explicitly identified state; comprehensions maintain their lexical scopes; direct calls bind positional, keyword-only, variadic and keyword-capture parameters. Top-level owned functions can recurse through the shared native execution stack.

Locally constructed records can be updated while ownership is unaliased. Passing a value into another assignment conservatively revokes that ownership. Mutating a borrowed input or an escaped local record remains unsupported. This is necessary because silently copying an aliased object would change the program's behavior.

Python conditions use JSON-value truthiness, and `and`/`or` return the selected operand with short-circuit evaluation. Recursive equality handles Python's numeric equality across booleans, integers and finite numbers, and preserves raw Unicode string identity. Native canonical equality normalizes Unicode; the frontend therefore cannot use that operation directly for Python string equality. Negative array and string subscripts and Boolean index conversion have explicit lowering. Arbitrary-precision integers and nonfinite numbers remain outside the represented value profile.

Omitted `Ellipsis` defaults use an explicit `[present, value]` representation. The native `cognition.engineering.python.arguments` operation binds ordinary call arguments or formal values to this representation. No JSON value is reserved as a sentinel: an omitted argument, explicit null, and an actual array `[false, null]` are distinct. Source emission reconstructs the original Python default semantics, and reimport recognizes those semantics again.

A local helper function can be called within its defining lexical frame and sees current bindings from that frame. Escaping function values, recursive local closures, and calls requiring shared closure cells across another helper frame remain unsupported. The restriction prevents accidental dynamic scope when another helper shadows a captured name.

Source emission supports the required control-flow terms through ordinary Python helpers. Reimport treats a helper as a native intrinsic only after matching its exact source body and required helper dependencies. A familiar helper name alone grants no semantics. The earlier limited expression importer was removed so that one-expression functions receive the same truth, equality and indexing rules as statement bodies.

## Repository snapshots and linked execution

`cognition.engineering.repository.import` accepts exact source units, host-provided CPython module syntax, a repository identity and revision, and an entry module/symbol. Native linkage follows reached imports, relative imports, import aliases, module aliases, original literal globals, local lexical bindings and direct function calls. It returns an executable program and the exact reached source closure.

The snapshot digest covers every supplied unit, including unused units. A separate closure digest covers the reached units. Each source record retains its path, module identity and SHA-256. A changed unused unit therefore changes snapshot identity without pretending that the reached program changed. Repeated or shadowed module declarations require module-initialization semantics and are rejected; namespace collisions between distinct source modules are also checked explicitly.

The operation does not execute module initializers, authenticate the host's repository authorization, or independently authenticate the relationship between source bytes and supplied parser syntax. Missing used dependencies remain errors. Discovery, authorized capture, retention and parser provenance remain explicit host responsibilities. Unreached imports never cause ambient packages to execute.

## Evidence and retained failures

The first expanded-source run is retained in `native/control-intelligence/evidence/engineering/pro02-source-roundtrip-initial.json`. It admitted 21 of the original 24 functions, compared 210 supplied inputs across original CPython, original native execution, emitted CPython and reimported native execution, and passed all 210 executions, covering 202 distinct function/input pairs plus 8 repeated inputs. Another 285 historical generated-constructor executions passed, covering 96 distinct pairs plus 189 repetitions. Its binary SHA-256 is `1f265ab031d2d5c4f22df9b45590d68f3a43eb4c988d594b4103b69100230709`; the evidence explicitly distinguishes that development binary from later source changes.

The remaining functions in that first run were `get`, `request_program` and `normalize_catalog`. The first two motivated explicit omitted-default binding and local-helper lowering. `normalize_catalog` requires imported `deepcopy`, mutable nested aliases, dictionary methods, set semantics, generators and structured exceptions. Those mechanisms must preserve the original behavior; admission cannot be obtained by silently cloning aliased records or ignoring fault conditions.

The independent repository qualifier uses original `resolver_native.py`, `production_native.py` and `construction_native.py`, compares native constructed terms with CPython constructed terms, and executes the constructed terms against independent collection/type expectations. The expanded cross-module run passed all 96 executions (92 distinct entry/constructor-input/execution-input combinations and 4 repeated empty-flattening inputs) across `flat`, `kind_is`, `range_` and `all_`, with no failed cases or errors. `pro02-repository-roundtrip-expanded.json` records exact source units, reached symbols, snapshot/closure identities, inputs, outputs, program digests and execution steps. Its immutable development binary SHA-256 is `b0534810859b094bbf346dc679cebc599c9b83bb9666ff5aeba2883096ac6f25`. A subsequent native admission scan admitted 23 of the same 24 functions; only `normalize_catalog` remains unresolved. This admission result is recorded in `pro02-source-scan-expanded.json` and is not an execution claim. The first 230-case execution attempt was interrupted after exposing a large-constructor scaling cost, and its incomplete status, exact raw calls, generated source and checkpoints are retained in `pro02-source-scaling-initial.json` and the adjacent `pro02-request-program-initial-*` artifacts. One isolated original `request_program` execution did complete and matched CPython exactly in 20,479 native steps, but took 65.44 seconds during an explicitly overlapping development run. That incomplete attempt did not establish reimported execution or a full 230-case result; the completed later replay is reported below. The external qualifier now records each operation, persists completed cases and suspended native checkpoints, and freezes raw first-case calls before execution. General lexical continuation lifting was then added to release obsolete SSA object versions while preserving live old aliases and evaluation failures. The emitter computes explicit transitive input environments for those lifted helpers. The initial five emission failures from that change are retained separately; their tests were not weakened. An intermediate engineering gate passed all 17 tests; its broader Control unit gate passed 76, with 3 previously ignored tests still ignored. Later results are listed below.

## Completed expanded-source replay

`pro02-source-roundtrip-expanded.json` records the completed replay on executable SHA-256 `13819248806d204c7cc6dc630304f753c5f96f7fd08ab8b69cd473dad7898f28`. Adjacent `.calls.json.gz`, `.events.jsonl.gz` and `.checkpoint.json.gz` archives retain exact first-case native calls, operation receipts and the latest suspended checkpoint. The qualifier's original deterministic inputs are now conformance and regression cases; this replay is not a fresh generalization estimate.

| Measured scope | Result |
| --- | --- |
| Original source functions inspected | 24/24 |
| Native source profile admitted | 23/24; `normalize_catalog` remains explicit |
| Supplied original-function inputs | 240 total; 230 executed and 10 unsupported |
| Original CPython/native/emitted CPython/reimported-native equivalence | 230/230 executions passed; 222 distinct function/input pairs and 8 repeats |
| Historical generated-constructor retention | 285/285 executions passed; 96 distinct pairs and 189 repeats |
| Independent executable multi-module replay after liveness changes | 96/96 executions passed; 92 distinct pairs and 4 repeats |
| Exact source guard replay after liveness changes | 6/6 passed; 122 source files parse |
| Qualification errors | 0 |
| Frozen engineering regression gate | 18/18 passed |
| Broader targeted native gate | 78 passed |
| Historical checkpoint-3 ordinary native suite | 334/334 passed |

`pro02-repository-roundtrip-lifetime.json` and `pro02-perceptual-source-guard-lifetime.json` record the multi-module and guard replays on the same executable SHA-256. These repeated deterministic cases are conformance/regression evidence, not a fresh generalization estimate.

The full replay took 336.7 seconds including external journaling and concurrent suite work. This elapsed time is not a fair performance comparison. The runtime lane separately compares frozen identical raw workloads in a quiet process window. The completed source run includes all 10 `get` inputs (omitted defaults and actual JSON values) and all 10 complete `request_program` constructions and reimports. The remaining 10 inputs are retained as unsupported rather than being dropped from the supplied denominator. The original-function repetitions are the two Boolean `resolver_contract` inputs executed five times each. The historical corpus contains 48 distinct `map_` inputs and 48 distinct `filter_` inputs. Every recorded outcome remains present, and repeated execution is not counted as additional distinct evidence.

Lexical continuation lifting passes exactly the free variables needed by the remaining source statements into ordinary native tail calls. This releases obsolete record versions without skipping assignment evaluation or losing old values that remain reachable through an alias. Python emission carries each helper's transitive original-input dependencies explicitly. Separate tests verify alias retention and that an unused failing assignment still blocks. The first five emitter failures and their correction are preserved in `pro02-lifetime-lifting-initial-failure.json`.

## Actual source-derived scoped reconstruction

`verify_engineering_scoped_reuse.py` imports the original cross-module `flat` constructor, executes that native constructor and independently compares its returned program with CPython. It then asks native acquisition to extract components from that actual program with `retainWholePrograms=false`. The resulting grammar has six productions: fold, input `/rows`, empty-array constant, concat, accumulator variable and item variable. The fold body hole introduces `acc`, `flat_item` and `index`; three productions require those bindings. The original complete procedure is absent as a production.

Native construction receives that acquired grammar and three numeric fitting observations. It receives no independent labels, externally selected production derivation or seeded complete candidate. The existing scoped engine reconstructed the original fold/concat procedure after expanding 2,848 partial programs and executing 65 candidates, of which 64 were rejected. Twelve source-disjoint evaluation cases then passed, including empty rows, nulls, booleans, raw Unicode, nested arrays, objects and wider collections. Reusing a fit source root as independent evidence was rejected. The selected candidate is exactly the original procedure, so this is source-derived reconstruction and reuse, not algorithmic invention.

The initial attempt reached a 512 MiB logical memory boundary at 1,364 expanded nodes and 6,000 pending nodes. That attempt and its exact sealed checkpoint are retained as `pro02-scoped-reuse-memory-boundary.*`. A fresh process resumed the same checkpoint under a 2 GiB memory grant and a larger scheduling grant, preserving the previous rejections and advancing revisions 43 through 46 without restarting enumeration. The renewed portion completed in 29.87 seconds; the combined external driver time was 137.22 seconds and is not a controlled performance measurement. No further grant escalation was required.

`pro02-scoped-source-reuse.json` contains the exact grammar, initial search request, production derivation, candidate, independent cases and receipts. Its companion `.search-checkpoint.json.gz` retains the final native frontier, and the original and renewed qualifier source snapshots match their recorded SHA-256 values. The large frontier exposed a substantive scheduler deficiency despite the successful reconstruction. The correction and replays below retain this result and the earlier memory boundary.

`pack_engineering_evidence.py` archives raw calls, events and checkpoints with deterministic gzip (empty filename, modification time zero). `pro02-evidence-archives.json` records SHA-256 and byte sizes for both the original and archived forms. All 28 archives were decompressed and verified against their recorded original bytes: 109,619,947 original bytes are represented by 3,289,330 archive bytes. The expanded source report is now a readable summary/index: its exact original 6,914,564 bytes remain in `pro02-source-roundtrip-expanded.full.json.gz`, while the same-name JSON index preserves headline metadata, per-function counts, case identities, inputs and output digests. Its representation field and archive descriptor distinguish the index from the complete original report; no observed outcome was removed from retained evidence. The scoped qualifier transparently restores compressed checkpoints; it requires an explicit `--allow-kernel-migration` option when the binary changes and records both binary hashes while leaving checkpoint validation and frontier migration to native code.

## Scheduler correction and connected original-source acquisition

The revised scoped scheduler prioritizes a partial program by its existing production cost plus the number of distinct unfilled holes. Each hole needs at least one production, so this is a generic lower bound on completion cost. It does not use a target program or independent assessment labels and does not prune the frontier. Legacy checkpoints are opened and rekeyed natively; prior nodes, trials, seen terms and outcomes remain retained.

`pro02-scoped-scheduler-comparison.json` compares the actual original-source experiment on old executable `13819248806d204c7cc6dc630304f753c5f96f7fd08ab8b69cd473dad7898f28` and revised executable `a3740a54602e5adfc1aa8d4fb4b2e643f18f0f34c858c3214632ee16c50eaa93`. The source grammar, fitting observations, selected executable and independent case suite are exactly equal across the fresh runs.

| Deterministic work/result | Earlier ordering | Completion lower bound |
| --- | ---: | ---: |
| Partial programs expanded | 2,848 | 67 |
| Complete candidates executed | 65 | 65 |
| Complete candidates rejected | 64 | 64 |
| Native execution steps | 811 | 811 |
| Pending frontier at the selected candidate | 12,313 | 88 |
| Independently assessed inputs passed | 12/12 | 12/12 |
| Successful memory grant | 2 GiB after a retained 512 MiB boundary | 512 MiB from fresh acquisition |

These are deterministic operation and frontier counts. Other native gates overlapped these replays, so elapsed-time speedup is not claimed. The 12 assessment inputs are reused across the old, fresh, migrated and connected paths; they are 12 distinct inputs, not an additive total across reports.

`pro02-scoped-source-migration.json` restores the exact earlier 512 MiB boundary from its compressed artifact. A one-step native migration checkpoint verifies that every one of the 6,000 prior frontier nodes and every seen term remain present, while observations, previous execution count, rejection count and native step count are unchanged. The new priority profile then reaches the same candidate after only one additional partial expansion, for 1,365 cumulative expansions, and passes the same 12 assessment cases. The already accumulated frontier remains retained; the migration does not pretend to recover its prior memory cost by discarding it.

`pro02-connected-original-source.json` exercises the connected acquisition operations with the actual native output of the original cross-file `flat` constructor. The external source selector initially supplies only that program's actual input subtree, producing an operational source gap. After a native process restart, the full original constructed program is supplied as additional source. The controller detects its binding requirements and selects the existing scoped construction engine automatically. It preserves the earlier behavioral construction cursor exactly, acquires no complete-procedure production during construction, reconstructs the procedure, rejects leaked fitting evidence, passes all 12 independent cases, extracts reusable source only after assessment, and invalidates dependent competence when its original source root is retracted. No external complete candidate is supplied to construction, and the original procedure's presence in the acquired source remains explicit.

The historical `a3740a…` kernel passed the coordinated 138-test target gate, including 18 engineering round-trip tests and six scoped-acquisition regressions, before these actual-source replays. The larger campaign manifest records the remaining native and application gates separately.

The later corrective final-source suite passed 344 ordinary tests across 27 targets, with three existing ignored tests separately exercised and passed through the actual signed Character JNI path. `pro02-corrective-native-suite-host.json` pins that separate gate to source snapshot `64c742b17f7ee671b8075cc8685a9d2fb5159b786d884a4569817d558d4e844a`, kernel `222a56afccfa06db955a0137059834d7fc50020477fb77fc42ae4a00abc64efc` and library `7f8eb1baa7108a9408dd243ec2c5d29bcec4d8c5a108417f43904019221921bd`. The 230 original-source executions, 285 historical-constructor executions and scoped-source experiments retain their earlier recorded binary identities; this final test gate does not relabel them as reruns on the later binary.

## Narrow correction to the integrated WP09 source

The integrated `shared/asterion-files/asterion/owned/perceptual_native.py` contained a pre-existing unmatched call parenthesis in the streamed-region coverage guard. The externally authored correction adds one closing parenthesis; it is not labeled a native-discovered source repair. The upstream WP09 reference was not changed.

| Exact file state | SHA-256 |
| --- | --- |
| Before correction | `15159c145d2f88154df50dd57b201a957d41ea4b5ae09437f874a998c264fdc4` |
| After correction | `714afb51c01ded1aa92327c83878432471061de20e306425fba5c11aab8a4c50` |

`pro02-perceptual-source-guard.json` records that all 122 native Python source files parse and that the exact guard accepts valid synthetic source metadata and rejects five corruptions: source digest, source extent, completeness flag, missing region and reordered region. This is source-guard qualification, not pixel perception qualification. Whole-module import was not qualified because the optional external ML package stack is absent. The exact pure constructor closure and the guard's native execution were exercised without importing that stack.

The earlier guard checker incorrectly expected a terminal `failed` state for a rejected program predicate; the kernel correctly returned a structured `blocked` program result. That checker failure is retained in `pro02-perceptual-initial-checker-failure.json`. The corrected checker accepts only the expected program-blocker code and records the actual state and receipt. The native guard and its expected behavior were not weakened.
