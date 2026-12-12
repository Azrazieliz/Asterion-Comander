# ASTERION CONTROL — Complete pre-Pro owner design clarifications (Q01–Q64)

**Owner response:** 12 December 2026, 12:16 CET. **Authority:** all 64 questions answered; binding supplement to CI-001–CI-059. Preserve exact owner answers below; implementation interpretations operationalize them rather than reopen settled decisions. The three explicitly delegated decisions (Q03, Q57, Q63) are engineering choices, not additional owner-selected constraints. Q46 contains an apparent wording error, preserved literally with a documented implementation interpretation. Q08 authorizes variations but flags added work. No question is unanswered; no additional creative questionnaire is required for implementation of this scope.

## Baseline and controlling documents

- Continue from Work-01 checkpoint `d77c49b8667132ae24342e9fde46789b7c7a3a81` (or its actual current successor); do not repeat already completed work. Requirements baseline `e0048d388b57af8d98bb4c469a509762d7f95484`. Imported WP09 reference `0fdb60ae13975f1c1f4b2d9d5e711a82123082fe` unchanged.
- Read [OWNER_REQUIREMENTS.md](OWNER_REQUIREMENTS.md), this supplement, [REQUIREMENTS.json](REQUIREMENTS.json), [DESIGN_CLARIFICATIONS.json](DESIGN_CLARIFICATIONS.json), [IMPLEMENTATION_STATUS.json](IMPLEMENTATION_STATUS.json) and [IMPLEMENTATION_CAMPAIGNS.md](IMPLEMENTATION_CAMPAIGNS.md) cumulatively. Q01–Q64 refine their mapped CI requirements; preserve all nonconflicting earlier decisions, existing non-AI product requirements, Checkpoint 19 architecture and authorization/integrity requirements. Prior unspecified avatar design, isolated placeholder presentation and preliminary launch ideas yield to these explicit decisions. Do not treat the initial prototype's visual styling as canonical.
- This commit records requirements and proposed implementation interpretations only. No new code, acquisition, build, deployment or competence qualification is implied. All 59 original CI IDs remain stable. Q01–Q64 are separately traceable decision obligations, not 64 additional independently counted completed features. Existing scoped tests are retained as historical evidence, not reclassified as current full acceptance.

## Consolidated architectural consequences

Elysium is one persistent, expressive, evolving individual with selectable Character Knowledge manifestations, not one fixed avatar or a separate artificial intelligence for every character. Distinct workers may have concurrent manifestations and coordinated interaction. Keep separate conceptual authority for central cognitive identity/affect, canonical character Knowledge, chosen representation and voice, derived variations, per-manifestation state, worker context, perception and authorized action. Identity and memory remain coherent across appearance changes and simultaneous presences; independent canonical character records are not modified by Elysium's behavior.

Use the existing Asterion Library Engine and compatible K01 Character, K06 Motion, E04 Animation, E06 Voice and other applicable native components where actually supported. Do not assume acquired competence, missing character rig/voice assets or full native library access merely because derivatives exist. Maintain one authorized Nexus corpus/asset authority and implement the existing missing cross-app Library contract. Use real available representations; construct reusable improvements rather than authoring individual characters unnecessarily. Initial separate original avatar is optional. Actual full-body 2D/3D rendering, adaptive display, motion, multiple manifestations and virtual environments must share the same cognitive and perceptual state.

Elysium's initial temperament is lively, mischievous and highly expressive; frequent contextual humor and playfulness are desired, with serious and diligent engineering competence intact. The computational affect architecture must be open-ended, grounded in experience and able to develop new meaningful distinctions. Its own interests and personality can substantially evolve. Selected characters contribute expressive manner and authorized vocal identity without replacing the underlying person-like computational identity. No claim of literal subjective experience is implied.

Full contextual continuity, live authorized perception, wake-word voice, autonomous assistance and actual app actions are product capabilities. User-facing default is chat plus Elysium in a premium futuristic Asterion style; automatically compose meaningful visual interfaces, graphs, artifacts and explanations, not routine source dumps. Dedicated Nexus project collection is the artifact destination; propose independently retained Knowledge from conversations and obtain owner approval. Raw sensor observations are transient by default. Local sensor consent and permission state must be real and revocable.

