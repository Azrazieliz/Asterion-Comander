# Build 21: integrated native language assessment

**Boundary:** actual host execution through the pinned **control-kernel --host-continuation**, SHA-256 `54a060b3788da180b30f84d57c65a6af7428912c6ca3fe5df64babe9d4a38df1`. No Android/device execution, production promotion, external model, or claim of general conversation, translation, or autonomous action.

| Area | Observed outcome |
|---|---|
| Original-source lexical retrieval | Direct French, German and Japanese lexical-source lookup cases passed. Ordinary “Translate ‘microscope’ into Japanese” returned original-source candidate spellings and ambiguity, not a qualified contextual translation. |
| Conditional relation transfer | French “Qui possède Atlas ?” returned Mira with an explicit sense qualification and no unconditional French fact. After the ordinary English assertion “Vera reads Vega”, German “Wer liest Vega?” was unresolved: no recovered meaning or answer. The combined source suite **failed** at this assertion; subsequent German withdrawal check did not run. The frozen German morphology inventory has no present-indicative “liest”; the original, larger training corpus does. This identifies a missing prerequisite, not proof the later candidate fixes the entire path. |
| Cross-language category reasoning | **Passed.** From “Vega est un violon”, Control supported “Is Vega a musical instrument?” and withdrew that conclusion when the original statement was retracted. In contrast, the French microscope case with incomplete original sense coverage produced a conditional English answer, not an unconditional rule. |
| Goal deliberation across turns | **Passed** with its original rule fixture. Control inferred routes from the owner's ordinary goal question and retained the goal for “What would be the next step?” and “What is still required?” Two-rule proof replay, later observation, reopening after retraction, removal of a supporting rule, and a symbolic transition proposal were exercised. It did not execute an action or promote a predicted effect to fact. |

**Inputs and caveats.** Direct source relations and reusable algorithms were developer-supplied; the source-qualified lexical candidates, category eligibility, alternative prerequisite routes, proof graphs and conversational answers were computed by Control, not hand-authored answers. Tests and objectives were externally supplied. A separate initial goal run against the unrelated baseline context had **no prerequisite rules** and could produce only a shorter route; this was not a valid input for the two-rule assertion. The successful run used the same independently retained bases and rules as the prior B20 acceptance fixture. None of these tasks qualify arbitrary multilingual conversation or novel repository engineering.

## Reproduction and receipt hashes

Run the following from the source worktree, with `K` set to the pinned kernel above. Original source and rule contexts are two different inputs.

```sh
python3 tests/relative_conjunction_actual/verify_interlingual_source.py "$K" ../control-relative-clause-actual/source-context.json OUT/source
python3 tests/relative_conjunction_actual/verify_interlingual_class.py "$K" OUT/class
python3 tests/relative_conjunction_actual/verify_goal_deliberation.py "$K" ../control-relative-clause-actual/rule-verified/source-context.json OUT/goal
```

| Exact artifact | SHA-256 |
|---|---|
| `tests/relative_conjunction_actual/verify_interlingual_source.py` | `4917110722eda00529aa7ac666556862e9e6fbf31bdd1118eeb4e5b9f8a9189a` |
| `tests/relative_conjunction_actual/verify_interlingual_class.py` | `1e9a8f8da1e2d656b05aa703b8764220042b83dddc8a44df5ff0ca37f44c9b65` |
| `tests/relative_conjunction_actual/verify_goal_deliberation.py` | `7b55a61032cde51741e3eb1f1b2568bf5d923cfe3281bf7e6963ee7369213642` |
| `control-relative-clause-actual/source-context.json` | `013b889c5a2b0387ecdd5abf2effd8ac0a5f33888b1105b9bb65c262e5be8fe8` |
| `control-relative-clause-actual/rule-verified/source-context.json` | `28936272e13aefc2e3a71cb5267fb9987c92ca1515b9e0ebc22ac406fe13412c` |
| `control-build21-language-integrated-actual/source.log` | `963aeba0518fbfc16010357aa3c82ae40290002b729d52d514ee6d8e594299b0` |
| `control-build21-language-integrated-actual/class.log` | `d6be9eec3c96a574a5b62e4b906fae040ad94d0479be7c1a68cdc3bd5e1f5dbe` |
| `control-build21-language-integrated-actual/goal-original-fixture.log` | `a624c0372f28ecb0db46cd0533945ce6d54ece33d3f48f0e197cb82be7c8950e` |
