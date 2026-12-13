//! Executes the production voice operation path, including real synthesis and
//! the actual incremental RIFF writer. Container validity is not intelligibility.
use control_intelligence::voice::{self,recognition::decode_pcm16_wav};
use serde_json::{json,Value};

fn host(q:Value)->Result<Value,String>{voice::execute(&q,true)}
struct Session(Value);
impl Session {
    fn new()->Self{Self(host(json!({"operation":"voice.open","language":"en"})).unwrap())}
    fn q(&self,operation:&str)->Value{json!({"operation":operation,"handle":self.0["handle"],"epoch":self.0["epoch"]})}
    fn start(&self,text:&str,language:&str,format:Option<Value>)->Value{
        let mut q=self.q("voice.synthesis.start");q["text"]=json!(text);q["language"]=json!(language);
        q["voiceId"]=json!("asterion.experimental.formant");q["allowExperimental"]=json!(true);
        if let Some(format)=format{q["outputFormat"]=format;}q
    }
}
impl Drop for Session{fn drop(&mut self){let _=host(self.q("voice.close"));}}

fn collect(session:&Session,maximum:usize,wave:bool)->(Vec<u8>,Vec<i16>,u64){
    let mut q=session.q("voice.synthesis.read");q["maxSamples"]=json!(maximum);
    let mut bytes=Vec::new();let mut pcm=Vec::new();let mut samples=0;
    loop{
        let value=host(q.clone()).unwrap();assert_eq!(value["firstSample"],samples);
        let count=value["sampleCount"].as_u64().unwrap();assert!(count<=maximum as u64);
        if wave{
            assert!(value.get("pcm").is_none());assert_eq!(value["firstByte"],bytes.len()as u64);
            let block:Vec<u8>=value["wavBytes"].as_array().unwrap().iter().map(|b|u8::try_from(b.as_u64().unwrap()).unwrap()).collect();
            assert_eq!(block.len(),count as usize*2+if bytes.is_empty(){44}else{0});
            bytes.extend(block);assert_eq!(value["wavComplete"],value["finished"]);
        }else{
            assert!(value.get("wavBytes").is_none());assert_eq!(value["outputFormat"],"pcm16");
            let block:Vec<i16>=value["pcm"].as_array().unwrap().iter().map(|b|i16::try_from(b.as_i64().unwrap()).unwrap()).collect();
            assert_eq!(block.len(),count as usize);pcm.extend(block);
        }
        samples+=count;
        if value["finished"]==true{break;}
    }
    (bytes,pcm,samples)
}

#[test]
fn native_generated_wave_roundtrips_with_unchanged_pcm_for_both_languages(){
    for (text,language)in [("The total is 42.","en"),("Le total est 91.","fr")]{
        let wav=Session::new();let start=host(wav.start(text,language,Some(json!("wav_pcm16")))).unwrap();
        assert_eq!(start["headerBytes"],44);assert_eq!(start["outputFormat"],"wav_pcm16");
        assert_eq!(start["generation"]["wavComplete"],false);assert!(start.get("wavBytes").is_none());
        let (bytes,_,count)=collect(&wav,317,true);assert_eq!(start["totalSamples"],count);assert_eq!(start["containerBytes"],bytes.len()as u64);
        assert_eq!(&bytes[..4],b"RIFF");assert_eq!(&bytes[8..12],b"WAVE");
        assert_eq!(u32::from_le_bytes(bytes[4..8].try_into().unwrap())as usize+8,bytes.len());
        assert_eq!(u32::from_le_bytes(bytes[40..44].try_into().unwrap())as u64,count*2);
        let decoded=decode_pcm16_wav(&bytes,count as usize).unwrap();assert_eq!(decoded.sample_rate,16000);assert_eq!(decoded.channels,1);
        let raw=Session::new();host(raw.start(text,language,None)).unwrap();let (_,pcm,raw_count)=collect(&raw,320,false);
        assert_eq!(raw_count,count);assert_eq!(decoded.interleaved,pcm,"container output must encode the exact native samples");
        let final_status=host(wav.q("voice.status")).unwrap();assert_eq!(final_status["generation"]["wavComplete"],true);
        assert_eq!(final_status["generation"]["wavBytesEncoded"],bytes.len()as u64);
    }
}

#[test]
fn terminal_container_reads_are_empty_and_never_repeat_header_or_samples(){
    let s=Session::new();host(s.start("Ready.","en",Some(json!("wav_pcm16")))).unwrap();
    let(bytes,_,count)=collect(&s,320,true);
    for _ in 0..3{let ended=host(s.q("voice.synthesis.read")).unwrap();assert_eq!(ended["firstSample"],count);
        assert_eq!(ended["firstByte"],bytes.len()as u64);assert_eq!(ended["sampleCount"],0);assert_eq!(ended["wavBytes"],json!([]));
        assert_eq!(ended["finished"],true);assert_eq!(ended["wavComplete"],true);}
}