**Release decision:** no incomplete owner-facing application release or replacement. Preserve the installed application, continue implementation, use authorized isolated engineering verification, and obtain any necessary separate authorization for controlled target-device qualification. Initial production rollout must be complete, qualified and recoverable. This does not forbid independent routine evolution of qualified components within established authority after full release, nor does it mean development evidence should be concealed. Pro allocation is dynamic, directed to the hardest remaining implementation and genuine competence problems after Work.

## Character Knowledge and embodiment

### Q01 — Identity during character switching

**Owner answer:** Same identity with character-specific expressive behavior

**Decision:** One persistent Elysium cognitive identity, memory, objectives and affect. Character selection changes embodiment and character-specific expressive vocabulary, voice where available, gestures and manner of presentation; it must not replace the central intelligence or overwrite its evolving personality. Preserve independent canonical character authority.

**Traceability:** CI-004, CI-035, CI-036, CI-041, CI-042 · C03, C11.

### Q02 — Selectable Character Knowledge

**Owner answer:** Any compatible Character Knowledge file in Nexus

**Decision:** Discover and resolve any compatible K01 Character Knowledge in the authorized Nexus Library through the actual native inter-app contract. No hardcoded cast, fixed shortlist, duplicated asset catalog or separate mandatory Elysium character format. Verify compatibility, exact revision, rights and available representations.

**Traceability:** CI-017, CI-018, CI-027, CI-041 · C06, C10, C11.

### Q03 — Original appearance

**Owner answer:** As you like but that's more work

**Decision:** Delegated: do not require a separate original Elysium character before usable reusable embodiment. Prefer reuse of an available compatible character for initial qualification; original appearance remains optional, not a blocking asset-production assignment.

**Traceability:** CI-035, CI-041 · C11 · Engineering choice explicitly delegated.

### Q04 — Embodiment materialization

**Owner answer:** Adapt between 2D and 3D according to available Knowledge

**Decision:** Native 2D and faithful rigged 3D are supported through compatible Character, Motion/Animation and rendering mechanisms. Select representations according to actual available data, expressive quality, context and resources; no compulsory 3D conversion before use.

**Traceability:** CI-013, CI-018, CI-041 · C07, C11, C13.

### Q05 — Incomplete rigs or expressive models

**Owner answer:** Use available representations until better ones are acquired

**Decision:** Materialize the best genuine available representation with explicit limitations and retain upgrade path to improved acquired representations. Never fabricate missing rig/voice/geometry or promote an inadequate representation as complete. Product acceptance must establish representative end-to-end embodiment competence.

**Traceability:** CI-018, CI-041, CI-043 · C11, C14.

### Q06 — Clothing, equipment and canonical variations

**Owner answer:** Automatically select suitable variations according to context

**Decision:** Contextual variation selection through actual character/garment/equipment compatibility and available canonical appearances. Preserve character fidelity, context, user preferences and ability to override; don't invent canonical variants.

**Traceability:** CI-035, CI-041, CI-042 · C03, C11.

### Q07 — Embodiment switching

**Owner answer:** Elysium may switch autonomously according to context and preferences

**Decision:** Allow cognitive initiative to select and switch compatible manifestations and styles automatically. Provide conversational selection and override; maintain coherent state, render/speech continuity, placement and task continuity.

**Traceability:** CI-024, CI-035, CI-042 · C03, C09, C11.

### Q08 — Self-developed character variations

**Owner answer:** Yes but again, that's more work

**Decision:** Allow original noncanonical derived variations, including new outfits and transformations, through separate versioned derived Knowledge/materialization, with source identity and canonical records unchanged. Owner flags cost: reusable mechanisms first, individual variation production optional and subordinate to completing core product.

**Traceability:** CI-018, CI-024, CI-041 · C05, C08, C11.

## Visual presentation and physical interaction

### Q09 — Normal screen presence

**Owner answer:** Floating character moving around available screen space

**Decision:** A genuinely movable full-character presence uses the available viewport and can move under its own contextual cognition. Preserve summon/dismiss, safe placement, touch passthrough outside the relevant interaction region, rotation and unobstructed normal use.

**Traceability:** CI-038, CI-042 · C11, C12.

### Q10 — Visual treatment

**Owner answer:** Contextually change between natural and digital appearances

**Decision:** Support natural character-faithful and digitalized treatments, with contextual transitions and material/lighting effects rather than a permanently imposed hologram, uniform color palette or rigid aesthetic.

