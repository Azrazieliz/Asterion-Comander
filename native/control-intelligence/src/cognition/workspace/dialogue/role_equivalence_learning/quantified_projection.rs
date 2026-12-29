//! Exact variable-preserving semantic implications from independently
//! qualified explicit source role equivalence. A learned local correction
//! may support a particular reading, but cannot prove a universal law.
//! These rules exist solely inside the original read-only query closure.
use super::*;
#[derive(Clone,Default,Serialize,Deserialize)]
pub(in crate::cognition::workspace::dialogue) struct Agenda{
 pub complete:bool,index:usize,projection:Value,source_sense:Option<String>,source_inventory:Value,
 pub rules:BTreeMap<String,Rule>,pub receipts:BTreeMap<String,Value>,
 #[serde(default)] candidates:Vec<Value>,#[serde(default)] candidate_index:usize,
 #[serde(default)] projected:bool
}
fn flat(atom:&Atom)->bool{atom.predicate!="source_scoped_predication"&&atom.arguments.len()>=2&&atom.validate(false).is_ok()&&atom.arguments.iter().all(|v|v.is_string()||v.is_number()||v.is_boolean()||semantic::variable(v).is_some())}
pub(in crate::cognition::workspace::dialogue) fn relevant(s:&Interaction,demands:&[Atom])->bool{demands.iter().any(|a|flat(a)&&has_original_role_mapping(s,&a.predicate,a.arguments.len()))}
fn inventory(s:&Interaction,a:&Atom,memory:u64,c:&AtomicBool)->Result<Option<(String,Value)>,String>{
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/3);let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/3);
 let Some((ids,proof))=exact_predicate_inventory(s,a,&mut english,&mut foreign,c)?else{return Ok(None);};if ids.len()!=1{return Ok(None);}Ok(ids.into_iter().next().map(|id|(id,proof)))
}
fn vars(arity:usize)->Vec<Value>{(0..arity).map(|i|json!({"var":format!("source-quantified-role-{i}")})).collect()}
fn source_path_valid(path:&Value)->bool{path.as_array().is_some_and(|rows|!rows.is_empty()&&rows.iter().all(|r|r["sourceDisjointValidated"]==true&&r["actualIndependentlyPairedConceptTransition"].is_object()&&r["actualOwnerConfirmedCorrectionTransferEvidence"].is_null()))}
fn exact_target(q:&Atom,template:&Atom,candidate:&Value,rows:&[Value])->Result<Option<Atom>,String>{
 let a=decode::<Atom>(&candidate["atom"],"quantified role transfer candidate")?;
 if a==*template||a==template.opposite()||a.arguments.len()!=template.arguments.len()||!source_path_valid(&candidate["mappingPath"]){return Ok(None);}
 // Invariance must hold for the independent source role variables, before
 // applying any equality or repeated argument in the current request.
 let sig=key(&a);let competing=rows.iter().filter_map(|r|decode::<Atom>(r,"competing role transfer candidate").ok()).any(|other|key(&other)==sig&&other!=a);if competing{return Ok(None);}
 if rows.iter().filter_map(|r|decode::<Atom>(r,"competing role cycle").ok()).any(|other|other==template.opposite()){return Ok(None);}
 let mut mapped=q.clone();for edge in candidate["mappingPath"].as_array().into_iter().flatten(){let Some(next)=transformed(&mapped,&edge["mapping"])else{return Ok(None);};mapped=next;}
 if mapped.arguments.iter().flat_map(semantic::variables).collect::<BTreeSet<_>>()!=q.arguments.iter().flat_map(semantic::variables).collect::<BTreeSet<_>>()||mapped.validate(false).is_err(){return Ok(None);}
 Ok(Some(mapped))
}
impl Agenda{
 pub(in crate::cognition::workspace::dialogue) fn advance(&mut self,s:&Interaction,demands:&[Atom],grant:&Value,c:&AtomicBool)->Result<(u64,Value),String>{
  if self.complete{return Ok((0,Value::Null));}if self.index>demands.len()||self.candidate_index>self.candidates.len(){return Err("E_INTEGRITY: original quantified role inference cursor".into());}
  let maximum=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut used=0u64;
  while self.index<demands.len(){
   if used>=maximum||c.load(Ordering::Acquire){return Ok((used,json!({"kind":if c.load(Ordering::Acquire){"interrupted"}else{"renewable-work-grant"},"actualQuantifiedSemanticRoleAgendaRetained":true})));}let q=&demands[self.index];
   if !flat(q)||!has_original_role_mapping(s,&q.predicate,q.arguments.len()){self.index+=1;used+=1;continue;}
   let extent=crate::cognition::workspace::serialized_extent(self)?.saturating_mul(8);if extent>memory/2{return Ok((used,json!({"kind":"memory","minimumMemoryBytes":extent.saturating_mul(2)})));}
   let local_memory=memory.saturating_sub(extent);
   if self.source_sense.is_none(){
    let Some((sense,proof))=inventory(s,q,local_memory,c)?else{self.index+=1;used+=1;continue;};self.source_sense=Some(sense);self.source_inventory=proof;used+=1;continue;
   }
   let template=Atom{predicate:q.predicate.clone(),arguments:vars(q.arguments.len()),negative:q.negative};
   if !self.projected{
    let mut local=grant.clone();local["work"]=json!(maximum.saturating_sub(used));local["memoryBytes"]=json!(local_memory);
    let response=contextual_projection_with_sense(s,&template,q.predicate.split_once(':').map(|(lang,_)|lang).unwrap_or("en"),self.source_sense.clone(),&mut self.projection,&local,c)?;
    used=used.saturating_add(response["workThisGrant"].as_u64().unwrap_or(0));if response["state"]!="complete"{return Ok((used,response["blocker"].clone()));}
    self.candidates=response["actualSourceQualifiedConceptCandidates"].as_array().cloned().unwrap_or_default();self.candidates.push(json!({"actualCompetingRoleStatesOnly":response["candidates"]}));self.projected=true;used=used.saturating_add(1);continue;
   }
   if self.candidate_index+1>=self.candidates.len(){self.index+=1;self.candidate_index=0;self.candidates.clear();self.projected=false;self.source_sense=None;self.source_inventory=Value::Null;self.projection=Value::Null;continue;}
   let row=&self.candidates[self.candidate_index];used+=1;
   let competing=self.candidates.last().and_then(|r|r["actualCompetingRoleStatesOnly"].as_array()).map(Vec::as_slice).unwrap_or(&[]).iter().map(|r|r["atom"].clone()).collect::<Vec<_>>();
   let Some(mapped)=exact_target(q,&template,row,&competing)?else{self.candidate_index+=1;continue;};
   let Some((sense,target_inventory))=inventory(s,&mapped,local_memory,c)?else{self.candidate_index+=1;continue;};self.candidate_index+=1;if row["actualTargetQualifiedConcept"].as_str()!=Some(sense.as_str()){continue;}
   let roots=path_roots(&row["mappingPath"]);if roots.len()<3{continue;}
   // Both directions use the actual independently qualified source
   // equivalence and exact independent original lexical concepts. The
   // arbitrary members remain variables, never fabricated examples.
   for (premise,conclusion) in [(&mapped,q),(q,&mapped)]{
    let id=digest("control.local-quantified-qualified-role-implication",&json!([premise,conclusion,roots,row["mappingPath"]]))?;
    if self.rules.contains_key(&id){continue;}
    let rule=Rule{id:id.clone(),premises:vec![premise.clone()],conclusion:conclusion.clone(),sources:roots.iter().cloned().collect(),epistemic:Epistemic::Acquired};
    self.receipts.insert(id.clone(),json!({"actualOriginalQuantifiedRoleDemand":q,"actualIndependentSourceRoleTemplate":template,"actualExactOtherRoleMeaning":mapped,"actualOriginalSourceConceptInventory":self.source_inventory,"actualOriginalTargetConceptInventory":target_inventory,"actualOriginalRolePermutationProof":row,"actualScopedVariableIdentityPreserved":true,"actualExplicitSourceEquivalenceOnly":true,"actualReadOnlyLocalInferenceRule":rule,"worldFactsAsserted":false,"actualNoUniversalLawFromCorrectionExamples":true}));self.rules.insert(id,rule);
   }
  }
  self.complete=true;Ok((used,Value::Null))
 }
}

