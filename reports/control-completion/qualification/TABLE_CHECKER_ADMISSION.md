# Table evidence checker: retained false-green baseline and correction

This changes only the host comparison tool. No detector, Java, native library,
original layout fixture, speech input, or acoustic model changed. The historical
seven-layout native qualification receipts remain unchanged; this work adds no
native accuracy observations.

## Confirmed defects and correction

The earlier checker could report `ok: true, passed: 0, total: 0` when a manifest
existed but the expected folder was empty or missing. It ignored manifest schema,
declared counts, fixture hashes, duplicate and extra observation IDs, and the
reference-free input wrapper. It could also overwrite an existing report.

The corrected CLI requires `--fixture-manifest-sha256`, an independently retained
pin. Before comparison it verifies the manifest schema; an integer fixture count
from 1 through 256; exact unique safe case IDs; exact input/expected file sets;
request/expected byte hashes; image dimensions and RGB hash; and the input
wrapper's exact case set and canonical JSON request equality. Observation IDs
must match the sealed set exactly, without duplicates. Duplicate JSON keys and
non-finite JSON values are refused. Input bytes and file sets are checked again
after comparison. A report must use a fresh path outside the sealed fixtures and
is created exclusively, so historical evidence cannot be overwritten.

The mandatory pin for the existing independently authored layout manifest is:

```text
b562031efe62099df4ffa40478d4d6437bc1d4fed75bbc668fff18a78a62233f
```

## Focused regression evidence

`tests/native_control/test_independent_table_checker.py` constructs inert
one-pixel requests, explicit synthetic abstention truth, and handwritten mock
observations in temporary directories. It never invokes a detector, native
library, JVM, or original fixture. Its valid positive control ensures that simply
rejecting every input cannot pass the test.

The baseline checker SHA-256 was
`c0640b5bffd7be948231fc2637c0f4942a8a249eb679029d658393b19532b4d2`, retained from
source `34770a155`. Twelve test methods exposed 23 failing admission/preservation
subcases. These include the vacuous zero-case pass, changed fixture bytes, bad
counts/schema, extra/duplicate/missing case sets, unsealed input requests, and
report overwrite. Missing observations already returned failure in the old
checker, but incorrectly wrote a comparison report before admitting the full
case set; that subcase is an admission-order failure, not a false-green result.

The corrected source passed all 12 methods. Exact source/test hashes, commands,
case names, scope, and outcomes are retained in
`table-checker-admission-red.json` and `table-checker-admission-green.json`.

The regression can be rerun without any external data:

```bash
python -B tests/native_control/test_independent_table_checker.py
```

The `--legacy-unpinned` option is only for reproducing the historical checker
baseline: the old CLI did not accept the new manifest-pin argument. The current
checker never makes that pin optional.

## Generator reproducibility boundary

The unchanged authoring script was run into a new directory without native
execution. Its manifest and all 14 sealed request/expected files reproduced the
retained bytes exactly. The reference-free `inputs.json` wrapper has identical
parsed JSON values but different serialization:

| Wrapper | SHA-256 |
| --- | --- |
| Retained historical wrapper | `6dd8001ef9b4ed19f227c2ff99a3292503ba3f23442702aee7687838b07aaeea` |
| Regenerated wrapper | `58a67b34b76ab41e3f7d552c27a84de92697ff7732e26ba95574638612b35db9` |

`table-fixture-regeneration.json` retains this difference. The checker verifies
each wrapper request against the manifest-sealed request bytes after strict JSON
parsing; it also records the exact wrapper hash actually compared. No original
file was rewritten to erase this difference. No original native observations or
speech evaluation were rerun.
