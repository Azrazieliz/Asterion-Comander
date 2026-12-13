# Native pixel document structure — isolated development checkpoint

Source `a3931da4f60f5805b1a9ce2210f35f02d504c414`, parent
`c252be5c2d1b2ea899e6fccc714f4a948f25b64d`. JNI probe source is
`81e47bf144910ee30ebfa71c78390d0636810d8b`. These commits build on the preserved
voice/perception campaign and do not modify WP09, Dot lifecycle/packaging,
Nexus providers, sensors, signing or production installations.

## Executable behavior and limits

The existing `perception.layout` path now derives a `document` result from the
same admitted, fresh RGB pixels. It reconstructs complete axis-aligned ruled
grids into ordered rows, columns and rectangular merged cells. It measures each
cell's actual contrasting ink, emits exact source-linked interior bounds and
can answer a cell-address/coordinate question with a native-coordinate outline.
It neither reads text nor infers headers, numeric values, checkmarks, labels or
control identity. Accessibility text does not enter the calculation.

The rule component is separated from disconnected cell ink. Internal absent
rules join adjacent slots only when their topology forms a rectangle without
contradictory surviving rules. Partial separators, broken junctions, open outer
borders, nonrectangular merges and inadequate resolution abstain. A structure
with an entirely absent row/column boundary has no observable hidden boundary;
the result describes only supported visible axes. Multiple supported tables are
ordered by their source geometry. Ambiguous rejected candidates remain explicit.

Current supported bounds: at least two rows and two columns, at least six
sampled pixels along each atomic cell interior, ten-pixel minimum line runs,
one-to-six-pixel rule thickness, sixteen rows/columns per table, at most eight
tables and 256 total output cells. Unruled/rotated tables, broad page semantics,
OCR and low-resolution or broken rules remain unavailable. These bounds describe
implemented competence and resource admission, not final product requirements.

## Shared contracts

The `asterion.control.pixel-layout/1` envelope and geometric queries are retained.
The additive `document` object has schema `asterion.control.ruled-document/1`.
The existing derived descriptor remains geometry-only; it does not retain raw
pixels or accumulate page history.

`NativeObservationTransport.boundedQuery` additionally admits:

- `{"kind":"table_summary"}` for supported table/cell counts.
- `{"kind":"cell","row":2,"column":3,"tableIndex":0}`; row and column
  are one-based, table index is zero-based and defaults to zero. A coordinate
  covered by a merged cell returns that cell's origin and spans.
- `{"kind":"cell_at","x":120,"y":60}` using the existing native coordinate
  space. Points on remaining rules or ambiguous/absent tables abstain.

Annotations carry source ID, capture generation, original capture time, pixel
digest, table/cell evidence IDs and bounds. They grant no action authority.
The existing Java pre/post-call grant, epoch/freshness and source checks apply;
late revocation, source replacement and expiration must discard annotations.

## Executed development evidence

`reports/control-native-completion/perception/development.json` retains exact
source/test hashes, commands and red/green logs. Fourteen new cases failed against
the unmodified baseline. Fifteen new document tests then passed; the additional
case covers missing grid intersections. The 31 existing pixel-geometry tests
also passed because the changed default path now computes document evidence.
These runs compiled the actual perception modules in a minimal dependency-only
host harness; they are not full-crate, JNI, Android or device acceptance.

The actual product Java bridge, transport and new probe compile with Java source
target 17 and the previously available JSON-java jar. Probe execution and
independent layout acceptance are recorded separately after the exact integrated
native library is built. No sensor was activated or real screenshot acquired.

## Reproduce in an approved host toolchain

```sh
cargo test --offline --locked --manifest-path native/control-intelligence/Cargo.toml \
  --test native_document --test native_perception --test perception_boundary
cargo build --offline --locked --manifest-path native/control-intelligence/Cargo.toml --lib
python scripts/run_control_document_jni.py \
  --library /absolute/target/debug/libcontrol_intelligence.so \
  --json-jar /absolute/existing/json-20240303.jar \
  --inputs /absolute/independent-table-evaluation/inputs.json \
  --report /absolute/new-document-jni-receipt.json
```

The probe takes only `{cases:[{id,request}]}` inputs, with normal `perception.layout`
source/query and RGB fields. The independently authored expected layouts remain
outside Java/native execution and must be compared separately with the returned
`observations`. The probe itself checks actual JNI transport, source hashes and
annotation revocation/expiry/replacement. A green transport receipt alone is not
an independent document-accuracy result. English/French understanding, OCR,
device perception and full CI-013/CI-039 acceptance remain open.
