//! Host execution of the production native signal path. These assertions check
//! literal planning, sample clocks, signal math and cancellation. They do not
//! establish listening-test intelligibility or authorized Character fidelity.
use control_intelligence::voice::pronunciation::{self,Language,Phone};
use control_intelligence::voice::synthesis::{Synthesizer,SynthesisOptions};
use std::sync::atomic::{AtomicBool,Ordering};

fn words(text:&str,language:Language)->Vec<String>{
    pronunciation::normalize(text,language).unwrap().into_iter().map(|t|t.text).collect()
}
fn render(text:&str,language:Language,chunk:usize)->Vec<i16>{
    let mut synth=Synthesizer::new(pronunciation::plan(text,language).unwrap(),16_000).unwrap();
    let stop=AtomicBool::new(false);let mut out=Vec::new();
    while !synth.finished(){let block=synth.next_chunk(chunk,&stop).unwrap();assert_eq!(block.first_sample,out.len()as u64);out.extend(block.samples);}
    assert_eq!(out.len()as u64,synth.total_samples());out
}

#[test]
fn independently_written_english_number_vectors(){
    for (input,expected) in [
        ("0","zero"),("21","twenty one"),("105","one hundred five"),
        ("1001","one thousand one"),("1,234.05","one thousand two hundred thirty four point zero five"),
        ("-42.05","minus forty two point zero five"),
        ("+7","plus seven"),("007","zero zero seven"),
        ("9999999999999999","nine nine nine nine nine nine nine nine nine nine nine nine nine nine nine nine"),
    ]{assert_eq!(words(input,Language::English).join(" "),expected,"{input}");}
}
#[test]
fn independently_written_french_number_vectors(){
    for (input,expected) in [
        ("21","vingt et un"),("70","soixante dix"),("71","soixante et onze"),
        ("80","quatre vingt"),("81","quatre vingt un"),("91","quatre vingt onze"),
        ("101","cent un"),("1001","mille un"),("1.234,05","mille deux cent trente quatre virgule zéro cinq"),
        ("-42,05","moins quarante deux virgule zéro cinq"),
    ]{assert_eq!(words(input,Language::French).join(" "),expected,"{input}");}
}
#[test]
fn unicode_text_and_punctuation_keep_exact_byte_spans(){
    let original="État : 42,05. Bonjour !";
    let tokens=pronunciation::normalize(original,Language::French).unwrap();
    assert_eq!(tokens[0].text,"état");assert_eq!(&original[tokens[0].source_start_byte..tokens[0].source_end_byte],"État");
    let number:Vec<_>=tokens.iter().filter(|t|&original[t.source_start_byte..t.source_end_byte]=="42,05").map(|t|t.text.as_str()).collect();
    assert_eq!(number,vec!["quarante","deux","virgule","zéro","cinq"]);
    let plan=pronunciation::plan(original,Language::French).unwrap();
    assert_eq!(plan.original_text,original);assert!(!plan.intelligibility_verified);
    assert_eq!(words("e\u{301}tat",Language::French),words("état",Language::French));
    assert_eq!(words("L’heure",Language::French),vec!["l'heure"]);
}
#[test]
fn unsupported_and_uncertain_pronunciation_are_explicit(){
    assert!(pronunciation::plan("xyzzy",Language::English).unwrap_err().starts_with("E_PRONUNCIATION_UNACQUIRED"));
    let approximate=pronunciation::plan_with_policy("cat",Language::English,true).unwrap();
    assert_eq!(approximate.approximated_words,vec!["cat"]);
    assert!(pronunciation::plan_with_policy("Γειά",Language::English,true).unwrap_err().starts_with("E_UNSUPPORTED"));
    assert!(pronunciation::normalize("Hello 🐈",Language::English).unwrap_err().starts_with("E_UNSUPPORTED"));
    assert!(Language::parse("auto").unwrap_err().starts_with("E_LANGUAGE"));
    assert!(pronunciation::plan("...",Language::English).unwrap_err().starts_with("E_EMPTY"));
    assert!(pronunciation::plan("   ",Language::English).unwrap_err().starts_with("E_EMPTY"));
    for (number,language)in [("1,23",Language::English),("12,345,67",Language::English),("1.2.3",Language::French)] {
        assert!(pronunciation::normalize(number,language).unwrap_err().starts_with("E_NUMBER"));
    }
}

