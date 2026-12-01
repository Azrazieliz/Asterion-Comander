# Pretrained retrieval reranker qualification — 2026-12-01

**Decision: retain optional experimental implementation; do not activate by default.** The 32-case exact-span comparison on pinned Control revision f30a169aac796491df484ed6515777681366e750 found 22/32 embedding versus 23/32 compound top-1, 29/32 versus 30/32 top-3, MRR 0.809896 versus 0.833333. Three newly correct first results and two regressions. The 32 distinct spans came from 24 files. This is a small diagnostic improvement, not statistically convincing generalization or a frontier-intelligence qualification. No training was performed.

- Exact model: cross-encoder/ms-marco-MiniLM-L6-v2, revision 233902d25c440f23af6f7d6e94d2946bac0bee0a, Apache-2.0, onnx/model_quint8_avx2.onnx, 23,200,716 bytes, SHA-256 c80a8b34256ea453093d612e3ac48d3d965a0c0a48c7906709af8b8e28461bf9.
- Tokenizer SHA-256 d241a60d5e8f04cc1b2b3e9ef7a4921b27bf526d9f6050ab90f9267a1f9e5c66. Both original publisher artifacts independently verified.
- Mean reranking latency 0.216648 s, load 0.167795 s, evaluator peak RSS 292,140 KiB. Concurrent embedding process peak RSS 1,173,132 KiB. Linux host, not Windows or Samsung measurements.
- Exact catalog readback passed. No source modification, paid inference, model deployment or additional training.
- [Exact-head run](https://github.com/Azrazieliz/Asterion-Comander/actions/runs/46700219508), head ae4a401c3c26f0c5d7d5b028398892ac907c8bc5; 54 source tests passed. [Evidence ZIP](https://github.com/Azrazieliz/Asterion-Comander/actions/runs/46700219508/artifacts/15515182400), SHA-256 2c192759ebb1168e7c5542826298a84417e9fdc90382edeb3812768b8083b67f, independently checked all seven internal manifest entries.

No reviewed autonomous manifest is enabled for this reranker. Larger disjoint project/workflow comparisons and physical-resource acceptance are still necessary before default promotion. Retain the already qualified embedding-only behavior.
