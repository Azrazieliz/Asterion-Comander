"""Small, pretrained CPU cross-encoder for Control's reviewed repository pages.

No training, model downloads, remote inference, or arbitrary ONNX execution
paths. Only the pinned publisher model and tokenizer with reviewed digests
are admitted. Retrieved pages remain exact Git-backed originals.
"""
from __future__ import annotations

import hashlib
import math
from pathlib import Path

REPO = "cross-encoder/ms-marco-MiniLM-L6-v2"
REVISION = "233902d25c440f23af6f7d6e94d2946bac0bee0a"
MODEL_FILE = "onnx/model_quint8_avx2.onnx"
MODEL_SHA = "c80a8b34256ea453093d612e3ac48d3d965a0c0a48c7906709af8b8e28461bf9"
TOKENIZER_FILE = "tokenizer.json"
TOKENIZER_SHA = "d241a60d5e8f04cc1b2b3e9ef7a4921b27bf526d9f6050ab90f9267a1f9e5c66"
TOP_K = 12
FUSION_K = 10


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


class RepositoryReranker:
    def __init__(self, directory, tokenizer_sha256, *, threads=2):
        if tokenizer_sha256 != TOKENIZER_SHA:
            raise ValueError("reviewed_reranker_tokenizer_digest_required")
        if type(threads) is not int or not 1 <= threads <= 4:
            raise ValueError("reranker_thread_budget")
        root = Path(directory).resolve(strict=True)
        model = root / MODEL_FILE
        tokenizer = root / TOKENIZER_FILE
        for path, expected, size_limit in ((model, MODEL_SHA, 32_000_000),
                                            (tokenizer, tokenizer_sha256, 2_000_000)):
            if (not path.is_file() or path.is_symlink() or
                    not path.resolve().is_relative_to(root) or path.stat().st_size>size_limit or
                    digest(path)!=expected):
                raise ValueError("reviewed_reranker_file_mismatch")
        import numpy as np
        import onnxruntime as ort
        from tokenizers import Tokenizer
        self.np = np
        self.tokenizer = Tokenizer.from_file(str(tokenizer))
        self.tokenizer.no_truncation()
        self.tokenizer.no_padding()
        self.tokenizer.enable_padding(pad_id=0, pad_token="[PAD]")
        options=ort.SessionOptions()
        options.intra_op_num_threads=threads
        options.inter_op_num_threads=1
        self.session=ort.InferenceSession(str(model),sess_options=options,
                                          providers=["CPUExecutionProvider"])
        if self.session.get_providers()!=["CPUExecutionProvider"]:
            raise RuntimeError("reranker_requires_local_cpu")
        self.inputs={row.name for row in self.session.get_inputs()}
        if not {"input_ids","attention_mask"}<=self.inputs or not self.inputs<={"input_ids","attention_mask","token_type_ids"}:
            raise RuntimeError("unexpected_pretrained_reranker_inputs")
        if len(self.session.get_outputs())!=1:
            raise RuntimeError("unexpected_pretrained_reranker_outputs")
        self.tokenizer_sha=tokenizer_sha256

    def provenance(self):
        return {"repository":REPO,"revision":REVISION,"model_sha256":MODEL_SHA,
                "tokenizer_sha256":self.tokenizer_sha,"engine":"onnxruntime_cpu",
                "max_pair_tokens":512,"shortlist":TOP_K,"fusion_k":FUSION_K,
                "training_performed":False}

    def __call__(self, query, passages):
        if not isinstance(query,str) or not 1<=len(query)<=12000 or not isinstance(passages,list) or not 1<=len(passages)<=TOP_K:
            raise ValueError("invalid_reranker_request")
        if any(not isinstance(p,str) or not 1<=len(p)<=20000 for p in passages):
            raise ValueError("invalid_reranker_passage")
        scores=[]
        for i in range(0,len(passages),4):
            pairs=[(query,p) for p in passages[i:i+4]]
            self.tokenizer.no_truncation()
            raw=self.tokenizer.encode_batch(pairs)
            lengths=[sum(row.attention_mask) for row in raw]
            self.tokenizer.enable_truncation(max_length=512,strategy="longest_first")
            batch=self.tokenizer.encode_batch(pairs)
            arrays={"input_ids":self.np.asarray([x.ids for x in batch],dtype=self.np.int64),
                    "attention_mask":self.np.asarray([x.attention_mask for x in batch],dtype=self.np.int64),
                    "token_type_ids":self.np.asarray([x.type_ids for x in batch],dtype=self.np.int64)}
            result=self.session.run(None,{k:arrays[k] for k in self.inputs})[0]
            if result.shape not in {(len(batch),),(len(batch),1)}:
                raise RuntimeError("unexpected_reranker_score_shape")
            values=result.reshape(-1)
            for value,length in zip(values,lengths):
                score=float(value)
                if not math.isfinite(score):
                    raise RuntimeError("nonfinite_reranker_score")
                scores.append({"score":score,"pair_tokens_before_truncation":length,
                               "ranking_input_truncated":length>512})
        return scores


def fuse(query, ranked, reranker):
    """Fixed reciprocal-rank fusion; no training or held-out tuning.

    Preserve the original embedding shortlist and its exact pages. Reranking
    cannot add a source outside that shortlist, hide mandatory pages, or alter
    source content. Only ranking features may be truncated.
    """
    if not ranked:
        return []
    chosen=ranked[:TOP_K]
    scores=reranker(query,[page["content"] for _,page in chosen])
    if len(scores)!=len(chosen):
        raise RuntimeError("reranker_score_count_mismatch")
    for row in scores:
        if (not isinstance(row,dict) or set(row)!={"score","pair_tokens_before_truncation","ranking_input_truncated"} or
                type(row["score"]) not in (int,float) or not math.isfinite(row["score"]) or
                type(row["pair_tokens_before_truncation"]) is not int or row["pair_tokens_before_truncation"]<1 or
                type(row["ranking_input_truncated"]) is not bool or
                row["ranking_input_truncated"]!=(row["pair_tokens_before_truncation"]>512)):
            raise ValueError("invalid_reranker_observation")
    order=sorted(range(len(chosen)),key=lambda i:(-scores[i]["score"],i))
    cross_rank={i:r+1 for r,i in enumerate(order)}
    rows=[]
    for i,(embedding_score,page) in enumerate(chosen):
        fusion=1/(FUSION_K+i+1)+1/(FUSION_K+cross_rank[i])
        rows.append({"basis":"neural_reranked","score":fusion,"embedding_score":embedding_score,
                     "embedding_rank":i+1,"cross_rank":cross_rank[i],"cross_encoder":scores[i],"page":page})
    return sorted(rows,key=lambda row:(-row["score"],row["embedding_rank"]))
