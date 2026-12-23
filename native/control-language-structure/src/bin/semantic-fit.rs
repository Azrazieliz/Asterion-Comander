use control_language_structure::{read_gzip,semantic_graph};
use serde_json::json;
use std::{fs,sync::atomic::AtomicBool};
fn main(){if let Err(error)=run(){eprintln!("{error}");std::process::exit(1)}}
fn run()->Result<(),String>{
    let args=std::env::args().skip(1).collect::<Vec<_>>();if args.len()!=6{return Err("usage: semantic-fit predecessor train dev held candidate result".into());}
    let model=read_gzip(fs::File::open(&args[0]).map_err(|e|e.to_string())?,512<<20)?;
    let fit=fs::read_to_string(&args[1]).map_err(|e|e.to_string())?;let dev=fs::read_to_string(&args[2]).map_err(|e|e.to_string())?;
    let c=AtomicBool::new(false);
    let candidate=semantic_graph::fit(&model,&fit,&dev,4,&c,|v|println!("{v}"))?;
    semantic_graph::write_gzip(&candidate,fs::File::create(&args[4]).map_err(|e|e.to_string())?)?;
    // Independent source enters only after candidate artifact is finalized.
    let held=fs::read_to_string(&args[3]).map_err(|e|e.to_string())?;
    let assessed=semantic_graph::assess(&candidate,&model,&fit,&dev,&held,&c)?;
    let demonstration=semantic_graph::interpret(&candidate,&model,"Investigate why Nexus Downloads stopped working after integration and develop the correction without publishing an incomplete application.",128<<20,&c)?;
    let result=json!({"independentAssessment":assessed,"artifactBytes":fs::metadata(&args[4]).map_err(|e|e.to_string())?.len(),"residentBytes":semantic_graph::resident_bytes(&candidate),"unfamiliarObjective":demonstration});
    fs::write(&args[5],serde_json::to_vec_pretty(&result).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;println!("{}",result["independentAssessment"]);Ok(())
}
