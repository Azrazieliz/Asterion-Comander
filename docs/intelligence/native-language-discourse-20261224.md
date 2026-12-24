# Native sustained discourse — host evidence, 24 Dec 2026

Build 4b executed two general-purpose conversational mechanisms over native meaning, reasoner and proof witnesses.

## Conjunctive query continuation — full PASS

Original question: "Who owns the device that serves the city that hosts Orion?"

Actual interaction:

- Original question: Mira.
- "And Vega?": Omar.
- "What about Orion?": Mira.

The original query had five joined semantic atoms, two independent typed relative variables, two class constraints and an answer projection. Each continuation replaced only the one external anchor while retaining every other argument, every predicate, polarity, join and class constraint. The return answer was recomputed from actual retained evidence, not copied from the original question. Source receipts bound the exact current mention and prior original utterance. All harness assertions passed in native host continuation.

## Typed referent history — real recall demonstrated; retraction integration pending

Four independently grounded statements were supplied and retained as four separate native focus frames: Atlas is a device; Mira owns Atlas; Lyra is a service; Ada owns Lyra. Then:

- "Who owns that device?" → "Mira owns Atlas."
- "Who owns that service?" → "Ada owns Lyra."

The first question resolved to an older matching frame despite an unrelated recent service mention. The second returned to the service frame rather than copying the immediate device referent. Native meaning receipts retained exact active mention witnesses and independent class-membership sources. A receipt's grammatical slot was initially annotated as slot zero even when the descriptor occupied the object role; the next implementation corrects metadata to the actual query atom and slot.

Source-retraction validation revealed that the existing shared retraction path clears all non-project discourse fields. This prevented a subsequent question from retaining the still-valid referent after deleting only one ownership source. The next implementation filters and carries forward surviving history frames after native evidence retraction, discarding removed utterance identities and revoked exact proof witnesses. This additional integration remains pending execution.

The persistent history is a bounded focus memory of already-grounded proof witnesses, not a second factual database: each membership is revalidated against live native facts and beliefs. A typed demonstrative cannot silently select between multiple matching entities in one frame.

Host harnesses: `tests/relative_conjunction_actual/verify_ellipsis.py`, `verify_history.py`. Real native interaction only, no Android-device or broad human-level conversational qualification.

## Build 5 follow-up — typed history retraction, full PASS

The shared retraction integration was completed and the complete host harness rerun. Both historical references retained exact source-backed class and mention witnesses in the correct query object slot (1). After the original Mira ownership source was withdrawn, the question "Who owns that device?" still resolved to Atlas using its surviving class assertion. It no longer claimed the withdrawn ownership and instead replied:

> I know which earlier reference you mean, but I cannot establish the requested relationship.

The history retained four surviving frames, removed the revoked source memberships, and returned semantic unknown rather than false. The host harness completed with explicit PASS. No Android device qualification is claimed.

## Build 5 — recursive propositional scope, full PASS

A native structural extension now composes finite complement clauses recursively as semantic proposition objects, rather than flattening embedded information into independent world assertions. Actual natural-language input/output:

- "Mira believes that Atlas serves Paris." → retained as `believe(mira,{proposition:serve(atlas,paris)})`, not `serve(atlas,paris)`.
- "Mira says that Vera thinks that Atlas serves Paris." → retained exact three-scope nested term `say(mira,{proposition:think(vera,{proposition:serve(atlas,paris)})})`.
- "Who believes that Atlas serves Paris?" → "Mira — according to your earlier statements."
- "Does Mira believe that Atlas serves Paris?" → "Yes, the attribution is supported by what you told me."
- "What does Mira believe?" → "The attributed content is: Atlas serves Paris." The native query projected a structured proposition rather than only a string identifier.
- "Does Atlas serve Paris?" → semantic unknown, with an honest natural response.
- "Does Vera think that Atlas serves Paris?" → semantic unknown, because the recorded statement only attributed that claim to Mira.

The complete scope host harness `tests/relative_conjunction_actual/verify_scope.py` passed. All embedded semantic roles and scope boundaries were independently derived from original dependency structures and source-attested lexical verb forms. The native structural term unifier established the queried attributions. The attributed belief's open-predicate content was rendered through the native surface reconstruction mechanism, not asserted as an independently established fact.

This is a demonstrated advance in communication semantics and nested reasoning. It is not unrestricted mental-state reasoning, general discourse ambiguity resolution, or frontier conversational qualification.

## Build 6 — shared structural competition, recursive proof response, provenance-aware correction

