//! Offline owned native sequence acquisition with exact original file pins
//! and streamed atomic candidate checkpoints. Never imports an external model,
//! grants source access, activates a model, or opens independent evaluation
//! labels. Only the explicitly selected local fitting source file is consumed.
use control_language_structure::causal_sequence::{Config,Example,LocalFitSession,packed,prepare_original_vocabulary_candidate,prepare_adaptive_optimizer_candidate,prepare_normalized_recurrent_candidate,prepare_pending_normalized_recurrent_candidate};
use serde_json::{json,Value};
use sha2::{Digest,Sha256};
use std::{fs::{self,File,OpenOptions},io::{BufReader,BufWriter,Read,Write},path::{Path,PathBuf},sync::atomic::AtomicBool};
type R<T>=Result<T,Box<dyn std::error::Error>>;
fn hash(bytes:&[u8])->String{format!("{:x}",Sha256::digest(bytes))}
fn read_exact_pinned(path:&Path,pin:&str,max:u64)->R<Vec<u8>>{
 let file=File::open(path)?;if file.metadata()?.len()>max{return Err("original local fit source exceeds admitted byte extent".into());}
 let mut bytes=Vec::new();file.take(max+1).read_to_end(&mut bytes)?;
 if bytes.len()as u64>max||hash(&bytes)!=pin{return Err("exact original fitting source identity changed".into());}Ok(bytes)
}
fn atomic_json(path:&Path,value:&Value)->R<()>{
 let temp=path.with_extension(format!("json.{}.partial",std::process::id()));
 let mut out=OpenOptions::new().write(true).create_new(true).open(&temp)?;
 serde_json::to_writer(&mut out,value)?;out.write_all(b"\n")?;out.sync_all()?;drop(out);
 // Only a study-owned metadata file is replaced.
 if cfg!(windows)&&path.exists(){fs::remove_file(path)?;}fs::rename(temp,path)?;Ok(())
}
fn sync_directory(path:&Path){#[cfg(unix)] {let _=File::open(path).and_then(|f|f.sync_all());}#[cfg(not(unix))]let _=path;}
/// The exact native binary is the recoverable model and fit cursor. The
/// progress surface must not duplicate the entire renewable contrastive
/// context inventory as tens or hundreds of MB of JSON on every quantum.
fn compact_progress(result:&Value)->Value{
 let Some(fields)=result.as_object()else{return result.clone();};
 let mut value=serde_json::Map::new();
 for (key,row) in fields{if !matches!(key.as_str(),"fitContinuation"|"checkpoint"|"checkpointPacked"){value.insert(key.clone(),row.clone());}}
 if let Some(cursor)=fields.get("fitContinuation").filter(|v|v.is_object()){
   value.insert("fitContinuationSummary".into(),json!({"sourceDigest":cursor["source_digest"],"epoch":cursor["epoch"],"epochs":cursor["epochs"],"row":cursor["row"],"nextToken":cursor["next_token"],"stateWeightsRevision":cursor["state_weights_revision"],"actualRenewableContextInventoryBytes":cursor["renewable_context_divergence"]["inventory_bytes"],"actualNativeContinuationRetainedInBinary":true}));
 }
 Value::Object(value)
}

fn checkpoint(dir:&Path,study:&Value,session:&LocalFitSession,result:&Value,ordinal:u64,cancel:&AtomicBool)->R<()>{
 let temp=dir.join(format!("candidate.{}.partial",std::process::id()));
 let latest=dir.join("candidate.latest.astseq");let previous=dir.join("candidate.predecessor.astseq");
 if temp.exists(){return Err("unfinished exact native checkpoint candidate; inspect before restarting".into());}
 let mut dst=BufWriter::new(OpenOptions::new().write(true).create_new(true).open(&temp)?);
 let pin=packed::write_checkpoint(session.checkpoint()?,&mut dst,false,cancel)?;
 dst.flush()?;dst.get_ref().sync_all()?;drop(dst);
 // The old complete candidate remains recoverable until the new exact
 // streamed payload is durably written. All paths are this study's generated
 // candidate files, never original source files.
 if latest.exists(){
   if cfg!(windows)&&previous.exists(){fs::remove_file(&previous)?;}
   fs::rename(&latest,&previous)?;sync_directory(dir);
 }
 fs::rename(&temp,&latest)?;sync_directory(dir);
 let report=json!({"schema":"asterion.control.local-native-fit-checkpoint/1","study":study,"checkpointSha256":pin,
    "sourceDigest":session.source_digest(),"quantumOrdinal":ordinal,"fitComplete":session.complete(),"candidateActivated":false,
    "retainedRecoverableFitCandidatePredecessorCount":u8::from(previous.exists()),"previousCandidateIndependentlyQualified":false,"previousCandidateNotActivationAuthority":true,"numericalProgress":compact_progress(result)});
 atomic_json(&dir.join("candidate.latest.json"),&report)?;sync_directory(dir);println!("{}",report);Ok(())
}
fn run()->R<()>{
 let args:Vec<String>=std::env::args().skip(1).collect();
 if args.len()!=4&&args.len()!=6{return Err("usage: control-language-fit-local <reviewed-config.json> <original-fit-rows.json> <exact-source-sha256> <dedicated-output-directory> [exact-predecessor.astseq native-predecessor-sha256]".into());}
 let configuration:Value=serde_json::from_slice(&fs::read(&args[0])?)?;
 let memory=configuration["grant"]["memoryBytes"].as_u64().ok_or("exact native memory grant required")?;
 let work=configuration["grant"]["work"].as_u64().ok_or("exact native renewable work grant required")?;
 if memory==0||work==0{return Err("positive exact native grant required".into());}
 let source=PathBuf::from(&args[1]);let dir=PathBuf::from(&args[3]);let pin=&args[2];
 let bytes=read_exact_pinned(&source,pin,memory/16)?;
 let rows:Vec<Example>=serde_json::from_slice(&bytes)?;drop(bytes);
 // Only immutable original source bytes and exact numerical study policy
 // identify the run. Resume/interval choices do not change its fit objective.
 let mut fit_configuration=configuration.clone();if let Some(row)=fit_configuration.as_object_mut(){for key in ["resume","maxQuanta","checkpointEveryQuanta"]{row.remove(key);}}
 let study=json!({"schema":"asterion.control.local-native-fit-study/1","originalFittingSourceSha256":pin,
    "nativeStudyConfigurationSha256":hash(fit_configuration.to_string().as_bytes()),"candidateActivated":false,"heldoutSourceAccessed":false});
 fs::create_dir_all(&dir)?;
 let identity=dir.join("study.json");let latest=dir.join("candidate.latest.astseq");let previous=dir.join("candidate.predecessor.astseq");let meta=dir.join("candidate.latest.json");
 let resume=configuration["resume"].as_bool().unwrap_or(false);let cancel=AtomicBool::new(false);
 let mut ordinal=0u64;let mut prior=None;if args.len()==6{if resume||identity.exists()||configuration["predecessorNativeSha256"].as_str()!=Some(args[5].as_str()){return Err("explicit new exact predecessor study required".into());}let (old,pin)=packed::read_checkpoint(BufReader::new(File::open(&args[4])?),memory,work,true,&cancel)?;let pending_transition=configuration["continuePendingNormalizedRecurrent"].as_bool().unwrap_or(false);
  if pin!=args[5]||old.fit_cursor.is_some()!=pending_transition||pending_transition&&configuration["config"]["normalized_recurrent"]!=true{return Err("exact native predecessor and explicit compatible pending architecture transition required".into());}let mut candidate=old;
  if configuration["config"]["adaptive_optimizer"]==true&&!candidate.config.adaptive_optimizer{if pending_transition{return Err("pending architecture transition must preserve the original optimizer policy".into());}candidate=prepare_adaptive_optimizer_candidate(candidate,&pin,memory,work,&cancel)?.0;}
  if configuration["config"]["normalized_recurrent"]==true&&!candidate.config.normalized_recurrent{let(next,receipt)=if pending_transition{prepare_pending_normalized_recurrent_candidate(candidate,&pin,memory,work,&cancel)?}else{prepare_normalized_recurrent_candidate(candidate,&pin,memory,work,&cancel)?};println!("{}",receipt);candidate=next;}else if pending_transition{return Err("pending architecture transition requires the actual previous unnormalized mechanism".into());}
  if configuration["extendOriginalVocabulary"]==true{
    if pending_transition{return Err("vocabulary expansion requires a complete exact original predecessor".into());}
    let requested:Config=serde_json::from_value(configuration["config"].clone())?;
    let(next,receipt)=prepare_original_vocabulary_candidate(candidate,&rows,requested,&pin,memory,work,&cancel)?;
    println!("{}",receipt);candidate=next;
  }
  prior=Some(candidate);}else if !resume&&configuration.get("predecessorNativeSha256").is_some(){return Err("exact supplied predecessor payload required".into());}
 if identity.exists(){
   let existing:Value=serde_json::from_slice(&fs::read(&identity)?)?;if existing!=study||!resume{return Err("study identity changed or explicit resume not selected".into());}
   if latest.exists(){
      let (model,actual)=packed::read_checkpoint(BufReader::new(File::open(&latest)?),memory,work,true,&cancel)?;
      if meta.exists(){
       let report:Value=serde_json::from_slice(&fs::read(&meta)?)?;
       if report["study"]!=study{return Err("native candidate study metadata changed".into());}
       if report["checkpointSha256"]==actual{ordinal=report["quantumOrdinal"].as_u64().unwrap_or(0);if report["fitComplete"]==true{return Err("exact native fit already complete; use independent assessment, not an implicit new epoch".into());}}
       else{
          // A crash between committed binary and metadata replacement is
          // not evidence of the preceding candidate's identity or completion.
          return Err("native candidate metadata does not pin the committed binary; inspect exact candidate before resume".into());
       }
      }else{return Err("native candidate metadata missing; inspect exact candidate before resume".into());}
      prior=Some(model);
   }else if previous.exists(){return Err("latest candidate missing; recover the exact preserved predecessor explicitly".into());}
 }else{
   if latest.exists()||previous.exists()||meta.exists()||resume{return Err("dedicated native fit directory is not a new exact study".into());}
   atomic_json(&identity,&study)?;sync_directory(&dir);
 }
 fit_configuration["compactLocalFitProgress"]=json!(true);
 let mut session=LocalFitSession::new(rows,fit_configuration,prior,memory,work,&cancel)?;
 let every=configuration["checkpointEveryQuanta"].as_u64().unwrap_or(1).max(1);
 let maximum=configuration["maxQuanta"].as_u64().unwrap_or(u64::MAX);if maximum==0{return Err("positive explicit native acquisition quantum count required".into());}
 for q in 0..maximum{
   let result=session.advance(work,&cancel)?;ordinal=ordinal.checked_add(1).ok_or("native acquisition ordinal exhausted")?;
   if ordinal%every==0||session.complete()||q+1==maximum{checkpoint(&dir,&study,&session,&result,ordinal,&cancel)?;}
   else{println!("{}",json!({"state":"native-fit-quantum-completed-in-memory","ordinal":ordinal,"progress":compact_progress(&result),"candidateActivated":false,"durableCheckpointPending":true}));}
   if session.complete(){break;}
 }
 Ok(())
}
fn main(){if let Err(error)=run(){eprintln!("{error}");std::process::exit(1);}}
