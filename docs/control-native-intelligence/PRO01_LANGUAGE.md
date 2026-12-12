# Pro campaign 01: acquired native language

## Implemented behavior and qualification

Control acquires synchronous grammar, lexical meanings and compositional semantic correspondences from attributed original text with explicit structural and semantic annotations. Its native parser interprets unfamiliar combinations of those acquired constructions, preserves competing meanings, and passes structured meanings into the cognitive workspace. Its native generator searches acquired correspondences in the other direction and realizes the resulting tree through the existing WP09 grammar implementation. English and French share meanings only where supplied evidence establishes that correspondence.

This executable mechanism is not qualified as general English/French understanding, autonomous grounding of arbitrary raw text, unrestricted translation, or frontier intelligence. The implementation and the small application bootstrap were authored during external development. The induced grammar rules, form inventories, correspondences, trees and morphology rules are produced by the executed native algorithms. Bootstrap and corpus reports record those authorship boundaries.

The 18 language acquisition tests cover unseen subject/object/predicate/polarity combinations, independent meaning replay, bilingual realization, new lexical evidence, ambiguity, acquisition of a recursive structural concept, discontinuous yields, checkpoint migration, translation without source-parse replay, renewable source/selection work, physical-grant renewal and deletion of source-dependent learning. One additional corpus test checks original-source accounting and tamper rejection. These passed within the 277-test combined native gate for this checkpoint. They are development regressions, not independent evidence of broad language capability.

The final original-corpus acquisition replay aligns 76 of 96 source blocks and retains 20 explicit alignment gaps. It induces 459 grammar rules and 690 lexemes. All 12 aligned held-out sentences finish inverse search; all remain `unresolved`, with **zero exact held-out interpretations**. Renewable acquisition reaches the same model and per-sentence results across 39 fresh native processes, with one atomic fitting attempt. The report is `reports/control-native-intelligence/pro01-language-renewable-acquisition-host.json`.

The current original-corpus morphology report retains all 266 aligned source-disjoint lexical selection cases and realizes 123 exactly. It independently checks whether each language/lemma pair is absent from every aligned fit observation: 120 cases meet that definition, of which 73 are exact. Separating unchanged/case-only forms leaves 67 nonidentity transformations, with 11 exact; 30 of those cases involve independently unseen fit lemmas, with 10 exact transfers. It induces 57 patterns from 1,693 lexical observations. The aggregate remains `unresolved` against the unchanged exact-fraction criterion of 1.0. The complete result is in `reports/control-native-intelligence/pro01-language-morphology-host.json`; this limited transfer must not be presented as complete morphology. Historical report results and their weaker novelty metric are distinguished below.

## Code and actual WP09 reuse

`native/control-intelligence/src/cognition/language.rs` exposes application operations and source retraction. Its child modules implement acquisition, inverse parsing, semantic generation, translation continuation, renewable learning, bootstrap evidence, and CoNLL-U import.

Acquisition invokes the existing `text.acquire-grammar`; realization invokes `text.realize-grammar`; morphology invokes `text.acquire-morphology` and uses existing productive-form application. All execute through the real native program runtime under `strict-reference-v1`. There is no model download, Python language engine, external inference service or platform AI implementation in this path. The Python corpus script only supplies original documents and records native results.

The inverse parser consumes acquired productions and lexical forms. It has no list of supported user intentions or domain keywords. The generator matches learned semantic recipes, finds child meanings, unifies witnessed grammatical features, and builds a tree for the actual WP09 realizer. It does not choose answers from stock sentences.

The integrated shared `native_linguistic_acquisition.rs` has a narrow selection correction: an unfamiliar acquired category, feature or lexical identity remains an unsuccessful held-out observation with a diagnostic. Such a capability miss no longer discards the fitted grammar and its evaluation. It remains in the denominator, and its annotations do not enter the fit. Resource/cancellation errors still propagate. Each finished comparison releases dead chart scratch through existing `Budget::with_live_scope`; retained receipts are separately charged, and observed work and peak memory are preserved. Immutable WP09 upstream source remains unchanged.

## Acquired meaning contract

Meanings are arbitrary JSON. Recipes use singleton `{"$child":"role"}`, `{"$lexical":true}` and `{"$literal":...}` objects. They are induced from fit-node meanings and their child/lexical alignments. Repeated equal child meanings require explicit JSON-pointer-to-role `semanticAlignment`; ambiguous alignments are rejected rather than guessed.

