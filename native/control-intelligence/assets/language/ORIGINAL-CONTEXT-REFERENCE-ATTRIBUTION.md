# Original contextual reference learning

The learned original-context-reference weights and fit frequency statistics
were derived from CANARD, the original human-annotated question-in-context
rewriting corpus. No external/pretrained model is used. Only original fit
dialogues supplied learning examples; a development partition calibrated
the score threshold and the exact saved candidate was frozen before the
original independent held dialogue partition was opened.

Original source: Ahmed Elgohary, Denis Peskov and Jordan Boyd-Graber,
*Can You Unpack That? Learning to Rewrite Questions-in-Context*, EMNLP 2019.
[Publication](https://aclanthology.org/D19-1605/) ·
[Dataset](https://doi.org/10.13016/zcop-ns5d) ·
[Original source license CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).

The learned coefficient and frequency-statistics artifacts are distributed
with the same CC BY-SA 4.0 attribution and license. No individual original
dialogue or held human rewrite is included. This attribution concerns the
source-derived learned artifacts, not a change to the original Control
application source license.

The evaluated task is recovering missing contextual terms present in the
original preceding dialogue, not generating a complete exact question
rewrite, resolving every ambiguity, or proving the current user's meaning.
The native source model returns these as hypotheses only. The title-free
diagnostic exposed substantially weaker transfer to ordinary conversations,
so a separate original-dialogue profile was trained with title slots absent.
The native runtime selects that assessed profile for ordinary conversations;
its terms are only presented as contextual hypotheses on unresolved replies,
not automatic interpretations. The original conversation remains authoritative.