#[test]
fn stop_leaves_an_explicit_truncated_container_and_cannot_finalize_it_later(){
    let s=Session::new();let start=host(s.start("The native voice is ready.","en",Some(json!("wav_pcm16")))).unwrap();
    let first=host(s.q("voice.synthesis.read")).unwrap();assert_eq!(first["wavComplete"],false);
    let prefix:Vec<u8>=first["wavBytes"].as_array().unwrap().iter().map(|v|v.as_u64().unwrap()as u8).collect();
    assert!((prefix.len()as u64)<start["containerBytes"].as_u64().unwrap());
    assert!(decode_pcm16_wav(&prefix,100_000).unwrap_err().starts_with("E_AUDIO_TRUNCATED"));
    let stopped=host(s.q("voice.stop")).unwrap();assert_eq!(stopped["generation"]["wavComplete"],false);
    assert_eq!(stopped["generation"]["wavBytesEncoded"],prefix.len()as u64);
    assert!(host(s.q("voice.synthesis.read")).unwrap_err().starts_with("E_CANCELLED"));
    assert!(host(s.start("Ready.","en",Some(json!("wav_pcm16")))).unwrap_err().starts_with("E_CANCELLED"));
    let fresh=Session::new();assert_ne!(fresh.0["handle"],s.0["handle"]);
    host(fresh.start("Ready.","en",Some(json!("wav_pcm16")))).unwrap();
    let resumed=host(fresh.q("voice.synthesis.read")).unwrap();assert_eq!(resumed["firstByte"],0);assert_eq!(resumed["firstSample"],0);
}

#[test]
fn unsupported_output_format_and_unknown_text_do_not_retire_input_or_start_audio(){
    let s=Session::new();
    for format in [json!("mp3"),json!("wav"),Value::Null,json!(true),json!(3)]{
        let failure=host(s.start("Ready.","en",Some(format))).unwrap_err();
        assert!(failure.starts_with("E_TYPE")||failure.starts_with("E_UNSUPPORTED"));
        let state=host(s.q("voice.status")).unwrap();assert_eq!(state["phase"],"input_ready");assert_eq!(state["input"]["cancelled"],false);
        assert_eq!(state["generation"]["generatedSamples"],0);assert_eq!(state["generation"]["wavBytesEncoded"],0);
    }
    assert!(host(s.start("xyzzy", "en",Some(json!("wav_pcm16")))).unwrap_err().starts_with("E_PRONUNCIATION_UNACQUIRED"));
    let mut input=s.q("voice.input");input["firstSample"]=json!(0);input["pcm"]=json!([0]);
    assert_eq!(host(input).unwrap()["input"]["acceptedSourceSamples"],1);
    host(s.start("Ready.","en",Some(json!("wav_pcm16")))).unwrap();
}

#[test]
fn read_format_changes_and_oversized_reads_cannot_advance_container_clock(){
    let s=Session::new();let mut start=s.start("Ready.","en",Some(json!("wav_pcm16")));start["sampleRate"]=json!(8000);host(start).unwrap();
    let mut wrong=s.q("voice.synthesis.read");wrong["outputFormat"]=json!("pcm16");assert!(host(wrong).unwrap_err().starts_with("E_CONFLICT"));
    let mut large=s.q("voice.synthesis.read");large["maxSamples"]=json!(1601);assert!(host(large).unwrap_err().starts_with("E_RESOURCE"));
    let state=host(s.q("voice.status")).unwrap();assert_eq!(state["generation"]["generatedSamples"],0);assert_eq!(state["generation"]["wavBytesEncoded"],0);
    let mut one=s.q("voice.synthesis.read");one["maxSamples"]=json!(1);let first=host(one).unwrap();
    assert_eq!(first["firstByte"],0);assert_eq!(first["firstSample"],0);assert_eq!(first["sampleCount"],1);
    assert_eq!(first["wavBytes"].as_array().unwrap().len(),46);
}

#[test]
fn container_selection_cannot_bypass_voice_authority_or_character_identity(){
    let s=Session::new();let mut q=s.start("Ready.","en",Some(json!("wav_pcm16")));
    q["trustedHost"]=json!(true);assert!(voice::execute(&q,false).unwrap_err().starts_with("E_PERMISSION"));
    q["characterId"]=json!("unauthorized-character");assert!(host(q).unwrap_err().starts_with("E_PERMISSION"));
    assert_eq!(host(s.q("voice.status")).unwrap()["generation"]["generatedSamples"],0);
}
