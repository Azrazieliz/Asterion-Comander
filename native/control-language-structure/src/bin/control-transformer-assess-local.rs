//! Actual independent transformer candidate evaluation with immutable source
//! and native checkpoint identities. Renewable assessment uses the exact
//! ordinary native scoring arithmetic; original cohort identities permit a
//! cumulative matched reference without replaying acquisition or mutating
//! the candidate. No protected ordinary behavioral answers are opened.
use control_language_structure::causal_sequence::{Example,transformer_candidate};
use serde_json::{json,Value};use sha2::{Sha256,Digest};use std::{fs::{self,File,OpenOptions},io::{BufReader,Write},sync::atomic::AtomicBool};
fn run()->Result<(),Box<dyn std::error::Error>>{
 let a=std::env::args().skip(1).collect::<Vec<_>>();if !matches!(a.len(),6|8|9){return Err("usage: control-transformer-assess-local <checkpoint> <native-pin> <independent-rows> <rows-sha256> <memory-bytes> <result> [original-fit-rows original-fit-sha256 [ordered-original-fit-cohort-row-counts-json]]".into());}
 let memory=a[4].parse::<u64>()?;let raw=fs::read(&a[2])?;if format!("{:x}",Sha256::digest(&raw))!=a[3]||raw.len()as u64>memory/8{return Err("exact independent native source identity changed".into());}let rows:Vec<Example>=serde_json::from_slice(&raw)?;drop(raw);let c=AtomicBool::new(false);
 let(mut model,pin)=transformer_candidate::read(BufReader::new(File::open(&a[0])?),memory,&c)?;if pin!=a[1]{return Err("native transformer model identity changed".into());}model.freeze_inference();
 let mut work=std::env::var("CONTROL_NATIVE_ASSESS_WORK").ok().and_then(|v|v.parse::<u64>().ok()).filter(|v|*v>0).unwrap_or(150_000_000_000);let mut query=json!({});let mut quantum=0u64;let mut previous_rows=0u64;
 let result=loop{let r=model.assess_quantum(&pin,&query,&rows,memory,work,&c)?;quantum+=1;let completed=r["completedRows"].as_u64().unwrap_or(0);
  println!("{}",json!({"actualIndependentAssessmentQuantum":quantum,"actualCompletedRows":completed,"actualOriginalIndependentRows":r["totalRows"],"actualScoredTargets":r["tokens"],"assessmentComplete":r["assessmentComplete"],"actualRemainingWork":r["remainingWork"],"candidateActivated":false}));
  if r["assessmentComplete"]==true{break r;}
  let cursor=r["assessmentCursor"].clone();let digest=r["assessmentCursorSha256"].clone();if cursor.is_null()||digest.is_null(){return Err("exact original assessment continuation missing".into());}
  if completed==previous_rows{let minimum=r["minimumNextWork"].as_u64().unwrap_or(0);if minimum==0{return Err("native independent assessment made no renewable progress".into());}let expanded=work.saturating_mul(2).max(minimum);if expanded<=work{return Err("native independent assessment work grant exhausted".into());}work=expanded;}
  previous_rows=completed;query["assessmentCursor"]=cursor;query["assessmentCursorSha256"]=digest;
 };
 let reference=if a.len()>=8{let fit_raw=fs::read(&a[6])?;if format!("{:x}",Sha256::digest(&fit_raw))!=a[7]{return Err("exact original reference source changed".into());}let fit:Vec<Example>=serde_json::from_slice(&fit_raw)?;drop(fit_raw);let cohorts=if a.len()==9{Some(serde_json::from_str::<Value>(&a[8])?)}else{None};model.assess_reference_with_ledger(&fit,&rows,cohorts.as_ref(),memory,u64::MAX/4,&c)?}else{Value::Null};
 let report=json!({"schema":"asterion.control.local-frozen-native-transformer-assessment/1","frozenCheckpointSha256":pin,"originalSourceSha256":a[3],"assessment":result,"actualMatchedEmpiricalReference":reference,"actualRenewableNativeAssessmentQuanta":quantum,"weightsUpdated":false,"candidateActivated":false});let mut out=OpenOptions::new().create_new(true).write(true).open(&a[5])?;serde_json::to_writer(&mut out,&report)?;out.write_all(b"\n")?;out.sync_all()?;println!("{}",report);Ok(())
}
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(1);}}
