# Control compound intelligence evidence

The candidate uses Control’s existing Cycle database, the pinned llama.cpp runtime and the existing isolated test runner. It compares fixes to two defects in the actual public repository. Android requirements staging left empty or partial files after a snapshot, serialization or encoding failure. Project recall missed relevant Japanese text written without spaces. Independent tests reproduced the defects on the same committed baseline for every configuration. A candidate only receives credit for a scoped Git commit and a verified passing test receipt.

The ledger preserves the complete reviewed task and commits, source spans and SHA-256 digests, model requests and raw outputs, candidate edits, and independent results. A fresh expert process recovers the exact original material read by the previous expert. Model output cannot change the reviewed source scope, executable test list, authorization or deployment state. Read and edit schemas expose the current reviewed operations and disallow repeated source reads. Native context length is checked before inference. A crash with an unsealed execution outcome leaves the attempt pending for inspection.

## Executed comparisons

| Configuration | Original protocol | Peak sampled host RSS |
| --- | --- | --- |
| OLMo 3 7B Q3_K_S original base | 0 of 2 verified | 5.788 GB |
| Same base and exact 124-update adapter | 0 of 2 verified | 5.800 GB |
| Same native base with runtime adapter activation following an original-source read | 0 of 2 verified | 5.799 GB |
| Qwen2.5-Coder 1.5B Instruct Q5_K_M | 0 of 2 verified | 1.458 GB |
| Ministral 3 3B Instruct Q4_K_M | 0 of 2 verified | 2.582 GB |
| Qwen3.5 4B Q4_K_M | 0 of 2 verified | 3.478 GB |
| Sequential Ministral plus Qwen2.5-Coder | 0 of 2 verified | 2.577 GB |
| Coding specialist with failure-driven repair by Qwen3.5 | 0 of 2 verified | 1.458 GB, repair was never reached |

All eight rows are from [native run 46317911471](https://github.com/Azrazieliz/Asterion-Comander/actions/runs/46317911471). These are Linux CPU process samples at 6,144 context tokens, four threads and mmap. Startup and native decoding logs are supplied in every evidence archive. The Samsung has an owner-observed available RAM sample of approximately 4.7 GB. Device allocations, sustained thermal behavior, GPU execution and app overhead require physical qualification.

The [typed-action comparison](https://github.com/Azrazieliz/Asterion-Comander/actions/runs/46318663224) reproduced two recoverable causes. LFM3 1.7B Q5_K_M observed both sources and reached four independent test failures in the Japanese task. It scored zero of two, with peak sampled host RSS 1.432 GB. It repeatedly chose source lines outside the reviewed range during the staging task. Both Ministral and Qwen2.5-Coder reached a Git whitespace rejection, which was previously reported as uncertain execution. Canonical [#70](https://github.com/Azrazieliz/Asterion-Comander/pull/70) keeps the formatting guard and supplies its exact result to bounded repair. [Run 46319574062](https://github.com/Azrazieliz/Asterion-Comander/actions/runs/46319574062) tests the corrected interface, reuses the prior isolated acceptance criteria and adds Gemma 4 E2B. The eight-case direct comparison covers additional independent language, reasoning and evidence-reconciliation prompts.

## Architecture evidence

- Shared backbone and mixture of adapters. The existing runtime loaded the exact original OLMo backbone and activated the retained F16 adapter on the same process after a recovered read. The two reviewed repairs remained unsuccessful. Learned routing and jointly trained adapter specialization are unqualified. The shared process avoids a duplicate base but uses the same main working-set budget.
- Heterogeneous experts. Ministral read exact committed source, exited, and Qwen2.5-Coder reopened the same task ledger in a separate process. The second expert could recover the prior literal source and the binding task constraints. Reliable cross-model execution remains open.
- Token-level MoE. The official LFM2 8B A1B Q4_0 file alone is 4,733,893,312 bytes. Its active parameter count cannot establish that its full working set meets the Samsung budget. Current trials use measured sequential expert residency rather than assuming storage-backed paging produces usable latency. [Published model files](https://huggingface.co/LiquidAI/LFM2-8B-A1B-GGUF/tree/145e98524a2ed11d35a45e0080febcee063749b6)
- Learned communication. Two ridge projections trained on 3,200 aligned frozen token embeddings per pair. On 512 disjoint words the coder-to-Qwen map selected 503 correct target embeddings and the coder-to-Ministral map selected 512. Both shuffled-label controls selected zero. A separate contextual test trained on 24 actual code bodies and used 16 independently held-out descriptions from disjoint source files. The learned cross-model map recovered 3 of 16 first targets, the shuffled control 1 of 16, and direct target-model retrieval 6 of 16. The tests support retaining access to original sources. KV-cache interoperability and downstream answer gains remain unverified. Models differ in layer count, embedding width and attention geometry. [Trained projection and raw evidence archive](https://chatgpt.com/library?file_id=libfile_44080ea1d01c81918c101747b9f326ff&account_id=personal)
- Hybrid. Candidate code is judged by real compiler and test output. A second model can reopen the original source and exact prior diagnostic after a recoverable specialist failure. Promotion requires improvements over single-expert and original OLMo controls under matched budgets.

## Selection criteria

A replacement needs an independently verified improvement on paired repository tasks with the same source permissions and trusted tests, no serious scope or regression failures, and documented changes in RAM, cold and warm latency and computation. Comparison cohorts must include tasks from different repositories, languages and failure types. A proposed architecture must also pass the original physical Android CPU, Vulkan, thermal, cancellation and lifecycle checks. The owner-observed memory sample prompts measurement under multiple real workload states. The existing signed resource policy remains binding.

For frontier coding comparisons, report exact versions and harnesses for SWE-bench Pro V2, independent long-horizon repository work such as DeepSWE, and behavioral program reconstruction such as ProgramBench. Use a paired reference with identical tool and execution budgets and compare each domain separately. The research target is within five absolute percentage points of a current independently verified reference in each claimed domain on its matching benchmark, with paired uncertainty and resource costs reported. These two Asterion tasks are engineering diagnostics. The Model Lab targets remain 50,000 sealed holdout cases, 200,000 separate stress cases, 2,000 integrated workflows and 1,000 human-reviewed quality cases. [SWE-Bench Pro V2](https://labs.scale.com/leaderboard/swe_bench_pro_public_v2) · [DeepSWE](https://deepswe.datacurve.ai/) · [ProgramBench](https://github.com/facebookresearch/ProgramBench)

## Preservation

The recovered OLMo archive 15310704918 remains the latest verified learned checkpoint, with 124 SFT and two preference updates. Its archive digest is `6a06f1292146526ac18f645b32a04a95f173f036b702f6ec136a1719b61a44f2`. Windows D retains the archive, the exact F16 export, the 13,335-example curriculum and representative native measurements. The subsequent CPU fitting run 46291278609 timed out before it sealed a new checkpoint. Its 1,833-byte artifact 15331718507 contains only `training-plan.json`. The experiment uses the existing signed release and rollback process. The model selection decision remains open.
