use control_intelligence::cognition::context_copy_edit::propose;
use serde_json::{json,Value};use std::{io::{BufRead,BufReader},fs::File,sync::atomic::AtomicBool};
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let cancel=AtomicBool::new(false);let mut total=0;let mut agreement=0;let mut sites=0u64;let mut spans=0u64;let mut predicted_edits=0;
 for line in BufReader::new(File::open(&args[1]).unwrap()).lines(){
  let row:Value=serde_json::from_str(&line.unwrap()).unwrap();let history:Vec<String>=serde_json::from_value(row["history"].clone()).unwrap();
  let actual=propose(&history,row["question"].as_str().unwrap(),64<<20,&cancel).unwrap();
  if actual["normalizedHypothesisTokens"]==row["expected"]{agreement+=1;}else{eprintln!("actual original held rewrite disagreement {} {} {}",row["id"],actual["normalizedHypothesisTokens"],row["expected"]);}
  sites+=actual["candidateSites"].as_u64().unwrap();spans+=actual["candidateSpans"].as_u64().unwrap();predicted_edits+=(!actual["questionEdit"].is_null())as u64;
  total+=1;if total%100==0{eprintln!("verified actual original held copy edit {total}");}
 }
 let result=json!({"schema":"asterion.control.original-source-copy-edit-native-parity/1","originalHeldQuestions":total,"exactNativeRewritePredictions":agreement,"candidateSites":sites,"candidateSpans":spans,"predictedEdits":predicted_edits,"actualNativePredictionParity":agreement==total,"generalComprehensionQualified":false,"externalModel":false});
 println!("{result}");assert_eq!(agreement,total);
}
