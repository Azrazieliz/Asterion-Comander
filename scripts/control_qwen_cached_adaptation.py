"""Train an actual selected Qwen3.5 backbone adapter with frozen-prefix caching.

The final feed-forward down projection is the only adapted layer. Its input
and the preceding residual can be cached exactly: there are no subsequent
attention layers before the final norm and tied vocabulary projection. We
optimize actual assistant-token cross entropy against the full frozen
vocabulary head, not a surrogate model or a text-only heuristic.

The already licensed real repair corpus is split by upstream project.
External evaluation is localized (reference diff establishes the span);
it is not autonomous repository localization or frontier certification.
"""
from __future__ import annotations

import argparse
import ast
import difflib
import hashlib
import json
from pathlib import Path
import math
import os
import random

CORPUS_SHA = "288d5b66199766ecb9a22bb5d2c11d2c8c0b3ec8e9ef6fd701d9de175195ed98"
BASE = "Qwen/Qwen3.5-4B"
REVISION = "851bf6e806efd8d0a36b00ddf55e13ccb7b8cd0a"
MODULE = "model.language_model.layers.31.mlp.down_proj"
RANK = 32
ALPHA = 64
SYSTEM = ("You are Asterion Control's localized source repair specialist. "
          "Preserve exact source behavior outside the reviewed edit. "
          "Return one JSON object with the corrected replacement. "
          "No invented tests, Markdown fences, or claims of execution.")


def digest(value):
    return hashlib.sha256(value).hexdigest()


