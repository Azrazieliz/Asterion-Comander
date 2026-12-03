# Native neural continuation and repair evidence

## Retained model and optimizer work

The exact retained OLMo archive `15310704918` verified as `6a06f1292146526ac18f645b32a04a95f173f036b702f6ec136a1719b61a44f2`. Its 124 supervised and two preference updates are the starting point. The adapter matched `dc9cbc7ca8fff17f773cdd3ab8241235291c5879bfa65037c866021ac910fe3b`, and all nine NF4 foundation files matched revision `5d19c438a3f72bd74a2b1e1f7aa90e24d359c690`.

The continuation completed eight supervised optimizer updates on eight separately authored compatibility edits. It retained 112 frozen LoRA tensors byte-for-byte, updated 524,288 parameters in layers 28–31 and took 253.10 seconds of fitting on the six-thread CPU run. The two real historical edit targets were reserved from training. The inherited optimizer archive was preserved and the continuation used a separate optimizer for the updated layers.

| Artifact | SHA-256 |
| --- | --- |
| Full adapter parameters before continuation | `ea9c0fd8c2781c8cfb565555ea03ed183d5596e6ded6ea8bef938df870079420` |
| Full adapter parameters after continuation | `7935a533c27d76459d968219a6366e2e4bb0ba1efd50cecdf2b723144137b478` |
| New PEFT `adapter_model.safetensors` | `c4d91f1312a23bf1be5ed629c54658bd644e29a53cf0b651301123ada3745e05` |
| New F16 GGUF adapter, 8,397,856 bytes | `a0341e6b3c0d7e6f65692e60f09cc48ca178f3ca4a9ba1a4941d97e3c30817a8` |
| Packed training checkpoint, 64,846,199 bytes | `53e6bfe4a8d07c2570253bdc0a198a7327fe7180891cb9e174e25a3b1ba4ab21` |

## Matched native failure analysis

The direct NF4 decoding comparison stopped with zero completed answers on this CPU. The completed comparison used actual llama.cpp revision `4b77dee0524c64b8471869232e2958bd9589607d`. Both adapters used the same `Olmo-3-7B-Instruct-Q3_K_S.gguf` base at revision `a2a9ae53f5a95087616b3f45ca96e9d2631344ee`, SHA-256 `2ef360215aea834c82a9009aab41054cbe9aed5b160a0a79075b7e80796c19ca`. Each request selected exactly one F16 adapter. Greedy generation used the same prompts, 2,048-token context and 256-token output budget, which fits the independently authored 153- and 217-token reference changes. Measured host decoding was 10.35–11.41 tokens per second.

The task is the actual Android requirements provenance defect at `351034efdc0d13562c82e0066d6f42da1b542b8a`. Two generated regions must preserve the older Android asset shape and compute a digest from the correct, independently scoped source map. The original source, verified reference and model variants used the same 11 tests. Linux test execution used read-only source mounts and verified socket denial. The test-suite SHA-256 is `0371e070f8e315c1163a82d6d4859e23d216767eca5c1e2268f67d41b3d7c903`.

| Variant | Test outcome | Accepted repair |
| --- | --- | --- |
| Original source | 7 passed, 4 failed | No |
| Independently authored reference `192bbe782e6cb6c6fb43f2f94d1cc75f13cc877e` | 11 passed | Yes |
| Retained OLMo adapter | 5 passed, 6 failed in diagnostic execution | No |
| Eight-update OLMo continuation | 5 passed, 6 failed in diagnostic execution | No |

The retained answer truncated the Android asset. The continuation produced a complete asset function and still assumed a nested `snapshot` member absent from the source. Both snapshot edits hashed an index string before encoding it and assigned the index digest where the source-map digest belonged. Their output also failed the strict edit format. The diagnostic runner extracted unambiguous Python to identify those semantic failures. No model repair was accepted. Installed Control `0.9.40` continues to use the original offline fallback.

The next preference corpus uses four original programming cases distinct from the evaluation inputs. Each preferred implementation passed every executable case and each rejected implementation failed at least one. Together the fixtures cover 11 checks for flat response shape, different data identities, correct byte conversion and absent versus explicit zero values. These are training fixtures. They contribute no numbers to the 50,000 unique holdout, 200,000 stress, 2,000 live workflow or 1,000 adjudicated targets.
