use control_language_structure::{read_gzip,semantic_graph,boundary,objective};
use serde_json::{json,Value};use std::{fs,sync::atomic::AtomicBool};
fn main(){if let Err(err)=run(){eprintln!("{err}");std::process::exit(1)}}
fn run()->Result<(),String>{let args=std::env::args().skip(1).collect::<Vec<_>>();if args.len()!=4{return Err("usage: discourse-analyze structure semantic boundary request".into())}
    let structure=read_gzip(fs::File::open(&args[0]).map_err(|e|e.to_string())?,512<<20)?;
    let semantic=semantic_graph::read_gzip(fs::File::open(&args[1]).map_err(|e|e.to_string())?,&structure,256<<20)?;
    let boundary=boundary::read_gzip(fs::File::open(&args[2]).map_err(|e|e.to_string())?,64<<20)?;
    let q:Value=serde_json::from_slice(&fs::read(&args[3]).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let result=objective::formulate_document(&structure,Some(&semantic),Some(&boundary),q["text"].as_str().ok_or("original")?,q["catalog"].as_array().ok_or("catalog")?,128<<20,&AtomicBool::new(false))?;
    println!("{}",json!({"result":result}));Ok(())
}