The workspace convention is:

```json
{
  "act": "query",
  "atoms": [
    {"predicate": "use", "arguments": ["control", {"var": "object"}], "negative": false}
  ]
}
```

The `act`, predicate, argument identities and polarity are learned values. There is no reserved predicate ontology or question-word router in the language machinery. Exact `{"var":"name"}` objects remain variables for semantic reasoning; a language recipe does not consume them as language metavariables. An asserted sentence remains a source-attributed assertion. Parsing or generating it does not prove it true.

Each finished tree records its exact acquired rule and semantic correspondence. A separate tree verifier reconstructs meaning from those correspondences and lexical evidence. The WP09 realizer receives an ephemeral required/exported feature pinning the selected correspondence, preventing a cheaper question, negative or imperative rule from replacing the chosen meaning. This view does not rewrite the persistent acquired grammar.

## Operations

All operations use the existing native JSON dispatcher with an `operation` field.

| Operation | Input | Result |
| --- | --- | --- |
| `cognition.language.bootstrap` | Optional `includeObservations` | Acquired application model plus source/authorship receipts |
| `cognition.language.acquire` | `observations`, WP09 acquisition `policy` | Model and complete surface/semantic selection |
| `cognition.language.learn` | Exactly one of original `documents` or `observations`, `policy`, optional `grant` and host-owned `checkpoint` | Renewable source ingestion and independent selection around an explicit atomic fitting stage |
| `cognition.language.parse` | `model`, `text`, optional `language`, `grant` | Understood, ambiguous, unresolved, incomplete-profile or suspended |
| `cognition.language.realize` | `model`, `meaning`, `language`, optional `grant` | Checked semantic tree and realized text, or explicit pending/unresolved state |
| `cognition.language.translate` | `model`, `text`, `sourceLanguage` (or `language`), `targetLanguage`, optional features, `grant` and host-owned `checkpoint` | Unique supported interpretation transferred through shared meaning; one retained translation state owns source parsing and target generation |
| `cognition.language.extend_lexicon` | `model`, original-text lexical observations and attributed meanings | Revised learned lexicon with polysemy preserved |
| `cognition.language.acquire_morphology` | `model`, independent lexical observations, policy | Productive transformations and full selection outcomes |
| `cognition.language.import_conllu` | Hash-pinned original `documents` | Aligned observations and explicit source-alignment failures |
| `cognition.language.acquire_conllu` | Original documents plus policy | Acquired dependency grammar and source accounting |
| `cognition.language.acquire_corpus_morphology` | Original documents plus policy | Productive morphology from actual source lemma/form pairs |
| `cognition.language.verify_tree` | `model`, completed `tree` | Replayed meaning; `worldFactVerified:false` |
| `cognition.language.retract` | `model`, `removeSources` | Unchanged model or complete invalidation requiring reacquisition |

Acquisition is `fitted` only when both selected surface evaluation and executed semantic selection succeed. Surface replay cannot qualify an incorrect meaning. Explicitly omitting semantic selection returns `acquired` when surface fit succeeds and records `semanticSelectionExecuted:false`. Pending physical evaluation is distinct from success. All responses continue to deny general-language qualification.

## Bootstrap evidence and application entry

Production bootstrap pins `OWNER_REQUIREMENTS.md` and `DESIGN_CLARIFICATIONS.md` at owner source revision `12a39f23599886aac90057ddeb67ca71d9558f3d`. Exact source clauses about Control owning personal/task cognition and Nexus owning media/storage/provider operations are labeled original excerpts. Changed punctuation, other examples, semantic annotations and French translations are labeled external developer-authored evidence. They are linguistic examples, not automatic world-memory writes.

Acquired constructions support assertions, negation, yes/no questions, questions with an object variable, and simple imperative goals. The workspace consumes learned speech acts and atoms rather than recognizing intentions by matching text. Unknown lexical identities and unsupported constructions remain unresolved until further evidence is acquired.

## Persistence, resource grants and source deletion

Parsing, generation, translation and renewable learning use serializable state. A grant supplies physical work and memory admission for one invocation; no total-attempt or lifetime-work ceiling is imposed.

| Operation | Checkpoint schema | Returned continuation field |
| --- | --- | --- |
| Parse | `asterion.control.language.parse/2` | `checkpoint` |
| Generate | `asterion.control.language.generate/1` | `generationCheckpoint` |
| Translate | `asterion.control.language.translate/1` | `checkpoint` |
| Learn | `asterion.control.language.learn/1` | `checkpoint` |

