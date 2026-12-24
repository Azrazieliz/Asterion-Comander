//! General native structural pack acquisition from original, partitioned
//! language corpora. The language and source provenance are inputs, not
//! English-specific weights or prewritten conversational examples.
use control_language_structure::{read_conllu,train,evaluate,write_gzip,attach_semantic_space,compact,resident_bytes,semantic::learn_space,source_segmentation,attach_source_segmentation};
use serde_json::{json,Value};use sha2::{Digest,Sha256};
use std::{fs,io::{self,Write},sync::atomic::AtomicBool};
fn hash(bytes:&[u8])->String{format!("{:x}",Sha256::digest(bytes))}
fn main(){if let Err(e)=run(){eprintln!("{e}");std::process::exit(1)}}
fn run()->Result<(),String>{
 let args=std::env::args().skip(1).collect::<Vec<_>>();
 if args.len()!=6{return Err("usage: multilingual-corpus-fit LANGUAGE FIT_SOURCE HELDOUT_SOURCE PROVENANCE_JSON OUTPUT_MODEL OUTPUT_RECEIPT".into());}
 let language=&args[0];let source=fs::read_to_string(&args[1]).map_err(|e|e.to_string())?;
 let held=fs::read_to_string(&args[2]).map_err(|e|e.to_string())?;
 let mut provenance:Value=serde_json::from_str(&fs::read_to_string(&args[3]).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
 let boundaries=source.match_indices("\n\n").map(|(i,_)|i+2).collect::<Vec<_>>();
 if boundaries.len()<12{return Err("E_LANGUAGE: independently partitionable original corpus required".into());}
 let split=boundaries[(boundaries.len()*4/5).min(boundaries.len()-2)];let train_text=&source[..split];let dev_text=&source[split..];
 let c=AtomicBool::new(false);let fit=read_conllu(train_text,&c)?;let dev=read_conllu(dev_text,&c)?;
 if fit.sentences.is_empty()||dev.sentences.is_empty(){return Err("E_LANGUAGE: empty original fit/development partition".into());}
 let fit_roots=fit.sentences.iter().map(|s|s.source.as_str()).collect::<std::collections::BTreeSet<_>>();
 if dev.sentences.iter().any(|s|fit_roots.contains(s.source.as_str())){return Err("E_LANGUAGE: fit and development sentence identity overlap".into());}
 provenance["sourceLanguage"]=json!(language);provenance["originalSourceSha256"]=json!(hash(source.as_bytes()));provenance["fitSha256"]=json!(hash(train_text.as_bytes()));provenance["developmentSha256"]=json!(hash(dev_text.as_bytes()));
 provenance["originalFitByteRange"]=json!([0,split]);provenance["originalDevelopmentByteRange"]=json!([split,source.len()]);
 provenance["externalModelUsed"]=json!(false);provenance["method"]=json!("native sparse contextual structure learner and source-conditioned distributional lexeme representation");
 let mut model=train(&fit,&dev,language,6,8,4,provenance.clone(),&c,|v|{println!("{v}");let _=io::stdout().flush();})?;
 // The independent source is not passed to either native parameter fitting
 // or model selection. Only after training do we actually parse it.
 let test=read_conllu(&held,&c)?;
 let known=fit.sentences.iter().chain(&dev.sentences).map(|s|s.source.as_str()).collect::<std::collections::BTreeSet<_>>();
 if test.sentences.iter().any(|s|known.contains(s.source.as_str())){return Err("E_LANGUAGE: heldout sentence identity overlaps source fit".into());}
 let metrics=evaluate(&model,&test,&c)?.summary();
 let space=learn_space(&fit,96,provenance.clone(),&c)?;attach_semantic_space(&mut model,space)?;
 let mut segmentation_receipt=Value::Null;let mut raw_metrics=Value::Null;
 if let Some(profile)=source_segmentation::acquire(&fit)?{
  let profile_bytes=serde_json::to_vec(&profile).map_err(|e|e.to_string())?;
  segmentation_receipt=json!({"sourceFitSha256":provenance["fitSha256"],"profileSha256":hash(&profile_bytes),"sourceFitSentences":fit.sentences.len(),"developmentMetrics":source_segmentation::evaluate(&profile,&dev)?,"heldoutMetrics":source_segmentation::evaluate(&profile,&test)?,"goldBoundariesProvidedAtInference":false,"heldoutParametersUpdated":false,"externalModel":false});
  attach_source_segmentation(&mut model,profile,segmentation_receipt.clone())?;
  raw_metrics=source_segmentation::evaluate_raw_structure(&model,&test,192<<20,&c)?;
 }
 compact(&mut model)?;
 write_gzip(&model,fs::File::create(&args[4]).map_err(|e|e.to_string())?)?;
 let output=fs::read(&args[4]).map_err(|e|e.to_string())?;
 let receipt=json!({"schema":"asterion.control.multilingual-structural-acquisition/1","language":language,"source":provenance,"fitSentences":fit.sentences.len(),"developmentSentences":dev.sentences.len(),"heldoutSentences":test.sentences.len(),"heldoutSha256":hash(held.as_bytes()),"heldoutMetrics":metrics,"sourceSegmentationReceipt":segmentation_receipt,"rawStructuralMetrics":raw_metrics,"heldoutParametersUpdated":false,"nativeModelRevision":model.revision,"candidateSha256":hash(&output),"candidateBytes":output.len(),"residentModelBytes":resident_bytes(&model),"generalLanguageQualified":false,"externalModelUsed":false});
 fs::write(&args[5],serde_json::to_vec_pretty(&receipt).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;println!("{receipt}");Ok(())
}
