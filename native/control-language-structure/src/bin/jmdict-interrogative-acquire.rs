use std::{env,fs};
use control_language_structure::jmdict_interrogative_acquisition as source;
use serde_json::Value;
fn main()->Result<(),Box<dyn std::error::Error>>{
 let args:Vec<_>=env::args().skip(1).collect();
 let [receipt,english,english_meta,japanese,japanese_meta,out]=args.as_slice()else{return Err("usage: original-acquisition.json independent-en-fit.conllu en-fit-source.json ja-heldout.conllu ja-heldout-source.json result.json".into())};
 let read=|p:&String|->Result<Value,Box<dyn std::error::Error>>{Ok(serde_json::from_slice(&fs::read(p)?)?)};
 let output=source::acquire(&read(receipt)?,&fs::read_to_string(english)?,read(english_meta)?,&fs::read_to_string(japanese)?,read(japanese_meta)?)?;
 fs::write(out,serde_json::to_vec(&output)?)?;Ok(())
}