The relative-clause and propositional-scope paths now share one original dependency lattice and one lexical source recovery bank. Distinct complete competing scope readings are not chosen simply by dispatch order. The entire six-query relative suite and entire seven-turn attribution suite passed again under this shared route.

A later actual conversation projected the complete nested proposition from Mira's earlier speech:

- "What does Mira say?" → "The attributed content is: Vera thinks that Atlas serves Paris."
- "Why?" → "Your earlier statement — Mira says that Vera thinks that Atlas serves Paris."

The second response was generated through recursive scoped semantic replay, not flattening the proof or repeating an embedded fact as world truth. Its single native proof witness retained the exact three-level meaning, original utterance source, and `source-recursive-proposition-replay/1` receipt. The full scoped proof replay harness passed.

Historical typed references were extended to explicit owner statements and corrections. The current utterance remains the primary source; the exact earlier class and mention witnesses that fixed the referent identity are included in statement provenance. Actual test:

1. Independently stated Atlas is a device, Atlas uses Orion, Lyra is a service, and Ada owns Lyra.
2. "Actually, that device uses Vega." → "Atlas uses Vega." Native interpretation selected Atlas from the older typed history, superseded the exact prior use fact, and retained both class and mention source roots in the corrected fact.
3. "What does Atlas use?" → Vega.
4. After the Atlas class source was withdrawn, the same question became semantic unknown rather than retaining the dependent corrected fact. This ordinary fixed-grammar unknown still returned an unresolved UI state rather than a conversational reply.
5. "Who owns Lyra?" → Ada, showing unrelated knowledge survived.

The entire correction/retraction harness passed. It demonstrates source-aware identity correction across an intervening topic, not arbitrary autonomous fact mutation or unrestricted language understanding.

## Build 7 — evidence-driven topic synthesis and sustained hypothetical reasoning, full PASS

### Open topic conversation

Actual broad question "What do you know about Atlas?" was answered with four independently verified direct propositions and four source-grounded one-hop context propositions. The native topic engine chose the relevant predicates and related entities from the actual source graph instead of requiring a predicate from the owner. It checked the native proof closure, scanned all relevant belief entries, deduplicated witnesses and tracked omitted candidate rows.

After the independent contrary statement "Mira does not own Atlas.", the follow-up "Tell me about Atlas." yielded:

> About Atlas, I have the following grounded information:
>
> Atlas is a device.
> Atlas serves Paris.
> Conflicting evidence concerns the claim: Mira owns Atlas.
> Vera uses Atlas.
>
> Related context:
> Paris is a city.
> Paris hosts Orion.
> Vera uses Lyra.
> Lyra serves Paris.

The answer retained exact opposing ownership source witnesses and did not collapse their contradiction into a fact. The final coverage receipt recorded 48 native belief entries scanned across three bounded search passes, five selected direct propositions (four displayed after contradictory-pair grouping), four related propositions and zero omitted candidate rows. Unrelated ownership facts were not included. An unfamiliar topic, Zorven, returned an honest unknown rather than invented details. The full topic synthesis host harness passed.

### Provisional worlds in conversation

Control independently parsed an original hypothetical, identified the exact factual argument to replace from source witnesses, and re-used the previously learned native rule semantics in a separate alternative proof closure.

| Original inquiry | Actual factual branch | Actual hypothetical branch |
|---|---|---|
| Suppose Atlas serves Lyon instead of Paris. Who trusts Atlas? | Paris | Lyon |
| Under that assumption, who supports Orion? | Atlas | No matching relationship established |
| Who trusts Atlas? | Paris | Ordinary factual query, no hypothetical change |
| What if Atlas serves Lyon instead? | Paris | Lyon, using prior query graph and uniquely grounded trailing contrast |
| If Lyra is a device, who trusts Lyra? | Unknown | Paris |

The scenario scope, exact original source spans, replacement argument role, active original source witnesses and previous scenario identity were retained. All factual base and rule arrays remained unchanged through every alternative evaluation; native baseModified was false. Natural responses expressly distinguished hypothetical conclusions from observed outcomes. The full scenario host harness passed.

This demonstrates transferable hypothetical reasoning and open evidence synthesis within the native relational architecture. It does not establish unrestricted causal inference, broad all-domain conversational competence, or Android device qualification.

## Build 8 — source-disjoint relational hypothesis discovery, full PASS

