//! Exact original native transformer acquisition, independent of protected
//! assessment labels and with recoverable streamed successor checkpoints.
use control_language_structure::causal_sequence::{Example,transformer_candidate::{self,Model,Study}};
use serde_json::{json,Value};use sha2::{Digest,Sha256};
use std::{fs::{self,File,OpenOptions},io::{BufReader,BufWriter,Write},path::Path,sync::atomic::AtomicBool};
type R<T>=Result<T,Box<dyn std::error::Error>>;
fn hash(bytes:&[u8])->String{format!("{:x}",Sha256::digest(bytes))}
fn save(dir:&Path,model:&Model,identity:&Value,ordinal:u64,result:&Value,c:&AtomicBool)->R<()>{
 let path=dir.join("candidate.latest.asttrf");let old=dir.join("candidate.predecessor.asttrf");let temp=dir.join(format!("candidate.{}.partial",std::process::id()));let mut out=BufWriter::new(OpenOptions::new().create_new(true).write(true).open(&temp)?);let pin=transformer_candidate::write(model,&mut out,c)?;out.flush()?;out.get_ref().sync_all()?;drop(out);
 if path.exists(){fs::rename(&path,&old)?;}fs::rename(&temp,&path)?;
 let report=json!({"schema":"asterion.control.local-native-transformer-fit/1","study":identity,"quantumOrdinal":ordinal,"fitComplete":model.completed(),"checkpointSha256":pin,"actualNativeTrainedTargets":model.target_count(),"actualNativeUpdates":model.update_count(),"actualNumericalCoefficients":model.parameter_count(),"candidateActivated":false,"actualNumericalProgress":result});
 let temp=dir.join(format!("metadata.{}.partial",std::process::id()));let mut out=OpenOptions::new().write(true).create_new(true).open(&temp)?;serde_json::to_writer(&mut out,&report)?;out.write_all(b"\n")?;out.sync_all()?;drop(out);fs::rename(temp,dir.join("candidate.latest.json"))?;let _=File::open(dir).and_then(|f|f.sync_all());println!("{}",report);Ok(())
}
fn run()->R<()>{
 let a=std::env::args().skip(1).collect::<Vec<_>>();if a.len()!=4&&a.len()!=6{return Err("usage: control-transformer-fit-local <study.json> <fit.json> <exact-source-sha256> <dedicated-directory> [exact-native-predecessor.asttrf native-pin]".into());}
 let cfg:Value=serde_json::from_slice(&fs::read(&a[0])?)?;let study:Study=serde_json::from_value(cfg["study"].clone())?;let memory=cfg["grant"]["memoryBytes"].as_u64().ok_or("explicit native memory grant")?;let work=cfg["grant"]["work"].as_u64().ok_or("explicit native work grant")?;let raw=fs::read(&a[1])?;if raw.len()as u64>memory/8||hash(&raw)!=a[2]{return Err("exact original fitting source identity changed".into());}let rows:Vec<Example>=serde_json::from_slice(&raw)?;drop(raw);
 let mut identity=json!({"actualOriginalFittingSourceSha256":a[2],"actualNativeStudySha256":hash(&serde_json::to_vec(&study)?),"actualNativeGrant":cfg["grant"],"heldoutSourceAccessed":false,"candidateActivated":false});if cfg["prepareOriginalSourceResidualPrior"]==true{identity["actualOriginalSourceResidualPrior"]=json!(true);identity["actualExactNumericalPredecessorSha256"]=cfg["predecessorNativeSha256"].clone();}
 if cfg["beginFreshOriginalAcquisition"]==true{identity["actualFreshOriginalCohortAcquisition"]=json!(true);identity["actualExactNumericalPredecessorSha256"]=cfg["predecessorNativeSha256"].clone();identity["actualRefreshOriginalSourceResidualPrior"]=cfg["refreshOriginalSourceResidualPrior"].clone();}
 let dir=Path::new(&a[3]);let cancel=AtomicBool::new(false);let resume=cfg["resume"].as_bool().unwrap_or(false);let mut ordinal=0u64;let mut model=if resume{
  let meta:Value=serde_json::from_slice(&fs::read(dir.join("candidate.latest.json"))?)?;if meta["study"]!=identity||meta["fitComplete"]==true{return Err("original transformer study state not pending or changed".into());}
  let (model,pin)=transformer_candidate::read(BufReader::new(File::open(dir.join("candidate.latest.asttrf"))?),memory,&cancel)?;if meta["checkpointSha256"]!=pin{return Err("exact native transformer checkpoint metadata changed".into());}ordinal=meta["quantumOrdinal"].as_u64().ok_or("native quantum identity")?;model
 }else if a.len()==6{
  let fresh=cfg["beginFreshOriginalAcquisition"]==true;if (fresh== (cfg["prepareOriginalSourceResidualPrior"]==true))||cfg["predecessorNativeSha256"]!=a[5]{return Err("explicit mutually exclusive exact original acquisition transition required".into());}
  let(mut model,pin)=transformer_candidate::read(BufReader::new(File::open(&a[4])?),memory,&cancel)?;if pin!=a[5]{return Err("exact original numerical transformer predecessor does not bind".into());}
  fs::create_dir(dir)?;
  if fresh{model.begin_fresh_original_acquisition(&rows,study,memory,&cancel)?;let transition=if cfg["refreshOriginalSourceResidualPrior"]==true{model.prepare_original_residual_prior(&rows,memory,work,&cancel)?}else{json!({"actualFreshOriginalCohortAdmitted":true,"actualNumericalPredecessorPreserved":true,"candidateActivated":false})};save(dir,&model,&identity,ordinal,&transition,&cancel)?;model}
  else{if !model.study_matches(&study){return Err("exact original numerical transformer predecessor study does not bind".into());}
   let transition=if let Some(path)=cfg["exactOriginalSourcePriorArtifact"].as_str(){let(previous,actual)=transformer_candidate::read(BufReader::new(File::open(path)?),memory,&cancel)?;if cfg["exactOriginalSourcePriorArtifactNativeSha256"]!=actual{return Err("immutable original source prior artifact pin changed".into());}model.reuse_original_residual_prior(previous,memory)?}else{model.prepare_original_residual_prior(&rows,memory,work,&cancel)?};println!("{}",transition);
   save(dir,&model,&identity,ordinal,&transition,&cancel)?;let diagnosis=model.original_fit_residual_diagnostic(&rows,memory,&cancel)?;println!("{}",diagnosis);model}
 }else{fs::create_dir(dir)?;Model::initialize(&rows,study,memory,work,&cancel)?};
 for _ in 0..cfg["maxQuanta"].as_u64().unwrap_or(u64::MAX){let result=model.fit_quantum(&rows,memory,work,&cancel)?;ordinal+=1;save(dir,&model,&identity,ordinal,&result,&cancel)?;if model.completed(){return Ok(());}if result["actualTargetsThisGrant"]==0{return Err("native transformer needs a larger renewable work grant".into());}}
 Ok(())
}
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(1);}}
