# Native coding and repository grounding qualification

## Coding

The first experiment used one pinned native CPU runtime, matched tasks and an independently executed network-isolated test gate. The tasks cover Android requirements provenance and cross-file symbol navigation. Reference implementations passed the initial 11 checks. The unmodified sources failed the intended assertions.

| Model | Original isolated cases passed | Observed failure | Host peak RSS |
|---|---:|---|---:|
| Qwen3.5 4B Q4 | 0/2 | Three attempts reached the 832-token limit. One yielded an incomplete patch and two yielded no answer text. | 3,812,572 KiB |
| Qwen3-Coder 30B-A3B IQ2 | 0/2 | Output format, source anchors and incomplete edits prevented acceptance. | 11,052,288 KiB |
| Qwen3-Coder 30B-A3B Q3 | 1/2 | The first provenance receipt passed the original gate. Symbol navigation failed patch application and then source syntax. | 13,443,532 KiB |
| Devstral Small 2 24B Q3 | 0 evaluated | Inference timed out at 480 seconds on both cases. | 10,921,528 KiB |

The provenance gate omitted an explicit legacy requirement. A new compatibility check replayed the exact candidate and found that it added `source_set_sha256: null` for legacy input. The verified failure receipt contained one failed and nine passed checks. The Q3 model repeated the rejected change on its first corrective attempt. Its second response failed patch formatting. Its original success therefore establishes partial implementation of one task. The strengthened case accepted no correction.

With reasoning disabled at the same 832-token limit, Qwen3.5 produced an applicable patch for the provenance task after feedback. The isolated suite rejected the result. Both navigation attempts failed before test execution.

| Evidence | Run | Artifacts |
|---|---|---|
| Original native comparison | [46473390878](https://github.com/Azrazieliz/Asterion-Comander/actions/runs/46473390878) | 15405550482, 15404614435, 15404454022, 15405597359 |
| Compatibility replay and direct generation | [46476202812](https://github.com/Azrazieliz/Asterion-Comander/actions/runs/46476202812) | 15404908511, 15407106124 |
| Scoped edit and decoding comparison | [46511468639](https://github.com/Azrazieliz/Asterion-Comander/actions/runs/46511468639) | Matched Qwen3.5 line edits with and without schema constraints, plus 30B Q3 and Qwen3.6 35B IQ2. Results tracked in the workflow. |

An independently authored implementation of the source-set digest and its legacy handling merged in [#74](https://github.com/Azrazieliz/Asterion-Comander/pull/74) at `192bbe782e6cb6c6fb43f2f94d1cc75f13cc877e`. The branch passed 13 local profile, staging and requirement checks and [46511009586](https://github.com/Azrazieliz/Asterion-Comander/actions/runs/46511009586). The combined changes passed 54 local checks. This change counts as product progress and as a verified reference repair.

## Shared representations and source continuity

The shared-representation study trained paired projections from the approved retrieval model and Qwen2.5-Coder on 90 Click and Flask cases. It selected checkpoints on 38 Requests cases and tested once against the 32 Control cases. The specialist alone scored 21 of 32 first results. Joint training scored 21, 20 and 21 across three seeds. Masking the coder in the joint network returned 21 on all three seeds. The retriever-only residual scored 22 in all three seeds and the shuffled-label arm also reached 22 once. The sample supports no adoption decision. Actual learned weights, per-case ranks, source vectors, provenance and generations are retained in the evidence archive with SHA-256 `249956d19c402a5d11ec31fe536141f90234676cf6b42cc7c295bbc89b81edce`.

The dedicated retriever merged in [#73](https://github.com/Azrazieliz/Asterion-Comander/pull/73) at `f86077254df2ab93e16e69a8ca34e65a26b2ca6b`. [Source gates](https://github.com/Azrazieliz/Asterion-Comander/actions/runs/46510516624) and 41 local checks passed. Native CPU inference recovered a real Cycle reservation result and six exact selected or requested source passages. A worker restart reproduced the search result.

The same native engine also switched from Qwen3 retrieval to Qwen3.5 generation and back with a one-model limit. At each checkpoint the router reported the expected model loaded and the other model unloaded. The first cached retrieval took 0.921 seconds, the short completion took 13.836 seconds and resumed retrieval took 0.786 seconds. The final evidence matched the initial result byte for byte. The test exercised a Linux host with local weights and the existing SQLite ledger.

Engineering acceptance on difficult real repositories, meaningful accuracy gains from collective training, mobile memory and performance qualification, and integrated physical-device acceptance remain open. No reasoning foundation or production model was promoted.