#[test]
fn french_known_elisions_keep_the_original_unicode_word(){
    let p=pronunciation::plan("J’écoute l’heure.",Language::French).unwrap();
    assert_eq!(p.original_text,"J’écoute l’heure.");assert!(p.approximated_words.is_empty());
    let first:Vec<_>=p.units.iter().take_while(|u|u.phone!=Phone::Pause).map(|u|u.phone).collect();
    assert_eq!(first,vec![Phone::ZH,Phone::EY,Phone::K,Phone::UW,Phone::T]);
    assert!(pronunciation::plan("l’inconnu",Language::French).is_err(),"elision cannot fabricate missing word knowledge");
}
#[test]
fn mixed_language_keeps_segment_language_and_spans(){
    let p=pronunciation::plan_mixed(&[("Hello! ".into(),Language::English),("Bonjour !".into(),Language::French)],false).unwrap();
    assert_eq!(p.original_text,"Hello! Bonjour !");assert_eq!(p.language_selection,"explicit-segments");
    assert_eq!(p.tokens[2].text,"bonjour");assert_eq!(p.tokens[2].source_start_byte,7);
    assert_eq!(p.tokens[2].language,Language::French);assert!(!p.intelligibility_verified);
    let en=pronunciation::plan("six",Language::English).unwrap();let fr=pronunciation::plan("six",Language::French).unwrap();
    assert_eq!(en.units.iter().filter(|u|u.phone!=Phone::Pause).map(|u|u.phone).collect::<Vec<_>>(),vec![Phone::S,Phone::IH,Phone::K,Phone::S]);
    assert_eq!(fr.units.iter().filter(|u|u.phone!=Phone::Pause).map(|u|u.phone).collect::<Vec<_>>(),vec![Phone::S,Phone::IY,Phone::S]);
}
#[test]
fn native_output_is_chunk_invariant_and_literal_text_dependent(){
    let phrase="The total is 42.";
    let tiny=render(phrase,Language::English,1);
    assert_eq!(tiny,render(phrase,Language::English,317));
    assert_eq!(tiny,render(phrase,Language::English,3200));
    let other=render("The total is 43.",Language::English,320);
    assert_ne!(tiny,other,"different unseen literal text must affect produced samples");
    assert!(tiny.iter().any(|x|*x>200));assert!(tiny.iter().any(|x|*x< -200));
    assert!(tiny.iter().all(|x|x.abs()<32767));
    assert!(tiny.iter().rev().take(240*16).all(|x|*x==0),"sentence pause is actual PCM silence");
}
#[test]
fn bilingual_sample_clocks_and_phoneme_timing(){
    for (text,language) in [("Ready.",Language::English),("Le total est 91.",Language::French)] {
        let p=pronunciation::plan(text,language).unwrap();
        let expected=p.units.iter().map(|u|u.duration_ms as u64*16).sum::<u64>();
        let mut s=Synthesizer::new(p,16_000).unwrap();assert_eq!(s.total_samples(),expected);
        let stop=AtomicBool::new(false);let mut cursor=0;
        loop{let c=s.next_chunk(320,&stop).unwrap();assert_eq!(c.first_sample,cursor);
            for event in &c.phonemes{assert!(event.first_sample<c.first_sample+c.samples.len()as u64);assert!(event.end_sample>c.first_sample);}
            cursor+=c.samples.len()as u64;if c.finished{break;}}
        assert_eq!(cursor,expected);assert!(s.next_chunk(320,&stop).unwrap().samples.is_empty());
    }
}
#[test]
fn cancellation_is_sticky_and_cannot_publish_new_audio(){
    let mut s=Synthesizer::new(pronunciation::plan("Hello world.",Language::English).unwrap(),16_000).unwrap();
    let stop=AtomicBool::new(false);let first=s.next_chunk(320,&stop).unwrap();assert_eq!(first.samples.len(),320);
    stop.store(true,Ordering::Release);assert!(s.next_chunk(320,&stop).unwrap_err().starts_with("E_CANCELLED"));
    stop.store(false,Ordering::Release);assert!(s.next_chunk(320,&stop).unwrap_err().starts_with("E_CANCELLED"));
    assert!(s.cancelled());assert!(!s.finished());assert_eq!(s.generated_samples(),320);
    let mut fresh=Synthesizer::new(pronunciation::plan("Ready.",Language::English).unwrap(),16_000).unwrap();
    assert_eq!(fresh.next_chunk(320,&stop).unwrap().first_sample,0);
}
#[test]
fn options_and_forged_unit_extents_fail_before_any_audio(){
    let p=pronunciation::plan("Ready.",Language::English).unwrap();
    for rate in [0,7999,48001] {assert!(Synthesizer::new(p.clone(),rate).is_err());}
    let options=SynthesisOptions{pitch_hz:f64::NAN,..Default::default()};
    assert!(Synthesizer::with_options(p.clone(),options).is_err());
    let options=SynthesisOptions{maximum_duration_ms:1,..Default::default()};
    assert!(Synthesizer::with_options(p.clone(),options).unwrap_err().starts_with("E_LIMIT"));
    let mut broken=p.clone();broken.units[0].duration_ms=u32::MAX;assert!(Synthesizer::new(broken,16000).is_err());
    let mut broken=p;broken.units[0].source_end_byte=usize::MAX;assert!(Synthesizer::new(broken,16000).is_err());
    let mut s=Synthesizer::new(pronunciation::plan("Ready.",Language::English).unwrap(),16_000).unwrap();
    assert!(s.next_chunk(0,&AtomicBool::new(false)).is_err());assert!(s.next_chunk(3201,&AtomicBool::new(false)).is_err());
    assert_eq!(s.generated_samples(),0);
}