The native runtime did not receive a rule, paired training-example specification, expected answer, or externally generated pattern. It received earlier independently stated facts, then eight new natural-language observations establishing several distinct relational paths.

For "What patterns can you infer?", Control independently constructed the candidate:

When serve(X,Y) and host(Y,Z) both hold, support(X,Z) may follow.

The mechanism selected the fit and validation entity partitions internally before candidate discovery, required independent source roots for held-out cases, retained exact witness atoms, and did not mistake unobserved cases for negative examples. The candidate had three distinct fit roots and an independently source-disjoint held-out match. It remained a hypothesis, not an activated factual rule.

After the independent contrary statement "Lyra does not support Orion.", the next pattern inquiry re-examined the same candidate and marked it refuted using the actual contradictory source witness. The native graph scan evaluated six relational composition candidates across 19 eligible source facts and 50 paths, with 516 work units and no omitted fact, path or candidate rows. The complete independent discovery/falsification harness passed.

This is a demonstrated, bounded native mechanism for inventing and independently evaluating relationship hypotheses from existing knowledge rather than requiring hand-authored rule programs. It does not imply unrestricted scientific reasoning, causal identification, autonomous model architecture invention, or frontier-level learning.

## Build 9 — sequential multi-act conversation and automatic learning feedback, full PASS

The native runtime now admits independent original sentence spans as ordinary conversation and evaluates them sequentially against the developing owned knowledge/discourse. It does not merely concatenate unrelated answers or require each fact/question as a separate user turn.

Actual original turn:

> Atlas is a device. Mira owns Atlas. Who owns that device?

Control retained the first two independently interpreted statements, then resolved the typed demonstrative using the acquired class and mention evidence. It returned the ownership answer. Both newly acquired facts retained the original single utterance source identity.

Actual next original turn:

> Paris is a city. Atlas serves Paris. Paris hosts Orion. Who owns the device that serves the city that hosts Orion?

Control acquired three additional independent source statements in sequence and applied the previously implemented five-atom nested query to the combined earlier and current facts, returning Mira. Every sentence span was retained exactly. On withdrawal of the first multi-act utterance source, both of its dependent facts were removed while the three unrelated later statements survived. The resulting ownership question returned an honest unknown text rather than an empty reply. Full native host sequence harness passed.

Automatic hypothesis feedback also passed. After source-disjoint pattern discovery, the ordinary subsequent statement "Lyra does not support Orion." produced:

> Lyra does not support Orion.
> That observation also contradicts an earlier inferred pattern, so I have marked the pattern as refuted.

The new fact automatically triggered native premise unification and the retained hypothesis received an exact contradictory source witness before any second discovery request. The subsequent formal discovery corroborated the refutation. No candidate relationship rule was activated or promoted to an observed fact. This demonstrates active application and revision of learned hypotheses during ordinary subsequent conversation.

These remain bounded native source/meaning mechanisms; neither test establishes complete conversational understanding, general self-improvement across all domains, Android device execution, or frontier intelligence.

## Build 11 — learned native semantic role equivalence, full host PASS

The actual native source interpreter handled unseen passive-to-active role transfer in facts and questions and learned that the relational wording `belong to` expresses inverse ownership roles from independently stated source pairs. Two examples froze the correspondence before a third held-out example independently qualified it. Native contextual lexical evidence from the original dependency lattice/source archive was retained. A previously unseen object/owner pair was queried through the newly acquired wording; the original matching ownership fact, not the teaching example, supplied the answer. Retracting one necessary teaching source invalidated the correspondence and resulted in an honest unknown rather than persistent learned behavior with no source support. The complete independent host harness passed; this demonstrates bounded structural and lexical transfer, not universal synonym understanding.

## Native multilingual original-corpus acquisition — independently measured, integration pending

The source-native Rust dependency/POS trainer and a second surface inventory learner fit an original public French GSD corpus without an externally trained model. Full raw train source SHA-256 `3071c358be75f8c8c05cc3e676555d2307c2ecca710e4d35174a3d3bcb14d8b2`; the first 3000 consecutive original sentences were frozen before training (2401 fit / 599 development). A 200-sentence original published test cohort (5100 words; ordinals 16–216, separate from all fit/development sentences and earlier trial cases) achieved **POS 94.67%, UAS 81.31%, LAS 74.33%, root 70.5%, exact sentence 7.5%**. Earlier 97-fit-sentence training on a distinct cohort was weak and never activated; scores are not a directly comparable improvement measure across disjoint cohorts. The native source-model revision is `db966e36a84241c68979d6a8de9ac07d2ff9be7fe0cf809910a3d7e0e3ca54ee`. The same fit cohort supplied observed finite verb forms, case/interrogative/negative inventories, and role order frequencies, rather than manually defined language-specific predicate tables. Packaged structural artifact is 16.08 MB compressed and approximately 28 MB resident after decoding; runtime qualification is pending. These corpus metrics establish genuine structural learning, not general French comprehension, translation, or conversational fluency.