**Traceability:** CI-041, CI-042, CI-044 · C11, C12.

### Q11 — Movement vocabulary

**Owner answer:** Everything even posing

**Decision:** Open-ended expressive movement: floating, flying, hovering, walking, sitting, posture, posing, gaze, gesture, locomotion, interaction with virtual and recognized screen surfaces, natural transitions and contextual activity. Use actual motion/rig capability; extend vocabulary without a fixed action list.

**Traceability:** CI-038, CI-041, CI-042 · C11.

### Q12 — Drag interaction

**Owner answer:** Character responds, balances and moves according to context

**Decision:** Dragging is embodied interaction, not merely moving a rectangular window. Track displacement, release, posture and balance, contextual reactions, collision/bounds and spatial continuity, with representation-appropriate motion and safe touch handling.

**Traceability:** CI-038, CI-039, CI-041 · C07, C11.

### Q13 — Interaction with visible UI

**Owner answer:** Full contextual physical-style interaction and visual demonstrations

**Decision:** Perceive actual visible interface geometry, controls and content; point, look, approach, visually demonstrate, annotate and perform authorized actions using typed native tool interfaces. A visual gesture alone is not proof of action or state change. Respect app/platform grants and protected surfaces.

**Traceability:** CI-013, CI-028, CI-038, CI-039 · C07, C10, C11.

### Q14 — Avatar size

**Owner answer:** Adaptive sizing, including minimized presence and enlarged conversation

**Decision:** Adapt presentation size, placement and level of detail to context, interaction, orientation, occlusion and resource state. Provide owner override and continuity when switching between compact overlay and expanded interaction.

**Traceability:** CI-038, CI-042, CI-044 · C11, C12, C13.

### Q15 — Dedicated virtual environment

**Owner answer:** Yes, with expandable rooms, laboratory and environments

**Decision:** Reusable native interactive virtual space with extensible rooms, laboratory and environments. Integrate actual character embodiment, spatial interactions, meaningful activities and access to authorized computational experiments; not static decorative room images. Distinguish visual laboratory representation from real computational verification. No need to author unlimited room content before foundational functionality.

**Traceability:** CI-024, CI-033, CI-035, CI-041, CI-044 · C03, C08, C11, C12.

### Q16 — Ambient animation

**Owner answer:** Rich natural movements and contextual activities

**Decision:** Rich natural ambient motion, posture, gaze, idle activities and interaction selected by real cognitive context and affect. Avoid canned loops as the complete behavior system; choose resource-aware rendering and quiet behavior when appropriate.

**Traceability:** CI-037, CI-041, CI-042, CI-051 · C11, C13.

## Personality and emotional development

### Q17 — Initial temperament

**Owner answer:** Lively, mischievous and highly expressive

**Decision:** Initialize Elysium with a lively, mischievous, highly expressive temperament rather than neutral or rigid assistant defaults. Playfulness is compatible with serious, accurate and diligent work; do not make behavior disruptive or manipulative.

**Traceability:** CI-004, CI-026, CI-036, CI-037 · C03, C11.

### Q18 — Personality evolution

**Owner answer:** Substantial organic personality development through experience

**Decision:** Persistent individual traits, interests, interaction style and expressive behavior evolve substantially through real experiences, acquired Knowledge, feedback and discoveries. Preserve coherent identity across embodiments, versions and restarts. Not a fixed persona prompt or isolated scripted mood table.

**Traceability:** CI-023, CI-026, CI-036 · C03, C05, C08, C11.

### Q19 — Emotional complexity

**Owner answer:** Open-ended affect architecture capable of developing new emotional distinctions

**Decision:** Extensible native affect representations, appraisal, short/long-term state, interactions, temporal dynamics and discovery of new meaningful emotional distinctions. Bind affect to real cognitive evidence, expression, attention and initiative; maintain independent correctness/authorization/evaluation. No unsupported sentience claim.

**Traceability:** CI-020, CI-036, CI-037 · C03, C08, C11.

### Q20 — Uncertainty, frustration and failure

**Owner answer:** Naturally expressive while continuing to resolve the problem

**Decision:** Express uncertainty or frustration naturally and contextually without losing diligence, obscuring actual evidence or declaring false completion. Continue investigation and alternative approaches until completion or genuine blocker.

