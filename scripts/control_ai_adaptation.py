"""Control Model Lab: local, evidence-gated assistant adaptation.

No downloading, credential access, remote model code, or automatic deployment.
Run validate/selftest without ML dependencies. Train only from a reviewed local
base snapshot on a suitable accelerator. Output is a candidate, not a release.
"""
from __future__ import annotations
import argparse
import hashlib
import json
import os
import re
import time
import platform
import importlib.metadata
import sys
from pathlib import Path

if __package__ in {None, ""}:
    sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
from scripts.control_ai_preferences import optimize, read_preferences

DOMAINS = frozenset(("reasoning","coding","tools","research","documents","device",
                     "cross_app","voice","diagnostics","cycles","creative","memory",
                     "multimodal","automation","content_behavior","artifacts","education"))
ROLES = {"system","user","assistant"}
RESUME_FILES = frozenset({"adapter_config.json", "adapter_model.safetensors",
    "optimizer.pt", "scheduler.pt", "rng_state.pth", "trainer_state.json"})

def digest(value):
    return hashlib.sha256(json.dumps(value,sort_keys=True,ensure_ascii=False,
                         separators=(",",":")).encode("utf-8")).hexdigest()

def read_examples(path):
    rows = []
    seen = set()
    # JSON permits Unicode line and paragraph separators inside string values.
    # Only the physical JSONL newline ends a record.
    for number, line in enumerate(Path(path).read_text(encoding="utf-8").split("\n"),1):
        if not line.strip():
            continue
        row = json.loads(line)
        if not isinstance(row,dict) or row.get("domain") not in DOMAINS:
            raise ValueError(f"{path}:{number}: invalid domain")
        if not isinstance(row.get("source"),str) or not row["source"].strip():
            raise ValueError(f"{path}:{number}: provenance required")
        if row.get("rights_verified") is not True:
            raise ValueError(f"{path}:{number}: dataset rights not verified")
        messages = row.get("messages")
        if not isinstance(messages,list) or len(messages)<2:
            raise ValueError(f"{path}:{number}: messages required")
        roles=[]
        for msg in messages:
            if (not isinstance(msg,dict) or set(msg)!={"role","content"}
                or msg["role"] not in ROLES or not isinstance(msg["content"],str)
                or not msg["content"].strip()):
                raise ValueError(f"{path}:{number}: invalid message")
            roles.append(msg["role"])
        if roles[0]=="system":
            roles=roles[1:]
        if roles != ["user","assistant"]*(len(roles)//2) or not roles:
            raise ValueError(f"{path}:{number}: invalid dialogue ordering")
        # Compare final user prompt independently of system or earlier context.
        # Exact normalized matches are rejected; semantic near-duplicates still
        # require a separate contamination audit before maturity certification.
        prompt=" ".join(messages[-2]["content"].casefold().split())
        key=digest(prompt)
        if key in seen:
            raise ValueError(f"{path}:{number}: duplicate final user prompt")
        seen.add(key)
        rows.append((key,row))
    if not rows:
        raise ValueError(f"{path}: empty corpus")
    return rows

def validate(train_path,holdout_path):
    train,holdout=read_examples(train_path),read_examples(holdout_path)
    if {k for k,_ in train}&{k for k,_ in holdout}:
        raise ValueError("training/holdout prompt contamination")
    def summarize(rows):
        counts={}
        for _,r in rows:
            counts[r["domain"]]=counts.get(r["domain"],0)+1
        return {"count":len(rows),"by_domain":counts,
                "sha256":digest([r for _,r in rows])}
    return train,holdout,{"training":summarize(train),"holdout":summarize(holdout),
                         "holdout_minimum_met":len(holdout)>=50000,
                         "semantic_contamination_audited":False,
                         "maturity_certified":False}

def encode(tokenizer,messages,max_tokens):
    # Model's own chat template: no Qwen-specific tokens.
    prefix=tokenizer.apply_chat_template(messages[:-1],tokenize=True,
                                          add_generation_prompt=True)
    full=tokenizer.apply_chat_template(messages,tokenize=True,
                                        add_generation_prompt=False)
    if not isinstance(prefix,list) or not isinstance(full,list):
        raise ValueError("chat template did not return token IDs")
    if full[:len(prefix)]!=prefix or len(full)<=len(prefix):
        raise ValueError("incompatible template: assistant-only masking not proven")
    if len(full)>max_tokens:
        raise ValueError("sample exceeds context budget; curate, do not silently truncate")
    return {"input_ids":full,"attention_mask":[1]*len(full),
            "labels":[-100]*len(prefix)+full[len(prefix):]}

def file_hash(path):
    h=hashlib.sha256()
    with Path(path).open("rb") as f:
        for chunk in iter(lambda:f.read(1024*1024),b""):h.update(chunk)
    return h.hexdigest()

def atomic_json(path, value):
    temporary=path.with_suffix(".tmp")
    with temporary.open("w",encoding="utf-8") as destination:
        json.dump(value,destination,indent=2)
        destination.write("\n")
        destination.flush()
        os.fsync(destination.fileno())
    os.replace(temporary,path)

def checkpoint_files(checkpoint):
    names=RESUME_FILES | ({"scaler.pt"} if (checkpoint/"scaler.pt").exists() else set())
    if checkpoint.is_symlink() or any((checkpoint/name).is_symlink() or
            not (checkpoint/name).is_file() for name in names):
        raise ValueError("incomplete_local_training_checkpoint")
    return {name:file_hash(checkpoint/name) for name in sorted(names)}

def seal_checkpoint(checkpoint, step, plan_sha):
    files=checkpoint_files(checkpoint)
    state=json.loads((checkpoint/"trainer_state.json").read_text(encoding="utf-8"))
    if checkpoint.name!=f"checkpoint-{step}" or state.get("global_step")!=step:
        raise ValueError("training_checkpoint_step_mismatch")
    atomic_json(checkpoint/"checkpoint-receipt.json",{"step":step,"plan_sha256":plan_sha,"files":files})

def resume_checkpoint(out, plan):
    # Only resume state produced in this trusted training workspace for the
    # identical run. Imported completed adapters still use safetensors alone.
    path=out/"training-plan.json"
    if path.is_symlink() or json.loads(path.read_text(encoding="utf-8"))!=plan:
        raise ValueError("resume_training_plan_mismatch")
    checkpoints=out/"checkpoints"
    if checkpoints.is_symlink() or not checkpoints.is_dir():
        raise ValueError("no_complete_local_training_checkpoint")
    directories=sorted((p for p in checkpoints.iterdir()
        if re.fullmatch(r"checkpoint-[1-9][0-9]*",p.name)),
        key=lambda p:int(p.name.removeprefix("checkpoint-")),reverse=True)
    for checkpoint in directories:
        receipt=checkpoint/"checkpoint-receipt.json"
        if checkpoint.is_symlink() or receipt.is_symlink() or not receipt.is_file():
            continue
        verified=json.loads(receipt.read_text(encoding="utf-8"))
        step=int(checkpoint.name.removeprefix("checkpoint-"))
        if (verified.get("step")!=step or verified.get("plan_sha256")!=digest(plan) or
                verified.get("files")!=checkpoint_files(checkpoint)):
            raise ValueError("training_checkpoint_integrity_mismatch")
        return checkpoint
    raise ValueError("no_complete_local_training_checkpoint")

def trainable_hash(model):
    import torch
    h=hashlib.sha256()
    for name,tensor in sorted(model.named_parameters()):
        if tensor.requires_grad:
            value=tensor.detach().cpu().contiguous()
            h.update(name.encode());h.update(str(value.dtype).encode())
            h.update(str(tuple(value.shape)).encode());h.update(value.view(-1).view(torch.uint8).numpy().tobytes())
    return h.hexdigest()

def training_device(requested,cuda_available):
    if requested=="cpu":return "cpu"
    if requested not in {"auto","cuda"}:raise ValueError("invalid_training_device")
    if not cuda_available:
        raise RuntimeError("CUDA accelerator unavailable; CPU training requires explicit --device cpu and a memory budget")
    return "cuda"

def admit_parent_adapter(candidate,base,revision,base_hashes):
    """Continue a completed local LoRA candidate after verifying its safetensors."""
    from scripts.control_ai_native_adapter_export import admit,canonical_paths
    candidate=Path(candidate).resolve(strict=True)
    identity=admit(candidate,Path(base))
    parent=json.loads((candidate/"candidate.json").read_text(encoding="utf-8"))
    if identity["training_base_revision"]!=revision or canonical_paths(parent["base_files_sha256"])!=base_hashes:
        raise ValueError("parent_training_base_mismatch")
    adapter=candidate/"adapter"
    if any(p.suffix in {".bin",".pt",".pth",".pkl",".pickle"} for p in adapter.rglob("*") if p.is_file()):
        raise ValueError("unsafe_parent_adapter_format")
    return adapter,{**identity,"parent_candidate_manifest_sha256":file_hash(candidate/"candidate.json"),
                    "parent_trainable_sha256":parent["trainable_sha256_after"],
                    "optimizer_continued":False}

def admit_parent_optimizer(candidate):
    """Find the sealed final Adam state belonging to the exact completed adapter."""
    candidate=Path(candidate).resolve(strict=True)
    manifest=json.loads((candidate/"candidate.json").read_text(encoding="utf-8"))
    plan=json.loads((candidate/"training-plan.json").read_text(encoding="utf-8"))
    step=manifest["training_metrics"]["supervised_updates"]
    root=candidate/"checkpoints"
    checkpoint=root/f"checkpoint-{step}"
    receipt_path=checkpoint/"checkpoint-receipt.json"
    if root.is_symlink() or receipt_path.is_symlink():
        raise ValueError("unsafe_parent_optimizer_checkpoint")
    receipt=json.loads(receipt_path.read_text(encoding="utf-8"))
    hashes=checkpoint_files(checkpoint)
    if (receipt.get("step")!=step or receipt.get("plan_sha256")!=digest(plan)
        or receipt.get("plan_sha256")!=manifest.get("training_plan_sha256")
        or receipt.get("files")!=hashes
        or hashes["adapter_model.safetensors"]!=file_hash(candidate/"adapter/adapter_model.safetensors")
        or json.loads((checkpoint/"trainer_state.json").read_text(encoding="utf-8"))["global_step"]!=step):
        raise ValueError("parent_optimizer_lineage_mismatch")
    return checkpoint/"optimizer.pt",hashes["optimizer.pt"],step


def inherit_adam_moments(trainer,checkpoint,sha):
    """Use only matching Adam moments. The successor has a new data order and schedule."""
    import torch

    if file_hash(checkpoint)!=sha:
        raise ValueError("parent_optimizer_changed_after_admission")
    old=torch.load(checkpoint,map_location="cpu",weights_only=True)
    optimizer=trainer.create_optimizer()
    if not isinstance(optimizer,torch.optim.AdamW):
        raise ValueError("parent_momentum_requires_adamw")
    current=optimizer.state_dict()
    groups=old["param_groups"]
    if len(groups)!=len(current["param_groups"]):
        raise ValueError("parent_optimizer_group_count_mismatch")
    inherited={}
    for prior,manifest,active in zip(groups,current["param_groups"],optimizer.param_groups):
        before,after=prior["params"],manifest["params"]
        if (len(before)!=len(after) or prior.get("betas")!=manifest.get("betas")
            or prior.get("eps")!=manifest.get("eps") or prior.get("amsgrad")!=manifest.get("amsgrad")):
            raise ValueError("parent_optimizer_algorithm_or_topology_mismatch")
        for old_id,new_id,param in zip(before,after,active["params"]):
            state=old["state"][old_id]
            fields={"step","exp_avg","exp_avg_sq"}
            if manifest.get("amsgrad"):fields.add("max_exp_avg_sq")
            if set(state)!=fields or any(
                not isinstance(value,torch.Tensor) or not torch.isfinite(value).all()
                or (value.numel()!=1 if name=="step" else value.shape!=param.shape)
                for name,value in state.items()):
                raise ValueError("parent_optimizer_state_tensor_mismatch")
            inherited[new_id]=state
    if not inherited or len(inherited)!=len(old["state"]):
        raise ValueError("parent_optimizer_parameters_missing")
    optimizer.load_state_dict({**current,"state":inherited})


def train_adapter(args):
    train,holdout,manifest=validate(args.train,args.holdout)
    preferences=read_preferences(args.preferences,train,holdout) if getattr(args,"preferences",None) else []
    # No training on holdout, no implicit downloads and no remote model code.
    os.environ["HF_HUB_OFFLINE"]="1"
    os.environ["TRANSFORMERS_OFFLINE"]="1"
    import torch
    from transformers import AutoConfig,AutoModelForCausalLM,AutoTokenizer,BitsAndBytesConfig,Trainer,TrainerCallback,TrainingArguments
    from peft import LoraConfig,PeftModel,get_peft_model,prepare_model_for_kbit_training
    device=training_device(getattr(args,"device","auto"),torch.cuda.is_available())
    torch.manual_seed(42)
    torch.set_num_threads(getattr(args,"threads",4))
    started=time.time()
    base=Path(args.base).resolve()
    if not (base/"config.json").is_file():
        raise ValueError("reviewed local base snapshot required")
    if not re.fullmatch(r"[0-9a-f]{40,64}",args.revision):
        raise ValueError("immutable base revision required")
    files=sorted(p for p in base.rglob("*") if p.is_file() and
                 (p.suffix in {".json",".safetensors",".model",".txt",".jinja"}))
    if not any(p.suffix==".safetensors" for p in files):
        raise ValueError("local safetensors weights required")
    hashes={}
    for p in files:
        h=hashlib.sha256()
        with p.open("rb") as f:
            for chunk in iter(lambda:f.read(1024*1024),b""):
                h.update(chunk)
        hashes[p.relative_to(base).as_posix()]=h.hexdigest()
    out=Path(args.output)
    resuming=getattr(args,"resume",False)
    if out.is_symlink() or (resuming and (not out.is_dir() or (out/"candidate.json").exists())):
        raise ValueError("resume_requires_unfinished_local_training_output")
    if not resuming and out.exists():
        raise ValueError("candidate output already exists; resume explicitly if unfinished")
    tokenizer=AutoTokenizer.from_pretrained(str(base),local_files_only=True,
                                             trust_remote_code=False)
    if tokenizer.pad_token_id is None:
        if tokenizer.eos_token_id is None:
            raise ValueError("tokenizer lacks padding and EOS")
        tokenizer.pad_token=tokenizer.eos_token
    encoded=[encode(tokenizer,r["messages"],args.context) for _,r in train]
    bf16=device=="cuda" and torch.cuda.is_bf16_supported()
    dtype=torch.float32 if device=="cpu" else torch.bfloat16 if bf16 else torch.float16
    precision=getattr(args,"precision","native")
    config=AutoConfig.from_pretrained(str(base),local_files_only=True,trust_remote_code=False)
    existing_quant=getattr(config,"quantization_config",None)
    quantized=precision=="nf4"
    if existing_quant and (not quantized or not isinstance(existing_quant,dict) or
            existing_quant.get("quant_method")!="bitsandbytes" or
            existing_quant.get("bnb_4bit_quant_type")!="nf4" or
            not existing_quant.get("load_in_4bit",existing_quant.get("_load_in_4bit",False))):
        raise ValueError("unsupported_prequantized_training_base")
    load_options={}
    if quantized:
        load_options["device_map"]={"":device}
        if not existing_quant:
            load_options["quantization_config"]=BitsAndBytesConfig(
                load_in_4bit=True,bnb_4bit_quant_type="nf4",
                bnb_4bit_use_double_quant=True,bnb_4bit_compute_dtype=dtype)
    if device=="cpu":
        import psutil
        budget=getattr(args,"memory_budget_mib",0)*1024**2
        base_bytes=sum(p.stat().st_size for p in files if p.suffix==".safetensors")
        # Admission estimate only. On-the-fly quantization still requires
        # transient RAM for source tensors and dequantization workspaces.
        estimate=base_bytes*(1 if existing_quant else 2)+2*1024**3
        if budget<=0 or estimate>budget or budget>psutil.virtual_memory().available:
            raise RuntimeError("cpu_training_memory_admission_failed")
        if not 1<=getattr(args,"max_steps",0):
            raise ValueError("cpu_training_requires_explicit_step_budget")
    model=AutoModelForCausalLM.from_pretrained(str(base),local_files_only=True,
        trust_remote_code=False,use_safetensors=True,torch_dtype=dtype,**load_options)
    model.config.use_cache=False
    if quantized:
        if not getattr(model,"is_loaded_in_4bit",False):
            raise RuntimeError("requested_nf4_base_not_loaded")
        model=prepare_model_for_kbit_training(model,use_gradient_checkpointing=True)
    requested=getattr(args,"target_modules","all-linear")
    targets=requested if requested=="all-linear" else requested.split(",")
    parent=None
    parent_path=getattr(args,"start_candidate",None)
    if parent_path:
        adapter,parent=admit_parent_adapter(parent_path,base,args.revision,hashes)
        model=PeftModel.from_pretrained(model,str(adapter),is_trainable=True,
                                       local_files_only=True)
    else:
        model=get_peft_model(model,LoraConfig(r=getattr(args,"rank",16),lora_alpha=2*getattr(args,"rank",16),lora_dropout=0.05,
            target_modules=targets,bias="none",task_type="CAUSAL_LM"))
    model.enable_input_require_grads()
    before=trainable_hash(model)
    if parent and before!=parent["parent_trainable_sha256"]:
        raise RuntimeError("loaded_parent_weight_identity_mismatch")
    warm=None
    if getattr(args,"inherit_adam",False):
        warm=admit_parent_optimizer(parent_path)
        parent.update(optimizer_continued=True,optimizer_checkpoint_sha256=warm[1],
                      optimizer_parent_step=warm[2],optimizer_scheduler_restarted=True)
    def collate(rows):
        width=max(len(r["input_ids"]) for r in rows)
        def padded(key,pad):
            return torch.tensor([r[key]+[pad]*(width-len(r[key])) for r in rows])
        return {"input_ids":padded("input_ids",tokenizer.pad_token_id),
                "attention_mask":padded("attention_mask",0),"labels":padded("labels",-100)}
    arguments={key:value for key,value in vars(args).items() if key not in {"resume","checkpoint_stop_at"}}
    runtime_versions={p:importlib.metadata.version(p) for p in
        ("torch","transformers","peft","accelerate")}
    plan={**manifest,"base_revision_declared":args.revision,"base_files_sha256":hashes,
          "training_arguments":arguments,"trainable_sha256_before":before,
          "trainer_source_sha256":file_hash(__file__),"runtime_versions":runtime_versions,
          "preferences_sha256":digest(preferences),"training_device":device,
          "status":"training_started","parent_adapter":parent,"production_replaced":False,"maturity_certified":False}
    if resuming:
        checkpoint=resume_checkpoint(out,plan)
    else:
        out.mkdir(parents=True,exist_ok=False)
        atomic_json(out/"training-plan.json",plan)
        checkpoint=None
    plan_sha=digest(plan)

    class VerifiedCheckpoint(TrainerCallback):
        def on_step_end(self,training_args,state,control,**kwargs):
            if state.global_step==getattr(args,"checkpoint_stop_at",0):
                control.should_save=True
                control.should_training_stop=True
            return control

        def on_save(self,training_args,state,control,**kwargs):
            if state.is_world_process_zero:
                step=state.global_step
                seal_checkpoint(out/"checkpoints"/f"checkpoint-{step}",step,plan_sha)
            return control

    checkpoint_steps=getattr(args,"save_steps",0)
    if getattr(args,"preference_only",False):
        if not parent or not preferences:
            raise ValueError("preference_only_requires_verified_parent_and_pairs")
        metrics={"sft_skipped":True,"reason":"continue_completed_adapter_with_preference_training"}
        after_sft=before
    else:
        trainer=Trainer(model=model,train_dataset=encoded,data_collator=collate,
            callbacks=[VerifiedCheckpoint()],
            args=TrainingArguments(output_dir=str(out/"checkpoints"),
                per_device_train_batch_size=1,gradient_accumulation_steps=getattr(args,"accumulate",8),
                gradient_checkpointing=True,num_train_epochs=args.epochs,
                max_steps=getattr(args,"max_steps",-1),use_cpu=device=="cpu",
                learning_rate=getattr(args,"learning_rate",1e-4),bf16=bf16,fp16=device=="cuda" and not bf16,logging_steps=1,
                save_strategy="steps" if checkpoint_steps else "epoch",save_steps=checkpoint_steps or 500,save_total_limit=2,report_to=[],
                remove_unused_columns=False,seed=42))
        if warm is not None and checkpoint is None:
            inherit_adam_moments(trainer,warm[0],warm[1])
        metrics=trainer.train(resume_from_checkpoint=str(checkpoint) if checkpoint else None).metrics
        metrics["supervised_updates"]=trainer.state.global_step
        if metrics["supervised_updates"]==getattr(args,"checkpoint_stop_at",0):
            saved=resume_checkpoint(out,plan)
            if saved.name!=f"checkpoint-{metrics['supervised_updates']}":
                raise RuntimeError("requested_fit_checkpoint_not_sealed")
            atomic_json(out/"checkpoint-progress.json",{"checkpoint":saved.name,
                "metrics":metrics,"target_supervised_updates":args.max_steps,"training_plan_sha256":plan_sha})
            return
        del trainer
        after_sft=trainable_hash(model)
        if before==after_sft:
            raise RuntimeError("sft_did_not_change_adapter_weights")
    preference_record=None
    if preferences:
        model.zero_grad(set_to_none=True)
        model.save_pretrained(str(out/"sft-adapter"),safe_serialization=True)
        preference_record=optimize(model,tokenizer,preferences,context=args.context,
            steps=args.preference_steps,learning_rate=args.preference_learning_rate,beta=args.preference_beta)
        preference_record["dataset_sha256"]=digest(preferences)
        preference_record["sft_weights_sha256"]=after_sft
    after=trainable_hash(model)
    if preferences and after==after_sft:
        raise RuntimeError("preference_training_did_not_change_adapter_weights")
    if before==after:raise RuntimeError("training_did_not_change_adapter_weights")
    model.save_pretrained(str(out/"adapter"),safe_serialization=True)
    tokenizer.save_pretrained(str(out/"adapter"))
    manifest.update({"base_revision_declared":args.revision,"base_files_sha256":hashes,
        "training_metrics":metrics,"training_precision":precision,"preference_training":preference_record,"parent_adapter":parent,"adapter_only":True,"evaluated":False,
        "device_verified":False,"production_replaced":False,"weights_changed":before!=after,
        "trainable_sha256_before":before,"trainable_sha256_after":after,
        "artifact_sha256":{p.relative_to(out).as_posix():file_hash(p) for p in sorted((out/"adapter").rglob("*")) if p.is_file()},
        "training_device":device,"elapsed_s":time.time()-started,
        "parameters_trainable":sum(p.numel() for p in model.parameters() if p.requires_grad),
        "seed":42,"training_arguments":arguments,"training_plan_sha256":plan_sha,
        "resumed_checkpoint":checkpoint.name if checkpoint else None,
        "runtime_versions":runtime_versions,
        "platform":platform.platform()})
    atomic_json(out/"candidate.json",manifest)
    print(json.dumps(manifest,indent=2))

def selftest():
    import tempfile
    with tempfile.TemporaryDirectory() as root:
        a,b=Path(root)/"train.jsonl",Path(root)/"holdout.jsonl"
        def example(p):
            return {"domain":"reasoning","source":"original synthetic test",
                "rights_verified":True,"messages":[{"role":"user","content":p},
                                      {"role":"assistant","content":"42"}]}
        a.write_text(json.dumps(example("question one")),encoding="utf-8")
        b.write_text(json.dumps(example("question two")),encoding="utf-8")
        _,_,m=validate(a,b)
        assert m["training"]["count"]==1 and not m["holdout_minimum_met"]
        b.write_text(json.dumps(example(" QUESTION   ONE ")),encoding="utf-8")
        try: validate(a,b)
        except ValueError: pass
        else: raise AssertionError("contaminated split accepted")
        class Tokenizer:
            def apply_chat_template(self,messages,tokenize,add_generation_prompt):
                return [1,2] if add_generation_prompt else [1,2,3,4]
        x=encode(Tokenizer(),example("x")["messages"],8)
        assert x["labels"]==[-100,-100,3,4]
        try: encode(Tokenizer(),example("x")["messages"],3)
        except ValueError: pass
        else: raise AssertionError("oversize accepted")
        r=example("x");r["rights_verified"]=False
        a.write_text(json.dumps(r),encoding="utf-8")
        try: read_examples(a)
        except ValueError: pass
        else: raise AssertionError("unverified rights accepted")
    print("5 local validation assertions passed; no model training or inference performed")

def main():
    p=argparse.ArgumentParser()
    s=p.add_subparsers(dest="op",required=True)
    s.add_parser("selftest")
    for name in ("validate","train"):
        q=s.add_parser(name);q.add_argument("--train",required=True)
        q.add_argument("--holdout",required=True)
        if name=="train":
            q.add_argument("--base",required=True);q.add_argument("--revision",required=True)
            q.add_argument("--output",required=True);q.add_argument("--context",type=int,default=2048)
            q.add_argument("--epochs",type=float,default=1)
            q.add_argument("--device",choices=("auto","cuda","cpu"),default="auto")
            q.add_argument("--threads",type=int,default=4)
            q.add_argument("--memory-budget-mib",type=int,default=0)
            q.add_argument("--max-steps",type=int,default=-1)
            q.add_argument("--save-steps",type=int,default=0)
            q.add_argument("--rank",type=int,default=16)
            q.add_argument("--accumulate",type=int,default=8)
            q.add_argument("--learning-rate",type=float,default=1e-4)
            q.add_argument("--precision",choices=("native","nf4"),default="native")
            q.add_argument("--target-modules",default="all-linear")
            q.add_argument("--preferences")
            q.add_argument("--start-candidate",help="Continue from verified completed local adapter weights")
            q.add_argument("--inherit-adam",action="store_true",
                           help="Reuse sealed Adam moments from the exact completed parent under a fresh schedule")
            q.add_argument("--checkpoint-stop-at",type=int,default=0,
                           help="Stop after sealing this update and continue the same plan with --resume")
            q.add_argument("--resume",action="store_true",help="Restore optimizer, scheduler and RNG from a verified checkpoint of this same unfinished local run")
            q.add_argument("--preference-only",action="store_true")
            q.add_argument("--preference-steps",type=int,default=0)
            q.add_argument("--preference-learning-rate",type=float,default=5e-6)
            q.add_argument("--preference-beta",type=float,default=0.1)
    a=p.parse_args()
    if a.op=="selftest":selftest()
    elif a.op=="validate":print(json.dumps(validate(a.train,a.holdout)[2],indent=2))
    else:
        if not 128<=a.context<=8192 or not 0<a.epochs<=10:
            raise ValueError("invalid training budget")
        if not 1<=a.threads<=8 or not 1<=a.rank<=128 or not 1<=a.accumulate<=32 or not 0<a.learning_rate<=0.01:
            raise ValueError("invalid_training_resource_budget")
        if not 0<=a.save_steps<=10000:raise ValueError("invalid_checkpoint_interval")
        if a.resume and (a.preference_only or a.preferences):
            raise ValueError("resume_supported_for_supervised_runs_only")
        if a.inherit_adam and (not a.start_candidate or a.preference_only):
            raise ValueError("inherited_optimizer_requires_completed_supervised_parent")
        if a.checkpoint_stop_at and (not 0<a.checkpoint_stop_at<a.max_steps or a.preference_only or a.preferences):
            raise ValueError("invalid_supervised_checkpoint_boundary")
        if not re.fullmatch(r"(?:all-linear|[A-Za-z_][A-Za-z0-9_]*(?:,[A-Za-z_][A-Za-z0-9_]*)*)",a.target_modules):
            raise ValueError("invalid_adapter_modules")
        if a.preference_only and (not a.start_candidate or not a.preferences):raise ValueError("preference_only_requires_verified_parent_and_pairs")
        if bool(a.preferences)!=bool(a.preference_steps) or not 0<=a.preference_steps<=100000:
            raise ValueError("invalid_preference_training_steps")
        if not 0<a.preference_learning_rate<=0.01 or not 0<a.preference_beta<=10:
            raise ValueError("invalid_preference_training_budget")
        train_adapter(a)
if __name__=="__main__":
    main()
