"""Offline, dependency-free checks for genuine candidate adaptation prerequisites."""
import importlib.util
import json
from pathlib import Path

import pytest

ROOT=Path(__file__).resolve().parents[1]
SPEC=importlib.util.spec_from_file_location(
    "control_ai_adaptation", ROOT/"scripts/control_ai_adaptation.py")
module=importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(module)


def example(prompt):
    return {"domain":"coding","source":"owner-authored original",
            "rights_verified":True,
            "messages":[{"role":"user","content":prompt},
                        {"role":"assistant","content":"verified expected response"}]}


def test_untrained_candidate_pipeline_selftest():
    module.selftest()


def test_prompt_leakage_and_provenance(tmp_path):
    train=tmp_path/"train.jsonl"; hold=tmp_path/"hold.jsonl"
    train.write_text(json.dumps(example("Explain deterministic receipts")),encoding="utf8")
    hold.write_text(json.dumps(example(" Compare two valid receipts ")),encoding="utf8")
    assert module.validate(train,hold)[2]["maturity_certified"] is False
    hold.write_text(json.dumps(example(" EXPLAIN  deterministic   RECEIPTS ")),encoding="utf8")
    with pytest.raises(ValueError,match="contamination"):
        module.validate(train,hold)
    row=example("This has missing rights")
    row["rights_verified"]=False
    train.write_text(json.dumps(row),encoding="utf8")
    with pytest.raises(ValueError,match="rights"):
        module.read_examples(train)


def test_actual_weight_training_is_not_faked():
    assert hasattr(module,"train_adapter")
    assert "CUDA accelerator unavailable" in (ROOT/"scripts/control_ai_adaptation.py").read_text()


def test_cpu_diagnostic_is_explicit_and_default_fails_closed():
    assert module.training_device("cpu",False)=="cpu"
    with pytest.raises(RuntimeError,match="requires explicit"):
        module.training_device("auto",False)
    assert module.training_device("auto",True)=="cuda"
    with pytest.raises(ValueError):module.training_device("remote",True)


def test_owner_corpus_targets_have_exact_source_spans_and_no_teacher_outputs(tmp_path):
    from scripts.control_ai_owner_corpus import build
    metadata=build(tmp_path)
    source=(tmp_path/"owner-quotations.txt").read_text()
    for split in ("train.jsonl","holdout.jsonl"):
        for _,row in module.read_examples(tmp_path/split):
            if row["target_origin"]=="verbatim_owner_instruction":
                assert source[row["source_char_start"]:row["source_char_end"]]==row["messages"][-1]["content"]
    _,_,receipt=module.validate(tmp_path/"train.jsonl",tmp_path/"holdout.jsonl")
    assert receipt["training"]["count"]==20
    assert receipt["holdout"]["count"]==12
    assert not metadata["proprietary_teacher_outputs"]
    assert not receipt["maturity_certified"]


def test_supervised_training_masks_each_assistant_turn_without_user_tokens():
    class Tokenizer:
        def apply_chat_template(self,messages,tokenize,add_generation_prompt):
            ids=[1]
            for m in messages:
                ids.extend([10 if m["role"]=="user" else 20,
                            int(m["content"]),99])
            if add_generation_prompt:
                ids.append(20)
            return ids
    messages=[{"role":"user","content":"101"},{"role":"assistant","content":"201"},
              {"role":"user","content":"102"},{"role":"assistant","content":"202"}]
    tokenizer=Tokenizer()
    supervised=module.encode(tokenizer,messages,64,supervise_all=True)
    preference=module.encode(tokenizer,messages,64)
    assert supervised["input_ids"]==preference["input_ids"]
    assert [x for x in supervised["labels"] if x!=-100]==[201,99,202,99]
    assert [x for x in preference["labels"] if x!=-100]==[202,99]

    class Broken(Tokenizer):
        def apply_chat_template(self,messages,tokenize,add_generation_prompt):
            ids=super().apply_chat_template(messages,tokenize,add_generation_prompt)
            if len(messages)==2 and not add_generation_prompt:
                ids[-1]=88
            return ids
    with pytest.raises(ValueError,match="assistant-only masking"):
        module.encode(Broken(),messages,64,supervise_all=True)


def test_heldout_prompt_in_earlier_dialogue_turn_is_contamination(tmp_path):
    train=tmp_path/"train.jsonl"; hold=tmp_path/"hold.jsonl"
    row=example("Different final training question")
    row["messages"]=[{"role":"user","content":" ＦＩＲＳＴ held-out question "},
                     {"role":"assistant","content":"first response"}]+row["messages"]
    train.write_text(json.dumps(row),encoding="utf-8")
    hold.write_text(json.dumps(example("first held-out question")),encoding="utf-8")
    with pytest.raises(ValueError,match="earlier conversation turns"):
        module.validate(train,hold)


def test_workflow_families_cannot_cross_training_and_holdout(tmp_path):
    train=tmp_path/"train.jsonl"; hold=tmp_path/"hold.jsonl"
    train.write_text(json.dumps({**example("First training task"),"workflow_family":"same"}))
    hold.write_text(json.dumps({**example("A separate prompt"),"workflow_family":"same"}))
    with pytest.raises(ValueError,match="workflow-family contamination"):
        module.validate(train,hold)
    hold.write_text(json.dumps({**example("A separate prompt"),"workflow_family":"different"}))
    assert module.validate(train,hold)[2]["workflow_family_disjoint_verified"]