## Native unspaced language acquisition — independent raw Japanese boundary assessment

A new source-native spelling segmenter learns its own lexicon, script-shape transitions and character-context token-boundary likelihoods from exact original annotated sentences. A bounded dynamic decoder reconstructs original UTF-8 token spans without gold token boundaries supplied at inference; unknown spans remain distinct. This is a prerequisite for native Japanese and other unspaced scripts that the prior whitespace-bound lexer could not process faithfully.

Original pinned Universal Dependencies Japanese GSD commit `c662dc96ed5ee5ac0fc8b5e44261557e431f50e6`, licensed CC-BY-SA-4.0. Train source SHA-256 `99f67fd88257e7cfe81d81c4b8ee98aff85fc22bb525d907475a2856c8cfa9f3`, independent test source SHA-256 `5f50ee6ed45c7ebda3787e593eaf5e9a225f25e53f6b4b32df778031862c843f`. Frozen cohort: 2400 fit, 600 development, 200 untouched published test sentences. On development, source-boundary feature acquisition improved the same cohort from F1 75.74% to 89.57%. The final frozen design evaluated the untouched 200 raw Japanese strings once (4431 gold token spans): **F1 89.81%, precision 89.29%, recall 90.34%, exact full sentences 55/200**. Explicitly retained 486 unknown spans. Exact segmenter profile SHA-256 `2ae77ab6b9d6ae48ecebcd3ee43d7c567be04a9da6fb7f4ee170f0a6dfb3f7ea`. These are actual original-text token segmentation measurements, not merely parser measurements on pre-tokenized gold inputs. Full native Japanese language runtime integration and semantic competence remain unqualified.

## Build 13 — independent native English/French semantic transfer, full host PASS

The source-trained French dependency lattice and independently acquired surface inventories were connected to actual native conversational semantic roles. Three independent natural-language equivalence examples caused Control to fit and freeze the correspondence from the French predicate `posséder` to the English native ownership role after two, independently validate the third, and transfer owned source knowledge in either direction without rewriting stored facts. A French question over the original English fact generated `Mira possède Atlas.`; a newly acquired English fact transferred to a different French question and generated `Vera possède Orion.`. A new French assertion `Ada possède Vega.` correctly answered the new English question `Who owns Vega?`. A separate French verb `utilise` also parsed an ordinary fact and generated the answer `Nova utilise Vega.` without using the taught ownership mapping. The complete generated affirmative sentences were independently re-parsed by the same native learned structural machinery for exact intended semantic-role replay; surface forms and their original corpus fit receipt were retained. On withdrawing the first necessary teaching source, the prior French query returned honest French unknown. All eleven actual original host turns passed. This establishes bounded bilingual semantic acquisition/transfer and generated role-expression, not general French conversational fluency or qualified Android device execution.

## Build 14 — independently acquired lexical concepts and autonomous hypothesis refinement, two full host PASS results

Control now traverses original source lexical hypernym and instance-hypernym edges from every independently attested noun sense and acquires only universally supported conceptual ancestors, with exact source path receipts. Original natural statements established Atlas as a laptop and separate ownership and use facts. No `Atlas be device` base fact was supplied. The native runtime independently acquired six-edge laptop→device and four-edge laptop→computer conceptual paths and introduced qualified lexical class implication rules; ordinary nested query `Who owns the device that Vera uses?` returned Mira through the inferred class witness, and `Is Atlas a computer?` returned supported with source proof. Polysemous `bat` did not imply `animal` because that ancestor was not shared by every original lexical sense; the corresponding query remained unknown. Retracting only Atlas's specific laptop membership invalidated the nested device query while the independently acquired lexical implication remained available. Full source concept host harness passed. Concept acquisition is source-grounded and conservative; it does not establish unqualified commonsense semantics or disambiguate all polysemy.

