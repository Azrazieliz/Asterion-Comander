# Repository retrieval for Control Cycle

The Windows worker's independent Cycle entry point accepts an owner-configured native embedding endpoint on loopback. The reviewed task manifest identifies readable Git scopes and binds mandatory source passages to exact SHA-256 values. Candidate write scopes and isolated test receipts stay in the existing executor. An owner source change that invalidates a reviewed passage stops dispatch before task reservation.

The implemented profile uses Qwen3-Embedding-0.6B Q8 with last-token pooling. The original repository revision is `97b0c614be4d77ee51c0cef4e5f07c00f9eb65b3`. The GGUF repository revision is `370f27d7550e0def9b39c1f16d3fbaa13aa67728` and the GGUF SHA-256 is `06507c7b42688469c4e7298b0a1e16deff06caf291cf0a5b278c308249c3e439`. The checked-in calibration is the original 128 public-source embedding mean from Click, Flask and Requests. Its SHA-256 is `b0679c2cb4c3a36c016c628f9887414d198b796c6082be4a1ca9281d2b28d973`. On the existing 32-case Control retrieval set, the calibrated configuration returned 21 correct first results. Plain cosine returned 20.

The retriever ranks exact source pages. Reviewed Python imports add up to two dependency hops. Cycle keeps the selected pages, required passages, Git revision, content hashes and compiled prompt hash in its existing receipt directory. The model can request additional exact pages before proposing an edit. Optional pages that exceed the current provider budget retain their source handles in the receipt. Required passages that exceed that budget stop dispatch. The current Windows inference client still enforces its existing prompt budget.

## Running the approved profile

Use the existing pinned native runtime and verify the GGUF against its hash before starting the owner-controlled service. Use model alias `asterion-repository-qwen3-embedding`, last-token pooling, and the following loopback endpoints.

```text
llama-server --model <verified-qwen3-embedding-gguf> --alias asterion-repository-qwen3-embedding --host 127.0.0.1 --port 18834 --embedding --pooling last --embd-normalize 2 --ctx-size 4096 --batch-size 2048 --ubatch-size 2048 --no-repack
python -m scripts.control_ai_repository_catalog --root . --project AsterionControl --scope asterion_remote/dev_backlog.py --scope asterion_remote/overnight_supervisor.py --search "Find atomic Cycle task reservation" --embedding-endpoint http://127.0.0.1:18834/v1/embeddings
```

For an existing reviewed Cycle, add `--repository-embedding-endpoint http://127.0.0.1:18834/v1/embeddings` to the normal independent worker invocation. The supplied manifest includes review references for its six initial tasks. The endpoint owner controls model loading.

Use the catalog's `--find-symbol NAME` action for an exact declaration lookup across the approved scope. It includes Unicode names and returns path, declaration line, Git blob and revision for each match. Those references work with the existing `--read` action.

## Evidence

Local source validation passed 41 regression checks covering Cycle state, exact originals, source expansion, two import hops and scope enforcement. Native CPU verification used llama.cpp revision `4b77dee0524c64b8471869232e2958bd9589607d` and the pinned GGUF. The real catalog lookup ranked `asterion_remote/dev_backlog.py` first for atomic Cycle reservation. A fresh process recovered the same catalog result. The Cycle context builder recovered all six selected or requested spans byte for byte from Git, including the mandatory owner passage. Peak sampled retriever RSS was 1,176,368 KiB. The test ran on a Linux host.

Physical Samsung inference, production Windows worker deployment, and model-selected source expansion in an independently verified real repository repair remain pending. The broader neural architecture comparison remains open.