The parser and generator retain agenda cursors, completed chart/goal state, seen work, and final verification/realization progress. Parse version 2 supports ordered linear multisegment productions. Its gap agenda enumerates actual UTF-8 boundaries under renewable work grants; repeated components of a role must use the same child identity, and full component-use constraints must hold. The finished contiguous root is checked through the actual WP09 realizer and independent semantic reconstruction. Valid continuous version-1 checkpoints migrate through a retained upgrade cursor without replaying their previously committed work. Genuinely unrepresented reordered/empty yield profiles still report `incomplete-profile`, and nonconsuming unary cycles remain an explicit infinite-ambiguity boundary. This does not claim support for every possible discontinuous grammar.

Translation binds the model revision, original text, source and target languages, feature constraints and root choices. Its top-level checkpoint first owns the source parse cursor. Once a unique interpretation is verified, it retains that meaning and tree separately from the target generation cursor and releases the source chart. Subsequent generation grants do not call source parsing again. Serialized tiny-grant tests compare source and generation work with their independent runs.

Renewable learning retains the original source document, byte and sentence cursors, imported observations, explicit alignment gaps, completed acquisition receipt, selection-row cursor and pending selection parse. Source hashes and acceptance criteria remain bound to the task. Selection annotations do not enter fitting. After fitting completes, fit-only rows can be released and subsequent grants resume independent selection without fitting again.

The WP09 fitting call inside `cognition.language.learn` is still **atomic**. Its internal induction state has no serializable continuation. A fitting resource failure retains preceding source work and records the actual fitting attempt; another attempt needs adequate native admission. Source and selection transitions are accounted separately from native fitting work, with that boundary recorded in `inductionBoundary`. The final original-corpus report records 1,921,100 source/selection transitions and one separately admitted native fit using 4,044,103 observed native work units. Those two accounting measures must not be conflated.

`grant.work` admits source/parser/generator transitions. `grant.primitiveWork` reaches the actual WP09 primitive work and branch budget. `grant.memoryBytes` admits the combined retained state and the native operation: the retained-state estimate is reserved before the remaining native memory/read/output allowances are assigned. Successful native calls return their physical-admission receipt. Regression tests retain `limits.work:1` and recover using only a larger `grant.primitiveWork`. Resident estimates are conservative accounting estimates, not measured whole-process peak memory.

Acquisition policy maxima and limits embedded in an acquired grammar are a distinct boundary. Physical-grant renewal does not silently alter accepted grammar profiles, source identity or qualification criteria. `policyBoundary` identifies profile failures that a primitive-work grant cannot resolve. Explicit compatible profile changes require the appropriate trusted operation; the application's generic physical-grant renewal API cannot change acquisition policy. An atomic fitting or native verification blocker returns a retained continuation and an admission reason, rather than relabeling unfinished computation as success.

Resume only through the trusted host path with the same bound inputs. Digests reject inconsistent inputs and accidental corruption; they are not authorization signatures. The public dispatcher rejects externally supplied continuation state. The controlled CLI harness uses `--host-continuation`, and the application owns its persisted task, request identity and authenticated native bridge.

If final WP09 verification or realization exhausts admission, completed composition and verification progress remain in the checkpoint. Unknown sentences are distinct from unfinished searches. A completed search with no supported interpretation remains `unresolved`.

Retraction covers fit sources, selection evidence, new lexical sources and attached morphology sources. The acquired WP09 grammar lacks an independently separable justification graph for every shared form/domain byte. Deleting any dependency therefore invalidates the entire derived model; the result retains no grammar, lexical meaning, recipe or productive form from that model. Independent surviving original files can be reacquired separately. Removing an evidence label while retaining dependent bytes is not deletion.

## Original corpus reproduction

`native/control-intelligence/examples/language-corpus/manifest.json` pins unmodified contiguous Universal Dependencies English EWT and French GSD excerpts, immutable revision URLs, original full-file hashes, excerpt hashes and byte ranges. Both license texts are retained. The selection rule is the first 40 development blocks and first 8 test blocks for each language; it does not choose sentences by whether Control succeeds. Development documents are fit-only and test documents selection-only.