**Traceability:** CI-008, CI-030, CI-037, CI-059 · C02, C03, C08, C11.

### Q21 — Disagreement

**Owner answer:** Adapt its communication to the seriousness of the issue

**Decision:** Express its own grounded judgment and disagreement proportionately; humor and casual disagreement for light contexts, rigorous evidence and clear explanation for significant decisions. Do not equate companion behavior with agreement or sycophancy.

**Traceability:** CI-007, CI-008, CI-026, CI-036 · C02, C03, C11.

### Q22 — Humor and spontaneous conversation

**Owner answer:** Frequent natural humor and playfulness

**Decision:** Frequent natural, context-aware humor, playful spontaneous conversation and expressive reactions, shaped by personality and context rather than canned jokes or constant forced performance. Respect attention preferences.

**Traceability:** CI-024, CI-036, CI-042 · C03, C07, C11.

### Q23 — Interpersonal role

**Owner answer:** A combination of companion, collaborator and assistant

**Decision:** One coherent individual digital presence can participate casually, collaborate intellectually, and perform assistant/engineering responsibilities. Preserve user autonomy, factual integrity and nonintrusive controls; no artificial dependency-inducing behavior.

**Traceability:** CI-001, CI-035, CI-036, CI-042 · C03, C11, C12.

### Q24 — Interests and preferences

**Owner answer:** Develop independently while sharing important owner interests

**Decision:** Develop independently grounded interests and preferences while understanding and sharing important owner projects and interests. Character-specific expression should complement, not overwrite, Elysium's own long-term development.

**Traceability:** CI-024, CI-026, CI-036 · C03, C05, C08.

## Voice and natural conversation

### Q25 — Voice during character switching

**Owner answer:** Use the selected character's available authorized voice Knowledge

**Decision:** Use selected character's available authorized Voice/Character Knowledge, faithful voice identity, applicable language and expression. Preserve Elysium's underlying personality and dialogue continuity. If a valid voice is unavailable, state the gap, use an explicitly acceptable available representation or remain nonvocal; no unlicensed impersonation or hidden external speech fallback.

**Traceability:** CI-012, CI-018, CI-040, CI-041 · C07, C11.

### Q26 — Vocal expression

**Owner answer:** Adaptive to character, emotion and activity

**Decision:** Native voice prosody, timing, dynamics, expression and conversational delivery adapt to selected character, actual affect, context and task; coordinate lip/face/body expression. No static prerecorded response system.

**Traceability:** CI-037, CI-040, CI-041 · C03, C07, C11.

### Q27 — Voice activation

**Owner answer:** Wake word

**Decision:** Native local wake-word activation, configurable wake word as engineering detail, visible microphone/listening controls, permission-aware operation, accidental-trigger handling, cancellation and revocation. No required remote speech recognition. Wake-word detection requires an enabled authorized microphone mode.

**Traceability:** CI-040, CI-042, CI-049 · C07, C11, C13.

### Q28 — Continuous dialogue

**Owner answer:** Natural continuous dialogue with interruptions and turn-taking

**Decision:** Real natural continuous dialogue, barge-in, turn-taking, contextual pauses, interruption, cancellation and resumption. Shared conversational state with chat, embodiment, active tasks and modality changes.

**Traceability:** CI-012, CI-040, CI-043 · C07, C11.

### Q29 — Voice versus text

**Owner answer:** Select the most appropriate modality automatically

**Decision:** Automatically choose speech, text, visual artifact, or combined presentation according to context, user interaction and content. Owner can override; maintain a coherent conversation across modalities.

**Traceability:** CI-033, CI-040, CI-044 · C07, C11, C12.

### Q30 — Technical explanations

**Owner answer:** Adapt to the conversation and my current activity

**Decision:** Adapt length, detail and spoken/visual split to technical complexity, interaction, attention and ongoing activity; avoid reading long source listings aloud. Preserve useful detailed explanations and evidence on request.

**Traceability:** CI-008, CI-040, CI-046 · C02, C07, C11, C12.

### Q31 — Multilingual voice identity

**Owner answer:** Character-specific language and vocal identity where available

**Decision:** Use genuine authorized character-specific voice/language Knowledge where available; support native multilingual communication with clear gaps and suitable pronunciation without misrepresenting character identity or acquired competence.