The native pattern learner also independently refined its earlier refuted `serve(X,Y) ∧ host(Y,Z) → support(X,Z)` hypothesis. It derived a candidate device class guard from positive fit examples without consulting heldout labels, froze it, and checked a separate guarded heldout match. The explicit `Lyra does not support Orion` counterexample could not be excluded without membership evidence. Control itself formulated the observation goal of whether Lyra is a device rather than silently using absence as false. Later explicit ordinary statement `Lyra is not a device` supplied a contrary class witness. Re-examination validated the source-disjoint guarded hypothesis with the counterexample explicitly excluded, and retained exact fit/heldout guard roots and original contradictory evidence. The revised pattern remains a hypothesis, not an activated factual rule. Full independent refinement host harness passed.

## Build 15 — Japanese native raw original structural analysis, full kernel PASS

A separately original-source-trained Japanese dependency model used 2401 fit / 599 development sentences and independently measured gold-token POS 95.37%, UAS 85.96%, LAS 79.42%, root 87.5% on 200 heldout sentences. This was distinct from raw text inference. Build 15 connected the separately acquired 2400-fit-sentence Japanese spelling segmenter to the shared native dependency tokenizer itself and the existing actual general-structure kernel operation. The original structural model revision `781d464f4de3f2107cb8818456ef5d2eaf8e237a93a669e6091e2ab486bf3e3c` and source spelling profile SHA-256 `2ae77ab6b9d6ae48ecebcd3ee43d7c567be04a9da6fb7f4ee170f0a6dfb3f7ea` were checked per actual request. Every returned token span was checked against original UTF-8 bytes and full non-whitespace original source coverage; no intermediate spaced proxy or gold token boundaries were supplied. Actual native kernel evaluation of the same frozen 200 untouched training-independent originals returned 4003 matched of 4431 gold token spans, boundary F1 89.81%, POS recall 86.91%, unlabeled attachment recall 66.55%, labeled attachment recall 62.06%, exact root accuracy 68.5%. All 200 actual requests passed the source span harness. This is native Japanese structural analysis, not qualified Japanese semantic understanding or conversational fluency.

## Original parallel-source autonomous lexical correspondence acquisition — standalone native assessment

A new independent source-native bilingual learner acquires lexical correspondences from original aligned Universal Dependencies PUD sentences, not from externally supplied lexical translation pairs. The four original English/French/German/Japanese PUD source files are CC-BY-SA-3.0 with exact source URLs/commit/hashes retained. The stable original-document identity hash partition separated 763 fit sentences across 297 original documents from 237 heldout sentences across 100 independent original documents before fitting. Unique source dependency-role paths and content POS provide weak aligned lexical evidence; recurrent fit and inverse-alignment support freeze candidates before heldout replay. Original aligned documents are distinct, but the path alignment itself is an inferred weak label, not a human-verified word translation.

Actual standalone native source acquisition results: EN→FR 90 frozen candidates, 53 encountered in independent heldout, 47 independently aligned correspondence hypotheses, 79.00% covered-role alignment agreement; EN→DE 77/43/34, 70.45%; EN→JA 18/9/4, 40.00%. Automatically acquired examples include receive→recevoir, government→gouvernement, say→sagen, write→schreiben, system→システム, film→映画. These numbers measure source-role alignment agreement, not general translation accuracy or all-senses semantic equivalence. Japanese lexical alignment remains weak and unqualified. The candidate lexicon preserves source document/sentence/path evidence and remains a hypothesis, never a world fact or execution authorization.

## Additional cross-lingual distributional learning — experimental native source fit, not activated

A separate general native sparse bidirectional expectation-maximization learner fits lexical correspondence probabilities from original aligned sentence identities and content POS, with only soft source dependency-role priors. Eight native-fit epochs in each direction and reciprocal candidate selection expand coverage across syntactically divergent original languages without provided translation pairs. On the same document-disjoint PUD fit/heldout split previously examined for structural alignment, EN→FR froze 552 candidates with 225 source-disjoint target-containment hypotheses (61.93% covered independent-source containment agreement, 65.03% structural-role agreement), EN→DE 468/147 (49.92% containment, 60.74% role), EN→JA 359/102 (47.36% containment, 34.75% role). The model parameters did not use heldout documents. Because these original heldout aggregates were examined for the preceding structural architecture, these are separate parameter-disjoint developmental assessments, not pristine architecture-level validation. Containment in a parallel sentence is not true word translation; compound-part candidate errors remain visible. Examples of additional plausible Japanese lexical hypotheses include 年, 選挙, 知る and 含む. The distributional model is deliberately not activated in ordinary semantic transfer. The source acquisition operation exposes its candidate reports for review and future independent source assessment.

