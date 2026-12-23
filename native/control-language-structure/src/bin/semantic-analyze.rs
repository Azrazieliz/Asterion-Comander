use control_language_structure::{read_gzip,semantic_graph,objective};
use serde_json::{json,Value};
use std::{fs,sync::atomic::AtomicBool};
fn main(){if let Err(error)=run(){eprintln!("{error}");std::process::exit(1)}}
fn run()->Result<(),String>{let args=std::env::args().skip(1).collect::<Vec<_>>();if args.len()!=3{return Err("usage: semantic-analyze predecessor semantic-model request".into());}
    let structure=read_gzip(fs::File::open(&args[0]).map_err(|e|e.to_string())?,512<<20)?;
    let model=semantic_graph::read_gzip(fs::File::open(&args[1]).map_err(|e|e.to_string())?,&structure,256<<20)?;
    let q:Value=serde_json::from_slice(&fs::read(&args[2]).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let text=q["text"].as_str().ok_or("source text")?;let c=AtomicBool::new(false);
    let result=if let Some(catalog)=q["catalog"].as_array(){objective::formulate_with_semantic(&structure,Some(&model),text,catalog,128<<20,&c)?}else{semantic_graph::interpret(&model,&structure,text,128<<20,&c)?};
    println!("{}",json!({"semanticResidentBytes":semantic_graph::resident_bytes(&model),"result":result}));Ok(())
}
