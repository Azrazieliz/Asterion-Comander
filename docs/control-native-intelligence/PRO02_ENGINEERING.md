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

The first expanded-source run is retained in `native/control-intelligence/evidence/engineering/pro02-source-roundtrip-initial.json`. It admitted 21 of the original 24 functions, compared 210 supplied inputs across original CPython, original native execution, emitted CPython and reimported native execution, and passed all 210. Another 285 historical generated-constructor cases passed. Its binary SHA-256 is `1f265ab031d2d5c4f22df9b45590d68f3a43eb4c988d594b4103b69100230709`; the evidence explicitly distinguishes that development binary from later source changes.

The remaining functions in that first run were `get`, `request_program` and `normalize_catalog`. The first two motivated explicit omitted-default binding and local-helper lowering. `normalize_catalog` requires imported `deepcopy`, mutable nested aliases, dictionary methods, set semantics, generators and structured exceptions. Those mechanisms must preserve the original behavior; admission cannot be obtained by silently cloning aliased records or ignoring fault conditions.

The independent repository qualifier uses original `resolver_native.py`, `production_native.py` and `construction_native.py`, compares native constructed terms with CPython constructed terms, and executes the constructed terms against independent collection/type expectations. The expanded cross-module run passed all 96 cases across `flat`, `kind_is`, `range_` and `all_`, with no failed cases or errors. `pro02-repository-roundtrip-expanded.json` records exact source units, reached symbols, snapshot/closure identities, inputs, outputs, program digests and execution steps. Its immutable development binary SHA-256 is `b0534810859b094bbf346dc679cebc599c9b83bb9666ff5aeba2883096ac6f25`. A subsequent native admission scan admitted 23 of the same 24 functions; only `normalize_catalog` remains unresolved. This admission result is recorded in `pro02-source-scan-expanded.json` and is not an execution claim. The first 230-case execution attempt was interrupted after exposing a large-constructor scaling cost, and its incomplete status, exact raw calls, generated source and checkpoints are retained in `pro02-source-scaling-initial.json` and the adjacent `pro02-request-program-initial-*` artifacts. One isolated original `request_program` execution did complete and matched CPython exactly in 20,479 native steps, but took 65.44 seconds during an explicitly overlapping development run. Reimported execution and the full 230-case result were not claimed. The external qualifier now records each operation, persists completed cases and suspended native checkpoints, and freezes raw first-case calls before execution. General lexical continuation lifting is being qualified to release obsolete SSA object versions while preserving live old aliases and evaluation failures. The emitter computes explicit transitive input environments for those lifted helpers. The initial five emission failures from that change are retained separately; their tests were not weakened. The frozen engineering gate passed all 17 tests; the broader Control unit gate passed 76, with 3 previously ignored tests still ignored.

## Narrow correction to the integrated WP09 source

The integrated `shared/asterion-files/asterion/owned/perceptual_native.py` contained a pre-existing unmatched call parenthesis in the streamed-region coverage guard. The externally authored correction adds one closing parenthesis; it is not labeled a native-discovered source repair. The upstream WP09 reference was not changed.

| Exact file state | SHA-256 |
| --- | --- |
| Before correction | `15159c145d2f88154df50dd57b201a957d41ea4b5ae09437f874a998c264fdc4` |
| After correction | `714afb51c01ded1aa92327c83878432471061de20e306425fba5c11aab8a4c50` |

`pro02-perceptual-source-guard.json` records that all 122 native Python source files parse and that the exact guard accepts valid synthetic source metadata and rejects five corruptions: source digest, source extent, completeness flag, missing region and reordered region. This is source-guard qualification, not pixel perception qualification. Whole-module import was not qualified because the optional external ML package stack is absent. The exact pure constructor closure and the guard's native execution were exercised without importing that stack.

The earlier guard checker incorrectly expected a terminal `failed` state for a rejected program predicate; the kernel correctly returned a structured `blocked` program result. That checker failure is retained in `pro02-perceptual-initial-checker-failure.json`. The corrected checker accepts only the expected program-blocker code and records the actual state and receipt. The native guard and its expected behavior were not weakened.