## Build 16/17 — original German structural acquisition, trilingual role transfer and sustained evidence dialogue, actual host PASS

German original UD GSD pinned corpus produced a native structural candidate from 2401 fit /599 development sentences, independently measured on 200 original heldout sentences (POS 92.35%, UAS 75.58%, LAS 69.57%, root 74.5%). The same fit source learned German surface forms and independently attested WH case/role profile (`Wer` nominative subject, 16 original examples) and root transitivity. Build16 withheld German teaching pair without punctuation was unresolved; native source analysis found the correct graph when the clause had an explicit terminal boundary. Build17 added general punctuation-only contextual reconsideration when an unparsed explicitly delimited source clause omits punctuation, requiring that synthetic boundary be a punctuation token only and every semantic role remain within exact original bytes; no semantic source content invented.

Actual full Build17 English/French/German semantic-role transfer harness passed. Three ordinary independently stated French/English and three German/English examples qualified native frozen source-disjoint correspondences. German ordinary query `Wer besitzt Atlas?` generated `Mira besitzt Atlas.` with native exact role replay. New original French assertion `Ada possède Vega.` with no English ownership fact supplied the answer to previously unseen German `Wer besitzt Vega?`; source-attested German interrogative case/role projection recovered the subject role despite an ambiguous dependency label, and Control composed two independently validated native mapping edges `de:besitzen → own → fr:posséder`. It generated `Ada besitzt Vega.` with exact native replay. New German `Vera besitzt Orion.` answered French `Qui possède Orion ?` through the reverse two-edge graph, and a German query over that German fact also succeeded. Withdrawal of an original German teaching source invalidated the dependent mapping and returned honest German unknown. This demonstrates bounded native trilingual role transfer, not universal translation, fluent multilingual dialogue or Android qualification.

Actual Build16 source-evidence dialogue PASS requalified on Build17: ordinary grounded unknown question `Does Nova support Orion?` triggered native source-rule abduction, independently found two explanations and formulated the concrete discriminating observation `Nova serves Paris?` without a supplied acquisition goal. An unrelated conversation turn did not erase the active question. The later independently supplied `Nova serves Paris.` automatically reopened and verified the original question, returning `That supplies evidence for the earlier question. I can now establish: Nova supports Orion.` No abductive hypothesis was inserted as a world fact, and the final conclusion was inferred from actual source premises rather than stored as a direct base fact. Distinct from giving a canned unknown answer or requiring the owner to restate the original question.

## Build17 — runtime autonomous original parallel lexical acquisition and communicative use, actual full PASS

The original PUD document-disjoint source learner ran inside the actual native kernel from provided original English/French annotated data, independently reacquiring 47 qualified structural-correspondence hypotheses (763 fit sentences, 237 heldout; no supplied lexical pairs or heldout parameter updates). Hash-checked retained original source bank then answered actual direct English→French `government → gouvernement`, English→German `say → sagen`, English→Japanese `film → 映画`, and composed independently fitted German→French `Regierung → gouvernement` and reverse paths through English with explicit shared-original-document limitation. Unsupported `blorb` returned no candidate. The actual ordinary translation request `Translate "government" into French.` returned genuine learned `gouvernement` with 8 original fit and 3 independently heldout aligned role witnesses, explicitly identifying it as a context-dependent lexical candidate rather than claiming fully verified semantic transfer for every sense. Native acquisition, lookup, direct/reverse/pivot and ordinary dialogue all passed. The weak distributional experiments remain inactive as full semantic claims.

## Build17 — native concept definition induction and automatic class-feedback core verified; context persistence correction pending

Twelve independently stated positive and explicitly contrasting negative examples for a novel class `a field unit` supplied ordinary source facts, not a definition. Native fit-only feature conjunction search independently induced `use(entity, Atlas) ∧ support(entity, Orion)` from four positive/four negative fit entities; independently source-disjoint heldout validation produced two supportive positive and two explicitly excluded negative examples, zero unresolved heldout examples, zero omitted facts/features/candidate rows. Control independently proposed an unclassified entity Nova as a meaningful new membership observation instead of asserting it. The later original statement `Nova is not a field unit.` automatically triggered contradiction against the inferred concept and generated the accurate conversational feedback that the prior hypothesis was refuted. Candidate rule remained inactive, absence never false. The final harness check exposed a missing `nativeConceptHypotheses` ordinary context retention field, so full persisted refutation retention remains to be verified in the next build. No claim of that final persistence test passing yet.
