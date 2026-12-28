//! An offline, renewable original-human-source fit and calibration operator.
//! Never accepts recognition, initiates recording, or accesses evaluation data.
use control_intelligence::voice::{offline_corpus::*,scorer::sha256,source_phonetic_hmm::{Model,Stats},sequence::Evidence,temporal_artifact::read_bounded};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},env,fs::{self,OpenOptions},io::Write,path::{Path,PathBuf}};
const BUILD:&str=env!("CONTROL_BUILD_INPUTS_SHA256");
const PASSES:u64=3;
#[derive(Serialize,Deserialize)]
struct FitState{native_build:String,plan_pin:String,model:Model,stats:Stats,cursor:usize,refused:Vec<Value>,parent:Option<String>}
fn write_new<T:Serialize>(path:&Path,value:&T)->Result<String>{let bytes=serde_json::to_vec(value).map_err(|e|e.to_string())?;
 let mut f=OpenOptions::new().create_new(true).write(true).open(path).map_err(|e|e.to_string())?;f.write_all(&bytes).and_then(|_|f.sync_all()).map_err(|e|e.to_string())?;Ok(sha256(&bytes))}
fn load_plan(path:&Path,permissions:&Path)->Result<(Plan,String)>{
 let bytes=read_bounded(path,MAX_PLAN)?;let pin=sha256(&bytes);let plan:Plan=parse(&bytes)?;
 let perms:Permissions=parse(&pinned(permissions,&plan.permission_manifest_sha256,MAX_PLAN)?)?;plan.validate(&perms)?;
 if !plan.spec.audio_profile.is_original(){return Err("E_HMM_SOURCE: original native PCM cohort required".into());}Ok((plan,pin))}
fn base(path:&Path)->Result<PathBuf>{path.canonicalize().map_err(|e|e.to_string())?.parent().map(Path::to_owned).ok_or("E_HMM_SOURCE: absent source base".into())}
fn checkpoint(dir:&Path,s:&mut FitState)->Result<String>{
 let nonce=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
 let path=dir.join(format!("fit-{}-{}-{nonce}.json",s.model.completed_passes,s.cursor));
 let pin=write_new(&path,s)?;s.parent=Some(pin.clone());
 println!("{}",json!({"state":"checkpointed","checkpoint":path,"sha256":pin,"passes":s.model.completed_passes,"cursor":s.cursor,"originalRowsUsed":s.model.actual_source_visits+s.stats.recordings as u64,"refused":s.refused.len(),"recognitionAcquired":false}));Ok(pin)}
