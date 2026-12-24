use control_language_structure::expert_arbitration::{Experts,Candidate,assess,read,train_gate,rank_frozen,sha};
use sha2::{Digest,Sha256};
use serde_json::{json,Value};use std::{fs,io::{BufRead,BufReader},collections::BTreeSet,sync::atomic::AtomicBool};
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let experts=Experts::load(&args[2..5]);let _cancel=AtomicBool::new(false);
 match args[1].as_str(){
 "fit"=>{
  let(rows,digest)=read(&args[5],&experts);let mut fit=vec![];let mut selection=vec![];for r in rows{let h=Sha256::digest(r.group.as_bytes());if h[0]%3==0{selection.push(r)}else{fit.push(r)}}
  let fit_groups=fit.iter().map(|r|r.group.clone()).collect::<BTreeSet<_>>();let selection_groups=selection.iter().map(|r|r.group.clone()).collect::<BTreeSet<_>>();assert!(fit_groups.is_disjoint(&selection_groups)&&!fit.is_empty()&&!selection.is_empty());
  let mut candidates=vec![];for a in 0..=4{for b in 0..=4-a{candidates.push(Candidate::Static{quarters:[a,b,4-a-b]});}}candidates.extend(train_gate(&fit,8));
  let mut scores=vec![];let mut best=None::<(f64,u64,Candidate)>;
  for c in candidates{let metrics=assess(&c,&selection);let macro_score=metrics["macroAccuracy"].as_f64().unwrap();let correct=metrics["correct"].as_u64().unwrap();scores.push(json!({"candidate":c,"selection":metrics}));if best.as_ref().is_none_or(|(m,k,_)|macro_score>*m||macro_score==*m&&correct>*k){best=Some((macro_score,correct,c));}}
  let(_,_,model)=best.unwrap();let result=json!({"schema":"asterion.control.native-frozen-expert-arbitration/1","actualNativeFit":true,"expertModelFileSha256":experts.pins,"originalCalibrationSourceSha256":digest,"calibrationFitGroups":fit_groups,"calibrationSelectionGroups":selection_groups,"calibrationFitRows":fit.len(),"calibrationSelectionRows":selection.len(),"sourceGroupDisjoint":true,"candidateComparisons":scores,"selectedCandidate":model,"heldOpened":false,"heldParametersUpdated":false,"candidateActivated":false,"externalModel":false});fs::write(&args[6],serde_json::to_vec_pretty(&result).unwrap()).unwrap();println!("{}",json!({"selectedCandidate":result["selectedCandidate"],"calibrationFitRows":fit.len(),"selectionRows":selection.len()}));
 },
 "assess"=>{
  let raw=fs::read(&args[5]).unwrap();let f:Value=serde_json::from_slice(&raw).unwrap();assert_eq!(f["expertModelFileSha256"],json!(experts.pins));let selected:Candidate=serde_json::from_value(f["selectedCandidate"].clone()).unwrap();let(rows,digest)=read(&args[6],&experts);
  let fit:BTreeSet<String>=serde_json::from_value(f["calibrationFitGroups"].clone()).unwrap();let selection:BTreeSet<String>=serde_json::from_value(f["calibrationSelectionGroups"].clone()).unwrap();assert!(rows.iter().all(|r|!fit.contains(&r.group)&&!selection.contains(&r.group)));
  let individual=[Candidate::Static{quarters:[4,0,0]},Candidate::Static{quarters:[0,4,0]},Candidate::Static{quarters:[0,0,4]}].iter().map(|c|assess(c,&rows)).collect::<Vec<_>>();
  let result=json!({"schema":"asterion.control.native-expert-arbitration-assessment/1","actualNativeAssessment":true,"frozenArbitrationSha256":sha(&raw),"originalHeldSourceSha256":digest,"selectedCandidate":selected,"selectedMetrics":assess(&selected,&rows),"orderedIndividualMetrics":individual,"originalGroupsDisjoint":true,"heldParametersUpdated":false,"candidateActivated":false,"generalLanguageQualified":false,"externalModel":false});fs::write(&args[7],serde_json::to_vec_pretty(&result).unwrap()).unwrap();println!("{result}");
 },
 "rank"=>{let frozen=fs::read(&args[5]).unwrap();let raw=fs::read(&args[6]).unwrap();let mut result=vec![];for l in BufReader::new(raw.as_slice()).lines(){let r:Value=serde_json::from_str(&l.unwrap()).unwrap();let rank=rank_frozen(&experts,&frozen,r["premise"].as_str().unwrap(),r["hypothesis"].as_str().unwrap()).unwrap();result.push(json!({"id":r["id"],"rank":rank}));}fs::write(&args[7],serde_json::to_vec_pretty(&result).unwrap()).unwrap();println!("actual raw source arbitration scores {}",result.len());},
 _=>panic!("expected fit, assess or rank"),
 }
}
