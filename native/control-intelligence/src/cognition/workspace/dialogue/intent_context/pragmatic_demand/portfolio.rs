//! Exact original demand occurrences are obligations, not a bag of possible
//! topic words. Distinguish jointly asked roles from competing readings.
use super::*;
fn bounds(v:&Value)->Option<(u64,u64)>{let span=&v["actualOriginalDemandOccurrence"]["originalSpan"];Some((span[0].as_u64()?,span[1].as_u64()?))}
fn family(v:&str)->Option<&'static str>{match v{
 "demand-reported-explanation"|"demand-intended-purpose"=>Some("reason-or-purpose"),"demand-temporal-relation"|"demand-duration"|"demand-frequency"=>Some("temporal"),"demand-method-or-manner"=>Some("method"),"demand-capability"|"demand-capability-or-method-scope"|"demand-authority-or-permitted-scope"|"demand-capability-authority-or-modal-condition"=>Some("capability-or-method"),_=>None}}
fn modal_only(v:&str)->bool{matches!(v,"demand-capability-or-method-scope"|"demand-capability-authority-or-modal-condition"|"possible-indirect-requested-outcome")}

/// A modal can qualify when, why or how without creating an independent
/// demand for execution. Keep exact source-family alternatives, each
/// original target and unsupported semantic families instead of discarding.
pub(super) fn groups(s:&Interaction,rows:&[Value])->Option<Vec<Value>>{
 let mut by_span=BTreeMap::<(u64,u64),Vec<Value>>::new();for row in rows{let(a,b)=bounds(row)?;let local_a=usize::try_from(a.checked_sub(s.source_text_origin_offset)?).ok()?;let local_b=usize::try_from(b.checked_sub(s.source_text_origin_offset)?).ok()?;let text=s.text.get(local_a..local_b)?;if a>=b||row["actualOriginalDemandOccurrence"]["originalText"]!=text{return None;}by_span.entry((a,b)).or_default().push(row.clone());}
 let mut out=vec![];for ((a,b),rows) in by_span{let mut classes=BTreeSet::<String>::new();let mut unsupported=BTreeSet::<String>::new();let mut modal=BTreeSet::<String>::new();let mut clauses=BTreeSet::<u64>::new();let mut unanchored=false;
  for row in &rows{if let Some(clause)=row["actualNearestOriginalClauseTokenId"].as_u64(){clauses.insert(clause);}else{unanchored=true;}
   for raw in row["actualDemandMeaningAlternatives"]["candidateSemanticOperatorFamilies"].as_array().into_iter().flatten().filter_map(Value::as_str){if modal_only(raw){modal.insert(raw.into());continue;}if let Some(k)=family(raw){classes.insert(k.into());}else{unsupported.insert(raw.into());}}
  }
  if classes.is_empty(){for m in &modal{if let Some(k)=family(m){classes.insert(k.into());}}}
  let original_scope_ambiguous=clauses.len()>1||unanchored&&!clauses.is_empty();
  out.push(json!({"actualOriginalDemandSpan":[a,b],"actualOriginalDemandSourceRows":rows,"actualCandidateMeaningClasses":classes,"actualOtherUnresolvedSemanticFamilies":unsupported,"actualOriginalModalQualificationFamilies":modal,"actualOriginalNearestClauseCandidates":clauses,"actualUnanchoredReference":unanchored,"actualOriginalTargetScopeAmbiguous":original_scope_ambiguous,"actualNotIndependentEffectAuthorization":true}));
 }
 Some(out)
}

/// Only source demands attached to the same governing clause or explicitly
/// coordinated unanchored question words share one retained target. Different
/// clause-scopes cannot be inferred to refer to the same earlier objective.
pub(super) fn shared_scope(g:&Value,groups:&[Value])->bool{
 if groups.is_empty()||groups.iter().any(|r|r["actualOriginalTargetScopeAmbiguous"]==true){return false;}
 let clauses=groups.iter().flat_map(|r|r["actualOriginalNearestClauseCandidates"].as_array().into_iter().flatten().filter_map(Value::as_u64)).collect::<BTreeSet<_>>();let unanchored=groups.iter().any(|r|r["actualUnanchoredReference"]==true);if clauses.len()==1&&!unanchored{return true;}if !clauses.is_empty()||!unanchored{return false;}if groups.len()==1{return true;}
 let ids=groups.iter().flat_map(|r|r["actualOriginalDemandSourceRows"].as_array().into_iter().flatten().filter_map(|row|row["actualOriginalDemandOccurrence"]["tokenId"].as_u64())).collect::<BTreeSet<_>>();
 let nodes=g["tokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);let mut roots=BTreeSet::new();for start in &ids{let Some(mut n)=nodes.iter().find(|r|r["id"].as_u64()==Some(*start))else{return false;};let mut seen=BTreeSet::new();loop{let Some(id)=n["id"].as_u64()else{return false;};if !seen.insert(id){return false;}if n["relation"]!="conj"{roots.insert(id);break;}let Some(parent)=n["head"].as_u64().filter(|v|ids.contains(v))else{return false;};let Some(next)=nodes.iter().find(|r|r["id"].as_u64()==Some(parent))else{return false;};n=next;}}
 roots.len()==1
}
pub(super) fn classes(groups:&[Value])->BTreeSet<String>{groups.iter().flat_map(|r|r["actualCandidateMeaningClasses"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect()}
pub(super) fn group_key(groups:&[Value])->Value{json!(groups.iter().map(|r|json!([r["actualOriginalDemandSpan"],r["actualCandidateMeaningClasses"],r["actualOtherUnresolvedSemanticFamilies"],r["actualOriginalModalQualificationFamilies"],r["actualOriginalNearestClauseCandidates"],r["actualUnanchoredReference"]])).collect::<Vec<_>>())}
pub(super) fn exact_same_inventory(a:&[Value],b:&[Value])->bool{a.len()==b.len()&&a.iter().zip(b).all(|(x,y)|x["actualOriginalDemandSpan"]==y["actualOriginalDemandSpan"]&&x["actualOriginalNearestClauseCandidates"]==y["actualOriginalNearestClauseCandidates"]&&x["actualUnanchoredReference"]==y["actualUnanchoredReference"])}

/// Generic time-role or symbolic-method evidence does not establish a
/// distinct duration, frequency, authorization, or performed capability.
/// Keep those original families independently open even when another
/// answer under the same broad class is available.
pub(super) fn qualify_outcome(group:&Value,result:&mut Value){
 let alternatives=group["actualOriginalDemandSourceRows"].as_array().into_iter().flatten().flat_map(|r|r["actualDemandMeaningAlternatives"]["candidateSemanticOperatorFamilies"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect::<BTreeSet<_>>();
 let mut missing=BTreeSet::<String>::new();for family in &alternatives{if matches!(*family,"demand-duration"|"demand-frequency"|"demand-authority-or-permitted-scope"|"demand-capability"|"demand-capability-authority-or-modal-condition"){missing.insert((*family).to_owned());}}
 if !missing.is_empty(){result["actualDemandAnswerNotFullyEstablished"]=json!(true);result["actualSpecificOriginalFamiliesNotEstablishedByBroadEvidence"]=json!(missing);}
 result["actualExactOriginalDemandFamilies"]=json!(alternatives);
}
