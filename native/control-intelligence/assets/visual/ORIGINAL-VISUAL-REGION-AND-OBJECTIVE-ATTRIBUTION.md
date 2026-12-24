# Original annotated region and narrative mention hypotheses

The owned region classification head was trained using original Open Images
human-annotated bounding boxes, on the frozen owned narrative image encoder.
Original Open Images bounding box annotations and verified labels: Google LLC
under CC BY 4.0, https://storage.googleapis.com/openimages/web/factsfigures.html.
Original human narratives and attribution are in ORIGINAL-NARRATIVE-ATTRIBUTION.md.
The objective mention ranker was fitted to explicit human narrative class-name
mentions among original verified labels. Nonmentions are not proof of
irrelevance. Original corpora and images are not distributed here.

No external pretrained model was used. Reproduction:
scripts/owned_visual_narrative/fit_visual_region_head.py and
fit_visual_objective_relevance.py.

The region head ranks a supplied crop among 15 enrolled source categories;
it neither detects bounding boxes nor qualifies arbitrary objects. Held image
identities are disjoint from the base narrative encoder's fit and selection
groups. The objective head learns a narrow explicit mention association,
not arbitrary semantic relevance. Neither converts hypotheses to scene truth.