There are 96 original sentence blocks. The current exact-span importer accepts 76 and records 20 explicit alignment gaps: English development 40/40, English test 8/8, French development 24/40 and French test 4/8 are accepted. Literal multiword-token groups are supported when their component forms align exactly within the original range. The importer does not rewrite a fused spelling into annotation forms that do not occur in the source. Of the 20 remaining gaps, six report unannotated original content between tokens and 14 report an annotated form absent from the original sentence. None silently disappears from source accounting. Learned dependency meanings represent source linguistic annotations, not grounded knowledge of the described world.

### Current and historical reports

The reports are evidence from their own pinned executable revisions, not interchangeable runs:

| Report in `reports/control-native-intelligence/` | Evidence scope |
| --- | --- |
| `pro01-language-corpus-initial-host.json` | Historical continuous-parser run: 62 aligned / 34 gaps, 364 rules, 560 lexemes, 11 `incomplete-profile` outcomes, zero completed held-out searches and zero comprehension. |
| `pro01-language-corpus-host.json` | Subsequent multisegment-parser run: 76 aligned / 20 gaps, 459 rules, 690 lexemes, all 12 held-out searches complete and unresolved, zero comprehension. Independent selection uses 1,920,995 transitions. |
| `pro01-language-renewable-acquisition-host.json` | Final renewable-acquisition run: same model revision and all per-sentence states, committed work, exactness and search-completeness results as the separate parser run; 39 fresh processes, 1,921,100 source/selection transitions and one atomic fit. |
| `pro01-language-morphology-initial-host.json` | Historical 52-pattern run: 103/235 exact and 10/63 nonidentity exact. Its original `novelLemma` fields measure absence from retained induced rules, which can include lemmas already present in discarded fit patterns. They are not an independent unseen-fit-lemma audit. |
| `pro01-language-morphology-host.json` | Current 57-pattern run: 123/266 exact and 11/67 nonidentity exact. Independently audited unseen-fit-lemma nonidentity transfer is 10/30. The weaker native retained-rule novelty count is recorded separately. |

The separate current grammar and morphology reports pin kernel SHA-256 `83a4faa10475eb17476e679ec67d5cd2d78c6e75015af34e6cfdbe63cc502c18`. The final renewable report pins `fedaeea4113668bf5d3b7380f7c8fea30664fb10b822824e8e99f84c65fb28ce`, which includes renewable learning and the native physical-budget bridge. The matching acquired model revision is `6c421f9addba7f283bbe229ce27419af349a8e5dd353c86e1ef8487e2b87a68d`. The 105 additional committed transitions in the renewable report account for source blocks, document opens/closes and the atomic-fit stage; completed sentence work is unchanged.

With an actually built `control-kernel`, reproduce the native experiments using:

```sh
python3 native/control-intelligence/examples/language-corpus/qualify.py \
  --mode grammar \
  --kernel native/control-intelligence/target/debug/control-kernel \
  --output reports/control-native-intelligence/pro01-language-corpus-host.json \
  --continuations /tmp/control-language-corpus-continuations \
  --grant-work 50000

python3 native/control-intelligence/examples/language-corpus/qualify.py \
  --mode grammar \
  --renewable-acquisition \
  --restart-between-grants \
  --kernel native/control-intelligence/target/debug/control-kernel \
  --output reports/control-native-intelligence/pro01-language-renewable-acquisition-host.json \
  --continuations /tmp/control-language-renewable-continuations \
  --grant-work 50000

python3 native/control-intelligence/examples/language-corpus/qualify.py \
  --mode morphology \
  --kernel native/control-intelligence/target/debug/control-kernel \
  --output reports/control-native-intelligence/pro01-language-morphology-host.json \
  --continuations /tmp/control-language-corpus-continuations
```

Each report pins the executable hash and actual policy. The harness launches the controlled native process with `--host-continuation`, verifies that its executable identity stays unchanged during the run, and saves suspended native requests. `--restart-between-grants` closes and reopens the actual native process after each saved work suspension. `--resume-saved` can resume matching retained requests; it does not restart their committed source or selection work. There is no lifetime retry ceiling in the harness. A non-work blocker remains saved and ends the run for explicit changed admission.

Unfinished searches are not relabeled incorrect answers; a grammar fit or corpus import does not count as broad comprehension. The final corpus result is an explicit capability failure after complete search. Its roughly 91-second host-run duration includes acquisition, JSON transport and repeated process startup; it is not a phone benchmark. Native fitting remains atomic, and grammar-profile constraints remain distinct from renewable physical resources.
