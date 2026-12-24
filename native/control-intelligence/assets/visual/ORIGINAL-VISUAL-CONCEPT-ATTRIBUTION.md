# Original visual concept hypotheses

This owned linear classification head was fitted on the already owned
source-trained narrative image encoder using original Open Images
human-verified 0/1 image-level concept labels. Unknown labels were not
treated as negatives. The original source images and annotations are credited
in ORIGINAL-NARRATIVE-ATTRIBUTION.md. Original Open Images class descriptions
and verified labels: Google LLC, CC BY 4.0, Open Images V6 documentation:
https://storage.googleapis.com/openimages/web/factsfigures.html.

No external pretrained model was used. Reproduction:
scripts/owned_visual_narrative/fit_visual_concept_head.py. Only fit-supported
class names, learned coefficients and aggregate assessment are bundled.
The existing held photo set was previously assessed for a different narrative
retrieval objective. The fit/selection procedure did not use held class
outcomes; held feature and label assessment began after selection froze.

Scores are learned concept-presence hypotheses on this image, not calibrated
population probabilities, verified object identities, object localization,
causal interpretation, or general visual intelligence. Objective text
similarity is separately represented; it is not proof of relevance.
