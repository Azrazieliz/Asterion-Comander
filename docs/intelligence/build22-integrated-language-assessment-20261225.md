# Build 22: integrated native language assessment

**Verdict:** no production qualification. All five combined suites stopped at an unmet assertion. There are useful partial capabilities and a release-blocking defect: a Japanese question can become a false remembered statement. This build must not be presented as reliable conversation.

**What actually ran:** unchanged frozen B22 native host executable `--host-continuation`, SHA-256 `05b0b579506c80a871ddebd575568b142a8f48e9f29440ad55506ed82af4339a`; starting context `013b889c5a2b0387ecdd5abf2effd8ac0a5f33888b1105b9bb65c262e5be8fe8`. Source assertions and scenarios were specified by the harness. Control produced the role structures, dictionary candidates, answers and state changes. No Android execution, new external model, production activation or claim about unrestricted conversation.

| Host path | What passed | What did not |
|---|---|---|
| Japanese case-marked clauses | Explicit declarative 太郎が本を読む。 was parsed and stored with the original subject and object. | The corresponding full-width-mark question was parsed as **assert**, even where its result looked supported. Worse, an unobserved proposition 太郎が魚を読む？ was newly asserted and incorrectly reported supported. Source punctuation inventory attested ASCII `?`, but the parser interpreted “not in question inventory” as “assert”. The aggregate test failed. |
| Japanese source interrogatives | The original declarative setup succeeded. Compact dictionary witnesses exist separately. | 誰が本を読む？ returned unresolved with no meaning. Subsequent object and source-withdrawal assertions did not run. No integrated WH qualification. |
| Cross-language source transfer | Direct source dictionary checks, ambiguous Japanese lexical candidates for “microscope”, conditional French answer “Mira” for «Qui possède Atlas ?», and the English source assertion passed. | «Wer liest Vega?» now produces the complete correct source-local query `de:lesen(?answer,vega)` (B21 did not produce a reading). B22 still returned unknown, not Vera. The source-case reconstruction had finite-form observations, but did not propagate their explicit count into the separate conditional dictionary-transfer stage. No German answer or withdrawal pass. |
| Automatic source-language routing | Frozen source calibration recorded 3,569 acceptances among 4,000 held-out in-language examples, all accepted correct, not universal open-set identification. Four separate candidate-language checks, short name abstention, and two Spanish/Portuguese full-confidence abstention checks passed. In ordinary automatic routing French returned the qualified answer Mira without the user specifying French. | German automatic routing recovered the source-local query but not “Vera”; suite stopped before its final ordinary single-name case. |
| Active reference clarification | Three source observations parsed and stored, including both positive and negative contrast evidence. | “Does it serve Paris?” stopped before the contrastive planner, as linguistic acquisition required; no discriminating question was offered and the “Yes” follow-up was not executed. The separately tested planner is not evidence that this ordinary Chat path worked. |

**Post-freeze, not executed on this host:** the live Japanese reader now maps compatible terminal marks to attested source punctuation, preserves byte offsets, and requires positive declarative evidence rather than treating an unknown force as assertion. New regression checks validate the actual speech act and absence of inserted facts, not just an answer word. Live German case reconstruction now propagates the independently measured finite-form count. Neither repair changes the frozen binary or establishes that a future build passes. Japanese live repaired file SHA `ac762931dd925e9bea2236bfbada235dabb91654c571c42f159aa8e078cfa1cd`; German live repaired file SHA `47c5ee4818a1c8043a236dc1756d468597f56534b4f93d13967cf0757b6fd7a1`.

**Reproduction:** run each `tests/relative_conjunction_actual/verify_<path>.py KERNEL SOURCE_CONTEXT OUT` on this frozen executable. The Japanese case harness was subsequently strengthened in live source; newly added assertions are not B22 evidence.

| Exact original run log | SHA-256 |
|---|---|
| `japanese_case_roles.log` | `d303bfe27616419a39e6cdbbe14c403e312e93edc152625448f20a994c8e5595` |
| `original_interrogative_dialogue.log` | `75cd233673be4e0e99921d192e3b8c26840671dc916c6f88aee4d5676e1b45cb` |
| `interlingual_source.log` | `de8065e5f2c5a1eb9f10ee8225ac2065e81ae6ed1c752e784c898a2efdbbe180` |
| `automatic_language.log` | `c4d6316ff4bddadaf27391c57e06f9fd03167157a578cccbe3648c3b0c9ed193` |
| `active_reference_inquiry.log` | `c8d1803b7a98af91146ff80915978d40ecc5301cb3b7ec0ed89d1529dedaab5e` |
