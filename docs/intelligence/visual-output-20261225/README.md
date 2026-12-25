# Source-grounded visual output

Control now has a local visual-document constructor. The objective and records are the source; the caller does not choose a chart grammar, supply coordinates, or draw an illustration by hand. This is post-build-23 source, not a released phone feature.

## Two examples to give Control

```text
Make a chart of the biggest shortfall against target, with the worst line first.
| line | actual | target |
|---|---|---|
| Clover interchange | 39 | 90 |
| Wood trail | 78 | 76 |
| South quay | 42 | 50 |
```

```text
Compose an abstract illustration titled "Winter aperture", with warm flowing copper horizontal ribbons and open space on the right.
```

An explicit, authorized ordinary Chat turn creates **visual.html**, an editable, closed local document. Plain JSON records, a CSV/TSV or Markdown table, and original node/edge pairs are supported. Opening the document locally performs the actual visual composition and measures it on the connected rendering surface. Its SVG is saved only when requested. No networking, external models, file scanning, installation, or publishing. The Android exporter uses its existing owner-selected destination and exact-file check; physical Android is unverified.

## What was implemented and what Control did

**Developers implemented** the scalar/relationship semantics and currently recognized brief vocabulary, candidate visual encodings, vector-field grammar, local source packager, measurement/selection algorithms and the independent assessment fixtures. This is not a pretrained model, general art understanding, or autonomous invention of the renderer itself.

**Control constructed** actual SVG geometry from the brief and data. For quantitative graphics it inferred original measurement and category roles, signed deficits, or chronological differences; for diagrams it computed feedback components, selected layout direction, and routed each original directed relationship. It chose between real candidate DOMs by measuring label and node collisions. For original abstract art it grew tapered paths from a continuous vector field, rasterized each candidate, measured visual mass, reserved space, chromatic balance, ink coverage and orientation, and used those measurements to revise the next field. No stock illustration, externally supplied coordinate list, per-example generator or external model.

| Actual local output | Independently observed result |
|---|---|
| [Shortfall chart](operations-mobile.png) | Six original lines. Largest observed deficit 51; geometric positions checked against original differences. Clicking the focus mark reveals the matching original row. |
| [Editorial time series](river-editorial.png) | Twelve original observations. Found +22 lux between January and April. Initial layout measured 2 clipped labels and 3 overlaps; final had none. |
| [Desktop dependency map](field-relations-desktop.png) and [mobile map](field-relations-mobile.png) | Same 7 nodes and 8 directed edges, including a feedback cycle. All edge endpoints checked independently. Desktop chose horizontal, mobile vertical. |
| [Warm horizontal commissioned study](quiet-estuary.png) | Focal centroid x=0.302, independent orientation −5.6°, reserved right-zone ink 0.0%. |
| [Angular dark commissioned study](pressroom.png) | Focal centroid x=0.694, independent orientation −42.0°, reserved left-zone ink 0.0%. |
| [Square vertical commissioned study](scored-glass.png) | Focal centroid y=0.307, independent orientation 88.0°, reserved bottom-zone ink 0.2%. |

Each art objective rendered seven candidates; all three improved on the initial image according to predeclared visual constraints. Favorable numeric composition is **not** evidence of broad taste, figurative drawing, arbitrary subject recognition, likeness, or owner artistic approval.

## Evidence and boundaries

- [Independent layout and screenshot checks](source-linked-assessment.json) and [art PNG measurements plus actual revision traces](abstract-art-assessment.json) cover development-authored synthetic examples, not user/device telemetry.
- [Closed document execution](source-packaging-assessment.json) covers the exact native packaging code and ordinary Chat handler in a focused parent harness, followed by opening the actual output under its script-hash CSP. All three documents rendered locally with zero HTTP requests; real SVG save worked. Denied and nonimperative cases did not enter the route. One source contained literal markup, which remained text.
- The full next native kernel and a physical Android device have not yet been qualified for this feature. Scope is explicit abstract composition and selected quantitative/relationship graphics. No claim that all unfamiliar charts, all artistic directions, or professional acceptance have been solved.
- Rust owns source admission and export, while the self-contained JavaScript uses the actual browser's font metrics, SVG, rasterization, canvas and local interaction. No render is claimed merely because a source document was generated.
