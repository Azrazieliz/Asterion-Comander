# Original contextual source copy edit model

The owned source-only question edit profile was fitted from original human
CANARD question rewrites (Elgohary, Peskov and Boyd-Graber, 2019), acquired from
the University of Maryland Digital Repository, https://doi.org/10.13016/zcop-ns5d.
The original corpus and license are not bundled; the model coefficients and
aggregate assessment are. See ORIGINAL-CONTEXT-REFERENCE-ATTRIBUTION.md.

No pretrained or external model was used. Reproduction scripts are
`scripts/owned_context_reference/fit_context_pointer_edits.py` and
`evaluate_saved_context_pointer_edits.py`. The latter freezes the exact saved
fit coefficients and dev-selected identity preference before held evaluation.
The previous held source was also used for a different term-recovery diagnostic;
this is not a new fully blind benchmark. The ordinary-conversation profile
removes the first two article metadata history slots.

The profile proposes one contiguous deletion or a replacement copied exactly
from an earlier turn. It is not a general language generator, verified meaning,
factual assertion, command, or authorization to mutate a user's request.