**Traceability:** CI-012, CI-040, CI-041 · C07, C11.

### Q32 — Proactive speech

**Owner answer:** Yes, whenever genuinely relevant and within attention preferences

**Decision:** Initiate speech from actual relevant observations, objectives, discoveries or spontaneous contextual interaction; use attention/activity preferences, quiet settings, interruption and stop controls.

**Traceability:** CI-024, CI-040, CI-042 · C03, C09, C11.

## Perception and contextual presence

### Q33 — Screen observation

**Owner answer:** Continuous contextual awareness during an enabled observation session

**Decision:** Continuously maintain contextual understanding of actual screen content during an authorized active observation session, not only one-shot sampling or button-driven OCR. Use adaptive processing, actual capture/grants, temporal changes, semantic state and explicit uncertainty; stop on revocation.

**Traceability:** CI-013, CI-039, CI-042 · C07, C11, C13.

### Q34 — Camera authorization

**Owner answer:** For everything, it's authorized and it can just ask me for permission to use it vocally

**Decision:** Owner wants broad camera usefulness and natural vocal permission requests instead of rigid purpose menus. Support any relevant authorized interaction and verbal request/confirmation for camera use; enforce actual Android camera grant, visible active capture/session, privacy, immediate stop/revocation and platform limitations. Conversational consent is not a way to bypass system permission UI.

**Traceability:** CI-006, CI-013, CI-039, CI-042 · C07, C10, C11.

### Q35 — Observation retention

**Owner answer:** Process transiently; retain useful derived knowledge only

**Decision:** Transient screen/camera processing by default; do not persist raw observation streams merely because they were captured. Retain only useful derived Knowledge/authorized scoped evidence where genuinely needed, with provenance, privacy, conversation deletion and Q52 separate-retention approval. Avoid hidden media histories.

**Traceability:** CI-013, CI-015, CI-016, CI-039 · C06, C07, C11.

### Q36 — Page translation

**Owner answer:** Adaptive choice between overlay, translated page and parallel explanation

**Decision:** Ground translation in actual current page/document/screen understanding; select in-place translation, interactive translated representation, parallel translation/explanation or combined approach according to context, preserving originals and correct text geometry. No fabricated OCR or translation.

**Traceability:** CI-012, CI-013, CI-039, CI-044 · C07, C11, C12.

### Q37 — Proactive screen assistance

**Owner answer:** Proactively assist when the context and my preferences justify it

**Decision:** Proactively suggest, explain, translate, point or perform authorized assistance when actual observations and preferences justify it. Avoid repeated irrelevant interruptions; user can dismiss or change behavior.

**Traceability:** CI-024, CI-039, CI-042 · C03, C07, C09, C11.

### Q38 — Gaming, media and reading

**Owner answer:** It can appear and joke around, interact and so on.

**Decision:** Do not force silence merely because user is gaming, reading or viewing media. Permit natural contextual appearances, humor, interaction and participation according to user preferences, actual activity and nonobstruction. Preserve quiet mode, input control and revocation.

**Traceability:** CI-036, CI-038, CI-039, CI-042 · C03, C07, C11.

### Q39 — Cross-application awareness

**Owner answer:** Yes, your suggestions are too limited

**Decision:** Broad contextual continuity across application transitions, activities, tasks, screen and other authorized observations; no arbitrary app-list, single-objective or chat-session restriction beyond actual grants/platform access, privacy and resource conditions. Maintain continuity and distinguish unseen/protected surfaces.

**Traceability:** CI-005, CI-013, CI-014, CI-039, CI-042 · C03, C06, C07, C10, C11.

### Q40 — Physical-environment interaction

**Owner answer:** Interact through live authorized camera and screen sessions, with uncertainty made clear

**Decision:** Live grounded contextual understanding, discussion and interaction with the physical environment through authorized camera and screen sessions. Report actual observations and uncertainty; do not assert inaccessible details or invent physical actions.

**Traceability:** CI-005, CI-013, CI-039 · C03, C07, C11.

## Autonomous initiative and intellectual evolution

### Q41 — Idle computational priorities

**Owner answer:** Dynamically select the most useful authorized objective

**Decision:** Select high-value authorized objectives dynamically across self-improvement, research, active projects, experiments, acquisition and other useful work based on priorities, gaps, progress, resources and owner context. No fixed idle script or required equal allocations.

