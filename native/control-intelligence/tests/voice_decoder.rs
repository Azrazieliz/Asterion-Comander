//! Score-vector decoder conformance only; these fixtures are not recognition recordings.
#[path = "../src/voice/decoder.rs"] mod decoder;
use decoder::*;
fn vocabulary()->Vec<String>{["","a","b"," ","é","bonjour","hello"].iter().map(|s|s.to_string()).collect()}
fn decoder()->CtcDecoder{CtcDecoder::new(vocabulary(),DecoderConfig::default()).unwrap()}
fn score(symbol:usize)->Vec<f64>{let mut row=vec![-3.0;vocabulary().len()];row[symbol]=3.0;row}
fn stream(symbols:&[usize])->Vec<Vec<f64>>{symbols.iter().map(|s|score(*s)).collect()}

#[test]fn blank_repeat_rule_matches_independent_sequence_definition(){
    // Mathematical reference: remove adjacent duplicates, THEN remove blank.
    for number in 0..243{
        let mut v=number;let symbols:Vec<usize>=(0..5).map(|_|{let x=v%3;v/=3;x}).collect();
        let mut unique=symbols.clone();unique.dedup();let expected=unique.iter().filter(|x|**x!=0).map(|x|vocabulary()[*x].clone()).collect::<String>();
        let mut actual=decoder();actual.push(0,&stream(&symbols[..2])).unwrap();actual.push(2,&stream(&symbols[2..])).unwrap();
        assert_eq!(actual.finish(false).unwrap().final_text,Some(expected));
    }
}
#[test]fn chunks_do_not_duplicate_runs_and_blank_permits_repeated_letters(){
    let mut d=decoder();assert_eq!(d.push(0,&stream(&[1,1])).unwrap().text,"a");
    let out=d.push(2,&stream(&[1,0,1,2])).unwrap();assert_eq!(out.text,"aab");assert_eq!(out.spans.len(),3);
    assert_eq!((out.spans[0].start_frame,out.spans[0].end_frame),(0,3));
    assert_eq!((out.spans[1].start_frame,out.spans[1].end_frame),(4,5));
    assert!(out.spans[0].stable);assert!(out.spans[1].stable);assert!(!out.spans[2].stable);
    let final_=d.finish(false).unwrap();assert_eq!(final_.final_text.as_deref(),Some("aab"));assert!(final_.spans.iter().all(|s|s.stable));
}
#[test]fn partial_output_is_never_final_text(){
    let mut d=decoder();let p=d.push(0,&stream(&[1,1,0])).unwrap();assert_eq!(p.text,"a");assert_eq!(p.state,HypothesisState::Partial);assert!(p.final_text.is_none());
}
#[test]fn unicode_and_mixed_language_survive_without_invented_auto_detection(){
    let mut d=decoder();d.push(0,&stream(&[5,3,6,3,4])).unwrap();let out=d.finish(false).unwrap();
    assert_eq!(out.final_text.as_deref(),Some("bonjour hello é"));assert_eq!(out.language,DecoderLanguage::Undetermined);
}
#[test]fn explicit_language_selection_changes_metadata_without_translating_tokens(){
    for language in [DecoderLanguage::English,DecoderLanguage::French]{
        let mut d=CtcDecoder::new(vocabulary(),DecoderConfig{language,..DecoderConfig::default()}).unwrap();
        d.push(0,&stream(&[4,5])).unwrap();let out=d.finish(false).unwrap();assert_eq!(out.language,language);assert_eq!(out.text,"ébonjour");
    }
}
#[test]fn absolute_sample_spans_use_declared_acoustic_frame_clock(){
    let mut d=CtcDecoder::new(vocabulary(),DecoderConfig{sample_rate:48000,samples_per_frame:480,start_sample:9600,..DecoderConfig::default()}).unwrap();
    let out=d.push(0,&stream(&[0,1,1,0,2])).unwrap();assert_eq!(out.spans[0].start_sample,10080);assert_eq!(out.spans[0].end_sample,11040);
    assert_eq!(out.spans[1].start_sample,11520);assert_eq!(out.spans[1].end_sample,12000);
}
#[test]fn all_blank_and_empty_scores_never_invent_text(){
    for samples in [vec![],stream(&[0,0,0,0])]{let mut d=decoder();let p=d.push(0,&samples).unwrap();assert!(p.text.is_empty());
        assert!(p.spans.is_empty());assert_eq!(d.finish(false).unwrap().final_text,Some(String::new()));}
}
#[test]fn low_margin_and_ties_block_final_transcript(){
    for mut ambiguous in [vec![0.0;7],vec![-3.0;7]]{
        ambiguous[1]=0.1;ambiguous[2]=0.0;let mut d=decoder();d.push(0,&stream(&[1])).unwrap();
        d.push(1,&[ambiguous]).unwrap();d.push(2,&stream(&[2])).unwrap();let out=d.finish(false).unwrap();
        assert_eq!(out.uncertain_frames,1);assert_eq!(out.state,HypothesisState::Uncertain);assert!(out.final_text.is_none());
    }
    let mut d=CtcDecoder::new(vocabulary(),DecoderConfig{minimum_margin:0.0,..DecoderConfig::default()}).unwrap();
    d.push(0,&[vec![1.0;7]]).unwrap();assert!(d.finish(false).unwrap().final_text.is_none());
}
#[test]fn malformed_or_reordered_chunk_is_atomic(){
    let mut d=decoder();d.push(0,&stream(&[1])).unwrap();let before=d.hypothesis();
    assert!(d.push(0,&stream(&[2])).is_err());assert!(d.push(2,&stream(&[2])).is_err());
    let mut invalid=score(2);invalid[3]=f64::NAN;assert!(d.push(1,&[score(2),invalid]).is_err());
    assert!(d.push(1,&[vec![1.0;2]]).is_err());assert_eq!(d.hypothesis(),before);
    assert_eq!(d.push(1,&stream(&[2])).unwrap().text,"ab");
}
#[test]fn declared_missing_frames_do_not_silently_bridge_repeated_syllables(){
    let mut d=decoder();d.push(0,&stream(&[1])).unwrap();let gap=d.discontinuity(3).unwrap();assert_eq!(gap.missing_frames,2);
    let next=d.push(3,&stream(&[1])).unwrap();assert_eq!(next.text,"aa");let out=d.finish(false).unwrap();
    assert_eq!(out.state,HypothesisState::Uncertain);assert!(out.final_text.is_none());
}
#[test]fn truncated_scores_never_finalize_a_partial_word(){
    let mut d=decoder();d.push(0,&stream(&[1,2])).unwrap();let out=d.finish(true).unwrap();
    assert_eq!(out.state,HypothesisState::Truncated);assert!(out.final_text.is_none());assert!(!out.spans.last().unwrap().stable);
}
#[test]fn cancellation_erases_hypothesis_and_cannot_be_reopened(){
    let mut d=decoder();d.push(0,&stream(&[1,2])).unwrap();let out=d.cancel();
    assert_eq!(out.state,HypothesisState::Cancelled);assert!(out.text.is_empty());assert!(out.spans.is_empty());assert!(out.final_text.is_none());
    assert_eq!(d.cancel(),out);assert!(d.push(2,&stream(&[1])).is_err());assert!(d.discontinuity(3).is_err());assert!(d.finish(false).is_err());
    assert_eq!(decoder().push(0,&stream(&[2])).unwrap().text,"b");
}
#[test]fn token_and_frame_and_chunk_bounds_do_not_partially_advance(){
    let mut d=CtcDecoder::new(vocabulary(),DecoderConfig{maximum_tokens:1,..DecoderConfig::default()}).unwrap();
    let before=d.hypothesis();assert!(d.push(0,&stream(&[1,2])).is_err());assert_eq!(d.hypothesis(),before);
    let mut d=CtcDecoder::new(vocabulary(),DecoderConfig{maximum_frames:2,maximum_chunk_frames:1,..DecoderConfig::default()}).unwrap();
    assert!(d.push(0,&stream(&[1,1])).is_err());d.push(0,&stream(&[1])).unwrap();d.push(1,&stream(&[1])).unwrap();
    assert!(d.push(2,&stream(&[0])).is_err());assert!(d.discontinuity(3).is_err());assert_eq!(d.finish(false).unwrap().text,"a");
}
#[test]fn invalid_vocab_and_overflowing_clock_are_rejected(){
    for vocab in [vec![],vec!["".into()],vec!["".into(),"".into()],vec!["wrong-blank".into(),"a".into()],vec!["".into(),"a\0".into()]]{
        assert!(CtcDecoder::new(vocab,DecoderConfig::default()).is_err());
    }
    for config in [DecoderConfig{start_sample:u64::MAX,..DecoderConfig::default()},DecoderConfig{minimum_margin:f64::INFINITY,..DecoderConfig::default()},
        DecoderConfig{maximum_frames:0,..DecoderConfig::default()},DecoderConfig{samples_per_frame:0,..DecoderConfig::default()}]{
        assert!(CtcDecoder::new(vocabulary(),config).is_err());
    }
}
#[test]fn finalized_decoder_rejects_late_scores(){
    let mut d=decoder();d.push(0,&stream(&[1])).unwrap();let out=d.finish(false).unwrap();
    assert!(d.push(1,&stream(&[2])).is_err());assert!(d.finish(false).is_err());assert_eq!(d.hypothesis(),out);
}
#[test]fn a_later_strong_blank_cannot_launder_an_uncertain_sound_into_final_text(){
    let mut d=decoder();let mut uncertain=vec![-10.0;7];uncertain[1]=0.1;uncertain[2]=0.0;
    d.push(0,&[score(1),uncertain,score(0),score(2),score(0)]).unwrap();
    let out=d.finish(false).unwrap();assert_eq!(out.text,"ab");assert_eq!(out.uncertain_frames,1);
    assert!(out.spans.iter().all(|s|s.stable));assert_eq!(out.state,HypothesisState::Uncertain);assert!(out.final_text.is_none());
}
#[test]fn exact_threshold_and_adjacent_float_margins_have_explicit_acceptance(){
    let threshold=0.5_f64;
    for (margin,accepted) in [(f64::from_bits(threshold.to_bits()-1),false),(threshold,false),(f64::from_bits(threshold.to_bits()+1),true)]{
        let mut d=decoder();let mut row=vec![-10.0;7];row[0]=0.0;row[1]=margin;
        d.push(0,&[row,score(0)]).unwrap();let out=d.finish(false).unwrap();
        assert_eq!(out.final_text.is_some(),accepted);assert_eq!(out.uncertain_frames,if accepted{0}else{1});
        if accepted{assert_eq!(out.final_text.as_deref(),Some("a"));}
    }
}
