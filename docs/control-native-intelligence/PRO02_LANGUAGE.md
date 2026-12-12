# Pro 02 native linguistic acquisition and grounding

This document records implementation scope. Execution identities and measured results belong to the Pro 02 evidence and reports; source existence does not establish qualification.

## Mechanisms

The existing WP09 aligned-tree induction is now a serializable state machine. Ordinary `text.acquire-grammar` and renewable Control acquisition drive the same node, rule-cost, grammar materialization and surface-selection operations. Retained state includes the source and node cursor, lexical forms, feature domains, rule counts, source support, pending costs and completed independent comparisons. Control separately retains semantic-correspondence induction and source/selection cursors. Native work, committed transitions and admission failures remain distinct. A failed transition retries only its own uncommitted work. One independent WP09 surface realization is still an atomic primitive; this is explicitly smaller than restarting the complete induction.

`cognition.language.diagnose` identifies unknown literal surfaces and forms. Optional exact selection annotations permit evaluator-only localization of missing categories, lexical identities, meanings, feature domains, compositional shapes and semantic conditions. These annotations do not enter fitting, mutate the model or become inferred world facts. Unannotated gaps produce requests for attributed lexical contexts and observable consequences.

`cognition.language.generalize` performs contrastive abstraction over fit-only semantic correspondences. Conditions that vary across witnesses of the same semantic recipe can be removed only when the abstraction does not merge an observed competing recipe. The ordinary parser and generator consume these correspondences. It retains original recipes and source support; it does not invent an unobserved lexical meaning.

The optional `relational-attachments-v1` source construction profile factors annotated dependency trees into lexical heads and individual attachments. Each attachment preserves the exact original characters and final source dependency meaning. Semantic induction learns a reversible object-extension operation from the parent/child relationship. Parsing and generation can combine separately witnessed dependencies into a previously unwitnessed complete structure. The default `source-tree-v1` profile remains available for direct comparison with Pro 01. The two profiles do not establish grounded world semantics merely from dependency annotations.

`cognition.language.ground` tests proposed executable meanings against original input/output observations, then invokes the existing protected engineering evaluator on source-disjoint observations. Programs receive only inputs. All fit failures, independent counterexamples and supported alternatives are retained. The successful result extends the ordinary acquired lexicon with an executable concept containing the exact standard WP09 program and its revision. `cognition.language.apply_grounded` applies an unambiguous acquired meaning to new input through the actual shared continuation engine. It refuses to select one of several unresolved senses silently. No new file format or external inference is introduced.

Candidate programs can come from native construction or attributed existing Knowledge. The grounding mechanism does not claim to have invented a candidate supplied by an external developer. It establishes a computational relationship between a lexical form and observed behavior, conditional on the supplied original evidence and its authority. Finite observational equivalence does not prove unrestricted semantic equivalence.

## Integrity and ownership

All new continuations remain behind the existing trusted host dispatch. Content digests bind exact inputs and detect corruption; they do not grant authority. Grounded lexical meanings retain lexical, candidate-construction, fit and independent evidence roots in the model's existing deletion dependency set. Deleting any dependency invalidates the model for reacquisition under the established conservative retention rule.

Owned source: `src/cognition/language.rs`, its child modules, language tests and original-corpus harness. The shared WP09 change is limited to `native_linguistic_acquisition.rs`, the new `native_linguistic_fitting.rs`, and exposure of that module by the runtime lane. It preserves the immutable upstream reference and must be recorded as an additional integration correction.

## Evaluation and honest limits

The unchanged original Pro 01 reports remain retained. Original-corpus replay must use the exact same pinned documents and partitions; the new profile is an explicit additional experiment. `--diagnose` records per-node diagnoses separately from the trained model. `--construction-profile relational-attachments-v1` selects the factored representation without changing original bytes or expected root meaning. No protected held-out answer enters induction.

Mechanism regressions cover interruption within grammar/semantic fitting, source/criterion tampering, abstraction, novel dependency composition and reverse generation, independent executable counterexamples, unfamiliar executable input, lexical integration and source deletion. Generated regressions establish those mechanisms, not broad real-world language competence.

Remaining problems include acquisition of arbitrary lexical meaning from raw originals, broad discourse/reference/pragmatics, scientific and conversational language beyond acquired structures, unresolved French fused multiword alignment, and independent broad comprehension. The original source diagnosis showed that the retained French alignment gaps involve literal contractions (`du`, `des`, `au`, `aux`) whose annotated components do not have disjoint literal source spans; silently expanding the original text would misrepresent acquisition evidence. That representation problem remains explicit.

The inverse chart now indexes rules by exact category and lexical alternatives by category, leading byte and exact original surface. Indexing skips only transitions the original matcher would necessarily reject. The retained cursor still denotes the original rule/lexical ordinal, so existing parse continuation work remains usable. `referenceLinearScans:true` retains the ordinary matcher as a diagnostic reference for equivalent outcomes and work measurements. Grammar verification, semantic replay and source checks remain active in both paths. This changes neither acquired meanings nor acceptance thresholds.
