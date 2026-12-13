## Active completion campaign: owner-authorized human speech evidence

**This addendum applies to `pro/control-completion-20261213`.** The owner has asked to supply the missing paired human speech evidence so this active run can make a real attempt at the recognition gate. Use only a bounded subset of the following public, attributed **CC BY 4.0** sources, retrieved through an ordinary authorized public route without a new account, payments, accepting terms on the owner's behalf, or bypassing any access restriction:

- **English first:** [OpenSLR SLR12 LibriSpeech](https://www.openslr.org/12/), with its [OpenSLR per-item dataset distribution](https://huggingface.co/datasets/openslr/librispeech_asr). Use selected rows from the publisher's clean training partition for fitting and separately held publisher test-clean speakers/works for evaluation. This is raw speech and text only; do not use any bundled pretrained models, recognizer, vocabulary tuning from evaluator text, or language model.
- **Then French, if reachable:** [OpenSLR SLR94 Multilingual LibriSpeech](https://www.openslr.org/94/) and [publisher AI at Meta per-item distribution](https://huggingface.co/datasets/facebook/multilingual_librispeech), French configuration. Use the same disjoint ownership and holdout rules. Do not fetch the multi-gigabyte archives.

Start on English with a small deterministic **clip-level** acquisition from public dataset rows, pinned to a dataset revision/official release and immutable clip IDs; a modest pilot, not automatic bulk mirroring. Bound the total retrieval to **100 MiB** and the initial run to existing authorized compute, no purchases. Record source URLs, attribution, dataset revision, clip hashes, speaker/work/chapter and split. Keep fit/dev/test speakers and source works disjoint and test input plus reference transcripts sealed with the evaluator before fitting. Exclude prior blind listening/negative inputs; do not republish corpus audio or transcripts to this repository. Do not collect or infer personal identity or clone anyone's voice.

These labels are **utterance-level**, not gold 20 ms Unicode alignments. Never split the text evenly across frames, pass reference labels to inference, or reinterpret phone/log-Mel dimensions as Unicode. If the current scorer only accepts externally aligned labels, implement or use the real native CTC sequence/monotonic alignment fit path starting from these paired labels, with a separate bounded proof of alignment quality; otherwise truthfully record the timing/label incompatibility. Freeze the model and decoding configuration before evaluator exposure. The existing native 16 kHz, 320-sample score clock stays exact.

**Hard gate remains actual held-out human audio → transcript through the native scorer/decoder and JNI**, with WER/CER, coverage/abstention, failure classes, and independently held speakers, not fixture vectors, supplied labels or a single repeated phrase. A small successful clip experiment is a pilot only. If the ordinary public item route, required authorization or wall-clock capacity is unavailable, preserve verified source, exact pinned dataset manifest and a runnable acquisition/fit/evaluation command, then continue independently authorized product work without claiming the human gate passed.

---

# Asterion Control: urgent owner authorization for the active Pro campaign

**Applies to `pro/control-native-voice-20261213` only.** Azrael explicitly authorizes this active Pro worker to take on the follow-on work below **as soon as its current assignment reaches a tested checkpoint**, without asking again or ending the active campaign just to seek another prompt. Finish and checkpoint the work in flight first. This extends the campaign; it does not discard already verified work or change the controlling architecture. Use remaining authorized execution capacity on implementation and tests. If the environment interrupts you, leave the strongest tested slice and an exact executable handoff. Maximum verified progress is the goal, not a claim that everything is finished.

## Start here: preserve what just landed

1. Read the actual current branch HEAD and the controlling `OWNER_REQUIREMENTS.md`, `DESIGN_CLARIFICATIONS.md`, and `IMPLEMENTATION_STATUS.json` under `docs/control-native-intelligence/`. Integrate the owner clarifications, CI-001–CI-059, Q01–Q64, and C01–C15 without changing their meaning.
2. Keep the existing recognition, synthesis, blind listening, and voice host work. The observed JNI/session source checkpoint is `b0c64e3dd8718d617645beff91db5a05c7d23470`; use your actual newer HEAD if present. Inspect exactly what each receipt proves. Do not rerun or train on sealed blind cases. A blind listening pass, native unit pass, host JNI pass, and Android device end-to-end pass are separate results.
3. Keep all work on this Pro branch or independent isolated worktrees applied to it. Do not overwrite or merge `dot/control-integration-20261212`, earlier Pro branches, or the immutable WP09 reference. Before edits in any shared Java host file, identify the latest Dot-side interface and document exact overlap. Dot owns runtime/scheduler, Android packaging, and device qualification; Nexus owns its provider and permission contract. Do not rebuild those systems in parallel.

## Priority 1: close the complete native voice transaction, not just its parts

If any part is unfinished, use the actual published branch components to take a permitted recording or controlled input through native streaming recognition, an authentic grounded response, native synthesis, and the Control host output sink in one session. In English and French, demonstrate final transcript and explicit unsupported handling, correct turn identity/context, playable generated PCM, and response-derived words rather than a fixed clip. Independently prove Stop, actual interruption/barge-in, buffer backpressure, stale/replaced turn rejection, permission loss, and failure recovery. Ensure a late recognition result never speaks after Stop or leaks into another turn. Separate valid passive transport from activation, and a supported prompt from open-language competence.

Measure cold/warm first partial, first audio, real-time factor, cancellation latency and memory for the exact runnable host path. Include real held-out or independently controlled samples and honest noisy, silent, wrong-language and unsupported-input negatives using only permitted evidence. Do not claim a user-facing capture path is live without its real lifecycle and permission evidence. No silent Android/cloud speech fallback, fixed demonstration response, substitute pretrained external intelligence, or private capture. Use the existing native contract rather than a competing engine. If already verified at equivalent depth, skip repeat runs and move on.

## Priority 2: native perception that produces useful evidence

Own a bounded missing semantic slice, not another capture/picker UI. Connect existing authorized transient frame transport to a native pipeline that can index and interpret benign screen or document fixtures: layout, visible text where supported, spatial regions, relationships, and changes across frames. Provide a structured observation with source identity, region, freshness, uncertainties, and reasons for abstention. Demonstrate one end-to-end task that uses the observation in Control, such as a question about a displayed document or a contextual annotation, not screenshots fed to an outside model. Include independently authored fixtures with changed layouts and at least one ambiguous, stale, or revoked input; verify they do not produce confident facts. If one competence is missing, implement the smallest real generalizable capability first and extend from there.

Reuse existing permissions. Do not enable background surveillance, activate real sensors, bypass any platform protection, or drive external applications autonomously from perception. Use authorized inert inputs and a local test surface. Keep sensing, semantic interpretation, and action authorization independent.

## Priority 3: connect voice, meaning, and embodiment without cloning Dot's work

Route an actual compatible Character Knowledge voice/policy through the existing Control renderer and host voice boundary. Demonstrate authorized character identity/revision selection, expression or timing bound to real speech events, and Stop or revision change removing the old voice. Show that unsupported Character voice is declared unavailable rather than replaced in secret. Do not author a separate Elysium character, touch Nexus provider ownership, or redo Dot's rendering/lifecycle work.

Then implement one genuinely missing compositional operation from spoken intent to an existing safe Control capability, using only fresh permitted evidence and explicit meaning/uncertainty. Demonstrate paraphrase and a meaningful contrast on a frozen development fixture and reject out-of-scope requests. Keep audio recognition, lexical understanding, inferred intent, authorization, and successful execution as separate receipts. Do not modify the original protected 12, their scoring, or their data. Dot owns the protected-benchmark track and current provenance corrections; do not duplicate them. If identity/intent is blocked, pivot to a substantive benign native compatibility slice: exact supported versioned artifact, binary format or protocol interoperability with round-trip, malformed-input and unknown-version negatives. No vulnerability exploitation, intrusion workflows, or protections bypass.

## Priority 4: give Dot code it can integrate immediately

- Prefer small ordered commits with independent tests, not one sprawling unverified refactor. Add material source, regression evidence, and contract changes to your Pro branch; use exact existing contracts when available. Run targeted local tests before broader ones. Once a lane is blocked, log the precise prerequisite and move to independent work.
- Preserve existing signing identity, production installation/data and Q62 restrictions. No app installation, production release, spending, account or license changes, downloads needing authorization, or unauthorized private data collection. Do not accept SDK licenses or invent hardware results. If an actual toolchain or target is missing, give exact runnable host/Android commands, prerequisites and expected outputs; no mock result may count as APK/device qualification.
- Update the existing implementation evidence only for behaviors actually observed. At each material checkpoint record commit and parent, file boundaries shared with Dot, fixture/provenance, exact commands and results, timing/resources where measured, important negatives, and what remains. Identify the best reviewed integration SHA and exactly how Dot can adopt/revert each slice. Continue while useful independent authorized work remains instead of stopping at a single green suite or producing an architectural report.


---

# 2026-12-13 — Owner clarification: final comprehensive GPT-6 Pro implementation campaign

**Scope: this addendum applies to pro/control-comprehensive-20261213 only.** Continue the substantive implementation of the complete Asterion Control intelligence and application. This is the owner's final available GPT-6 Pro effort for this campaign, not a Work assignment, an architectural consultation, a roadmap request, or an instruction to stop after delivering a report. The broad preceding assignment is a minimum scope, not a ceiling on development depth. Complete as many connected, operational production mechanisms as the authorized environment and remaining capacity actually permit.

Do not restart the architecture, discard the existing implementation, reduce the original requirements to fit current limitations, or merely add additional framework layers. Do not equate adding functions, schemas, fixtures, method names, UI screens, or small successful tests with completion. The intended result is a capable independent native intelligence inside the complete Control product, not a collection of narrow demonstrations.

## 1. Recover and preserve the actual current implementation

- Inspect the live branch HEAD and working tree, controlling owner requirements, design clarifications, implementation status register, all CI-001–CI-059, Q01–Q64 and C01–C15 obligations, prior Pro handoffs, the V6 roadmap and original product trackers. Resolve apparent contradictions using the actual owner-approved chronology; do not silently supersede a requirement.
- The observed comprehensive branch is already seven commits ahead of the completion checkpoint 253ea11b279ea9d6bc12c26947a12dca26526254. It already contains new discourse and correction mechanisms, productive language forms, causal reasoning, induction, repository graph/search, replanning, workspace improvements and incremental cognitive storage. Start from actual newer source if present, not that historical checkpoint. Inspect these mechanisms and their call sites before extending them.
- Use the existing native/control-intelligence runtime and actual Android/Windows integration contracts. Identify the path from an input to native cognition, evidence, operation, result, persistence and recovery. Improve the real paths; do not create an alternate engine that the application never calls.
- Preserve successful mechanisms, exact source identities, data formats, provenance, authority, user settings and established regression evidence. Repair the actual root cause when a path fails. Do not erase a functioning implementation because a more ambitious one is planned.
- Respect the existing branch-specific speech and completion addenda above. The separate voice campaign, any concurrently assigned perception campaign, Dot integration and Nexus/WP09 ownership must not be duplicated or overwritten. Review their actual published deltas and handoffs; document precise dependencies and conflicts. Work on genuinely missing Control-owned mechanisms. Do not force-push, replace a parallel branch, or merge an unqualified candidate into production.
- Maintain the existing architecture and permitted native implementation methods. Do not substitute an unrelated pretrained general intelligence, an external model service, a system speech recognizer, a conventional prompt wrapper, or scripted task responses for the required intelligence. Ordinary permitted non-intelligence libraries and established platform interfaces are not to be discarded merely for being external; retain the binding architecture's distinction.

## 2. Establish implementation depth and evidence before advancing

For every substantive lane, determine the real missing capability, current reachable behavior, representation and algorithms, integration point, adverse conditions, resource bounds and acceptance criteria. Investigate actual source, not only file names or status text. Prioritize bottlenecks shared by many features and complete vertical paths before adding disconnected subsystems.

Maintain the distinction between absent implementation, inadequate implementation, implementation not yet connected, and implementation awaiting qualification. Do not reimplement a completed mechanism because a device acceptance box is open. Do not close an implementation deficiency on the basis of an inert fixture, a mock, a source-only interface, a narrow exact replay or a favorable receipt produced by unrelated code.

## 3. Native language intelligence: make meaning executable

The historical sealed comprehension result of 0/12 and Pro 02's 0/10 complete fresh utterances are serious unresolved evidence, not targets to memorize. Recover the actual failure categories without importing withheld evaluation answers into development.

Extend the existing cognition/language pipeline to support compositional meaning from ordinary English and French rather than a finite collection of recognized phrases. In particular:

- Implement productive morphology, lexical derivation, inflection, agreement, compounding, irregular forms and acquisition of previously unseen words using admissible linguistic and contextual evidence. Keep lexical senses, source provenance and confidence distinct from surface strings.
- Develop robust segmentation, syntactic composition, semantic role assignment, predicate-argument structure, coordination, subordination, relative clauses, quantifiers, negation, modality, tense/aspect, scope and compositional constraints. Preserve meaningful competing analyses instead of manufacturing a single confident interpretation.
- Advance the existing discourse and correction machinery to resolve references across sentences, ellipsis, context, temporal order, entity identity, topic shifts, dialogue intentions and ambiguous pronouns. Treat user corrections as evidence-backed changes with scope and revision, not global string substitutions.
- Represent meaning in a typed native semantic structure that can be used by reasoning, memory, planning, knowledge acquisition and generation. Make ambiguity and missing context operational: the engine should reason over justified alternatives, request clarification when genuinely necessary, and abstain rather than invent a fact.
- Implement productive generation from semantic intent with grammatical and discourse consistency. Make paraphrase, question answering, explanation and bilingual translation preserve roles, quantities, negation, scope, referents and uncertainty. Avoid canned completions and literal token substitution as a substitute for meaning.
- Develop cross-linguistic transfer through compatible semantic representations without assuming that English and French share all surface grammatical properties. Allow new lexical and linguistic knowledge to be learned and revised using independently sourced ordinary material within existing authorization.
- Connect the entire path to actual Control chat and task interpretation: input, semantic alternatives, knowledge lookup, reasoning, action proposal or answer, provenance and durable context. No action may be authorized merely because a parser produced an intent.

Do not optimize against sealed examples or relax their evaluator. Use independently authored developmental examples with meaning-preserving paraphrases, meaning-changing contrasts, unseen vocabulary, ambiguity, long discourse, invalid input and bilingual transfer. Distinguish parsing success from full semantic comprehension, correct generation, translation and successful task execution.

## 4. Productive computational reasoning and search

The historical exposed diagnostic spent approximately 94% of its first three million turns on child/waiter bookkeeping without a complete interpretation. The later local optimization made those turns cheaper, which is not sufficient. Identify and remove redundant computational work at its source while retaining legitimate alternative proofs and exact recovery.

Inspect the real parser, proof search, work queues, waiter relationships, semantic constraints, state equivalence and memoization. Implement the necessary combination of shared subcomputations, canonical state identity, dependency-directed scheduling, incremental chart/proof construction, constraint propagation, subsumption, invalidation, cycle detection, useful-work prioritization and adaptive search. Avoid repeated traversal of already settled equivalent states. Track a meaningful progress measure rather than raw loop or operation counts.

For bounded exploration, distinguish complete, incomplete, suspended, disproven and resource-exhausted results. Preserve evidence and proof obligations, ambiguity, cancellation, exact resumability and alternatives relevant to the task. Any pruning must have a justified applicability condition and explicit consequences. A budget exhaustion must never masquerade as proof that no answer exists.

Make execution interruptible and resource-aware on the real target architecture. Record productive expansions, duplicate states, queue/memory peaks, completed interpretations, time to useful result and recovery properties in authorized targeted host evaluations. Do not claim a speedup solely because individual bookkeeping operations became faster.

## 5. General intelligence, knowledge acquisition and scientific reasoning

Expand the existing typed proofs, exact arithmetic, semantic reasoning, causal and induction machinery beyond narrow supported demonstrations. Connect it to genuine knowledge acquisition and problem solving rather than another generic dispatcher.

- Build and refine concepts, typed relations, constraints, abstractions, hierarchies, compositional rules and contextual exceptions from admissible observations and source material. Maintain identity, version, provenance, scope, support and counterevidence.
- Support deductive, inductive, abductive, analogical, causal and counterfactual reasoning with explicit distinctions between established facts, hypotheses, assumptions, inferred conclusions and uncertainty. Handle contradictions by comparing evidence and contexts; do not blindly overwrite one source or flatten incompatible claims.
- Formulate unfamiliar problems: infer relevant variables and constraints, construct alternate representations, identify missing information, choose methods, check intermediate conclusions, and revise the formulation when evidence conflicts.
- Extend existing mathematical and computational mechanisms with composition, symbolic and numerical methods, dimensional/constraint checks, proof or counterexample search, explicit assumptions and verified result handling. Use appropriate exactness and uncertainty; avoid pretending one finite supported domain is universal.
- Implement substantive scientific investigation: generate competing hypotheses, distinguish correlation from causation, propose discriminating experiments, identify confounds, model predictions, assess measurement uncertainty, interpret results and revise hypotheses. Integrate with authorized Research/Experiment workflows.
- Learn from ordinary documents, source code, observations and user corrections through the existing authorized acquisition paths. Resolve extraction against source evidence; retain links to exact source segments. Distinguish uncertain inferred knowledge from an authoritative source assertion.
- Make new knowledge immediately usable for subsequent inference, generation and planning where justified. Promote learned generalizations only with appropriate evidence, reversibility and applicability boundaries.

Demonstrate connected problem solving on independently constructed unfamiliar combinations rather than enumerating expected answers. Show meaningful counterexamples, contradictions, failed hypotheses and revision of conclusions, not only successful arithmetic or retrieval.

## 6. Engineering competence and independent improvement

Develop the real repository graph/search and software engineering mechanisms already on this branch into a connected engineering workflow.

- Build revision-pinned semantic repository representations across files, languages, symbols, call relationships, data flow, configuration, interfaces, build definitions, dependency graphs, tests and documented requirements. Use incremental indexing with exact invalidation on source changes.
- Reason from observable failures, requirements and actual code to competing defect hypotheses. Trace root causes through call chains and state transitions. Identify impacts, constraints and possible repairs; distinguish probable diagnoses from proven ones.
- Construct and evaluate candidate edits using structured program representations, concrete source spans, expected contracts and regression risk. Preserve unrelated source and established functionality. Support unfamiliar benign repository tasks and bounded native artifact/binary/protocol compatibility through ordinary authorized interfaces; no intrusion, exploitation or bypass of protections.
- Support controlled isolated experiments, comparison of alternate repairs, independent validation, reviewable patches, rollback, and learning from unsuccessful as well as successful attempts. Feed accepted engineering knowledge into future tasks rather than treating each repair as a one-off.
- Advance autonomous improvement of Control's own admissible knowledge, strategies and computational mechanisms through the established candidate/evidence/promotion architecture. Keep accepted runtime separate from candidates; preserve known-good baseline, independent evaluator, authorization, scope, provenance, resource budget and reversible promotion. Do not permit a candidate to rewrite its own evaluation or grant itself additional permissions.
- Distinguish external Pro-authored improvements from improvements discovered, executed, evaluated and retained by Control itself. Source edits made during this campaign do not demonstrate autonomous self-development. A genuine autonomous improvement requires independently attributable discovery and measured improvement on appropriate held-out tasks.

Do not produce an unrestricted self-modification or execution pathway. Preserve existing user authority and sandbox restrictions.

## 7. Autonomous work, planning and execution

Deepen the existing planner, acquisition/replanning, workers, scheduler interfaces and durable execution state instead of constructing a duplicate task engine.

A worker should convert an authorized underspecified goal into a justified objective model, constraints, dependencies, alternatives, milestones and observable completion conditions. It should select appropriate existing capabilities, acquire missing information through authorized paths, execute permitted steps, inspect actual outcomes, revise the plan and retain useful learning.

Implement the missing operational pieces of dependency-aware planning, resource allocation, scoped worker collaboration, conflict detection, independent worker competence, dynamic replanning, partial results, failed-operation recovery, bounded retries, stuck-state detection, durable checkpointing, cancellation and resumption. Make uncertainty and execution status meaningful at each stage. A request accepted by an API is not proof of task completion.

Use durable task and operation identities, idempotency and transactional state transitions where appropriate. Recover from interruption without duplicating irreversible actions or confusing previous and current results. Preserve genuine Stop and revocation enforcement at every execution boundary; never silently restart cancelled work. Long-running work must remain within existing authority, resource limits and approved scheduling. Do not bypass Android security or depend on interacting with a locked foreground UI.

Connect actual planning and reasoning to the existing Work/project interface, workers, actionable progress, useful intermediate artifacts and reviewable outcomes. Dot retains runtime/scheduler integration and physical acceptance; provide compatible source-level improvements and exact handoffs rather than a competing scheduler.

## 8. Scalable memory, learning and continuity

Inspect the newly introduced incremental ControlCognitiveStore changes and existing native workspace/query, memory and persistence mechanisms. Extend them into usable large-scale cognition rather than expensive full-state snapshotting.

Implement necessary storage-backed paging, incremental updates, bounded working sets, semantic and structural indexing, task-aware retrieval, versioned entity identity, provenance, temporal context, contradiction management, user correction propagation, consolidation, compaction, and selective invalidation. Retain the distinction between ephemeral conversation state, durable project knowledge, learned generalizations and sensitive or scoped records.

Ensure authorized multi-worker and multi-project continuity without leaking private data between scopes. Define ownership, revision conflicts, deletion, retention, invalidation of derived content where required, backup and recovery. Preserve encryption, existing storage identities, upgrade paths and transactional guarantees. Use retrieval and memory in native inference, planning, language and learning, not only in a visible conversation archive.

Provide bounded evidence of large working-set behavior, incremental change, retrieval correctness, stale/conflicting knowledge, interrupted persistence and deletion/recovery. Separate logical capacity estimates and measured host results from physically verified phone behavior.

## 9. Native multimodal and embodied intelligence

Respect the separate speech campaign and any independently assigned perception campaign. Inspect their actual source and handoffs before changes. Do not duplicate functioning native capture, recognition, synthesis, raster or document components. Own the missing cross-modal cognitive and product integration, and extend Control-owned perception only where no active parallel campaign owns the same slice.

The raster implementation's 65,536-pixel cap and dominant-border assumptions are evidence of a bounded mechanism, not general scene understanding. Build on the existing authorized transient frame transport and native perception/document pathways. Where appropriate and not duplicated, advance multiscale representation, hierarchical segmentation, layout and spatial relationships, visible text and OCR, semantic objects and affordances, complex document and interface interpretation, temporal correspondence and changing scene state. Preserve source, region, time, transform, confidence, ambiguity and abstention for observations.

Integrate visual and textual evidence with the native semantic graph, discourse, memory, reasoning and task planner. Distinguish observed pixels, accessibility text, inferred objects and authorized actions. Ground any proposed interaction in a fresh observation, coordinate transform, verified target identity, permission and expected result; recheck after change. Do not confuse a guessed target with an authorized action. Use inert permitted fixtures and local surfaces, not real unsolicited capture, background surveillance or unauthorized third-party operation.

Support cross-modal document/page comprehension and translation, native artifact/media interpretation, and genuinely useful visual reasoning. Do not use screenshot loops, accessibility-only substitutes or a remote vision intelligence to claim native understanding. Preserve the supported live transport and permission lifecycle. Keep unsupported formats or observations explicit.

## 10. Native voice and Elysium integration

Do not restart the separate voice repair, retrain on protected evaluations, or repeat already established host demonstrations. Consume its verified native recognition/synthesis/session contracts. Historical 100% WER on three held-out recordings remains an unresolved result unless a later valid receipt proves otherwise. Full native voice acceptance requires actual audio-derived recognition and intelligible response-derived speech, not labels or generated fixture vectors.

For Control-owned integration, ensure conversation turn identity, partial/final semantics, context, speech response, Stop, interruption, route changes, stale-event rejection, bounded buffers and permission loss are connected. Preserve microphone-off defaults and music coexistence. No live microphone or new private recording access is authorized by this clarification.

Advance Elysium as a real operational manifestation of signed Character knowledge, not a generic avatar or static decorative image. Reuse existing renderer, signed Character admission, GLB/motion, selection and native host mechanisms; inspect the actual gaps before coding. Support version-aware Character selection and switching, resource identity and availability, faithful compatible 2D/3D appearance, native articulation, motion/pose/gaze, facial expression, clothing, equipment and accessories; voice/expression synchronization through the existing Sound/voice contract; direct interaction, dragging, screen presence, multiple manifestations and virtual rooms. Connect behavioral and affective state to Character personality, context, memory and appropriate interactions. Keep identity stable across revisions and do not invent absent canonical assets or substitute unrelated voices or designs. Separate Control rendering/interaction from Nexus ownership of Character assets and the relevant specialist engines.

## 11. Complete the real application, not only the intelligence library

Compare current source and reachable integration against the full approved V6 and native intelligence requirements, including original modules. Fix missing functionality rather than cosmetically filling empty screens.

Complete source-level paths for Chat/Elysium landing, conversation handling, Work and projects, workers and task outcomes, Research and Experiment views, computational graphs, native documents/media, artifact creation/export/reopen/reuse, developer and data studios, Skills, automations, memory controls and user-facing evidence/status. Make navigation, rotation, accessibility, lifecycle recovery, failures and unsupported states accurate. Use real native results and actual persistence, not hardcoded demonstration content.

Preserve original Control features and exact ownership: paired Android/Windows workers, watchdog and independent recovery, native cellular WSS and reconnection, authorized actions/tasks/schedules, browser filtering and approved crawlers, downloads through the existing Downloader, encrypted vault and persistent sessions, real embedded VPN/Tor and original modules. Consult the binding V6 tracker (https://github.com/Azrazieliz/Asterion-Comander/issues/3) and its individual tickets. Only approved browser extras and recovery mechanisms are authorized. Do not duplicate the specialist engines, resurrect the retired MCP gateway, alter pairing/signer, or introduce a new connector or transport merely for convenience.

Where physical behavior remains untested but source is complete, preserve it for integration rather than claiming it is absent or reimplementing it. Where an actual source defect blocks the original workflow, repair the existing implementation. Do not count open acceptance alone as proof of missing code.

## 12. Nexus, WP09 and partner interoperability

Respect the owner-scoped Nexus Library contract in https://github.com/Azrazieliz/AsterionNexus/issues/19 and the exact WP09 upstream interfaces. Nexus is Library/provider authority; the internal corpus remains private. Do not create a second Library or export the private corpus provider. Do not redefine the universal Asterion format, change the upstream WP09 reference, or duplicate Art/Sound/3D/Core/Downloader/Rounder engines.

Advance missing Control-side source paths for scoped authorized discovery, stable item/revision/type/size/digest, compatible signed Character/Knowledge/Executable and native document sessions, authorized Nexus-mediated streaming, bounded offline cache, dedicated project-organized Control collection, separately granted artifact creation, committed receipts and verified reopen. Read access is not write or overwrite permission. Revocation, stale revision, unavailable provider, digest mismatch, invalid format, interrupted read, denied grant and cache expiry must produce explicit correct outcomes without broader fallback or exposure of provider credentials.

Use the existing signed partner operation lifecycle for start, actual progress, Stop, failure, verified result and recovery. Record exact consumed contracts and integration prerequisites. Do not invent the partner-side implementation or claim signed cross-app acceptance from a local stub.

## 13. Resource, safety, security and operational integrity

Design for the actual phone-native target, native ARM64 and the established CPU/GPU/NPU dispatch architecture. Preserve established CPU/GPU/NPU budgets, thermal and memory policy, cancellation and fallback semantics. Distinguish source-level dispatch support from a measured target-hardware result. Use bounded caches, incremental/streaming computation, resource accounting, safe admission and explicit pressure handling rather than unbounded memory or background loops.

Preserve authority, permission and revocation, secure sessions, encrypted persistence, data migration, backup/restore/deletion, transaction integrity, power-loss recovery, pairing, credentials, signing identity, existing installed data and owner's privacy choices. Keep sensing, inference, user consent, execution and verification distinct. No unapproved access, account changes, payments, license acceptance, secret retrieval, private-data collection, signing, production installation or release deployment.

## 14. Execution boundary and efficient use of remaining Pro capacity

This is an isolated source implementation campaign with focused authorized local host verification where it materially advances implementation correctness. It is not a request for the full release build, device operations, hardware benchmarking, large training workloads, live external-app execution, new dataset acquisition or broad CI campaigns. Do not trigger new CI jobs deliberately or alter CI policy. Any existing branch-scoped corpus authorization remains limited to that branch and its original bounds. Dot owns integrated Android/Windows build, actual hardware qualification, runtime coordination, live device testing and release preparation. Nexus owns its provider and library implementation.

Prioritize connected native cognition and computational efficiency, then general reasoning/learning and autonomous engineering, then workers and scalable memory; advance multimodal integration, Elysium, product functionality and interoperability wherever independent work is available. These are execution priorities, not permission to stop after the first lane. Reassess relative priority against actual blockers and completed source. Do not spend most of the effort on status reports, massive redundant test suites, speculative rewrites, broad toolchain setup or reiterating investigations already performed.

Make substantive ordered commits as implementation progresses, with narrowly scoped verification and exact evidence where available. If a necessary tool, dataset, upstream contract, asset, or physical prerequisite is absent, record precisely what is missing and continue on another authorized independent source path. Do not create fake fallbacks or downgrade an acceptance gate to evade a blocker.

## 15. Non-negotiable qualification and release integrity

- Preserve sealed evaluation cases, scorer, provenance, split, denominators and original qualification rules. Never tune using withheld answers, replace hard gates with easy surrogates, add test-specific branches, or present the same case twice as independent evidence.
- Distinguish source authored, source integrated, local component verified, end-to-end host verified, independently evaluated and physically qualified. Host success is not Android/device acceptance, and a passing small gate is not frontier-grade intelligence.
- Frontier-grade claims require broad independent comparisons on difficult language, general reasoning, scientific, software, research, planning and multimodal tasks with appropriate resource accounting, repeatability, uncertainty and adverse inputs. Do not make such a claim without evidence.
- Preserve the owner-facing release hold under Q62/Q63 and V6 M13 (https://github.com/Azrazieliz/Asterion-Comander/issues/17). An incomplete replacement must not be installed or distributed. Full signed in-place upgrade, data preservation, live paired workers, original workflows, Nexus interoperability, voice/music coexistence, live visual sharing, screen-off lifecycle, physical Stop, sustained resource behavior and regression acceptance are separate requirements. See original acceptance backlog https://github.com/Azrazieliz/Asterion-Comander/issues/2.
- Do not mark an overall obligation fully qualified merely because a scoped test, fixture, compilation, or receipt passes. Report actual negative results as carefully as positive results.

## 16. Continue implementation and leave an exact integration handoff

Continue actual development through the remaining available authorized capacity; do not stop after a plan, a diagnostic, a single green test or one subsystem if other independent substantive work remains. Do not repeatedly ask for continuation authorization for work already covered here. If execution is interrupted, the repository must contain the strongest coherent source checkpoint that was actually produced.

At each material checkpoint, preserve exact branch, parent and commit identity; changed production paths; concrete operational behavior; existing mechanisms preserved; verified command/result and fixture provenance where applicable; resource evidence and limitations; interface/ownership overlap; remaining source defects and separate qualification blockers. Keep the implementation register truthful and do not inflate completion percentages.

At termination, identify the best integration checkpoint and ordered changes for Dot, prerequisites, merge conflicts, compatibility, migration/rollback, exact host/Android qualification commands where relevant, and a prioritized list of genuinely remaining implementation deficiencies versus device acceptance. Include the precise missing evidence and scope of every important unqualified claim. No automatic production merge or release.

**The final objective is not the largest report, the greatest number of commits, the longest list of APIs, or the appearance of completion. It is the greatest achievable substantive, connected, evidence-grounded advancement of Asterion Control's actual independent native intelligence and complete product while preserving every binding owner requirement.**