def write(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    pending = path.with_suffix(path.suffix + ".pending")
    pending.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    pending.replace(path)


def project_split(rows):
    projects = {}
    seen = {}
    for row in rows:
        split = row["split"]
        if split not in {"train", "validation", "holdout"}:
            raise ValueError("unapproved_corpus_split")
        if projects.setdefault(row["project"], split) != split:
            raise ValueError("project_crosses_corpus_splits")
        old, new = row["input"].encode("utf-8"), row["target"].encode("utf-8")
        if digest(old) != row["before_region_sha256"] or digest(new) != row["after_region_sha256"]:
            raise ValueError("source_region_identity_changed")
        if seen.setdefault(digest(old), split) != split:
            raise ValueError("source_region_crosses_corpus_splits")
        if (len(row["licenses"]) != 2 or
                any(record["kind"] not in {"MIT","BSD-family","Apache-2.0"} for record in row["licenses"])):
            raise ValueError("unapproved_source_license")
    return projects


def localized(row):
    old = row["input"].splitlines(keepends=True)
    new = row["target"].splitlines(keepends=True)
    ops = [op for op in difflib.SequenceMatcher(a=old,b=new,autojunk=False).get_opcodes() if op[0]!="equal"]
    if not ops:
        raise ValueError("unchanged_example")
    a,b,c,d = ops[0][1],ops[-1][2],ops[0][3],ops[-1][4]
    if a==b or c==d:
        if a>0 and c>0:
            a,c=a-1,c-1
        elif b<len(old) and d<len(new):
            b,d=b+1,d+1
        else:
            raise ValueError("unanchorable_example")
    return make_span(row,a,b,"".join(new[c:d]))


def make_span(row, a, b, replacement=None):
    original = row["input"]
    lines = original.splitlines(keepends=True)
    if not 0<=a<b<=len(lines):
        raise ValueError("invalid_edit_window")
    item = {**row, "first":a+1, "last":b, "old":"".join(lines[a:b]),
            "prefix":"".join(lines[:a]), "suffix":"".join(lines[b:])}
    if replacement is not None:
        item["replacement"]=replacement
        if splice(item,replacement)!=row["target"]:
            raise ValueError("reference_edit_is_not_exact")
    return item


def splice(item, replacement):
    if not isinstance(replacement,str) or not replacement.strip() or "\0" in replacement or len(replacement)>16000:
        raise ValueError("invalid_replacement")
    if item["prefix"]+item["old"]+item["suffix"] != item["input"]:
        raise ValueError("source_preimage_changed")
    if replacement==item["old"]:
        raise ValueError("unchanged_edit")
    return item["prefix"]+replacement+item["suffix"]


def prompt(item):
    return ("Required behavior: "+item["goal"]+
            "\nThe complete original reviewed source is divided into BEFORE, EDIT, AFTER. "
            "Replace only EDIT; retain literal indentation and newlines. "
            "Return JSON with exactly one key, replacement.\n"
            "BEFORE:\n"+item["prefix"]+"\nEDIT:\n"+item["old"]+
            "\nAFTER:\n"+item["suffix"]+"\nReturn the replacement now.")


def encode(tokenizer, item):
    messages=[{"role":"system","content":SYSTEM},{"role":"user","content":prompt(item)}]
    rendered=tokenizer.apply_chat_template(messages,tokenize=False,add_generation_prompt=True,
                                           enable_thinking=False)
    before=tokenizer(rendered,add_special_tokens=False).input_ids
    target=json.dumps({"replacement":item["replacement"]},ensure_ascii=False,separators=(",",":"))
    target_ids=tokenizer(target,add_special_tokens=False).input_ids
    if tokenizer.decode(target_ids,skip_special_tokens=False,clean_up_tokenization_spaces=False)!=target:
        raise ValueError("target_token_roundtrip_failed")
    if len(before)>768 or len(target_ids)>192 or len(before)+len(target_ids)+1>960:
        raise ValueError("source_or_target_exceeds_budget")
    if tokenizer.eos_token_id is None:
        raise ValueError("missing_native_eos")
    return before+target_ids+[tokenizer.eos_token_id],len(before)


def corpus_from_parent(parent):
    raw=(parent/"corpus.json").read_bytes()
    if digest(raw)!=CORPUS_SHA:
        raise RuntimeError("parent_corpus_digest_mismatch")
    for line in (parent/"SHA256SUMS").read_text().splitlines():
        expected,name=line.split("  ",1)
        file=(parent/name).resolve(strict=True)
        if not file.is_relative_to(parent.resolve()):
            raise RuntimeError("parent_artifact_integrity_failed")
        with file.open("rb") as stream:
            if hashlib.file_digest(stream,"sha256").hexdigest()!=expected:
                raise RuntimeError("parent_artifact_integrity_failed")
    rows=json.loads(raw)
    projects=project_split(rows)
    for row in rows:
        for record in row["licenses"]:
            license_path=parent/"licenses"/(record["sha256"]+".txt")
            if digest(license_path.read_bytes())!=record["sha256"]:
                raise RuntimeError("license_evidence_mismatch")
    return rows,projects


def parse_response(raw):
    def pairs(items):
        result={}
        for key,value in items:
            if key in result:
                raise ValueError("duplicate_response_key")
            result[key]=value
        return result
    value=json.loads(raw,object_pairs_hook=pairs)
    if not isinstance(value,dict) or set(value)!={"replacement"}:
        raise ValueError("invalid_replacement_response")
    return value["replacement"]


def ast_equal(a,b):
    try:
        return ast.dump(ast.parse(a),include_attributes=False)==ast.dump(ast.parse(b),include_attributes=False)
    except SyntaxError:
        return False


def train(args):
    import gc
    import time
    import torch
    import torch.nn.functional as F
    import psutil
    from safetensors.torch import save_file
    from transformers import AutoTokenizer, Qwen3_5ForConditionalGeneration

    out=args.out.resolve()
    out.mkdir(parents=True,exist_ok=True)
    torch.manual_seed(20261201)
    torch.set_num_threads(4)
    torch.set_num_interop_threads(1)
    rng=random.Random(20261201)
    rows,projects=corpus_from_parent(args.parent.resolve())
    tokenizer=AutoTokenizer.from_pretrained(args.base,local_files_only=True,trust_remote_code=False)
    prepared={s:[] for s in ("train","validation","holdout")}
    exclusions=[]
    for row in rows:
        try:
            item=localized(row)
            ids,start=encode(tokenizer,item)
            prepared[row["split"]].append((item,ids,start))
        except ValueError as exc:
            exclusions.append({"project":row["project"],"bug":row["bug"],"symbol":row["symbol"],"reason":str(exc)})
    counts={s:len(items) for s,items in prepared.items()}
    write(out/"admission.json",{"counts":counts,"projects":projects,"exclusions":exclusions,
        "corpus_sha256":CORPUS_SHA,"training_only_projects":[p for p,s in projects.items() if s=="train"],
        "localization":"upstream reference diff defines the external diagnostic span",
        "scope":"localized replacement, not frontier reasoning or repository localization"})
    if any(counts[s]<n for s,n in {"train":32,"validation":5,"holdout":8}.items()):
        raise RuntimeError("insufficient_project_disjoint_training_examples")
    # Freeze holdout selection before any learned update. No holdout cache or
    # loss is used to select checkpoints. Native functional evaluation follows.
    held=sorted([item for item,_,_ in prepared["holdout"]],
                key=lambda item:digest((item["project"]+item["bug"]+item["symbol"]).encode()))
    write(out/"holdout.json",held[:12])
    write(out/"training-corpus.json",[item for s in ("train","validation") for item,_,_ in prepared[s]])
    weights=sum(p.stat().st_size for p in Path(args.base).glob("*.safetensors"))
    if weights<=0 or psutil.virtual_memory().available<weights+2_000_000_000:
        raise RuntimeError("frozen_backbone_cpu_memory_admission_failed")
    model=Qwen3_5ForConditionalGeneration.from_pretrained(args.base,local_files_only=True,
        trust_remote_code=False,use_safetensors=True,dtype=torch.bfloat16,device_map={"":"cpu"})
    model.eval().requires_grad_(False)
    text_model=model.model.language_model
    layer=text_model.layers[-1]
    if len(text_model.layers)!=32 or layer.layer_type!="full_attention":
        raise RuntimeError("unexpected_selected_backbone_geometry")
    down=layer.mlp.down_proj
    head=model.lm_head
    if down.in_features!=9216 or down.out_features!=2560 or head.out_features!=248320:
        raise RuntimeError("unexpected_selected_backbone_tensor_geometry")
    if model.get_input_embeddings().weight.data_ptr()!=head.weight.data_ptr():
        raise RuntimeError("expected_tied_vocabulary_projection")
    capture={}
    def before_residual(module,inputs):
        capture["residual"]=inputs[0].detach()
    def before_down(module,inputs):
        capture["features"]=inputs[0].detach()
    def after_down(module,inputs,output):
        capture["down"]=output.detach()
    handles=[layer.post_attention_layernorm.register_forward_pre_hook(before_residual),
             down.register_forward_pre_hook(before_down),down.register_forward_hook(after_down)]
    cache={}
    start_time=time.monotonic()
    try:
        for split in ("train","validation"):
            chunks=[[],[],[],[]]
            for i,(item,ids,start) in enumerate(prepared[split]):
                with torch.no_grad():
                    x=torch.tensor([ids],dtype=torch.long)
                    output=text_model(input_ids=x,use_cache=False).last_hidden_state
                    # Assistant token j is predicted by position j-1.
                    pos=slice(start-1,len(ids)-1)
                    residual=capture["residual"][0,pos].contiguous()
                    features=capture["features"][0,pos].contiguous()
                    down_value=capture["down"][0,pos].contiguous()
                    reconstructed=text_model.norm(residual+down_value)
                    if not torch.equal(reconstructed,output[0,pos]):
                        raise RuntimeError("frozen_prefix_reconstruction_not_exact")
                    chunks[0].append(features.clone())
                    chunks[1].append(residual.clone())
                    chunks[2].append(down_value.clone())
                    chunks[3].append(x[0,start:].clone())
                    capture.clear()
                if (i+1)%8==0 or i+1==len(prepared[split]):
                    print("frozen_feature_examples",split,i+1,"/",len(prepared[split]),flush=True)
            cache[split]=tuple(torch.cat(parts) for parts in chunks)
            print("actual_cached_target_tokens",split,len(cache[split][-1]),flush=True)
    finally:
        for handle in handles:
            handle.remove()
    # The frozen prefix is no longer needed. Keep only the real final norm
    # and tied vocabulary projection. No backward through billions of weights.
    norm=text_model.norm
    del capture, layer, down, text_model, model, output, x, chunks, reconstructed, residual, features, down_value
    gc.collect()
    A=torch.nn.Parameter(torch.empty(RANK,9216,dtype=torch.float32))
    B=torch.nn.Parameter(torch.zeros(2560,RANK,dtype=torch.float32))
    torch.nn.init.kaiming_uniform_(A,a=math.sqrt(5))
    def weight_hash():
        return digest(A.detach().contiguous().numpy().tobytes()+B.detach().contiguous().numpy().tobytes())
    initial=weight_hash()
    optimizer=torch.optim.AdamW((A,B),lr=2e-4,weight_decay=.01)
    def loss(split,indices):
        feature,residual,base_output,labels=(t[indices] for t in cache[split])
        delta=F.linear(F.linear(feature.float(),A),B)*(ALPHA/RANK)
        hidden=norm(residual+(base_output.float()+delta).to(base_output.dtype))
        logits=head(hidden).float()
        return F.cross_entropy(logits,labels)
    def validation():
        total=0.
        count=len(cache["validation"][-1])
        with torch.no_grad():
            for i in range(0,count,32):
                indices=slice(i,min(i+32,count))
                size=min(32,count-i)
                total+=float(loss("validation",indices))*size
        return total/count
    def save_checkpoint(step,stats):
        folder=out/f"checkpoint-{step:05d}"
        folder.mkdir()
        adapter=folder/"adapter"
        adapter.mkdir()
        key="base_model.model."+MODULE
        save_file({key+".lora_A.weight":A.detach().contiguous(),
                   key+".lora_B.weight":B.detach().contiguous()},str(adapter/"adapter_model.safetensors"))
        write(adapter/"adapter_config.json",{"base_model_name_or_path":BASE,"revision":REVISION,
            "peft_type":"LORA","task_type":"CAUSAL_LM","r":RANK,"lora_alpha":ALPHA,
            "target_modules":[MODULE],"lora_dropout":0.0,"bias":"none","inference_mode":True})
        torch.save({"optimizer":optimizer.state_dict(),"torch_rng":torch.get_rng_state(),
                    "python_rng":rng.getstate(),"completed_updates":step},folder/"optimizer.pt")
        write(folder/"training-state.json",{"step":step,"weight_sha256":weight_hash(),
              "base_revision":REVISION,"corpus_sha256":CORPUS_SHA,"statistics":stats})
        return folder
    initial_val=validation()
    count=len(cache["train"][-1])
    history=[]
    best=(initial_val,None)
    total_updates=0
    write(out/"training-start.json",{"initial_weight_sha256":initial,"initial_validation_loss":initial_val,
        "actual_cached_target_tokens":{s:len(cache[s][-1]) for s in cache},"rank":RANK,"alpha":ALPHA,
        "trainable_parameters":A.numel()+B.numel(),"method":"exact frozen final-MLP activation caching",
        "prefix_forward_reconstruction":"bit-exact at zero adapter"})
    for epoch in range(1,4):
        order=list(range(count))
        rng.shuffle(order)
        for start in range(0,count,32):
            indices=order[start:start+32]
            optimizer.zero_grad(set_to_none=True)
            objective=loss("train",indices)
            if not torch.isfinite(objective):
                raise RuntimeError("nonfinite_adaptation_loss")
            objective.backward()
            torch.nn.utils.clip_grad_norm_((A,B),1.0)
            optimizer.step()
            total_updates+=1
            if total_updates%64==0:
                print("actual_adapter_updates",total_updates,"loss",float(objective),flush=True)
                if start+32<count:
                    save_checkpoint(total_updates,{"epoch":epoch,"last_loss":float(objective.detach()),
                        "validation_not_yet_measured":True,"epoch_order":order,"next_offset":start+32})
        val=validation()
        history.append({"epoch":epoch,"updates":total_updates,"validation_loss":val})
        folder=save_checkpoint(total_updates,history)
        if val<best[0]:
            best=(val,folder)
        write(out/"training-progress.json",{"completed_updates":total_updates,"history":history,
            "weight_sha256":weight_hash(),"selected":best[1].name if best[1] else None})
    if weight_hash()==initial:
        raise RuntimeError("adapter_weights_unchanged")
    write(out/"training-result.json",{"completed_updates":total_updates,"history":history,
        "initial_validation_loss":initial_val,"selected_validation_loss":best[0],
        "selected_checkpoint":best[1].name if best[1] else None,"initial_weight_sha256":initial,
        "final_weight_sha256":weight_hash(),"elapsed_seconds":round(time.monotonic()-start_time,3),
        "production_promoted":False,"behavioral_gain_verified":False})
    if best[1] is None:
        raise RuntimeError("no_validation_improvement_no_adapter_promotion")


if __name__=="__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("--base",type=Path,required=True)
    parser.add_argument("--parent",type=Path,required=True)
    parser.add_argument("--out",type=Path,required=True)
    train(parser.parse_args())
