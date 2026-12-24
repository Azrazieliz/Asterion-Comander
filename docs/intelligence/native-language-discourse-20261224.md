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
