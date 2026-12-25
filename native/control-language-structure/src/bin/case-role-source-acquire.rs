use std::{env,fs};
use control_language_structure::case_role_acquisition;
use serde_json::Value;
fn main()->Result<(),Box<dyn std::error::Error>>{
 let a=env::args().skip(1).collect::<Vec<_>>();
 if a.len()!=6{return Err("usage: language fit.conllu heldout.conllu provenance.json profile.json evaluation.json".into());}
 let source:Value=serde_json::from_str(&fs::read_to_string(&a[3])?)?;
 let fit=fs::read_to_string(&a[1])?;
 let test=fs::read_to_string(&a[2])?;
 let model=case_role_acquisition::acquire(&fit,&a[0],source["fit"].clone())?;
 let evaluation=case_role_acquisition::evaluate(&model,&test,source["heldout"].clone())?;
 fs::write(&a[4],serde_json::to_vec(&model)?)?;fs::write(&a[5],serde_json::to_vec_pretty(&evaluation)?)?;
 println!("{}",serde_json::to_string_pretty(&evaluation)?);Ok(())
}