#[test]
fn vowel_source_excites_upper_formants_and_fundamental_clock(){
    let pcm=render("we",Language::English,320);
    // W lasts 85ms; inspect eight complete 125Hz periods well inside IY.
    // A six-harmonic source cannot excite the 2.3kHz formant: this regression
    // detects that signal defect without pretending to test word recognition.
    let start=85*16+600;let wave=&pcm[start..start+1024];
    let magnitude=|frequency:f64|->f64{
        let (mut re,mut im)=(0.0,0.0);
        for (i,s)in wave.iter().enumerate(){let phase=2.0*std::f64::consts::PI*frequency*i as f64/16000.0;
            re+=*s as f64*phase.cos();im-=*s as f64*phase.sin();}
        (re*re+im*im).sqrt()/wave.len()as f64
    };
    assert!(magnitude(125.0)>10.0,"fundamental excitation exists");
    assert!(magnitude(2250.0)>5.0,"upper formant receives harmonic energy");
    assert!(magnitude(125.0)>5.0*magnitude(170.0),"pitch follows the native sample clock");
}

#[test]
fn admitted_sample_rates_and_prosody_remain_finite_without_hard_clipping(){
    for sample_rate in [8000,16000,22050,24000,48000] {
        let plan=pronunciation::plan("The native voice is ready?",Language::English).unwrap();
        let options=SynthesisOptions{sample_rate,pitch_hz:180.0,rate:1.6,amplitude:0.8,..Default::default()};
        let mut synth=Synthesizer::with_options(plan,options).unwrap();let stop=AtomicBool::new(false);
        let mut maximum=0i32;let mut clipped=0usize;let mut count=0usize;
        while !synth.finished(){for sample in synth.next_chunk((sample_rate/50)as usize,&stop).unwrap().samples{
            maximum=maximum.max((sample as i32).abs());clipped+=usize::from(sample==i16::MIN||sample==i16::MAX);count+=1;
        }}
        assert!(count>sample_rate as usize);assert!(maximum>500);assert_eq!(clipped,0);
    }
}