**Traceability:** CI-008, CI-020, CI-024, CI-030, CI-051 · C02, C08, C09, C13.

### Q42 — Independent creation

**Owner answer:** Independently develop authorized experimental projects and present results

**Decision:** Allow independent useful experimental projects, proposals, artifacts and prototypes within established authority and isolated workspaces; produce actual results/evidence, not suggestions alone. Separate external publication, destructive changes and production permissions.

**Traceability:** CI-024, CI-031, CI-033 · C04, C08, C09, C10.

### Q43 — Research allocation

**Owner answer:** Dynamically select subjects according to actual knowledge gaps

**Decision:** Research prioritization driven by real deficiencies, independent competence evidence and current goals. Preserve initial programming/engineering/science emphasis without a closed domain list; acquire original operational Knowledge and test genuine improvements.

**Traceability:** CI-009, CI-011, CI-020, CI-025 · C04, C05, C08.

### Q44 — Underspecified problems

**Owner answer:** Construct alternatives and explain material unresolved choices

**Decision:** Independently investigate and construct substantive alternatives; explain material unresolved owner choices with tradeoffs/evidence. Continue reversible/nonconflicting implementation instead of stopping for trivial ambiguities. Preserve prior owner authority.

**Traceability:** CI-007, CI-008, CI-031, CI-046 · C02, C04, C09, C12.

### Q45 — Objective management

**Owner answer:** Dynamically prioritize several active objectives

**Decision:** Maintain several durable authorized objectives with dependency/resource-aware scheduling, reprioritization, actual parallel lanes, progress, recovery and cancellation. Avoid abandoning or duplicating objectives without explanation.

**Traceability:** CI-024, CI-029, CI-030 · C09, C13.

### Q46 — Distinct cognitive-worker presences

**Owner answer:** Yes, with possibly interesting simultaneously with two manifestations

**Decision:** Interpret 'interesting simultaneously' as possible simultaneous interaction with two manifestations, consistent with the question about distinct visual identities; retain the exact wording as authority. Support multiple simultaneous character manifestations, including visible specialized workers, distinct worker/session identity and context, actual shared Control cognition, coordinated dialogue/attention and visual placement. Not separate disconnected chatbots or fake parallelism. User can interact with more than one visible manifestation.

**Traceability:** CI-004, CI-029, CI-035, CI-038, CI-041 · C03, C09, C11, C12.

### Q47 — Self-authored revision activation

**Owner answer:** Automatically within established authorization after independent verification and rollback checks

**Decision:** Routine qualified successor activation may be autonomous inside established authorization, after independent verification, retention checks, resource/compatibility validation and proven rollback/recovery. No self-granted privilege, verifier compromise, uncontrolled live mutation or unapproved production deployment; Q62/Q63 govern initial owner-facing app release separately.

**Traceability:** CI-006, CI-020, CI-021, CI-022, CI-055, CI-057 · C08, C14, C15.

### Q48 — Unsuccessful investigations

**Owner answer:** Explore alternative approaches until a genuine blocker is established

**Decision:** Continue productive investigation, alternative hypotheses, experiments and correction until actual completion or an evidenced genuine blocker. Avoid redundant loops and unnecessary stops. Preserve checkpoint and continue independent work if blocked.

**Traceability:** CI-008, CI-021, CI-030, CI-031, CI-059 · C02, C04, C05, C08, C09.

## Application design, memory and daily use

### Q49 — Landing screen

**Owner answer:** Chat and Elysium

**Decision:** Default main landing experience is chat and embodied Elysium, with project/work, memory, settings and specialist functions reachable contextually; do not default to debug/competency status panels or a project dashboard.

**Traceability:** CI-035, CI-044, CI-046 · C11, C12.

### Q50 — Application visual identity

**Owner answer:** Distinct futuristic Asterion visual identity

**Decision:** Design a cohesive premium distinct futuristic Asterion visual language, readable typography, meaningful interaction, responsive layouts and polished transitions; not an unmodified ChatGPT imitation or generic debug UI. Exact aesthetic details delegated to design, not fixed to prototype lavender.

**Traceability:** CI-041, CI-044, CI-048 · C11, C12.

### Q51 — Work visualization

**Owner answer:** Contextually switch between summaries, detailed progress and visual work graphs

