//! Learn role programs over observed argument labels, not memorized
//! participants or one preset arity. Only complete unique independently
//! anchored source events contribute executable bijections. Independent
//! held documents containing unseen predicate pairs measure transfer.
use super::*;
#[derive(Clone,PartialEq,Eq,PartialOrd,Ord)]
struct Frame{source:Vec<String>,target:Vec<String>}
#[derive(Clone,PartialEq,Eq,PartialOrd,Ord)]
struct Program(Vec<(String,String)>);
#[derive(Default)]struct Support{count:u64,documents:BTreeSet<String>,predicates:BTreeSet<(String,String)>,witnesses:BTreeSet<String>}
impl Support{fn add(&mut self,row:&Value,pair:&(String,String))->Result<()>{
 let doc=row["document"].as_str().ok_or("E_INTEGRITY: original role program document")?;let sentence=row["sentence"].as_str().ok_or("E_INTEGRITY: original role program sentence")?;
 let key=sha(serde_json::to_string(&json!([doc,sentence,row["sourceTextSha256"],row["targetTextSha256"],row["sourcePredicateToken"],row["targetPredicateToken"],row["independentlyAlignedSlots"]])).map_err(|e|e.to_string())?.as_bytes());
 if self.witnesses.insert(key){self.count+=1;self.documents.insert(doc.into());self.predicates.insert(pair.clone());}Ok(())
}}
fn event(row:&Value)->Option<(Frame,Program,(String,String))>{
 if row["fullProjection"]!=true||!row["unmatchedSourceParticipants"].as_array().is_some_and(Vec::is_empty)||!row["unmatchedTargetParticipants"].as_array().is_some_and(Vec::is_empty)||!row["predicateWitness"].is_object(){return None;}
 let collect=|name:&str|->Option<Vec<String>>{let mut roles=row[name].as_array()?.iter().map(|r|r.as_str().filter(|v|!v.is_empty()).map(str::to_owned)).collect::<Option<Vec<_>>>()?;roles.sort();if roles.len()<2||roles.windows(2).any(|p|p[0]==p[1]){return None;}Some(roles)};
 let frame=Frame{source:collect("sourceArgumentRoles")?,target:collect("targetArgumentRoles")?};
 if frame.source.len()!=frame.target.len()||row["sourceArgumentCount"].as_u64()!=Some(frame.source.len()as u64)||row["targetArgumentCount"].as_u64()!=Some(frame.target.len()as u64){return None;}
 let slots=row["independentlyAlignedSlots"].as_array()?;let mut pairs=Vec::new();let mut src=BTreeSet::new();let mut dst=BTreeSet::new();let mut si=BTreeSet::new();let mut ti=BTreeSet::new();
 for slot in slots{if !slot["independentIdentityWitness"].is_object(){return None;}let a=slot["sourceRole"].as_str()?.to_owned();let b=slot["targetRole"].as_str()?.to_owned();if !src.insert(a.clone())||!dst.insert(b.clone())||!si.insert(slot["sourceToken"].as_u64()?)||!ti.insert(slot["targetToken"].as_u64()?){return None;}pairs.push((a,b));}
 if src.into_iter().collect::<Vec<_>>()!=frame.source||dst.into_iter().collect::<Vec<_>>()!=frame.target{return None;}pairs.sort();
 let predicates=(norm(row["sourcePredicate"].as_str()?),norm(row["targetPredicate"].as_str()?));if predicates.0.is_empty()||predicates.1.is_empty(){return None;}Some((frame,Program(pairs),predicates))
}
type Inventory=BTreeMap<Frame,BTreeMap<Program,Support>>;
fn is_held(row:&Value)->bool{Sha256::digest(row["document"].as_str().unwrap_or("").as_bytes())[0]%5==0}
pub(super) fn induce(rows:&[Value],c:&AtomicBool)->Result<Vec<Value>>{
 let mut fit=Inventory::new();let mut fit_pairs=BTreeMap::<Frame,BTreeSet<(String,String)>>::new();
 for row in rows.iter().filter(|r|!is_held(r)){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original role program fitting".into());}
  let Some((frame,program,pair))=event(row)else{continue;};fit_pairs.entry(frame.clone()).or_default().insert(pair.clone());fit.entry(frame).or_default().entry(program).or_default().add(row,&pair)?;
 }
 let mut frozen=Vec::new();
 for (frame,variants)in fit{let total=variants.values().map(|s|s.count).sum::<u64>();let mut sorted=variants.into_iter().collect::<Vec<_>>();sorted.sort_by(|a,b|b.1.count.cmp(&a.1.count).then(a.0.cmp(&b.0)));let mut iter=sorted.into_iter();let Some((program,support))=iter.next()else{continue;};let second=iter.next().map(|(_,x)|x.count).unwrap_or(0);
  // Each mapping was selected before any independent event was consulted.
  if support.count<3||support.documents.len()<2||support.predicates.len()<2||support.count<=second||lower(support.count,total)<0.5{continue;}
  let all_fit_predicates=fit_pairs.remove(&frame).ok_or("E_INTEGRITY: original fit role program predicates")?;
  frozen.push((frame,program,support,total,all_fit_predicates));
 }
 let mut out=vec![];let indexed=frozen.iter().enumerate().map(|(i,(frame,_,_,_,_))|(frame.clone(),i)).collect::<BTreeMap<_,_>>();
 let mut outcomes=(0..frozen.len()).map(|_|[Support::default(),Support::default(),Support::default(),Support::default()]).collect::<Vec<_>>();
 for row in rows.iter().filter(|r|is_held(r)){if c.load(Ordering::Acquire){return Err("E_CANCELLED: independent original role program replay".into());}let Some((shape,actual,pair))=event(row)else{continue;};let Some(&index)=indexed.get(&shape)else{continue;};let(_,program,_,_,fit_predicates)=&frozen[index];let new=!fit_predicates.contains(&pair);let slot=match(new,&actual==program){(true,true)=>0,(true,false)=>1,(false,true)=>2,(false,false)=>3};outcomes[index][slot].add(row,&pair)?;
 }
 for((frame,program,support,total,all_fit_predicates),[fresh_correct,fresh_wrong,known_correct,known_wrong])in frozen.into_iter().zip(outcomes){if c.load(Ordering::Acquire){return Err("E_CANCELLED: independent original role program replay".into());}
  let independent=fresh_correct.count+fresh_wrong.count;let qualified=fresh_correct.count>=2&&fresh_correct.documents.len()>=2&&fresh_correct.predicates.len()>=2&&lower(fresh_correct.count,independent)>=0.5&&fresh_wrong.count==0&&known_wrong.count==0;
  let mapping=program.0.iter().map(|(a,b)|json!({"sourceRole":a,"targetRole":b})).collect::<Vec<_>>();
  out.push(json!({"schema":"asterion.control.original-compositional-role-program/1","sourceRoles":frame.source,"targetRoles":frame.target,"actualBijection":mapping,"programDigest":sha(serde_json::to_string(&json!([frame.source,frame.target,mapping])).map_err(|e|e.to_string())?.as_bytes()),"fitSupport":support.count,"fitOpposingPrograms":total-support.count,"fitDocuments":support.documents,"fitPredicatePairs":all_fit_predicates,"actualFitWitnessDigest":sha(serde_json::to_string(&support.witnesses).map_err(|e|e.to_string())?.as_bytes()),"heldFreshPredicateSupport":fresh_correct.count,"heldFreshPredicateOppositions":fresh_wrong.count,"heldKnownPredicateSupport":known_correct.count,"heldKnownPredicateOppositions":known_wrong.count,"heldFreshDocuments":fresh_correct.documents,"heldFreshPredicatePairs":fresh_correct.predicates,"actualIndependentFreshWitnessDigest":sha(serde_json::to_string(&fresh_correct.witnesses).map_err(|e|e.to_string())?.as_bytes()),"actualOpposingFreshWitnessDigest":sha(serde_json::to_string(&fresh_wrong.witnesses).map_err(|e|e.to_string())?.as_bytes()),"actualFitFrozenBeforeHeldout":true,"actualFreshPredicateRoleProgramQualified":qualified,"partialRoleEvidenceNotTreatedAsComplete":true,"predicateMeaningOrWorldIdentityEstablished":false,"externalEffectsAuthorized":false}));
 }
 Ok(out)
}