#[test]
fn explicit_german_and_japanese_kana_render_without_claiming_intelligibility(){
    let cancel=AtomicBool::new(false);
    for (text,language) in [("Guten Tag, 21,5.",Language::German),("きゃっと カタカナ、さんぜん。",Language::Japanese)]{
        assert!(pronunciation::plan(text,language).is_err(),"unqualified spelling rules require explicit permission");
        let p=pronunciation::plan_with_policy(text,language,true).unwrap();
        assert_eq!(p.original_text,text);assert!(!p.approximated_words.is_empty());assert!(!p.intelligibility_verified);
        assert!(p.units.iter().all(|u|u.language==language&&text.is_char_boundary(u.source_start_byte)&&text.is_char_boundary(u.source_end_byte)));
        let mut synth=Synthesizer::new(p,16_000).unwrap();
        let mut audible=false;
        for _ in 0..10{let audio=synth.next_chunk(320,&cancel).unwrap();
            assert_eq!(audio.samples.len(),320);audible|=audio.samples.iter().any(|sample|*sample!=0);}
        assert!(audible);
    }
    let jp=pronunciation::plan_with_policy("きゃー",Language::Japanese,true).unwrap();
    let phones:Vec<_>=jp.units.iter().map(|u|u.phone).collect();
    assert_eq!(&phones[..4],&[Phone::K,Phone::Y,Phone::AA,Phone::AA]);
    assert!(pronunciation::plan_with_policy("日本語",Language::Japanese,true).unwrap_err().contains("kana reading required"));
    assert!(pronunciation::plan_with_policy("っあ",Language::Japanese,true).is_err());
    let de=pronunciation::normalize("1.234,5",Language::German).unwrap();
    assert_eq!(de.iter().map(|t|t.text.as_str()).collect::<Vec<_>>(),vec!["eintausendzweihundertvierunddreißig","komma","fünf"]);
    let ja=pronunciation::normalize("3000",Language::Japanese).unwrap();
    assert_eq!(ja[0].text,"さんぜん");
}

