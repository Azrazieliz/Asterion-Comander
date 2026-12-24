# Native language composition — host evidence, 24 Dec 2026

## What changed

The native language runtime was extended in three independently transferable mechanisms, not fixture-specific application logic:

1. Recursive restrictive relative clauses bind the relative marker (or omitted object) to an exact antecedent logical term. Nominal class qualification and arbitrary attested predicates become conjunctive premises. The resulting query uses the existing verified reasoner's shared-variable joins.
2. Open vocabulary proof explanation generates actual finite clauses from native, corpus-attested form/lemma associations, then independently parses the generated surface and compares each subject, predicate, object and polarity. Unsupported realization remains symbolic rather than asserting a fluent result.
3. Conditional acquisition independently parses original grammatical clause spans, binds indefinite nominal introductions to typed variables, reuses definite references when unique, and constructs a range-restricted rule. The conclusion may permute variables, and antecedents can have different subjects. The existing native closure derives newly supported consequences from later statements.

The development process implemented these algorithms. Control independently composed the semantic graphs, inferred consequences and selected/replayed explanation surfaces from the natural-language inputs below. No external model, manually supplied meaning graph, rules AST or answer was provided to the host interaction.

## Actual execution

Build 3 compiled the native kernel; host-continuation interaction executed the following using independently stated conversational context. The 15 original statements establish devices Atlas/Nova, service Lyra, owners Mira/Omar/Ada, Vera's use of both Atlas and Lyra, served cities Paris/Lyon, and hosted entities Orion/Vega. All 15 were retained through native natural-language assertion.

| Original natural-language question | Actual answer | Native evidence |
|---|---|---|
| Who owns the device that Vera uses? | Mira | Supported, 3 exact conjunct witnesses |
| Who owns the device that serves Paris? | Mira | Supported, 3 exact witnesses |
| Who owns the device that serves the city that hosts Orion? | Mira | Supported, 5 exact conjunct witnesses |
| Who owns the device that serves the city that hosts Vega? | Omar | Supported, 5 exact witnesses |
| Who owns the device that serves the city that hosts Atlas? | No matching chain established | Unknown, not false; no matching witness |
| Who owns the service that Vera uses? | Ada | Supported, 3 exact conjunct witnesses |

Each query retained structural source spans, relative grammatical bindings, and class membership evidence. The two nested queries share two separately scoped relative variables. The service distractor was excluded by explicit class membership, rather than comparison against the expected answer.

### Follow-up conversation

Following the nested Orion question, the original one-word question **Why?** yielded five provenance-linked explanation steps:

1. Your earlier statement — Atlas is a device.
2. Your earlier statement — Mira owns Atlas.
3. Your earlier statement — Atlas serves Paris.
4. Your earlier statement — Paris is a city.
5. Your earlier statement — Paris hosts Orion.

The two previously unsupported predicates (serve, host) each passed the corpus form evidence and exact structural replay checks. This is native proof-grounded explanation, not broad conversational fluency or free-form text generation.

### Independently acquired rule inference

The original conditionals were supplied as complete English statements **before the later facts**:

- If a device serves a city, the city trusts the device.
- If a device serves a city and the city hosts a server, the device supports the server.

Control retained the first rule with three typed premises and role-swapped conclusion; it retained the second with five typed premises and two separate relational antecedents. Ten subsequent ordinary natural-language statements established the relevant facts and distractors.

| Question | Native actual result |
|---|---|
| Who trusts Atlas? | Paris. Supported, inferred from the learned first rule. |
| Who trusts Lyra? | Unknown, correctly excluding Lyra, which was introduced as a service rather than a device. No false inference. Build 3 displayed no conversational answer because a generic unresolved open-vocabulary query lacks an honest unknown response. |
| Who supports Orion? | Atlas supports Orion. Supported, epistemic inferred, with six exact source witnesses (five needed facts and the original rule). |

The first run's rule harness incorrectly required an answered UI state for a semantically unknown query; the rerun verified the native unknown outcome but its final assertion incorrectly expected an answer variable named `answer` instead of the legacy fixed-grammar projection `subject`. Both execution outputs are retained, and the harness now discovers the actual projection variable. These were harness expectations, not failed logical inference; no full green rerun of the corrected end-to-end harness has yet been claimed.

## Reproduction and limits

Host scripts: `tests/relative_conjunction_actual/verify.py`, `verify_explanation.py`, `verify_rule.py`. The first two completed with explicit PASS. The rule outcomes above were actually observed even though the harness required its noted correction. The build remains native host validation only; this does not establish Android device usability, fully general speech understanding, unrestricted rule language, autonomous software invention, or frontier conversational quality. Further interaction mechanisms are separately tracked and require their own compilation and execution evidence.