/// Replay the already selected variable-role path against its surviving
/// independently admitted mapping records and the exact lexical senses;
/// no graph-wide alternative search or newly generated world fact.
pub(in crate::cognition::workspace::dialogue) fn validate_rule(s:&Interaction,rule:&Rule,receipt:&Value,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if receipt["actualReadOnlyLocalInferenceRule"]!=json!(rule)||receipt["worldFactsAsserted"]!=false||receipt["actualScopedVariableIdentityPreserved"]!=true||receipt["actualExplicitSourceEquivalenceOnly"]!=true||rule.epistemic!=Epistemic::Acquired{return Ok(false);}
 let q=decode::<Atom>(&receipt["actualOriginalQuantifiedRoleDemand"],"original quantified role rule demand")?;let template=decode::<Atom>(&receipt["actualIndependentSourceRoleTemplate"],"actual original role template")?;let mapped=decode::<Atom>(&receipt["actualExactOtherRoleMeaning"],"original transferred variable role")?;let row=&receipt["actualOriginalRolePermutationProof"];let path=&row["mappingPath"];let target=decode::<Atom>(&row["atom"],"actual independent template role result")?;
 if template!=(Atom{predicate:q.predicate.clone(),arguments:vars(q.arguments.len()),negative:q.negative})||!source_path_valid(path)||!mapping_path_still_admitted(s,path)||!replays_mapping_path(&template,&target,path)||row["actualFiniteSemanticStateClosureComplete"]!=true{return Ok(false);}
 let mut replay=q.clone();for edge in path.as_array().into_iter().flatten(){let Some(next)=transformed(&replay,&edge["mapping"])else{return Ok(false);};replay=next;}if replay!=mapped{return Ok(false);}
 let roots=path_roots(path);if roots.len()<3||rule.sources!=roots.iter().cloned().collect::<Vec<_>>(){return Ok(false);}let [premise]=rule.premises.as_slice()else{return Ok(false);};if !(premise==&q&&rule.conclusion==mapped||premise==&mapped&&rule.conclusion==q)||rule.id!=digest("control.local-quantified-qualified-role-implication",&json!([premise,rule.conclusion,roots,path]))?{return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let Some((source,source_evidence))=inventory(s,&q,memory,c)?else{return Ok(false);};let Some((target,target_evidence))=inventory(s,&mapped,memory,c)?else{return Ok(false);};
 Ok(source_evidence==receipt["actualOriginalSourceConceptInventory"]&&target_evidence==receipt["actualOriginalTargetConceptInventory"]&&path.as_array().and_then(|v|v.first()).is_some_and(|r|r["actualSourceSenseConstraint"].is_null()||r["actualSourceSenseConstraint"]==source)&&row["actualTargetQualifiedConcept"]==target)
}
