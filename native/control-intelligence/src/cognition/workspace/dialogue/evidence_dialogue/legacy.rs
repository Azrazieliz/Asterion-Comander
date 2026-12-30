//! Compatibility replay of already pending legacy owner inquiries. New source
//! investigations use the shared signed open-world information policy.
use super::*;
const SCHEMA:&str="asterion.control.source-evidence-dialogue/1";
pub(super) fn observe(s:&mut Interaction,budget:usize,cancel:&AtomicBool)->Result<(),String>{
 if budget<1||cancel.load(Ordering::Acquire)||s.phase!="done"||s.meaning["act"]!="assert"||s.answers["status"]!="supported"||s.answers["closureComplete"]!=true||!s.knowledge.complete(){return Ok(());}
 let prior=s.discourse[FIELD].clone();if prior["schema"]!=SCHEMA||prior["status"]!="awaiting-independent-observation"||prior["requestedTime"]!=json!(s.time)||prior["querySource"]==s.source{return Ok(());}
 let needed=decode::<Atom>(&prior["candidateObservation"],"prior evidence inquiry")?;let goal=decode::<Atom>(&prior["goal"],"prior investigation goal")?;
 let current=atoms(&s.meaning)?;let Some(observation)=current.iter().find(|a|**a==needed||**a==needed.opposite())else{return Ok(());};
 if s.knowledge.beliefs.len()>budget.saturating_mul(4){return Ok(());} // bounded optional automatic replay
 let witnesses=s.knowledge.bases.iter().filter(|f|f.atom==*observation&&f.sources.contains(&s.source)&&!f.epistemic.conditional()&&f.valid.contains(s.time)).map(|f|json!({"fact":f.id,"sources":f.sources,"atom":f.atom})).collect::<Vec<_>>();if witnesses.is_empty(){return Ok(());}
 let result=s.knowledge.query(&goal,s.time)?;if result["closureComplete"]!=true{return Ok(());}
 let state=result["status"].as_str().unwrap_or("unknown");let sentence=prior["goalSurface"].as_str().unwrap_or("the previously investigated relationship");
 let text=match state{"supported"=>format!("That supplies evidence for the earlier question. I can now establish: {sentence}"),"refuted"=>"That observation lets me resolve the earlier question in the negative.".into(),"inconsistent"=>"The new observation leaves conflicting evidence for the earlier question.".into(),_ if observation.negative!=needed.negative=>"That observation rules out the proposed missing condition. The earlier conclusion is still not established.".into(),_=>"That supplies the requested missing observation, but the earlier conclusion is still not established.".into()};
 let receipt=json!({"schema":SCHEMA,"priorQuerySource":prior["querySource"],"originalGoal":goal,"newObservation":observation,"newWitnesses":witnesses,"currentKnowledgeRevision":s.knowledge.revision,"replayedQuery":result,"newSource":s.source,"hypothesesAreFacts":false,"externalEffectsAuthorized":false});
 s.answers["conversationalEvidenceFeedback"]=receipt.clone();s.responses.push(json!({"text":text,"basis":SCHEMA}));s.discourse[FIELD]["status"]=json!(if state=="supported"||state=="refuted"{"resolved-by-new-source-evidence"}else{"reassessment-needed"});s.discourse[FIELD]["lastFeedback"]=receipt;Ok(())
}

