//! Reviewed local precision adaptation/qualification using authenticated
//! streamed native checkpoint files. Construction never opens the separate
//! independent source partition. Existing revisions are never overwritten.
use control_language_structure::causal_sequence::{Example,mixed_precision,packed};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{fs::{self,File,OpenOptions},io::{BufReader,Read,Write},path::Path,sync::atomic::AtomicBool};
type R<T>=Result<T,Box<dyn std::error::Error>>;
fn hash(b:&[u8])->String{format!("{:x}",Sha256::digest(b))}
fn read_exact(path:&str,pin:&str,max:u64)->R<Vec<u8>>{let f=File::open(path)?;if f.metadata()?.len()>max{return Err("reviewed original precision source exceeds grant".into());}let mut b=Vec::new();f.take(max+1).read_to_end(&mut b)?;if b.len()as u64>max||hash(&b)!=pin{return Err("reviewed original source identity changed".into());}Ok(b)}
fn publish(path:&str,data:&[u8])->R<()>{let final_path=Path::new(path);if final_path.exists(){return Err("preserve existing precision evidence".into());}let temporary=final_path.with_extension(format!("precision.{}.partial",std::process::id()));let mut out=OpenOptions::new().create_new(true).write(true).open(&temporary)?;out.write_all(data)?;out.sync_all()?;drop(out);fs::hard_link(&temporary,final_path)?;fs::remove_file(temporary)?;Ok(())}
fn run()->R<()>{
 let a=std::env::args().skip(1).collect::<Vec<_>>();let action=a.first().map(String::as_str).unwrap_or("");
 if !(action=="prepare"&&a.len()==8||action=="qualify"&&a.len()==11){return Err("usage: prepare <reviewed-policy.json> <prior.astseq> <prior-pin> <calibration.json> <calibration-source-sha> <new-candidate.astseq> <new-report.json>; qualify <reviewed-policy.json> <prior.astseq> <prior-pin> <independent.json> <independent-source-sha> <frozen-candidate.astseq> <candidate-pin> <calibration-report.json> <calibration-report-sha> <new-report.json>".into());}
 let policy:Value=serde_json::from_slice(&fs::read(&a[1])?)?;let memory=policy["grant"]["memoryBytes"].as_u64().filter(|v|*v>0).ok_or("reviewed memory grant required")?;let work=policy["grant"]["work"].as_u64().filter(|v|*v>0).ok_or("reviewed work grant required")?;let tolerance=policy["maximumMeanCrossEntropyIncrease"].as_f64().filter(|v|v.is_finite()&&*v>=0.).ok_or("explicit reviewed numerical accuracy tolerance required")?;
 if policy["externalEffectsAuthorized"]!=false||policy["activationAuthorized"]!=false||policy["exactOriginalSourcesReviewed"]!=true||policy.get("rows").is_some(){return Err("explicit original reviewed local precision study required".into());}
 let cancel=AtomicBool::new(false);let raw=read_exact(&a[4],&a[5],memory/32)?;let rows:Vec<Example>=serde_json::from_slice(&raw)?;drop(raw);let (prior,pin)=packed::read_checkpoint(BufReader::new(File::open(&a[2])?),memory,work,false,&cancel)?;if pin!=a[3]{return Err("exact recoverable original FP32 predecessor differs".into());}
 let mut report=if action=="prepare"{
  if Path::new(&a[6]).exists()||Path::new(&a[7]).exists(){return Err("preserve previous candidate and qualification receipts".into());}let extra=policy["maximumExtraCoefficientBytes"].as_u64().filter(|v|*v>0).ok_or("reviewed adaptive exact-block memory grant required")?;
  let (candidate,mut report)=mixed_precision::prepare(&prior,&pin,&rows,extra,tolerance,memory,work,&cancel)?;
  if let Some(model)=candidate{let final_path=Path::new(&a[6]);let temp=final_path.with_extension(format!("astseq.{}.partial",std::process::id()));let mut out=OpenOptions::new().create_new(true).write(true).open(&temp)?;let candidate_pin=packed::write_checkpoint(&model,&mut out,true,&cancel)?;out.sync_all()?;drop(out);fs::hard_link(&temp,final_path)?;fs::remove_file(temp)?;report["frozenCandidateCheckpointSha256"]=json!(candidate_pin);report["exactCalibrationSourceFileSha256"]=json!(a[5]);}
  report
 }else{
  if Path::new(&a[10]).exists(){return Err("preserve existing independent qualification receipt".into());}let original_report=read_exact(&a[8],&a[9],memory/64)?;let calibration:Value=serde_json::from_slice(&original_report)?;if calibration["frozenCandidateCheckpointSha256"]!=a[7]||calibration["exactCalibrationSourceFileSha256"]==a[5]{return Err("exact candidate or independent original partition differs from frozen calibration".into());}
  // Read only within the reviewed remaining resident budget. The native
  // comparison also accounts for all co-resident model and output evidence.
  let prior_resident=(prior.weights.len()as u64)*4+(prior.pieces.len()as u64)*160+((prior.source_ids.len()+prior.source_text_digests.len())as u64)*144;
  let(candidate,candidate_pin)=packed::read_checkpoint(BufReader::new(File::open(&a[6])?),memory.saturating_sub(prior_resident),work,false,&cancel)?;if candidate_pin!=a[7]{return Err("exact frozen candidate payload differs".into());}
  let mut result=mixed_precision::qualify(&prior,&candidate,&pin,&candidate_pin,&calibration,&rows,tolerance,memory,work,&cancel)?;result["exactFrozenCalibrationReceiptFileSha256"]=json!(a[9]);result
 };
 report["exactSelectedOriginalObservationFileSha256"]=json!(a[5]);report["originalPredecessorFilePreserved"]=json!(true);report["physicalDeploymentAuthorized"]=json!(false);let mut out=serde_json::to_vec(&report)?;out.push(b'\n');publish(a.last().unwrap(),&out)?;println!("{report}");Ok(())
}
fn main(){if let Err(error)=run(){eprintln!("{error}");std::process::exit(1);}}
