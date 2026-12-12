# Retained native acquired language models

The files in `manifest.json` contain the complete serialized native models used
by the cited experiments. Gzip headers have an empty filename and timestamp 0.
The manifest records hashes of both the compressed artifact and recovered JSON,
the native model revision, source lineage, execution identity and qualification
boundaries. Original-source models retain the Universal Dependencies English
EWT and French GSD attribution and CC BY-SA 4.0 source license documented in
`../../examples/language-corpus/manifest.json` and the accompanying license files.

For example, the following recovers a model as an ordinary JSON file:

```python
import gzip
from pathlib import Path

artifact = Path("original-relational.json.gz")
Path("original-relational.json").write_bytes(gzip.decompress(artifact.read_bytes()))
```

Pass the decoded JSON value as `model` to `cognition.language.parse`,
`cognition.language.realize`, or another documented native language operation.
The kernel verifies its internal revision before use. `evaluate_subtrees.py`
accepts the recovered file through `--model`; source excerpt bytes and evaluator
answers remain in the separate original-corpus harness.

Model retention establishes reproducibility. It does not turn a failed
qualification into a successful one, establish world truth from annotations,
or qualify broad language competence. Failed original evaluations remain in the
cited reports, including the complete original 12-case and 70-subtree
denominators.
