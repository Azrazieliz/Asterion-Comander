use control_language_structure::{read_conllu,train,evaluate,analyze,write_gzip,attach_semantic_space,compact,resident_bytes,semantic::learn_space};
use serde_json::json;
use sha2::{Digest,Sha256};
use std::{fs,io::{self,Write},path::Path,sync::atomic::AtomicBool};
fn main(){if let Err(error)=run(){eprintln!("{error}");std::process::exit(1)}}
fn run()->Result<(),String>{
    let args=std::env::args().skip(1).collect::<Vec<_>>();if args.len()<5{return Err("usage: fit train.conllu dev.conllu test.conllu candidate.json.gz receipt.json [tagEpochs parseEpochs]".into());}
    let c=AtomicBool::new(false);let read=|path:&str|->Result<(String,String),String>{let bytes=fs::read(path).map_err(|e|e.to_string())?;let sha=format!("{:x}",Sha256::digest(&bytes));let text=String::from_utf8(bytes).map_err(|e|e.to_string())?;Ok((text,sha))};
    let (fit_text,fit_sha)=read(&args[0])?;let (dev_text,dev_sha)=read(&args[1])?;
    if fit_sha==dev_sha{return Err("E_SCOPE: fit and development sources identical".into());}
    let fit=read_conllu(&fit_text,&c)?;let dev=read_conllu(&dev_text,&c)?;drop(fit_text);drop(dev_text);
    let tag_epochs=args.get(5).and_then(|v|v.parse().ok()).unwrap_or(4);let parse_epochs=args.get(6).and_then(|v|v.parse().ok()).unwrap_or(6);
    let provenance=json!({"source":"Universal Dependencies English-EWT r2.19","sourceCommit":"6b021622f3ab7902730f313fa5955a8b8cdd52b8","license":"CC BY-SA 4.0","fitSha256":fit_sha,"developmentSha256":dev_sha,"architecture":"source-trained sparse averaged contextual tagger + nonprojective transition dependency graph parser","externalModelUsed":false,"generalSemanticQualification":false});
    let mut model=train(&fit,&dev,"en",tag_epochs,parse_epochs,4,provenance,&c,|progress|{println!("{progress}");let _=io::stdout().flush();})?;
    // Test source enters only after all training and development selection.
    let (test_text,test_sha)=read(&args[2])?;if test_sha==fit_sha||test_sha==dev_sha{return Err("E_SCOPE: independent test source overlaps".into());}let test=read_conllu(&test_text,&c)?;drop(test_text);
    let fit_ids=fit.sentences.iter().map(|s|s.source.as_str()).chain(dev.sentences.iter().map(|s|s.source.as_str())).collect::<std::collections::BTreeSet<_>>();
    if test.sentences.iter().any(|s|fit_ids.contains(s.source.as_str())){return Err("E_SCOPE: independent test sentence identities overlap".into());}
    let held=evaluate(&model,&test,&c)?.summary();let structure_revision=model.revision.clone();let space=learn_space(&fit,96,json!({"sha256":fit_sha,"sourceCommit":model.training["sourceCommit"],"source":model.training["source"],"license":model.training["license"]}),&c)?;attach_semantic_space(&mut model,space)?;compact(&mut model)?;let file=fs::File::create(Path::new(&args[3])).map_err(|e|e.to_string())?;write_gzip(&model,file)?;
    let candidate_bytes=fs::read(&args[3]).map_err(|e|e.to_string())?;let candidate_sha=format!("{:x}",Sha256::digest(&candidate_bytes));
    let objective="Investigate why Nexus Downloads stopped working after integration and develop the correction without publishing an incomplete application.";
    let structural=analyze(&model,objective,64<<20,&c)?;
    let receipt=json!({"schema":"asterion.control.original-corpus-structure-assessment/1","nativeModelRevision":model.revision,"structuralPredecessorRevision":structure_revision,"residentModelBytes":resident_bytes(&model),"source":model.training,"independentTestSha256":test_sha,"test":held,"testMalformed":test.malformed,"testParametersUpdated":false,"candidateSha256":candidate_sha,"candidateBytes":candidate_bytes.len(),"unfamiliarPracticalObjective":structural,"structuralTarget":{"minimumUas":0.75,"minimumLas":0.65},"structuralTargetPassed":held["uas"].as_f64().unwrap_or(0.)>=0.75&&held["las"].as_f64().unwrap_or(0.)>=0.65,"generalUnderstandingQualified":false,"canonicalActivationAuthorized":false});
    fs::write(&args[4],serde_json::to_vec_pretty(&receipt).map_err(|e|e.to_string())?).map_err(|e|e.to_string())?;
    println!("{}",json!({"test":receipt["test"],"candidateBytes":receipt["candidateBytes"],"structuralTargetPassed":receipt["structuralTargetPassed"],"generalUnderstandingQualified":false}));Ok(())
}
