use control_intelligence::cognition::context_reference::{rank,threshold_for};
use serde_json::{json,Value};use std::{io::{BufRead,BufReader},fs::File,collections::BTreeSet,sync::atomic::AtomicBool};
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let cancel=AtomicBool::new(false);let mut total=0;let mut terms=0;let mut max_diff=0.0f32;let mut agreement=0;

 for line in BufReader::new(File::open(&args[1]).unwrap()).lines(){
  let row:Value=serde_json::from_str(&line.unwrap()).unwrap();let history:Vec<String>=serde_json::from_value(row["history"].clone()).unwrap();let question=row["question"].as_str().unwrap();
  let threshold=threshold_for(&history,64<<20).unwrap();let actual=rank(&history,question,64<<20,&cancel).unwrap();let expected=row["expectedScores"].as_object().unwrap();assert_eq!(actual.len(),expected.len(),"source term identity {}",row["id"]);
  let mut selected=BTreeSet::new();
  for c in actual{let wanted=expected[&c.term].as_f64().unwrap()as f32;let diff=(c.score-wanted).abs();max_diff=max_diff.max(diff);assert!(diff<0.005,"source context feature/weight parity {} {} {} {}",row["id"],c.term,c.score,wanted);
   if c.score>=threshold{selected.insert(c.term);}terms+=1;
  }
  let wanted: BTreeSet<String>=serde_json::from_value(row["selectedTerms"].clone()).unwrap();
  if selected==wanted{agreement+=1;}else{eprintln!("threshold difference at {}",row["id"]);}
  total+=1;if total%1000==0{eprintln!("verified actual original held dialogue row {total}");}
 }
 let exact=agreement==total;let output=json!({"schema":"asterion.control.original-context-reference-native-parity/1","originalHeldQuestions":total,"originalCandidateTerms":terms,"exactSelectedTermSets":agreement,"maxAbsoluteScoreDifference":max_diff,"actualNativeScoreParity":true,"actualNativeSelectionParity":exact,"generalComprehensionQualified":false,"externalModel":false});println!("{output}");assert!(exact);
}
