use std::{fs,path::Path,sync::atomic::AtomicBool};
fn main()->Result<(),Box<dyn std::error::Error>>{let a=std::env::args().skip(1).collect::<Vec<_>>();if a.len()!=5{return Err("usage: parallel-source-arguments LANGUAGE SOURCE.conllu EN.conllu PROVENANCE.json OUT.json".into());}
 let p=serde_json::from_slice(&fs::read(&a[3])?)?;let r=control_language_structure::parallel_argument_acquisition::acquire(&a[0],&fs::read_to_string(&a[1])?,&fs::read_to_string(&a[2])?,&p,256<<20,&AtomicBool::new(false))?;
 fs::write(Path::new(&a[4]),serde_json::to_vec(&r)?)?;println!("{}",serde_json::json!({"language":a[0],"aligned":r["alignedSentences"],"doublyAnchored":r["uniqueDoublyParticipantAnchoredPairs"]}));Ok(())}
