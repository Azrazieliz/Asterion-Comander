#[path="../multilingual_surface.rs"] mod multilingual_surface;
use std::fs;
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(1)}}
fn run()->Result<(),String>{
 let args=std::env::args().skip(1).collect::<Vec<_>>();
 if args.len()!=4{return Err("usage: multilingual-surface-fit LANGUAGE ORIGINAL_FIT_TEXT PROVENANCE_JSON OUTPUT_INVENTORY".into());}
 let text=fs::read_to_string(&args[1]).map_err(|e|e.to_string())?;
 let provenance=serde_json::from_str(&fs::read_to_string(&args[2]).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 let inventory=multilingual_surface::acquire(&text,&args[0],provenance)?;
 fs::write(&args[3],serde_json::to_vec_pretty(&inventory).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 println!("{}",serde_json::json!({"language":inventory["language"],"fitSha256":inventory["fitSha256"],"fitSentences":inventory["fitSentences"],"roleOrderCounts":inventory["roleOrderCounts"],"dominantRoleOrder":inventory["dominantRoleOrder"],"revision":inventory["revision"]}));Ok(())
}
