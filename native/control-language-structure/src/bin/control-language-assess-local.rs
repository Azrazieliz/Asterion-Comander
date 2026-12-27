//! Frozen local numerical qualification. The fitting executable never opens
//! these independent sources. A read-only native checkpoint is authenticated
//! before evaluation, and result never constitutes deployment authority.
use control_language_structure::causal_sequence::{assess_frozen_local,assess_structural_frozen_local,packed};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{fs::{self,File,OpenOptions},io::{BufReader,Read,Write},path::Path,sync::atomic::AtomicBool};
type R<T>=Result<T,Box<dyn std::error::Error>>;
fn hash(bytes:&[u8])->String{format!("{:x}",Sha256::digest(bytes))}
fn run()->R<()>{
 let args=std::env::args().skip(1).collect::<Vec<_>>();
 if args.len()!=6{return Err("usage: control-language-assess-local <reviewed-policy.json> <frozen.astseq> <native-checkpoint-digest> <independent-rows.json> <exact-source-sha256> <new-result.json>".into());}
 let mut q:Value=serde_json::from_slice(&fs::read(&args[0])?)?;
 let memory=q["grant"]["memoryBytes"].as_u64().ok_or("exact bounded evaluation memory required")?;
 let work=q["grant"]["work"].as_u64().ok_or("exact renewable evaluation work required")?;
 let maximum=q["maxQuanta"].as_u64().ok_or("explicit positive evaluation quantum count required")?;
 if memory==0||work==0||maximum==0{return Err("positive reviewed evaluation grants required".into());}
 if q.get("rows").is_some()||q.get("assessmentCursor").is_some()||q.get("checkpointPacked").is_some(){return Err("reviewed evaluation policy cannot include replacement inputs".into());}
 let path=Path::new(&args[5]);if path.exists(){return Err("preserve prior independent assessment result".into());}
 let file=File::open(&args[3])?;if file.metadata()?.len()>memory/16{return Err("independent original source exceeds reviewed memory extent".into());}
 let mut raw=Vec::new();file.take(memory/16+1).read_to_end(&mut raw)?;if raw.len()as u64>memory/16||hash(&raw)!=args[4]{return Err("independent original source exact identity changed".into());}
 q["rows"]=serde_json::from_slice(&raw)?;drop(raw);
 let cancel=AtomicBool::new(false);let(model,pin)=packed::read_checkpoint(BufReader::new(File::open(&args[1])?),memory,work,false,&cancel)?;
 if pin!=args[2]{return Err("exact frozen candidate identity changed".into());}q["checkpointSha256"]=json!(pin);
 let mut result=Value::Null;let mut total_quanta=0u64;if q["assessmentKind"]=="original-structural-roles"{result=assess_structural_frozen_local(&q,&model,work,memory,&cancel)?;total_quanta=1;}else{for i in 0..maximum{
  total_quanta=i+1;result=assess_frozen_local(&q,&model,work,memory,&cancel)?;
  if result["exactSourceAndTextDisjoint"]!=true{return Err("independent evaluation source overlaps fitting inventory".into());}
  if result["assessmentComplete"]==true{break;}
  if result["assessmentTokensProcessedThisGrant"].as_u64().unwrap_or(0)==0{return Err("reviewed grant cannot advance independent assessment".into());}
  q["assessmentCursor"]=result["assessmentCursor"].clone();q["assessmentCursorSha256"]=result["assessmentCursorSha256"].clone();
 }}
 let report=json!({"schema":"asterion.control.local-frozen-native-assessment/1","originalSourceSha256":args[4],"frozenCheckpointSha256":pin,"actualIndependentAssessmentQuanta":total_quanta,"weightsUpdated":false,"candidateActivated":false,"generalLanguageQualified":false,"assessment":result});
 let temp=path.with_extension(format!("json.{}.partial",std::process::id()));let mut out=OpenOptions::new().create_new(true).write(true).open(&temp)?;serde_json::to_writer(&mut out,&report)?;out.write_all(b"\n")?;out.sync_all()?;drop(out);
 // No replacement of any existing independent qualification receipt.
 fs::hard_link(&temp,path)?;fs::remove_file(temp)?;println!("{}",report);Ok(())
}
fn main(){if let Err(error)=run(){eprintln!("{error}");std::process::exit(1);}}