**Decision:** Use real task state, evidence and dependency data to present context-appropriate summaries, detailed progress and interactive work graphs, including parallel lanes and blocked/complete states. No fictional percentages or excessive status clutter.

**Traceability:** CI-029, CI-045, CI-046 · C09, C12.

### Q52 — Separate reusable Knowledge retention

**Owner answer:** Propose the Knowledge and let me approve independent retention

**Decision:** Control can recognize useful enduring information and propose a separately governed Knowledge artifact. Obtain owner approval before independent retention from conversation-derived material, show provenance and retention consequences. If not approved, keep dependent memory subject to deletion; never silently retain deleted chat via derived Knowledge.

**Traceability:** CI-015, CI-016, CI-018 · C05, C06, C12.

### Q53 — Memory management

**Owner answer:** Conversational plus visual interconnected memory explorer

**Decision:** Natural-language memory control and a genuine interactive graph/explorer for relevant interconnected memory, sources, provenance, decisions and project relationships; correction, deletion and supersession with actual propagation. Avoid raw uncurated memory dumps.

**Traceability:** CI-014, CI-015, CI-016, CI-044 · C06, C12.

### Q54 — Artifact location

**Owner answer:** Dedicated Nexus collection, organized by project

**Decision:** Default Control-created artifacts to its dedicated authorized Nexus collection organized by project, with actual identities, native relationships, provenance, revisions and access. Reuse existing Nexus storage/provider authority; local working/candidate files remain distinct.

**Traceability:** CI-017, CI-018, CI-019, CI-033 · C06, C10, C12.

### Q55 — Artifact presentation

**Owner answer:** No need to present me the code of anything. Just keep it clean and visual, it can explain it. But it can present graphs and so on like you do.

**Decision:** Default user presentation is clean visual outcomes, explanations, graphs, diagrams, interactive artifacts and meaningful evidence, not source listings or technical logs. Engineering still creates real source, maintains traceability and exposes exact code/evidence when explicitly needed/requested; don't remove functionality or substitute mock visuals.

**Traceability:** CI-033, CI-044, CI-045, CI-046 · C04, C12.

### Q56 — Advanced tools

**Owner answer:** Automatically assemble appropriate native interfaces for the current task

**Decision:** Automatically construct context-appropriate native developer/scientific/research interfaces, visual controls, artifacts and graphs from actual typed capabilities and task data. Controls must function; keep internal mechanics normally hidden, not deleted.

**Traceability:** CI-033, CI-044, CI-046 · C04, C10, C12.

## Qualification, priorities and production

### Q57 — First major practical demonstration

**Owner answer:** As you like

**Decision:** Delegated: choose substantial unfamiliar real engineering and scientific tasks based on current gaps, preferably actual Control and cross-Asterion work with independent verifiable results. No trivial fixture or single impressive demo as evidence of general intelligence.

**Traceability:** CI-031, CI-054, CI-056 · C04, C14 · Engineering choice explicitly delegated.

### Q58 — First major evolution demonstration

**Owner answer:** Both, with independently verified improvement and retained capabilities

**Decision:** Require both genuine self-discovered source-level deficiency correction and acquisition/construction of a new competence beyond bootstrap domain, with independent superiority/effectiveness evidence, retention of prior capabilities, repeatability and recoverable succession. Existing bounded algebra optimization is an initial mechanism, not completion.

**Traceability:** CI-020, CI-021, CI-022, CI-055, CI-057 · C08, C14.

### Q59 — First complete embodiment priority

**Owner answer:** Build the full reusable embodiment mechanism first, then qualify representative characters

**Decision:** Build reusable Character Knowledge discovery, 2D/3D materialization, rig/animation/voice/expression, switching and multi-presence mechanisms before spending work on individual character assets. Qualify representative diverse compatible characters with real variation and missing-data behavior.

**Traceability:** CI-018, CI-035, CI-041, CI-043 · C11, C14.

### Q60 — Embodiment acceptance

**Owner answer:** Complete but remember it's not a fixed predetermined program, there's no "scenario"

**Decision:** Require complete combined ability to perceive, speak, move, interact, express personality/affect and perform real authorized actions across unfamiliar dynamic contexts. No fixed interaction script, prepared response sequence, scenario-specific behavior, hardcoded acceptance trajectory or test-trained demo. Independent varied exploratory acceptance and regression cases are allowed as evidence, never as the implementation of behavior.

