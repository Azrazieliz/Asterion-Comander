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

// Supply controlled logits through an existing typed context input rather than
// manufacturing weights or loading an acoustic/language model. This isolates
// the exact beam search, grammar and probability normalization code.
fn score_probe(logits:&[f32],columns:usize,schema:Value,pieces:Value,width:usize)->(Value,Value){
    let capacity=logits.len()/columns;
    let p=json!({"version":1,"origin":"asterion-developed",
        "tokenizer":{"bos":1,"eos":2,"pad":0,"pieces":pieces},
        "forward":{"version":1,"origin":"asterion-developed","parameters":{},"nodes":[],
            "inputs":{"prefix":{"shape":[1,capacity]},"row":{"shape":[1,capacity,columns]}},
            "outputs":{"logits":"row"}},
        "context_inputs":{"row":"scores"},"token_input":"prefix","logits_output":"logits",
        "policy":{"max_tokens":capacity,"beam_width":width,"max_interpretations":width,
            "max_grammar_states":1024,"plausibility_log_margin":0.0},"schema":schema});
    (p,json!({"scores":{"shape":[1,capacity,columns],"values":logits}}))
}

#[test]
fn shared_logit_offset_cannot_erase_an_earlier_token_decision() -> Result<()> {
    for offset in [0.,1e24,-1e24] {
        let mut logits=vec![0.,0.,0.,0.,2.];
        logits.extend_from_slice(&[offset;5]);
        let (p,input)=score_probe(&logits,5,json!({"enum":[0,1]}),json!({"3":[48],"4":[49]}),2);
        let r=decode(&p,&input,&NoWeights,&mut budget(),&AtomicBool::new(false))?;
        let expected=-(4.*(-2f64).exp()).ln_1p()-5f64.ln();
        eprintln!("uniform last-row offset {offset:e}: {:?}",r["values"]);
        assert_eq!(r["complete"],true);
        assert_eq!(r["values"].as_array().unwrap().len(),1);
        assert_eq!(r["values"][0]["value"],1);
        assert_eq!(r["values"][0]["tokens"],json!([1,4,2]));
        assert!((r["values"][0]["log_probability"].as_f64().unwrap()-expected).abs()<1e-12);
    }
    Ok(())
}
#[test]
fn nonzero_probability_tails_survive_peaked_logits() -> Result<()> {
    let (p,input)=score_probe(&[-60.,-60.,-60.,0.,-60.,-60.,-60.,0.,-60.,-60.],
        5,json!({"enum":[0,1]}),json!({"3":[48],"4":[49]}),2);
    let r=decode(&p,&input,&NoWeights,&mut budget(),&AtomicBool::new(false))?;
    let expected=-2.*(4.*(-60f64).exp()).ln_1p();
    let actual=r["values"][0]["log_probability"].as_f64().unwrap();
    assert!((actual-expected).abs()<1e-36,"{actual} vs {expected}");
    Ok(())
}
#[test]
fn narrow_grammar_admits_a_wide_enum_without_cloning_it_for_impossible_tokens() -> Result<()> {
    let alphabet=264;
    let mut pieces=json!({});
    for byte in 0..=255 {pieces[(byte+8).to_string()]=json!([byte]);}
    let mut rows=vec![-20f32;7*alphabet];
    for (row,&byte) in b"100173".iter().enumerate(){rows[row*alphabet+8+byte as usize]=0.;}
    rows[6*alphabet+2]=0.;
    let (program,input)=score_probe(&rows,alphabet,json!({"enum":(100000..100256).collect::<Vec<_>>()}),pieces,1);
    let cancel=AtomicBool::new(false);
    let mut full=Budget::new(8<<20,10_000_000);
    let baseline=decode(&program,&input,&NoWeights,&mut full,&cancel)?;
    eprintln!("256-value enum: work={}, peak={}",full.work,full.peak_bytes);
    assert_eq!(baseline["complete"],true);
    assert_eq!(baseline["values"][0]["value"],100173);
    let mut bounded=Budget::new(8<<20,200_000);
    bounded.reserve(32)?;
    assert_eq!(decode(&program,&input,&NoWeights,&mut bounded,&cancel)?,baseline);
    assert_eq!(bounded.live_bytes,32);
    let mut short=Budget::new(8<<20,full.work-1);
    short.reserve(32)?;
    assert!(decode(&program,&input,&NoWeights,&mut short,&cancel).is_err());
    assert_eq!(short.live_bytes,32);
    Ok(())
}

#[test]
fn first_byte_filter_retains_unicode_checks_suffix_and_checks_even_rejected_ids() -> Result<()> {
    // At the second step the high-scoring token begins with the correct
    // UTF-8 lead byte but diverges at its continuation; it must not win.
    let mut scores=vec![-10f32;4*6];
    for (row,token) in [3,4,3,2].into_iter().enumerate(){scores[row*6+token]=5.;}
    scores[6+5]=10.;
    let (mut program,input)=score_probe(&scores,6,json!({"enum":["é"]}),
        json!({"3":[34],"4":[195,169],"5":[195,170]}),1);
    let cancel=AtomicBool::new(false);
    let r=decode(&program,&input,&NoWeights,&mut budget(),&cancel)?;
    assert_eq!(r["complete"],true);
    assert_eq!(r["values"][0]["tokens"],json!([1,3,4,3,2]));
    assert_eq!(r["values"][0]["value"],"é");
    program["tokenizer"]["pieces"]["6"]=json!([255]);
    assert!(decode(&program,&input,&NoWeights,&mut budget(),&cancel).unwrap_err()
        .to_string().contains("exceeds output vocabulary"));
    Ok(())
}
