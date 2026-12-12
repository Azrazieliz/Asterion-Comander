# Pro campaign 01: acquired native language

## Implemented behavior and qualification

Control acquires synchronous grammar, lexical meanings and compositional semantic correspondences from attributed original text with explicit structural and semantic annotations. Its native parser interprets unfamiliar combinations of those acquired constructions, preserves competing meanings, and passes structured meanings into the cognitive workspace. Its native generator searches acquired correspondences in the other direction and realizes the resulting tree through the existing WP09 grammar implementation. English and French share meanings only where supplied evidence establishes that correspondence.

This executable mechanism is not qualified as general English/French understanding, autonomous grounding of arbitrary raw text, unrestricted translation, or frontier intelligence. The implementation and the small application bootstrap were authored during external development. The induced grammar rules, form inventories, correspondences, trees and morphology rules are produced by the executed native algorithms. Bootstrap and corpus reports record those authorship boundaries.

The language tests cover unseen subject/object/predicate/polarity combinations, independent meaning replay, bilingual realization, new lexical evidence, ambiguity, acquisition of a recursive structural concept, checkpoint integrity, physical interruption, and deletion of source-dependent learning. They are development regressions, not independent evidence of broad language capability.

The original-corpus morphology experiment retains all 235 aligned source-disjoint lexical selection cases. It realizes 103 exactly, including 68 previously unseen lemmas. Separating unchanged/case-only forms leaves 63 nonidentity transformations: 10 exact, including 9 exact transfers to previously unseen lemmas. The aggregate remains `unresolved` against the unchanged exact-fraction criterion of 1.0. The complete result is in `reports/control-native-intelligence/pro01-language-morphology-host.json`; this limited transfer must not be presented as complete morphology.

## Code and actual WP09 reuse

`native/control-intelligence/src/cognition/language.rs` exposes application operations and source retraction. Its child modules implement acquisition, inverse parsing, semantic generation, bootstrap evidence, and CoNLL-U import.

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
| `cognition.language.parse` | `model`, `text`, optional `language`, `grant` | Understood, ambiguous, unresolved, incomplete-profile or suspended |
| `cognition.language.realize` | `model`, `meaning`, `language`, optional `grant` | Checked semantic tree and realized text, or explicit pending/unresolved state |
| `cognition.language.translate` | Parse inputs plus `targetLanguage` | Unique supported interpretation transferred through shared meaning |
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

Parsing and generation use serializable agendas. A grant supplies physical work and memory admission for one invocation; no total-attempt or lifetime-work ceiling is imposed. Parse checkpoints use `asterion.control.language.parse/1`; generation checkpoints use `asterion.control.language.generate/1`. They retain agenda cursors, completed chart/goal state, seen work, and final verification/realization progress. A new grant continues from that state instead of replaying the complete search.

Pass the parse response's `checkpoint` or generation response's `generationCheckpoint` with the same input/model/language/feature selection. Digests reject inconsistent inputs and accidental corruption. A digest is not an authorization signature: externally supplied self-consistent checkpoint bytes do not grant authority. The application owns the persisted task and request identity.

If final WP09 verification or realization exhausts its grant, completed composition remains in the checkpoint and the response is suspended. Unknown sentences are distinct from unfinished searches. Discontinuous acquired rules produce an explicit `incomplete-profile` indication because the current inverse chart supports continuous yields. The WP09 forward realizer retains its existing multisegment support.

Retraction covers fit sources, selection evidence, new lexical sources and attached morphology sources. The acquired WP09 grammar lacks an independently separable justification graph for every shared form/domain byte. Deleting any dependency therefore invalidates the entire derived model; the result retains no grammar, lexical meaning, recipe or productive form from that model. Independent surviving original files can be reacquired separately. Removing an evidence label while retaining dependent bytes is not deletion.

## Original corpus reproduction

`native/control-intelligence/examples/language-corpus/manifest.json` pins unmodified contiguous Universal Dependencies English EWT and French GSD excerpts, immutable revision URLs, original full-file hashes, excerpt hashes and byte ranges. Both license texts are retained. The selection rule is the first 40 development blocks and first 8 test blocks for each language; it does not choose sentences by whether Control succeeds. Development documents are fit-only and test documents selection-only.

There are 96 original sentence blocks. The exact-span importer accepts 62 and records 34 alignment gaps, including multiword tokens needing character segmentation, empty nodes without literal yield, and annotations that cannot align to original text. None silently disappears from source accounting. Learned dependency meanings represent source linguistic annotations, not grounded knowledge of the described world.

With an actually built `control-kernel`, reproduce the native experiments using:

```sh
python3 native/control-intelligence/examples/language-corpus/qualify.py \
  --mode grammar \
  --kernel native/control-intelligence/target/debug/control-kernel \
  --output reports/control-native-intelligence/pro01-language-corpus-host.json \
  --continuations /tmp/control-language-corpus-continuations \
  --grant-work 10000

python3 native/control-intelligence/examples/language-corpus/qualify.py \
  --mode morphology \
  --kernel native/control-intelligence/target/debug/control-kernel \
  --output reports/control-native-intelligence/pro01-language-morphology-host.json \
  --continuations /tmp/control-language-corpus-continuations
```

Each report pins the executable hash and actual policy. Unfinished inverse parses retain checkpoint requests. They are not relabeled incorrect answers; a grammar fit or corpus import does not count as broad comprehension. Acquisition still uses the bounded WP09 induction invocation; its fit phase has no serializable continuation yet. That is a remaining interruption limitation, distinct from implemented parse/generation continuation.