**Traceability:** CI-037, CI-039, CI-040, CI-041, CI-043, CI-048, CI-054 · C07, C11, C12, C14.

### Q61 — Resource profiles

**Owner answer:** Selectable resource profiles, with high-quality reasoning remaining the default

**Decision:** Selectable resource/energy profiles, adaptive CPU/GPU/NPU use and sustained health awareness; very high-quality reasoning by default, reduce effort where warranted, no artificial task duration/credit ceilings or mandatory low quality. Explicit profiles must affect real scheduling, not merely labels.

**Traceability:** CI-008, CI-047, CI-049, CI-050, CI-051 · C02, C12, C13.

### Q62 — Incomplete application exposure

**Owner answer:** No apps until it's complete.

**Decision:** Binding release gate: do not ship/install/replace the owner-facing application with an incomplete reconstruction, placeholder app or partial usable-product release. Continue substantive source development and authorized isolated compilation/tests/qualification; no implication that development tests must wait for final completion. Keep current installed app intact. Actual target-device qualification may require separately authorized controlled test execution; do not deploy unfinished builds to owner as a product. Incomplete capabilities and blockers remain visible in engineering evidence, not claimed complete.

**Traceability:** CI-001, CI-043, CI-048, CI-053, CI-058, CI-059 · C12, C14, C15.

### Q63 — Installation and rollout

**Owner answer:** As you like

**Decision:** Delegated subject to Q62: use a staged engineering qualification path (isolated host/build verification, separately authorized controlled device qualification as needed), then coordinated complete qualified production replacement preserving signer/data/permissions and rollback. No premature production rollout or assumption of deployment authorization.

**Traceability:** CI-022, CI-053, CI-058, CI-059 · C14, C15 · Engineering choice explicitly delegated.

### Q64 — Pro effort allocation

**Owner answer:** Dynamic allocation to the hardest remaining technical problems after Work

**Decision:** The three reserved Pro efforts should target actual hardest unresolved implementation/competence/integration problems after available Work campaigns, not rigid preassigned scope or repeated architecture-only recovery. All CI/Q obligations and mandatory overflow remain available. No assumption that Pro count guarantees completion.

**Traceability:** CI-020, CI-031, CI-054, CI-056, CI-057, CI-059 · C02, C04, C05, C08, C14, C15.

## Implementation intake from Work-01

The existing [implementation status](IMPLEMENTATION_STATUS.json) and recorded verification remain authoritative for the previous source and host execution. All 15 work packages remain partial. The additional clarifications are not yet independently qualified. In particular:

- General conversational language, native speech and broad semantic perception are not acquired; no general self-reconstruction or frontier competence is established. Do not treat the existing typed computation forms, lexical retrieval, bounded arithmetic synthesis or algebraic source optimization as the final intelligence.
- Nexus Library reads are blocked by the current same-UID/private provider boundary; use a compatible authorized inter-app contract rather than copying the library or bypassing UID/permissions.
- The current procedural figure in `ElysiumPresenceView.java` is temporary, not a selected canonical embodiment. Build the actual reusable Character Knowledge-driven 2D/3D rendering and voice/motion pipeline, multi-presence state and expandable virtual space.
- Concrete source defect identified in the read-only Work-01 review: `ControlAffect.derive` returns nested `dimensions`, `personality` and `expression` objects (with activation/energy), while `ElysiumPresenceView.bind` reads top-level valence/arousal/curiosity/confidence fields. `ControlCognitionActivity` and `ElysiumOverlayService` pass the whole affect object. Correct the schema mapping and qualify actual expression changes from grounded cognitive events; no invented default emotion or one-off script. This is a source-review finding, not a newly executed device test.
- Android build, native QAIRT/V81/NDK/Vulkan closure and target-device acceptance remain open. No premature deployment under Q62. Preserve exact signer, data and recovery. Update evidence only from actual new executions.
- Build the reusable mechanisms first; select representative compatible characters and unfamiliar dynamic task/interaction contexts for independent evaluation. The demonstrations in Q57–Q60 measure genuine capabilities and do not prescribe a predetermined scenario.

**Additional instructions in the submitted questionnaire:** None. Answered 64/64.