#[test]
fn original_fit_lexeme_readings_are_learned_and_ambiguity_is_not_guessed(){
    use serde_json::json;
    use control_intelligence::dispatch;
    use control_intelligence::voice::scorer::sha256;
    let document=|id:&str,entries:&[(&str,&str)]|{
        let mut source=String::new();
        for (i,(surface,reading)) in entries.iter().enumerate(){
            source.push_str(&format!("# sent_id = {id}-{i}\n# text = {surface}\n1\t{surface}\t{surface}\tNOUN\t_\t_\t0\troot\t_\tUnidicInfo={reading},{surface},{surface},{surface},{reading}\n\n"));
        }
        let hash=sha256(source.as_bytes());
        json!({"id":id,"sourceWork":id,"sourceRoots":[hash],"sourceSha256":hash,"partition":"fit","language":"ja","text":source})
    };
    let a=document("fit-a",&[("日本語","ニホンゴ"),("日本","ニホン"),("語","ゴ"),("生","セイ")]);
    let b=document("fit-b",&[("生","ナマ"),("漢字","カンジ")]);
    let input=json!({"operation":"cognition.language.acquire_corpus_readings","documents":[a,b],"policy":{"maximumObservations":100}});
    let learned=dispatch(input.clone()).unwrap();assert_eq!(learned["readingObservationCount"],6);
    assert_eq!(learned["generalLanguageQualified"],false);assert_eq!(learned["activationAuthorized"],false);
    let model=&learned["readingModel"];
    let result=pronunciation::plan_with_reading_candidate("日本語を",Language::Japanese,true,model).unwrap();
    assert_eq!(result.acquired_readings[0].kana,"ニホンゴを");
    assert_eq!(result.original_text,"日本語を");assert!(!result.intelligibility_verified);
    assert!(pronunciation::plan_with_reading_candidate("生",Language::Japanese,true,model).unwrap_err().contains("AMBIGUOUS"));
    assert!(pronunciation::plan_with_reading_candidate("未習",Language::Japanese,true,model).is_err());
    assert!(pronunciation::plan_with_reading_candidate("日本語",Language::Japanese,false,model).is_err());
    let projected=dispatch(json!({"operation":"cognition.language.project_readings","text":"日本語を","readingModel":model})).unwrap();
    let slice=&projected["readingCandidate"];
    assert_eq!(slice["parentRevision"],model["revision"]);
    assert_eq!(slice["entries"].as_object().unwrap().len(),3);
    assert!(pronunciation::plan_with_reading_candidate("漢字",Language::Japanese,true,slice).is_err());
    let p=pronunciation::plan_with_reading_candidate("日本語を",Language::Japanese,true,slice).unwrap();
    assert_eq!(p.acquired_readings[0].kana,"ニホンゴを");
    assert_eq!(p.acquired_readings[0].parent_revision.as_deref(),model["revision"].as_str());
    // Actual dedicated audio-host dispatch with the bounded projection;
    // no microphone or accepted recognition binding is opened.
    let host=|q:serde_json::Value|->serde_json::Value{
        let r:serde_json::Value=serde_json::from_str(&control_intelligence::invoke_voice_host_json(&q.to_string())).unwrap();
        assert_eq!(r["ok"],true,"{r}");r["result"].clone()
    };
    let opened=host(json!({"operation":"voice.open","language":"ja"}));
    let handle=&opened["handle"];let epoch=&opened["epoch"];
    let speech=host(json!({"operation":"voice.synthesis.start","handle":handle,"epoch":epoch,"language":"ja",
        "text":"日本語を","voiceId":"asterion.experimental.formant","allowExperimental":true,
        "allowApproximatePronunciation":true,"readingCandidate":slice}));
    assert_eq!(speech["recognitionAcquired"],false);
    let pcm=host(json!({"operation":"voice.synthesis.read","handle":handle,"epoch":epoch,"maxSamples":320}));
    assert_eq!(pcm["pcm"].as_array().unwrap().len(),320);
    host(json!({"operation":"voice.close","handle":handle,"epoch":epoch}));

    let mut tampered=model.clone();tampered["entries"]["日本語"][0]["reading"]=json!("ナマ");
    assert!(pronunciation::plan_with_reading_candidate("日本語",Language::Japanese,true,&tampered).is_err());
    let mut mixed=input.clone();mixed["documents"][1]["partition"]=json!("selection");
    assert!(dispatch(mixed).is_err());
    let mut independent=document("selection-c",&[("日本語","ニホンゴ"),("生","セイ"),("未習","ミシュウ")]);
    independent["partition"]=json!("selection");
    let selection=dispatch(json!({"operation":"cognition.language.evaluate_corpus_readings","readingModel":model,
        "documents":[independent],"policy":{"maximumObservations":100}})).unwrap();
    let measured=&selection["readingSelection"];
    assert_eq!(measured["exactReadingCount"],1);assert_eq!(measured["ambiguousRefusals"],1);assert_eq!(measured["unacquiredRefusals"],1);
    assert_eq!(measured["exactLexemeLookup"]["exactReadingCount"],1);
    assert_eq!(measured["candidateRevision"],model["revision"]);
    assert_eq!(measured["selectionParametersUpdated"],false);assert_eq!(selection["activationAuthorized"],false);
    let mut overlap=input["documents"][0].clone();overlap["partition"]=json!("selection");
    assert!(dispatch(json!({"operation":"cognition.language.evaluate_corpus_readings","readingModel":model,
        "documents":[overlap],"policy":{"maximumObservations":100}})).is_err());
}
