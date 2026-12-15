//! Native owned-context contract, not acquired language competence.
//! No weights, model activation, external artifact or benchmark input.
use asterion_store::{
    owned_decode::{decode, encode},
    owned_inference::{Budget, ParameterSource, Tensor},
    Result,
};
use serde_json::{json, Value};
use std::sync::atomic::AtomicBool;

struct NoWeights;
impl ParameterSource for NoWeights {
    fn load(&self, _: &str, _: &Value, _: &mut Budget, _: &AtomicBool) -> Result<Tensor> {
        panic!("this transport fixture must not load weights")
    }
}

// Probe the first two *actual* context tokens through the tensor graph:
// put their IDs at logits '0' and '1'. UTF-8 é merges to ID 264, whereas a
// quote is 42. A leading JSON quote reverses the selected digit, even with
// sufficient capacity for both representations.
fn program(capacity: usize) -> Value {
    let mut pieces = json!({});
    for byte in 0..=255 {
        pieces[(byte + 8).to_string()] = json!([byte]);
    }
    pieces["264"] = json!([195, 169]);
    json!({
        "version":1, "origin":"asterion-developed",
        "tokenizer":{"bos":1,"eos":2,"pad":0,"byte_offset":8,
                     "pieces":pieces,"merges":[[203,177]]},
        "context_encode":{"input":"text","textOnly":true,"token_input":"ids",
                          "output":"result","native_port":"context","mask_port":"mask"},
        "encoder":{"version":1,"origin":"asterion-developed","parameters":{},"nodes":[],
                   "inputs":{"ids":{"shape":[1,capacity]}},"outputs":{"result":"ids"}},
        "forward":{"version":1,"origin":"asterion-developed","parameters":{},
                   "inputs":{"prefix":{"shape":[1,2]},"encoded":{"shape":[1,capacity]}},
                   "nodes":[
                       {"id":"row","op":"reshape","inputs":["encoded"],
                        "shape":[1,1,capacity],"attrs":{"shape":[1,1,capacity]}},
                       {"id":"scores","op":"pad","inputs":["row"],"shape":[1,2,265],
                        "attrs":{"shape":[1,2,265],"start":[0,0,55]}}
                   ],"outputs":{"logits":"scores"}},
        "context_inputs":{"encoded":"context"},"token_input":"prefix","logits_output":"logits",
        "policy":{"max_tokens":2,"beam_width":1,"max_interpretations":1,
                  "max_grammar_states":64,"plausibility_log_margin":0.0},
        "schema":{"enum":[0,1]}
    })
}

fn sample() -> Value {
    json!({"text":"é\"\\\n"})
}

fn budget() -> Budget {
    Budget::new(8 << 20, 1_000_000)
}

fn assert_decision(p: &Value, expected: u64) -> Result<()> {
    let mut b = budget();
    b.reserve(32)?;
    let result = decode(p, &sample(), &NoWeights, &mut b, &AtomicBool::new(false))?;
    assert_eq!(b.live_bytes, 32);
    assert!(b.work > 0);
    assert_eq!(result["complete"], true);
    assert_eq!(result["values"].as_array().unwrap().len(), 1);
    assert_eq!(result["values"][0]["value"], expected);
    assert_eq!(result["values"][0]["tokens"], json!([1, 56 + expected, 2]));
    Ok(())
}

#[test]
fn utf8_bpe_text_decodes_at_exact_admitted_capacity() -> Result<()> {
    let p = program(6);
    let cancel = AtomicBool::new(false);
    let encoded = encode(&p, &sample(), &NoWeights, &mut budget(), &cancel)?;
    assert_eq!(encoded["tokenCount"], 6);
    assert_eq!(encoded["context"]["values"], json!([1.,264.,42.,100.,18.,2.]));
    assert_decision(&p, 0)
}

#[test]
fn extra_capacity_cannot_silently_change_tokens_or_output() -> Result<()> {
    assert_decision(&program(16), 0)
}

#[test]
fn legacy_absent_and_explicit_false_keep_json_wire_bytes() -> Result<()> {
    let mut p = program(16);
    p["context_encode"].as_object_mut().unwrap().remove("textOnly");
    assert_decision(&p, 1)?;
    p["context_encode"]["textOnly"] = json!(false);
    assert_decision(&p, 1)
}

fn assert_both_refuse(p: &Value, input: &Value, expected: &str) -> Result<()> {
    let cancel = AtomicBool::new(false);
    let mut b = budget();
    b.reserve(32)?;
    for run in [encode, decode] {
        let error = run(p, input, &NoWeights, &mut b, &cancel).unwrap_err();
        assert!(error.to_string().starts_with(expected), "{error}");
        assert_eq!(b.live_bytes, 32);
    }
    Ok(())
}