fn fit(plan_path:&Path,permissions:&Path,dir:&Path,resume:Option<(&Path,&str)>)->Result<()>{
 let(plan,pin)=load_plan(plan_path,permissions)?;let root=base(plan_path)?;
 fs::create_dir_all(dir).map_err(|e|e.to_string())?;
 let mut s=if let Some((path,sha))=resume{
  let mut old:FitState=parse(&pinned(path,sha,32<<20)?)?;
  if old.native_build!=BUILD||old.plan_pin!=pin||old.model.fit_plan_sha256!=pin||old.model.source_count!=plan.fit.len()||old.cursor>plan.fit.len()||old.model.completed_passes>PASSES||old.stats.recordings+old.refused.len()!=old.cursor{return Err("E_HMM_RESUME: mismatched exact native source, plan or checkpoint cursor".into());}
  old.model.validate()?;old.parent=Some(sha.into());old
 }else{
  let mut references=vec![];for row in &plan.fit{let e=row.evidence.analysis();let path=allowed_path(&root,&row.transcript_file)?;references.push(String::from_utf8(pinned(&path,&e.transcript_sha256,1<<20)?).map_err(|e|e.to_string())?);}
  let model=Model::acquire(pin.clone(),&references)?;let stats=model.stats();FitState{native_build:BUILD.into(),plan_pin:pin.clone(),model,stats,cursor:0,refused:vec![],parent:None}
 };
 while s.model.completed_passes<PASSES{
  while s.cursor<plan.fit.len(){let row=&plan.fit[s.cursor];let r=plan.load_record(&root,row)?;let (pcm,_)=r.evidence.prepare(plan.spec.audio_profile,r.pcm,&r.transcript)?;
   match s.model.observe_training(&pcm,&r.transcript,s.model.completed_passes==0,&mut s.stats){
    Ok(())=>{},Err(e) if e.starts_with("E_HMM_ALIGNMENT: insufficient")=>s.refused.push(json!({"sourceId":row.evidence.analysis().id,"reason":e})),Err(e)=>return Err(e)
   }s.cursor+=1;if s.cursor%128==0{checkpoint(dir,&mut s)?;}
  }
  let receipt=s.model.renew(&s.stats,s.refused.len())?;
  let path=dir.join(format!("pass-{}-receipt.json",s.model.completed_passes));
  write_new(&path,&json!({"measurement":receipt,"explicitRefusals":s.refused,"planSha256":pin,"nativeInputsSha256":BUILD}))?;
  s.cursor=0;s.refused.clear();s.stats=s.model.stats();checkpoint(dir,&mut s)?;
 }
 let path=dir.join("candidate-model.json");let sha=write_new(&path,&s.model)?;
 println!("{}",json!({"state":"candidate_fit_complete","model":path,"sha256":sha,"passes":PASSES,"actualSourceVisits":s.model.actual_source_visits,"recognitionAcquired":false,"activationAuthorized":false}));Ok(())
}
#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct Row{audio_file:PathBuf,transcript_file:PathBuf,evidence:Evidence,source_pcm_sha256:String,#[serde(default)]conversion_receipt_sha256:Option<String>}
#[derive(Deserialize)]
#[serde(rename_all="camelCase")]
struct SourceManifest{schema:String,purpose:String,fit_plan_sha256:String,permission_manifest_sha256:String,rows:Vec<Row>}
fn dist<T:Eq>(a:&[T],b:&[T])->u64{let mut p=(0..=b.len()as u64).collect::<Vec<_>>();let mut c=p.clone();for(i,x)in a.iter().enumerate(){c[0]=i as u64+1;for(j,y)in b.iter().enumerate(){c[j+1]=(p[j+1]+1).min(c[j]+1).min(p[j]+u64::from(x!=y));}std::mem::swap(&mut p,&mut c);}p[b.len()]}
fn export_conv_features(plan_path:&Path,permissions:&Path,feature_path:&Path,manifest_path:&Path)->Result<()>{
 use control_intelligence::voice::source_temporal_conv as conv;
 use sha2::{Sha256,Digest};
 use std::io::{Read,Seek,SeekFrom};
 let(plan,pin)=load_plan(plan_path,permissions)?;let root=base(plan_path)?;
 if manifest_path.exists(){return Err("E_FEATURE_EXPORT: final native feature manifest already exists".into());}
 let progress=manifest_path.with_extension("progress.json");
 let mut digest=Sha256::new();let mut offset=0usize;let mut rows=vec![];let mut resumed=0usize;
 let empty_unsealed=feature_path.exists()&&!progress.exists()&&!feature_path.is_symlink()&&fs::metadata(feature_path).map_err(|e|e.to_string())?.len()==0;
 let mut dest=if empty_unsealed{OpenOptions::new().read(true).write(true).open(feature_path).map_err(|e|e.to_string())?}
 else if feature_path.exists()||progress.exists(){
  if feature_path.is_symlink()||progress.is_symlink(){return Err("E_FEATURE_EXPORT: nonlocal progress file".into());}
  let saved:Value=parse(&read_bounded(&progress,MAX_PLAN)?)?;
  if saved["schema"]!="asterion.control.original-acoustic-feature-progress/1"||saved["fitPlanSha256"]!=pin||saved["nativeInputsSha256"]!=BUILD||
   saved["featureContract"]!=conv::feature_contract()||saved["heldEvaluationOpened"]!=false||saved["heldCalibrationOpened"]!=false{
   return Err("E_FEATURE_EXPORT: exact cohort/native feature progress changed".into());
  }
  rows=saved["rows"].as_array().ok_or("E_FEATURE_EXPORT: progress rows")?.clone();
  if rows.len()>plan.fit.len(){return Err("E_FEATURE_EXPORT: progress exceeds original cohort".into());}
  let mut file=OpenOptions::new().read(true).write(true).open(feature_path).map_err(|e|e.to_string())?;
  for(i,row)in rows.iter().enumerate(){
   let e=plan.fit[i].evidence.analysis();let text=row["text"].as_str().ok_or("E_FEATURE_EXPORT: original transcript")?;
   if row["id"]!=e.id||row["sourceSha256"]!=e.source_sha256||row["transcriptSha256"]!=e.transcript_sha256||
      row["sourcePcmSha256"]!=plan.fit[i].evidence.source_pcm_sha256()||sha256(text.as_bytes())!=e.transcript_sha256||
      row["phoneLabels"]!=conv::label_phones(text)?||row["offset"].as_u64()!=Some(offset as u64){
    return Err("E_FEATURE_EXPORT: resumed row no longer matches exact original source".into());
   }
   let frames=row["frames"].as_u64().filter(|n|*n>0&&*n<=1500).ok_or("E_FEATURE_EXPORT: observed native frame extent")?as usize;
   let mut bytes=vec![0u8;frames*99];file.read_exact(&mut bytes).map_err(|e|e.to_string())?;
   if row["featureSha256"]!=sha256(&bytes){return Err("E_FEATURE_EXPORT: changed native feature prefix bytes".into());}
   digest.update(&bytes);offset+=bytes.len();
  }
  if saved["featurePrefixSha256"]!=format!("{:x}",digest.clone().finalize())||saved["featureBytes"].as_u64()!=Some(offset as u64){
   return Err("E_FEATURE_EXPORT: incomplete or changed exact progress prefix".into());
  }
  // Recover only the last durable feature prefix. An interrupted unsealed
  // tail cannot be presented as an original completed feature record.
  file.set_len(offset as u64).map_err(|e|e.to_string())?;
  file.seek(SeekFrom::Start(offset as u64)).map_err(|e|e.to_string())?;resumed=rows.len();file
 }else{OpenOptions::new().create_new(true).read(true).write(true).open(feature_path).map_err(|e|e.to_string())?};
 let publish=|dest:&mut std::fs::File,rows:&[Value],digest:&Sha256,offset:usize|->Result<()>{
  dest.sync_data().map_err(|e|e.to_string())?;
  let record=json!({"schema":"asterion.control.original-acoustic-feature-progress/1","fitPlanSha256":pin,"nativeInputsSha256":BUILD,
   "featureContract":conv::feature_contract(),"featurePrefixSha256":format!("{:x}",digest.clone().finalize()),"featureBytes":offset,"rows":rows,
   "heldEvaluationOpened":false,"heldCalibrationOpened":false,"candidateActivationAuthorized":false});
  let nonce=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();let tmp=progress.with_extension(format!("next-{}-{nonce}",std::process::id()));
  write_new(&tmp,&record)?;fs::rename(&tmp,&progress).map_err(|e|e.to_string())?;Ok(())
 };
 if rows.is_empty(){publish(&mut dest,&rows,&digest,offset)?;}
 let extract=|row:&FitRow|->Result<(Vec<u8>,Value)>{
  let r=plan.load_record(&root,row)?;let(pcm,_)=r.evidence.prepare(plan.spec.audio_profile,r.pcm,&r.transcript)?;
  let raw=conv::features(&pcm)?;let labels=conv::label_phones(&r.transcript)?;
  let bytes=raw.iter().map(|v|*v as u8).collect::<Vec<_>>();let source=r.evidence.analysis();
  let meta=json!({"id":source.id,"sourceSha256":source.source_sha256,"transcriptSha256":source.transcript_sha256,
   "sourcePcmSha256":r.evidence.source_pcm_sha256(),"featureSha256":sha256(&bytes),"frames":raw.len()/99,"text":r.transcript,"phoneLabels":labels});
  Ok((bytes,meta))
 };
 // Inference of each recording's actual deterministic features is independent.
 // Workers never change corpus membership or model weights, and the sole
 // writer publishes in original fit order. A checkpoint spans a bounded batch.
 let workers=std::thread::available_parallelism().map(|n|n.get()).unwrap_or(1).min(4);
 let remaining=&plan.fit[rows.len()..];
 for chunk in remaining.chunks(workers){
  let finished=std::thread::scope(|scope|->Result<Vec<(Vec<u8>,Value)>>{
   let handles=chunk.iter().map(|row|{let extract=&extract;scope.spawn(move||extract(row))}).collect::<Vec<_>>();
   handles.into_iter().map(|h|h.join().map_err(|_|"E_FEATURE_EXPORT: native feature worker failed".to_owned())?).collect()
  })?;
  for(bytes,mut meta)in finished{
   meta["offset"]=json!(offset);dest.write_all(&bytes).map_err(|e|e.to_string())?;digest.update(&bytes);offset+=bytes.len();rows.push(meta);
  }
  if rows.len()%32<workers||rows.len()==plan.fit.len(){publish(&mut dest,&rows,&digest,offset)?;}
 }
 dest.sync_all().map_err(|e|e.to_string())?;let artifact=format!("{:x}",digest.finalize());
 let manifest=json!({"schema":"asterion.control.original-dual-temporal-conv-fit-export/1","fitPlanSha256":pin,"featureSha256":artifact,"featureBytes":offset,
  "nativeInputsSha256":BUILD,"featureContract":conv::feature_contract(),"actualOriginalSourceRows":rows.len(),"rows":rows,
  "resumedExactLocalFeaturePrefixRows":resumed,"resumedPrefixRecomputed":resumed==0,"parallelOriginalFeatureWorkers":workers,
  "heldEvaluationOpened":false,"heldCalibrationOpened":false,"recognitionAcquired":false});
 let receipt=write_new(manifest_path,&manifest)?;
 println!("{}",json!({"state":"exact_fit_feature_export_complete","manifestSha256":receipt,"featureSha256":artifact,"bytes":offset,"actualSourceRows":plan.fit.len(),"recognitionAcquired":false}));Ok(())
}
fn save_score_progress(path:&Path,prior:Option<&str>,value:&Value)->Result<String>{
 if path.exists(){let pin=prior.ok_or("E_SCORE_RESUME: explicit preceding progress pin required")?;let _=pinned(path,pin,64<<20)?;}
 else if prior.is_some(){return Err("E_SCORE_RESUME: previous exact progress unavailable".into());}
 let nonce=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?.as_nanos();
 let tmp=path.with_extension(format!("checkpoint-{nonce}.tmp"));let pin=write_new(&tmp,value)?;
 fs::rename(&tmp,path).map_err(|e|e.to_string())?;
 #[cfg(unix)] if let Some(parent)=path.parent(){fs::File::open(parent).and_then(|f|f.sync_all()).map_err(|e|e.to_string())?;}
 Ok(pin)
}
fn score(plan_path:&Path,fit_permissions:&Path,model_path:&Path,model_pin:&str,manifest_path:&Path,permissions_path:&Path,output:&Path,conv:bool,streaming:bool,prior_enabled:bool,resume_pin:Option<&str>)->Result<()>{
 use control_intelligence::voice::source_temporal_conv;
 let(plan,pin)=load_plan(plan_path,fit_permissions)?;let bytes=pinned(model_path,model_pin,32<<20)?;
 let hmm=if conv{None}else{let m:Model=parse(&bytes)?;m.validate()?;if m.fit_plan_sha256!=pin||m.source_count!=plan.fit.len()||m.completed_passes!=PASSES{return Err("E_HMM_SCORE: complete exact fit required".into());}Some(m)};
 let neural=if conv{let m=source_temporal_conv::Model::load_frozen(&bytes,&base(model_path)?)?;if m.fit_plan_sha256!=pin||m.actual_source_rows!=plan.fit.len(){return Err("E_CONV_SCORE: complete exact fit required".into());}Some(m)}else{None};
 let bytes=read_bounded(manifest_path,MAX_PLAN)?;let manifest_pin=sha256(&bytes);let m:SourceManifest=parse(&bytes)?;
 if m.schema!="asterion.control.temporal-score-manifest/1"||m.purpose!="calibration"||m.fit_plan_sha256!=pin{return Err("E_HMM_SCORE: exact admitted calibration-source manifest required".into());}
 let permissions:Permissions=parse(&pinned(permissions_path,&m.permission_manifest_sha256,MAX_PLAN)?)?;
 if permissions.schema!="asterion.control.acoustic-permissions/1"||permissions.authorized_sources.iter().any(|p|p.permitted_use!="calibration"){return Err("E_HMM_SCORE: separate calibration admission required".into());}
 let held:BTreeMap<_,_>=plan.excluded.iter().filter(|x|x.partition=="calibration").map(|x|(x.id.as_str(),x)).collect();let mut seen=BTreeSet::new();
 if held.len()!=m.rows.len()||held.is_empty(){return Err("E_HMM_SCORE: complete calibration partition required".into());}
 for r in &m.rows{let e=&r.evidence;e.validate("calibration")?;let p=held.get(e.id.as_str()).ok_or("E_HMM_SCORE: unknown held row")?;
  if !seen.insert(&e.id)||e.kind!="human"||e.start_sample!=0||r.conversion_receipt_sha256.is_some()||e.source_sha256!=p.source_sha256||e.pcm_sha256!=p.pcm_sha256||r.source_pcm_sha256!=p.source_pcm_sha256||r.source_pcm_sha256!=e.pcm_sha256||e.speaker_id!=p.speaker_id||e.source_group!=p.source_group||!permissions.authorized_sources.iter().any(|k|k.permission_id==e.permission_id&&k.source_root==e.source_root&&k.source_sha256==e.source_sha256){return Err("E_HMM_SCORE: changed held identity or absent permission".into());}}
 // Read only source-pinned fit transcripts for candidate lexical alternatives,
 // before loading the separately held calibration audio or its reference.
 let mut fit_words=BTreeMap::<String,u64>::new();let mut fit_transcripts=BTreeMap::<String,String>::new();
 if conv{let root=base(plan_path)?;for row in &plan.fit{let e=row.evidence.analysis();let path=allowed_path(&root,&row.transcript_file)?;
  let text=String::from_utf8(pinned(&path,&e.transcript_sha256,1<<20)?).map_err(|e|e.to_string())?;
  for word in text.split_whitespace(){*fit_words.entry(word.to_ascii_uppercase()).or_default()+=1;}
  if prior_enabled{fit_transcripts.entry(e.transcript_sha256.clone()).or_insert(text);}
 }}
 // Acquire the source language prior from fit-only exact transcript bytes
 // before loading any held audio/reference, with identical-text leakage
 // rejected explicitly even across otherwise different source groups.
 let prior=if prior_enabled{
  if m.rows.iter().any(|r|fit_transcripts.contains_key(&r.evidence.transcript_sha256)){return Err("E_CTC_PRIOR: exact fit/calibration transcript overlap".into());}
  Some(neural.as_ref().ok_or("E_CTC_PRIOR: native dual candidate required")?.acquire_fit_language_prior(&fit_transcripts.into_iter().collect::<Vec<_>>())?)
 }else{None};
 if output.exists(){return Err("E_SCORE: complete calibration result already exists".into());}
 let progress_path=output.with_extension("calibration-progress.json");let lock_path=output.with_extension("calibration-progress.lock");
 let lock=OpenOptions::new().create(true).read(true).write(true).open(&lock_path).map_err(|e|e.to_string())?;
 fs2::FileExt::try_lock_exclusive(&lock).map_err(|_|"E_SCORE_RESUME: calibration output already has an active worker")?;
 let identity=json!({"nativeInputsSha256":BUILD,"fitPlanSha256":pin,"modelSha256":model_pin,"sourceOnlyManifestSha256":manifest_pin,"permissionManifestSha256":m.permission_manifest_sha256,"dualConv":conv,"streaming":streaming,"sourcePriorEnabled":prior_enabled});
 let mut progress_pin=resume_pin.map(str::to_owned);let mut streaming_equivalence=Value::Null;
 let resumed=if let Some(p)=resume_pin{
   let state:Value=parse(&pinned(&progress_path,p,64<<20)?)?;
   if state["schema"]!="asterion.control.calibration-progress/1"||state["identity"]!=identity{return Err("E_SCORE_RESUME: exact original candidate and source identity changed".into());}
   streaming_equivalence=state["streamingEquivalence"].clone();
   let done=state["rows"].as_array().ok_or("E_SCORE_RESUME: exact completed row receipts")?.clone();
   if done.len()>m.rows.len()||done.len()!=state["completedOriginalRows"].as_u64().unwrap_or(u64::MAX)as usize{return Err("E_SCORE_RESUME: invalid completed row extent".into());}
   for (i,row)in done.iter().enumerate(){let e=&m.rows[i].evidence;if row["id"]!=e.id||row["sourceSha256"]!=e.source_sha256||row["referenceSha256"]!=e.transcript_sha256{return Err("E_SCORE_RESUME: previously assessed original row changed".into());}}
   done
 }else{if progress_path.exists(){return Err("E_SCORE_RESUME: existing progress needs its exact prior digest".into());}vec![]};
 let root=base(manifest_path)?;let mut rows=vec![];let mut totals=[(0u64,0u64);3];let mut joint_totals=[(0u64,0u64);2];let mut prior_totals=[(0u64,0u64);2];let mut prior_unresolved=0usize;let mut joint_unresolved=0usize;
 for (index,r) in m.rows.iter().enumerate(){let e=&r.evidence;let old=resumed.get(index);
  let (text,got,joint)=if let Some(row)=old{
   // Recheck the original reference and recompute metrics from exact prior
   // pinned native candidate receipts; never infer or read the audio again.
   let path=allowed_path(&root,&r.transcript_file)?;
   let text=String::from_utf8(pinned(&path,&e.transcript_sha256,1<<20)?).map_err(|e|e.to_string())?;
   let joint=if row["jointCandidate"].is_null(){None}else{Some(row["jointCandidate"].clone())};
   (text,row["rawOutput"].clone(),joint)
  }else{
   let (pcm,text)=load_original(&root,&r.audio_file,&r.transcript_file,plan.spec.audio_profile,&e.source_sha256,&r.source_pcm_sha256,&e.transcript_sha256)?;
   if pcm.len()as u64!=e.end_sample{return Err("E_HMM_SCORE: changed observed PCM extent".into());}
   let joint=if let Some(model)=&neural{
   if streaming{let stop=std::sync::atomic::AtomicBool::new(false);
    if streaming_equivalence.is_null(){streaming_equivalence=model.verify_streaming_equivalence(&pcm,&stop)?;
     if streaming_equivalence["bitIdenticalBatchAndStreamingLogits"]!=true||streaming_equivalence["exactFinalSourceClock"]!=true{return Err("E_CONV_STREAM: observed batch/stream equivalence was not established".into());}}
    Some(model.decode_joint_streaming_with_prior(&pcm,&fit_words,prior.as_ref(),&stop)?)
   }else{Some(model.decode_joint_with_prior(&pcm,&fit_words,prior.as_ref())?)}
  }else{None};
   let got=if let Some(candidate)=&joint{candidate["rawOriginalCandidate"].clone()}else{hmm.as_ref().ok_or("E_SCORE: undefined exact candidate")?.decode(&pcm)?};
   (text,got,joint)
  };
  if let Some(candidate)=&joint{let hyp=candidate["bestHypothesis"].as_str().unwrap_or("");if hyp.is_empty(){joint_unresolved+=1;}
   let pairs=[(dist(&text.chars().collect::<Vec<_>>(),&hyp.chars().collect::<Vec<_>>()),text.chars().count()as u64),
     (dist(&text.split_whitespace().collect::<Vec<_>>(),&hyp.split_whitespace().collect::<Vec<_>>()),text.split_whitespace().count()as u64)];
   for i in 0..2{joint_totals[i].0+=pairs[i].0;joint_totals[i].1+=pairs[i].1;}
   if prior_enabled{
    let learned=candidate["sourceLearnedLanguagePriorCandidate"]["bestHypothesis"].as_str().unwrap_or("");if learned.is_empty(){prior_unresolved+=1;}
    let measured=[(dist(&text.chars().collect::<Vec<_>>(),&learned.chars().collect::<Vec<_>>()),text.chars().count()as u64),
     (dist(&text.split_whitespace().collect::<Vec<_>>(),&learned.split_whitespace().collect::<Vec<_>>()),text.split_whitespace().count()as u64)];
    for i in 0..2{prior_totals[i].0+=measured[i].0;prior_totals[i].1+=measured[i].1;}
   }
  }
  let hyp=got["bestHypothesis"].as_str().ok_or("E_HMM_SCORE: missing hypothesis")?;let phones=got["bestPhoneticSymbols"].as_str().ok_or("E_HMM_SCORE: missing phones")?;
  let refphones=Model::reference_labels(&text)?;let pairs=[(dist(&text.chars().collect::<Vec<_>>(),&hyp.chars().collect::<Vec<_>>()),text.chars().count()as u64),(dist(&text.split_whitespace().collect::<Vec<_>>(),&hyp.split_whitespace().collect::<Vec<_>>()),text.split_whitespace().count()as u64),(dist(&refphones.chars().collect::<Vec<_>>(),&phones.chars().collect::<Vec<_>>()),refphones.chars().count()as u64)];
  for i in 0..3{totals[i].0+=pairs[i].0;totals[i].1+=pairs[i].1;}let receipt=json!({"id":e.id,"sourceSha256":e.source_sha256,"referenceSha256":e.transcript_sha256,"errorAndReferenceCounts":pairs,"rawOutput":got,"jointCandidate":joint});
  if let Some(previous)=old{if previous!=&receipt{return Err("E_SCORE_RESUME: previously assessed numeric receipt changed".into());}}
  rows.push(receipt);
  if old.is_none(){
   let state=json!({"schema":"asterion.control.calibration-progress/1","identity":identity,"completedOriginalRows":rows.len(),"rows":rows,"streamingEquivalence":streaming_equivalence,"previousProgressSha256":progress_pin,"recognitionAcquired":false});
   progress_pin=Some(save_score_progress(&progress_path,progress_pin.as_deref(),&state)?);
   println!("{}",json!({"state":"calibration-checkpointed","completedOriginalRows":rows.len(),"totalOriginalRows":m.rows.len(),"progressSha256":progress_pin,"recognitionAcquired":false}));
  }
 }
 let rates=totals.map(|(a,b)|a as f64/b as f64);let report=json!({"schema":if conv{"asterion.control.original-dual-temporal-conv-calibration/1"}else{"asterion.control.native-source-phonetic-hmm-calibration/1"},"modelSha256":model_pin,"fitPlanSha256":pin,"sourceOnlyManifestSha256":manifest_pin,"nativeInputsSha256":BUILD,"actualUtterances":rows.len(),"rawCharacterErrorRate":rates[0],"rawWordErrorRate":rates[1],"rawPhoneSymbolErrorRate":rates[2],"nativeStreamingCandidate":streaming,"streamingEquivalence":streaming_equivalence,"jointCandidateCharacterErrorRate":if conv{Some(joint_totals[0].0 as f64/joint_totals[0].1 as f64)}else{None},"jointCandidateWordErrorRate":if conv{Some(joint_totals[1].0 as f64/joint_totals[1].1 as f64)}else{None},"jointUnresolvedUtterances":if conv{Some(joint_unresolved)}else{None},"sourceLearnedLanguagePriorCharacterErrorRate":if prior_enabled{Some(prior_totals[0].0 as f64/prior_totals[0].1 as f64)}else{None},"sourceLearnedLanguagePriorWordErrorRate":if prior_enabled{Some(prior_totals[1].0 as f64/prior_totals[1].1 as f64)}else{None},"sourcePriorUnresolvedUtterances":if prior_enabled{Some(prior_unresolved)}else{None},"sourcePriorCandidateActivated":false,"rows":rows,"completeCalibrationPartition":true,"actualResumedRowsWithoutAcousticReevaluation":resumed.len(),"independentQualification":false,"recognitionAcquired":false,"activationAuthorized":false});
 let receipt=write_new(output,&report)?;if let Some(p)=progress_pin.as_deref(){let _=pinned(&progress_path,p,64<<20)?;fs::remove_file(&progress_path).map_err(|e|e.to_string())?;}println!("{}",json!({"report":output,"sha256":receipt,"cer":rates[0],"wer":rates[1],"phoneError":rates[2],"actualResumedRowsWithoutAcousticReevaluation":resumed.len(),"recognitionAcquired":false}));Ok(())
}
fn fit_articulation(plan_path:&Path,permissions:&Path,model_path:&Path,model_pin:&str,output:&Path)->Result<()>{
 use control_intelligence::voice::source_articulatory::Articulation;
 let (plan,pin)=load_plan(plan_path,permissions)?;let root=base(plan_path)?;
 let model:Model=parse(&pinned(model_path,model_pin,32<<20)?)?;model.validate()?;
 if model.fit_plan_sha256!=pin||model.source_count!=plan.fit.len()||model.completed_passes!=PASSES{return Err("E_SOURCE_ARTICULATION: exact completed acoustic source candidate required".into());}
 let mut stage=Articulation::acquire(pin.clone(),model_pin.into())?;let mut refused=vec![];
 for row in &plan.fit{let r=plan.load_record(&root,row)?;let(pcm,_)=r.evidence.prepare(plan.spec.audio_profile,r.pcm,&r.transcript)?;
  match stage.observe(&model,&pcm,&r.transcript){Ok(())=>{},Err(e)if e.starts_with("E_HMM_ALIGNMENT: insufficient")=>refused.push(json!({"source":row.evidence.analysis().id,"reason":e})),Err(e)=>return Err(e)}
 }
 stage.consolidate_contexts()?;if stage.original_source_rows+refused.len()as u64!=plan.fit.len()as u64{return Err("E_SOURCE_ARTICULATION: incomplete original admission".into());}
 let pin=write_new(output,&stage)?;println!("{}",json!({"state":"source_articulation_fit_complete","model":output,"sha256":pin,"measurement":stage.summary(),"explicitRefusals":refused,"nativeInputsSha256":BUILD}));Ok(())
}
fn render_articulation(model_path:&Path,model_pin:&str,text:&str,output:&Path,receipt:&Path)->Result<()>{
 use control_intelligence::voice::{source_articulatory::Articulation,pronunciation::{self,Language}};
 let stage:Articulation=parse(&pinned(model_path,model_pin,32<<20)?)?;stage.validate()?;
 let plan=pronunciation::plan(text,Language::English)?;let(samples,mut evidence)=stage.render(&plan,170.)?;
 let len=samples.len().checked_mul(2).and_then(|v|u32::try_from(v).ok()).ok_or("E_RESOURCE: native PCM size")?;
 let mut header=Vec::with_capacity(44);header.extend(b"RIFF");header.extend((len+36).to_le_bytes());header.extend(b"WAVEfmt ");header.extend(16u32.to_le_bytes());header.extend(1u16.to_le_bytes());header.extend(1u16.to_le_bytes());header.extend(16000u32.to_le_bytes());header.extend(32000u32.to_le_bytes());header.extend(2u16.to_le_bytes());header.extend(16u16.to_le_bytes());header.extend(b"data");header.extend(len.to_le_bytes());
 let mut bytes=header;for sample in samples{bytes.extend(sample.to_le_bytes());}
 let mut f=OpenOptions::new().create_new(true).write(true).open(output).map_err(|e|e.to_string())?;
 f.write_all(&bytes).and_then(|_|f.sync_all()).map_err(|e|e.to_string())?;
 evidence["waveSha256"]=json!(sha256(&bytes));evidence["aggregateModelSha256"]=json!(model_pin);evidence["nativeInputsSha256"]=json!(BUILD);
 let pin=write_new(receipt,&evidence)?;println!("{}",json!({"candidate":output,"receipt":receipt,"sha256":pin,"speechIntelligibilityEstablished":false,"activationAuthorized":false}));Ok(())
}
fn main(){let a=env::args().skip(1).collect::<Vec<_>>();let result=require_clean_native_build().and_then(|_|match(a.first().map(String::as_str),a.len()){
 (Some("fit"),4|6)=>fit(Path::new(&a[1]),Path::new(&a[2]),Path::new(&a[3]),(a.len()==6).then(||(Path::new(&a[4]),a[5].as_str()))),
 (Some("articulate-fit"),6)=>fit_articulation(Path::new(&a[1]),Path::new(&a[2]),Path::new(&a[3]),&a[4],Path::new(&a[5])),
 (Some("articulate-render"),6)=>render_articulation(Path::new(&a[1]),&a[2],&a[3],Path::new(&a[4]),Path::new(&a[5])),
 (Some("conv-fit-export"),5)=>export_conv_features(Path::new(&a[1]),Path::new(&a[2]),Path::new(&a[3]),Path::new(&a[4])),
 (Some("score"|"conv-score"|"conv-stream-score"|"conv-prior-score"),8)=>score(Path::new(&a[1]),Path::new(&a[2]),Path::new(&a[3]),&a[4],Path::new(&a[5]),Path::new(&a[6]),Path::new(&a[7]),a[0]!="score",a[0]=="conv-stream-score",a[0]=="conv-prior-score",None),
 (Some("score-resume"|"conv-score-resume"|"conv-stream-score-resume"|"conv-prior-score-resume"),9)=>score(Path::new(&a[1]),Path::new(&a[2]),Path::new(&a[3]),&a[4],Path::new(&a[5]),Path::new(&a[6]),Path::new(&a[7]),a[0]!="score-resume",a[0]=="conv-stream-score-resume",a[0]=="conv-prior-score-resume",Some(&a[8])),
 _=>Err("usage: control-voice-source-hmm fit PLAN FIT_PERMISSIONS OUTPUT [RESUME PIN] | score PLAN FIT_PERMISSIONS MODEL PIN CALIBRATION_SOURCE_MANIFEST CALIBRATION_PERMISSIONS OUTPUT | articulate-fit PLAN FIT_PERMISSIONS HMM_MODEL PIN OUTPUT | articulate-render ARTICULATION_MODEL PIN TEXT WAV RECEIPT".into())});
 if let Err(e)=result{eprintln!("{}",json!({"state":"blocked","error":e,"recognitionAcquired":false}));std::process::exit(1);}
}
