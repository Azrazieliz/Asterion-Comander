use control_language_structure::{read_gzip,meaning};
use serde_json::{json,Value};use std::{fs,sync::atomic::AtomicBool};
fn main(){if let Err(err)=run(){eprintln!("{err}");std::process::exit(1)}}
fn run()->Result<(),String>{let args=std::env::args().skip(1).collect::<Vec<_>>();if args.len()!=3{return Err("usage: meaning-fit structural-model bootstrap-original request".into())}
    let structure=read_gzip(fs::File::open(&args[0]).map_err(|e|e.to_string())?,512<<20)?;
    let source:Value=serde_json::from_slice(&fs::read(&args[1]).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let request:Value=serde_json::from_slice(&fs::read(&args[2]).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    let model=&source["result"]["model"];let observations=source["result"]["observations"].as_array().ok_or("source observations")?;let cancel=AtomicBool::new(false);
    let bank=meaning::learn(&structure,model,observations,128<<20,&cancel)?;
    let mut results=vec![];for text in request.as_array().ok_or("texts")?.iter().filter_map(Value::as_str){let result=meaning::interpret(&structure,&bank,model,text,128<<20,&cancel)?;results.push(json!({"text":text,"result":result}));}
    println!("{}",json!({"bank":bank,"results":results}));Ok(())
}