#[test]
fn text_only_refuses_structured_values_and_invalid_discriminants() -> Result<()> {
    let mut p = program(16);
    assert_both_refuse(&p, &json!({"text":{"x":1}}), "E_TYPE:")?;
    for bad in [Value::Null, json!(1), json!("false")] {
        p["context_encode"]["textOnly"] = bad;
        assert_both_refuse(&p, &sample(), "E_MODEL:")?;
    }
    Ok(())
}

#[test]
fn malformed_token_identities_are_not_rounded_or_aliased() -> Result<()> {
    for role in ["bos", "eos", "pad"] {
        let mut p = program(16);
        p["tokenizer"][role] = json!(16_777_217);
        assert_both_refuse(&p, &sample(), "E_MODEL:")?;
    }
    for alias in ["08", "+8"] {
        let mut p = program(16);
        p["tokenizer"]["pieces"][alias] = json!([0]);
        assert_both_refuse(&p, &sample(), "E_MODEL:")?;
    }
    Ok(())
}

#[test]
fn no_truncation_or_unowned_program_fallback() -> Result<()> {
    assert_both_refuse(&program(5), &sample(), "E_BUDGET:")?;
    let mut p = program(16);
    p["origin"] = json!("foreign");
    assert_both_refuse(&p, &sample(), "E_MODEL:")?;
    let mut p = program(16);
    p["encoder"]["origin"] = json!("foreign");
    assert_both_refuse(&p, &sample(), "E_MODEL:")?;
    Ok(())
}

#[test]
fn encode_only_mask_and_cancellation_remain_exact() -> Result<()> {
    let mut p = program(8);
    p["encode_only"] = json!(true);
    p["token_capacity"] = json!(8);
    let cancel = AtomicBool::new(false);
    let mut b = budget();
    b.reserve(32)?;
    let result = encode(&p, &sample(), &NoWeights, &mut b, &cancel)?;
    assert_eq!(result["tokens"]["values"], json!([1, 264, 42, 100, 18, 2, 0, 0]));
    assert_eq!(result["mask"]["values"], json!([1, 1, 1, 1, 1, 1, 0, 0]));
    let used = b.work;
    let cancelled = AtomicBool::new(true);
    for run in [encode, decode] {
        let error = run(&p, &sample(), &NoWeights, &mut b, &cancelled).unwrap_err();
        assert_eq!(error.to_string(), "E_CANCELLED");
        assert_eq!((b.live_bytes, b.work), (32, used));
    }
    Ok(())
}

// The original ByteTokenizer constructs each merge only from literal
// bytes or earlier merges, not arbitrary future entries in the pieces map.
fn two_rank_program() -> Value {
    let mut p = program(16);
    p["tokenizer"]["pieces"]["265"] = json!([195, 169, 34]);
    p["tokenizer"]["merges"] = json!([[203, 177], [264, 42]]);
    p["forward"]["nodes"][1]["shape"] = json!([1, 2, 266]);
    p["forward"]["nodes"][1]["attrs"]["shape"] = json!([1, 2, 266]);
    p
}

#[test]
fn acquired_merges_must_be_constructible_in_declared_order() -> Result<()> {
    let mut p = two_rank_program();
    let encoded = encode(&p, &sample(), &NoWeights, &mut budget(), &AtomicBool::new(false))?;
    assert_eq!(encoded["tokenCount"], 5);
    assert_eq!(encoded["context"]["values"][1].as_f64(), Some(265.0));
    assert_decision(&p, 0)?;

    // Both concatenation checks still match, but rank 0 now needs rank 1.
    p["tokenizer"]["pieces"]["264"] = json!([195, 169, 34]);
    p["tokenizer"]["pieces"]["265"] = json!([195, 169]);
    p["tokenizer"]["merges"] = json!([[265, 42], [203, 177]]);
    assert_both_refuse(&p, &sample(), "E_MODEL: BPE")
}

#[test]
fn invalid_explicit_tokenizer_metadata_never_falls_back_to_raw_bytes() -> Result<()> {
    for (field, invalid) in [
        ("merges", json!({})), ("merges", Value::Null),
        ("byte_offset", json!("8")), ("byte_offset", json!(-1)),
    ] {
        let mut p = program(16);
        p["tokenizer"][field] = invalid;
        assert_both_refuse(&p, &sample(), "E_MODEL:")?;
    }
    let mut p = program(16);
    let tokenizer = p["tokenizer"].as_object_mut().unwrap();
    tokenizer.remove("merges");
    tokenizer.remove("byte_offset");
    tokenizer["pieces"].as_object_mut().unwrap().remove("264");
    let encoded = encode(&p, &sample(), &NoWeights, &mut budget(), &AtomicBool::new(false))?;
    assert_eq!(encoded["tokenCount"], 7);
    assert_eq!(encoded["context"]["values"][1].as_f64(), Some(203.0));
    assert_decision(&p, 0)
}
