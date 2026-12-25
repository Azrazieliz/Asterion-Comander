use std::{env,fs::{self,File},io::{BufReader,BufWriter}};
use control_language_structure::jmdict_source_acquisition;
use serde_json::Value;
fn main()->Result<(),Box<dyn std::error::Error>>{
 let a=env::args().skip(1).collect::<Vec<_>>();
 if a.len()!=4{return Err("usage: original-JMdict_e.gz source-provenance.json original-derived-records.jsonl receipt.json".into());}
 let source:Value=serde_json::from_str(&fs::read_to_string(&a[1])?)?;
 let reader=BufReader::new(flate2::read::GzDecoder::new(File::open(&a[0])?));
 let output=BufWriter::new(File::create(&a[2])?);
 let receipt=jmdict_source_acquisition::acquire(reader,output,source,256<<20)?;
 fs::write(&a[3],serde_json::to_vec_pretty(&receipt)?)?;
 println!("Independently read {} original entries, {} original senses; source revision {}",receipt["originalEntryCount"],receipt["originalSenseCount"],receipt["revision"]);Ok(())
}
