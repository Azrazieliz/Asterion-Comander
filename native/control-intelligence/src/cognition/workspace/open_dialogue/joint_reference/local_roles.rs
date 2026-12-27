//! An entity occurrence or answer-result variable in an earlier original
//! clause may serve as an antecedent before that clause has been asserted.
//! This is an exact source-bound pragmatic role, not a new world fact.
//! Only the selected complete original clause factors contribute.
use super::*;
fn feature<'a>(tag:&'a str,name:&str)->Option<&'a str>{tag.split('|').find_map(|x|x.split_once('=').filter(|(k,_)|*k==name).map(|(_,v)|v))}
fn source_agreement(gap:&Value,part:&Value,same_language:bool)->bool{
 if !same_language{return true;}let tag=part["sourceHeadTag"].as_str().unwrap_or("");let numbers=gap["actualRequestedSourceNumbers"].as_array().map(Vec::as_slice).unwrap_or(&[]);let gender=gap["actualRequestedSourceGender"].as_str();
 if let Some(n)=feature(tag,"Number"){if !numbers.is_empty()&&!numbers.iter().any(|v|v==n){return false;}}
 if let Some(g)=feature(tag,"Gender"){if gender.is_some_and(|v|v!=g){return false;}}
 true
}
pub(super) fn candidates(body:&Value,selected:&[Value],clause:usize,gap:&Value,bindings:&Bindings,grant:&Value,c:&AtomicBool)->Result<BTreeMap<String,Value>,String>{
 let Some(raw)=body["text"].as_str()else{return Ok(BTreeMap::new());};let Some([mention,_])=span(&gap["actualOriginalReferenceSpan"])else{return Ok(BTreeMap::new());};let language=selected.get(clause).and_then(|r|r["actualOriginalClauseLanguage"].as_str()).or_else(||body["originalLanguage"].as_str()).unwrap_or("en");
 let descriptor=&gap["actualSourceNominalDescription"];
 if descriptor.is_object(){
  // Exact earlier independently admitted assertive class/property facts
  // constitute a source-local description domain. An earlier question,
  // conditional proposition or unrelated named mention supplies no class.
  let mut rows=Vec::<(Atom,Value)>::new();let mut participants=BTreeMap::<String,Value>::new();
  for(i,row)in selected.iter().take(clause).enumerate(){
   if row["meaning"]["act"]!="assert"||row["meaning"]["hypothetical"]==true||row["meaning"]["conditional"]==true{continue;}
   for part in row["meaning"]["sourceRoleParticipants"].as_array().into_iter().flatten(){
    let Some([a,b])=span(&part["originalSourceSpan"])else{continue;};if a>=b||b>mention||raw.get(a as usize..b as usize).is_none()||!source_agreement(gap,part,row["actualOriginalClauseLanguage"].as_str()==Some(language)){continue;}
    let entity=part["entity"]["var"].as_str().and_then(|v|bindings.get(v)).unwrap_or(&part["entity"]);let Some(name)=entity.as_str()else{continue;};
    participants.entry(name.to_owned()).or_insert(json!({"part":part,"span":[a,b],"clause":i,"factorDigest":digest("control.source-local-role-factor",row)?}));
   }
   for a in row["meaning"]["atoms"].as_array().into_iter().flatten(){
    let atom=crate::cognition::semantic::substitute_atom(&decode::<Atom>(a,"original local nominal description proposition")?,bindings)?;
    if atom.predicate!="be"||atom.arguments.len()!=2||!atom.arguments[0].is_string(){continue;}
    rows.push((atom,json!({"actualOriginalSource":body["source"],"actualOriginalClauseIndex":i,"actualSourceClauseFactorDigest":digest("control.source-local-role-factor",row)?,"actualOriginalSourceAssertiveProposition":a,"sourceRoots":[body["source"]]})));
   }
  }
  let memory=grant["memoryBytes"].as_u64().unwrap_or(0);
  let candidates=dialogue::joint_description_candidates(descriptor,&rows,memory,c)?;
  let mut out=BTreeMap::new();for(name,binding)in candidates{let Some(p)=participants.get(&name)else{continue;};
   let witnesses=dialogue::joint_description_witnesses(&binding);out.insert(name.clone(),json!({"entity":name,"label":name,"actualSourceLocalOccurrence":true,"actualOriginalSource":body["source"],"actualOriginalTextSha256":body["textSha256"],"actualAntecedentClauseIndex":p["clause"],"actualOriginalAntecedentSpan":p["span"],"actualSourceRoleParticipant":p["part"],"actualSourceClauseFactorDigest":p["factorDigest"],"actualSourceDescriptionBinding":binding,"actualOriginalSourceDescriptionPropositionWitnesses":witnesses,"actualCompleteDescriptionSupported":binding["actualCompleteDescriptionSupported"],"sourceRoots":[body["source"]],"actualReferenceScopeOnly":true,"actualSourceFactNotAssumed":true}));
  }return Ok(out);
 }
 // Recency within a single source is exact original clause order. Scan
 // the nearest earlier independently admitted cohort first; an unresolved
 // previous answer role can remain a scoped variable for a later query.
 for(i,row)in selected.iter().take(clause).enumerate().rev(){
  let mut out=BTreeMap::new();let previous_language=row["actualOriginalClauseLanguage"].as_str().or_else(||body["originalLanguage"].as_str()).unwrap_or("en");
  for part in row["meaning"]["sourceRoleParticipants"].as_array().into_iter().flatten(){let Some([a,b])=span(&part["originalSourceSpan"])else{continue;};if a>=b||b>mention||raw.get(a as usize..b as usize).is_none()||!source_agreement(gap,part,previous_language==language){continue;}
   let mut entity=part["entity"].clone();if let Some(v)=entity["var"].as_str().and_then(|key|bindings.get(key)){entity=v.clone();}
   let (key,label,result_variable)=if let Some(name)=entity.as_str(){if matches!(name,"i"|"me"|"you"|"we"|"us"|"he"|"him"|"she"|"her"|"it"|"they"|"them"){continue;}(name.to_owned(),name.to_owned(),false)}else if let Some(v)=entity["var"].as_str().filter(|v|v.starts_with("answer_")){if row["meaning"]["act"]!="query"||selected[clause]["meaning"]["act"]!="query"||selected[i+1..clause].iter().any(|r|r["meaning"]["act"]!="query"){continue;}(format!("source-result:{v}"),format!("the result of clause {}",i+1),true)}else{continue;};
   let receipt=json!({"entity":entity,"label":label,"actualSourceLocalOccurrence":true,"actualOriginalSource":body["source"],"actualOriginalTextSha256":body["textSha256"],"actualAntecedentClauseIndex":i,"actualOriginalAntecedentSpan":[a,b],"actualSourceRoleParticipant":part,"actualSourceClauseFactorDigest":digest("control.source-local-role-factor",row)?,"sourceRoots":[body["source"]],"actualBoundResultVariable":result_variable,"actualReferenceScopeOnly":true,"actualSourceFactNotAssumed":true});
   out.entry(key).or_insert(receipt);
  }
  if !out.is_empty(){return Ok(out);}
 }Ok(BTreeMap::new())
}
