//! Dedicated local acoustic learner. No JNI/public voice size expansion,
//! microphone access, signing authority or production activation.
use control_intelligence::voice::{temporal::{self,Spec,Trainer},temporal_artifact as artifact,sequence::Recording,scorer::sha256};
use serde_json::{json,Value};
use std::path::Path;
fn run(args:&[String])->Result<Value,String>{
    match args.first().map(String::as_str){
        Some("profile") if args.len()==1=>Ok(json!({"contract":temporal::contract(),"buildRevision":env!("CONTROL_BUILD_REVISION"),
            "buildTree":env!("CONTROL_BUILD_TREE"),"nativeInputsSha256":env!("CONTROL_BUILD_INPUTS_SHA256"),
            "sourceDirty":env!("CONTROL_BUILD_DIRTY"),"explicitSourcePin":env!("CONTROL_BUILD_EXPLICIT_PIN"),"recognitionAcquired":false})),
        Some("init") if args.len()==5=>{
            let spec:Spec=serde_json::from_slice(&artifact::read_bounded(Path::new(&args[1]),64*1024)?).map_err(|e|e.to_string())?;
            let t=Trainer::new(spec,args[2].clone(),args[3].clone())?;
            artifact::save(Path::new(&args[4]),&t,None,&json!({"state":"uninitialized_unaccepted"}))
        },
        Some("fit") if args.len()==6=>{
            let(mut t,m)=artifact::load(Path::new(&args[1]),&args[2])?;
            if m.native_inputs_sha256!=env!("CONTROL_BUILD_INPUTS_SHA256"){return Err("E_ACOUSTIC_PROFILE: incompatible native continuation; explicit migration required".into());}
            let rows:Vec<Recording>=serde_json::from_slice(&artifact::read_bounded(Path::new(&args[3]),32*1024*1024)?).map_err(|e|e.to_string())?;
            let rate=args[4].parse::<f64>().map_err(|_|"E_TYPE: learning rate")?;
            let receipt=t.fit_batch(rows,rate)?;
            artifact::save(Path::new(&args[5]),&t,Some(args[2].clone()),&receipt)
        },
        Some("infer") if args.len()==5=>{
            let bytes=artifact::read_bounded(Path::new(&args[1]),artifact::MAX_MODEL)?;
            let model=artifact::decode_model(&bytes,&args[2])?;
            if model.training_updates==0{return Err("E_UNQUALIFIED: no learned state in selected artifact".into());}
            let raw=artifact::read_bounded(Path::new(&args[3]),temporal::MAX_SAMPLES*2)?;
            if raw.len()%2!=0{return Err("E_CTC_INPUT: exact little-endian PCM16 required".into());}
            let pcm:Vec<_>=raw.chunks_exact(2).map(|x|i16::from_le_bytes(x.try_into().unwrap())).collect();
            let chunk=args[4].parse::<usize>().map_err(|_|"E_TYPE: chunk size")?;
            let start=std::time::Instant::now();
            let mut out=temporal::infer_pcm(&model,&pcm,chunk)?;
            out["artifactSha256"]=json!(args[2]);out["pcmSha256"]=json!(sha256(&raw));out["observedSamples"]=json!(pcm.len());
            out["elapsedMicros"]=json!(u64::try_from(start.elapsed().as_micros()).unwrap_or(u64::MAX));
            Ok(out)
        },
        _=>Err("usage: control-speech-learn profile | init SPEC.json PLAN_SHA EXCLUSIONS_SHA NEW_DIR | fit PRIOR_DIR MANIFEST_SHA PRIVATE_BATCH.json RATE NEW_DIR | infer INFERENCE.bin SHA PRIVATE_PCM16LE CHUNK_SAMPLES".into()),
    }
}
fn main(){
    let args:Vec<_>=std::env::args().skip(1).collect();
    match run(&args){Ok(v)=>println!("{v}"),Err(e)=>{eprintln!("{}",json!({"error":e,"recognitionAcquired":false}));std::process::exit(2);}}
}
