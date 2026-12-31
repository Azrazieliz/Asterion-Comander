//! Shared original-source operation grounding. A subsystem supplies the
//! concepts of its actual executable operations, never anticipated sentence
//! patterns or correct answers. Original acquired dependency roles and exact
//! lexical source concepts produce competing scoped operation readings. The
//! lexical work frontier is renewable and source-bound.
use super::{hash,Result,StructureModel};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
use std::{cell::RefCell,rc::Rc};
type OriginalSenseDomain=BTreeMap<String,BTreeSet<String>>;
#[derive(Default)]
struct DomainMemo{depth:usize,budget:u64,extent:u64,age:u64,rows:BTreeMap<String,(Rc<OriginalSenseDomain>,u64,u64)>}
thread_local!{static DOMAINS:RefCell<DomainMemo>=RefCell::new(DomainMemo::default());}
/// A native original objective may consult several computations described
/// by different operation ontologies. Their dictionary sense inventory is
/// the same original lexical acquisition, not a set of independently
/// selected meanings. Share it only within the actual request lifetime.
pub struct RequestDomainScope;
pub fn request_domain_scope(memory:u64)->RequestDomainScope{
    DOMAINS.with(|cell|{let mut m=cell.borrow_mut();if m.depth==0{*m=DomainMemo{depth:1,budget:memory/32,..DomainMemo::default()};}else{m.depth+=1;m.budget=m.budget.min(memory/32);}});
    RequestDomainScope
}
impl Drop for RequestDomainScope{fn drop(&mut self){DOMAINS.with(|cell|{let mut m=cell.borrow_mut();m.depth=m.depth.saturating_sub(1);if m.depth==0{*m=DomainMemo::default();}});}}
fn memoized_domain(key:&str)->Option<Rc<OriginalSenseDomain>>{
 DOMAINS.with(|cell|{let mut m=cell.borrow_mut();if m.depth==0{return None;}m.age=m.age.saturating_add(1);let age=m.age;let row=m.rows.get_mut(key)?;row.2=age;Some(row.0.clone())})
}
fn store_domain(key:String,domain:Rc<OriginalSenseDomain>){
 DOMAINS.with(|cell|{let mut m=cell.borrow_mut();if m.depth==0{return;}
    let extent=domain.iter().map(|(sense,forms)|128u64.saturating_add(sense.len()as u64).saturating_add(forms.iter().map(|s|s.len()as u64+64).fold(0u64,u64::saturating_add))).fold(key.len()as u64+128,u64::saturating_add).saturating_mul(2);
    if extent>m.budget{return;}
    while m.extent.saturating_add(extent)>m.budget{let Some(old)=m.rows.iter().min_by_key(|(_,r)|r.2).map(|(k,_)|k.clone())else{return;};if let Some(row)=m.rows.remove(&old){m.extent=m.extent.saturating_sub(row.1);}}
    m.age=m.age.saturating_add(1);let age=m.age;m.extent=m.extent.saturating_add(extent);m.rows.insert(key,(domain,extent,age));
 });
}


const SCHEMA:&str="asterion.control.original-source-operation-grounding/3";
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Anchor{operation:String,lemma:String,pos:String,role:String,senses:BTreeSet<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct SourceRole{role:String,original_span:[usize;2],original_role_scope:[usize;2],text:String,pos:String,source_token_id:Option<u64>,source_attachment:String}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Scope{original_clause_id:Value,original_predicate:String,predicate_span:Value,original_scope:Value,roles:Vec<SourceRole>,directive:bool,negative:bool}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct ConceptPath{original_sense:String,current:String,edges:Vec<Value>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct Hierarchy{pending:VecDeque<ConceptPath>,visited:BTreeSet<(String,String)>,original_lemma_witnesses:BTreeMap<String,BTreeSet<String>>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct State{schema:String,input_pin:String,anchors:Vec<Anchor>,anchor_at:usize,scopes:Vec<Scope>,clause_at:usize,role_at:usize,pending_role_records:Option<Vec<Value>>,pending_role_at:usize,pending_hierarchy:Option<Hierarchy>,current:Vec<Value>,receipts:Vec<Value>,total_work:u64}
fn pin(v:&Value)->String{hash(v.to_string().as_bytes())}
fn extent<T:Serialize>(v:&T)->Result<u64>{struct Sink(u64);impl std::io::Write for Sink{fn write(&mut self,buf:&[u8])->std::io::Result<usize>{self.0=self.0.checked_add(buf.len()as u64).ok_or_else(||std::io::Error::other("operation scope extent"))?;Ok(buf.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}let mut r=Sink(0);serde_json::to_writer(&mut r,v).map_err(|e|e.to_string())?;Ok(r.0)}
fn lexical_pos(pos:&str)->Option<&'static str>{match pos{"VERB"|"AUX"|"v"=>Some("v"),"NOUN"|"PROPN"|"n"=>Some("n"),"ADJ"|"a"|"s"=>Some("a"),"ADV"|"r"=>Some("r"),_=>None}}
fn span(v:&Value)->Option<[usize;2]>{Some([usize::try_from(v[0].as_u64()?).ok()?,usize::try_from(v[1].as_u64()?).ok()?])}
fn exact_roles(original:&str,tokens:&[Value],value:&Value,role:&str)->Vec<SourceRole>{
 let Some(sp)=span(&value["originalSpan"])else{return vec![];};let Some(text)=original.get(sp[0]..sp[1])else{return vec![];};
 if value.get("originalText").is_some_and(|v|v!=text){return vec![];}
 // Multi-token arguments are one original role, not a string that must
 // equal an individual token. Recover exact syntactic heads whose parent
 // lies beyond the original role scope; ambiguous structural heads remain
 // separate source candidates with the same original role identity.
 let contained=tokens.iter().filter(|t|span(&t["originalSpan"]).is_some_and(|p|p[0]>=sp[0]&&p[1]<=sp[1])).collect::<Vec<_>>();
 let ids=contained.iter().filter_map(|t|t["tokenId"].as_u64()).collect::<BTreeSet<_>>();
 let exact=contained.iter().filter(|t|span(&t["originalSpan"])==Some(sp)).copied().collect::<Vec<_>>();
 let mut heads=if exact.is_empty(){contained.iter().filter(|t|t["predictedParent"].as_u64().is_none_or(|id|!ids.contains(&id))).copied().collect::<Vec<_>>()}else{exact};
 if heads.is_empty(){return vec![];}
 let direct=heads.len()==1&&span(&heads[0]["originalSpan"])==Some(sp);
 let attachment=if direct{"exact-original-role-token"}else if heads.len()==1{"original-structural-role-head"}else{"competing-original-structural-role-head"};
 heads.sort_by_key(|t|span(&t["originalSpan"]));heads.into_iter().filter_map(|t|{
  let p=span(&t["originalSpan"])?;let raw=original.get(p[0]..p[1])?;
  if t["originalText"]!=raw{return None;}
  let pos=t["partOfSpeech"].as_str().and_then(lexical_pos)?;
  Some(SourceRole{role:role.to_owned(),original_span:p,original_role_scope:sp,text:raw.into(),pos:pos.into(),source_token_id:t["tokenId"].as_u64(),source_attachment:attachment.into()})
 }).collect()
}
fn compile(source:&str,contract:&Value,ontology:&Value,model:&StructureModel)->Result<(Vec<Anchor>,Vec<Scope>)>{
 if contract["originalSha256"]!=hash(source.as_bytes())||contract["sourceStructureRevision"]!=model.revision{return Err("E_REVISION: original acquired operation source scope changed".into());}
 let mut anchors=Vec::new();let mut seen=BTreeSet::new();
 for op in ontology.as_array().ok_or("E_TYPE: actual native operation ontology")?{
  let id=op["operationId"].as_str().filter(|v|!v.is_empty()).ok_or("E_TYPE: operation identity")?;
  for row in op["anchorConcepts"].as_array().ok_or("E_TYPE: native operation concept anchors")?{
   let lemma=row["lemma"].as_str().filter(|v|!v.trim().is_empty()).ok_or("E_TYPE: operation lexical concept")?.to_lowercase();
   let pos=row["partOfSpeech"].as_str().and_then(lexical_pos).ok_or("E_TYPE: operation lexical concept POS")?;
   let role=row["sourceRole"].as_str().unwrap_or("any");if !matches!(role,"predicate"|"argument"|"modifier"|"any"){return Err("E_TYPE: native operation anchor role scope".into());}
   if seen.insert((id.to_owned(),lemma.clone(),pos.to_owned(),role.to_owned())){anchors.push(Anchor{operation:id.into(),lemma,pos:pos.into(),role:role.into(),senses:BTreeSet::new()});}
  }
 }
 if anchors.is_empty(){return Err("E_TYPE: native operation concepts absent".into());}
 let tokens=contract["sourceTokens"].as_array().ok_or("E_TYPE: acquired original tokens")?;let mut scopes=Vec::new();
 for clause in contract["candidateObligations"].as_array().ok_or("E_TYPE: acquired original clause obligations")?{
  let p=span(&clause["predicateSpan"]).ok_or("E_EVIDENCE: original predicate byte span")?;let raw=source.get(p[0]..p[1]).ok_or("E_EVIDENCE: original predicate bytes")?;
  if clause["originalPredicate"]!=raw{return Err("E_EVIDENCE: acquired original predicate bytes differ".into());}
  let mut roles=exact_roles(source,tokens,&json!({"originalSpan":p,"originalText":raw}),"predicate");
  // The actual original byte span/token remains exact. A source-read-only
  // competing native interpretation can use its alternative POS for lexical
  // semantic acquisition; execution selection never receives this row.
  if clause["actualReadOnlyCompetingSourceRequestHypothesis"]==true&&clause["alternativePredicatePartOfSpeech"]=="VERB"&&clause["actualIndependentActionAuthorityEstablished"]==false{
   for role in &mut roles{if role.original_span==p&&role.original_role_scope==p&&role.text==raw{role.pos="v".into();}}
  }
  for row in clause["originalArgumentRoles"].as_array().into_iter().flatten(){roles.extend(exact_roles(source,tokens,row,row["role"].as_str().unwrap_or("argument")));}
  for row in clause["attachedModifierHypotheses"].as_array().into_iter().flatten(){roles.extend(exact_roles(source,tokens,&row["token"],"modifier"));}
  roles.sort_by_key(|r|(r.original_role_scope,r.original_span,r.role.clone()));roles.dedup_by(|a,b|a.original_role_scope==b.original_role_scope&&a.original_span==b.original_span&&a.role==b.role);
  let mut exact_scope=clause.clone();let scope_spans=clause["sourceSpans"].as_array().into_iter().flatten().filter_map(span).collect::<BTreeSet<_>>();
  exact_scope["actualOriginalScopedQuantityRoleCandidates"]=json!(contract["actualOriginalScopedQuantityCandidates"]["actualOriginalQuantityRoleCandidates"].as_array().into_iter().flatten().filter(|row|span(&row["actualOriginalTargetRole"]["actualOriginalTargetRoleSpan"]).is_some_and(|p|scope_spans.contains(&p)||roles.iter().any(|r|r.original_span==p||r.original_role_scope==p))).collect::<Vec<_>>());
  scopes.push(Scope{original_clause_id:clause["clauseId"].clone(),original_predicate:raw.into(),predicate_span:clause["predicateSpan"].clone(),original_scope:exact_scope,roles,directive:clause["directiveMorphology"]==true,negative:clause["negativeDirectiveSignal"]==true});
 }Ok((anchors,scopes))
}
fn compatible(anchor:&Anchor,source:&SourceRole)->bool{match anchor.role.as_str(){"predicate"=>source.role=="predicate","modifier"=>source.role=="modifier","argument"=>!matches!(source.role.as_str(),"predicate"|"modifier"),_=>true}}
fn native_source_form(model:&StructureModel,raw:&str)->BTreeSet<String>{let mut forms=BTreeSet::from([raw.to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(raw));}forms}
fn sense_candidates(model:&StructureModel,source:&SourceRole,english:&mut crate::lexical_knowledge::Bank,foreign:&mut crate::interlingual_bank::Bank,c:&AtomicBool)->Result<Rc<OriginalSenseDomain>>{
 let forms=native_source_form(model,&source.text);
 let key=pin(&json!(["original-source-role-domain",model.language,model.revision,source.text,source.pos,forms,crate::lexical_knowledge::ORIGINAL_SHA256]));
 if let Some(domain)=memoized_domain(&key){return Ok(domain);}
 let mut senses=BTreeMap::<String,BTreeSet<String>>::new();for form in forms{
  if model.language=="en"{for id in english.original_candidates(&form,&source.pos,c)?.into_keys(){senses.entry(id).or_default().insert(form.clone());}}
  else{for row in foreign.english_senses(&model.language,&form,Some(&source.pos),c)?{if let Some(id)=row["englishSourceSynset"].as_str(){senses.entry(id.into()).or_default().insert(form.clone());}}}
 }
 let domain=Rc::new(senses);store_domain(key,domain.clone());Ok(domain)
}
fn original_anchor_domain(lemma:&str,pos:&str,english:&mut crate::lexical_knowledge::Bank,c:&AtomicBool)->Result<BTreeSet<String>>{
 let key=pin(&json!(["original-native-operation-anchor-domain",lemma,pos,crate::lexical_knowledge::ORIGINAL_SHA256]));
 if let Some(domain)=memoized_domain(&key){return Ok(domain.keys().cloned().collect());}
 let rows=english.original_candidates(lemma,pos,c)?;let ids=rows.into_keys().collect::<BTreeSet<_>>();
 let domain=Rc::new(ids.iter().map(|id|(id.clone(),BTreeSet::from([lemma.to_owned()]))).collect());store_domain(key,domain);Ok(ids)
}
fn scope_receipt(scope:&Scope,rows:Vec<Value>)->Value{
 let mut grouped=BTreeMap::<String,Vec<Value>>::new();for row in rows{if let Some(id)=row["operationId"].as_str(){grouped.entry(id.into()).or_default().push(row);}}
 // Compare actual role support within this original source scope.
 // A long definition or many synonymous anchors may not outvote a
 // competing reading: identical source-span/sense evidence is one unit.
 let mut profile=BTreeMap::<String,(BTreeSet<[usize;2]>,BTreeSet<[usize;2]>,BTreeSet<[usize;2]>)>::new();
 for (id,witnesses) in &grouped{
  let mut predicates=BTreeSet::new();let mut arguments=BTreeSet::new();let mut direct=BTreeSet::new();
  for w in witnesses{
   let Some(p)=span(&w["actualOriginalRoleScopeSpan"]).or_else(||span(&w["actualOriginalRoleSpan"]))else{continue;};
   let shared=w["sharedOriginalLexicalConceptIds"].as_array().is_some_and(|v|!v.is_empty());
   if shared&&w["actualSourceRole"]=="predicate"{predicates.insert(p);}
   if shared&&w["actualSourceRole"]!="predicate"&&w["actualSourceRole"]!="modifier"{arguments.insert(p);}
   if shared&&w["uniqueOriginalSourceSense"]==true{direct.insert(p);}
  }
  profile.insert(id.clone(),(predicates,arguments,direct));
 }
 let dominates=|a:&(BTreeSet<[usize;2]>,BTreeSet<[usize;2]>,BTreeSet<[usize;2]>),b:&(BTreeSet<[usize;2]>,BTreeSet<[usize;2]>,BTreeSet<[usize;2]>)|a.0.is_superset(&b.0)&&a.1.is_superset(&b.1)&&a.2.is_superset(&b.2)&&a!=b;
 let undominated=profile.iter().filter(|(id,p)|!profile.iter().any(|(other,q)|other!=*id&&dominates(q,p))).map(|(id,_)|id.clone()).collect::<Vec<_>>();
 let predicate_operations=grouped.iter().filter(|(_,r)|r.iter().any(|v|v["actualSourceRole"]=="predicate"&&(v["exactSourceConceptLabel"]==true||v["uniqueOriginalSourceSense"]==true))).map(|(id,_)|id.clone()).collect::<Vec<_>>();
 let selected=if predicate_operations.len()==1{Some(predicate_operations[0].clone())}else{None};
 let scoped_candidate=if undominated.len()==1&&profile.get(&undominated[0]).is_some_and(|p|!p.0.is_empty()&&(!p.1.is_empty()||!p.2.is_empty())){Some(undominated[0].clone())}else{None};
 // An information request may have a generic matrix verb and an operation-
 // bearing object phrase. Only the exact source-reconciled read-only scope
 // may contribute this alternative; it is never executable action authority.
 let argument_candidate=if selected.is_none()&&scope.directive&&!scope.negative&&scope.original_scope["actualReadOnlyCompositionalArgumentOperationCandidate"]==true&&scope.original_scope["actualIndependentActionAuthorityEstablished"]==false&&undominated.len()==1{
  let id=&undominated[0];grouped[id].iter().any(|w|w["actualSourceRole"].as_str().is_some_and(|r|matches!(r,"obj"|"object"|"iobj"|"obl:arg"))&&w["actualOriginalRoleAttachment"]!="competing-original-structural-role-head"&&w["exactSourceConceptLabel"]==true&&w["sharedOriginalLexicalConceptIds"].as_array().is_some_and(|v|!v.is_empty())&&!grouped.iter().filter(|(other,_)|*other!=id).any(|(_,rows)|rows.iter().any(|x|x["actualOriginalRoleSpan"]==w["actualOriginalRoleSpan"]&&x["sharedOriginalLexicalConceptIds"].as_array().is_some_and(|v|!v.is_empty())))).then(||id.clone())
 }else{None};
 let options=grouped.into_iter().map(|(id,witnesses)|{
  let(p,a,d)=&profile[&id];
  json!({"operationId":id,"originalAcquiredRoleWitnesses":witnesses,"distinctOriginalPredicateRoleSpans":p,"distinctOriginalArgumentRoleSpans":a,"independentlyUnambiguousOriginalRoleSpans":d,"dominatedByCompetingSourceScopeReadings":profile.iter().filter(|(other,q)|*other!=&id&&dominates(q,&profile[&id])).map(|(other,_)|other).collect::<Vec<_>>(),"actualIndependentOutcomeEvidenceRequired":true})
 }).collect::<Vec<_>>();
 // Preserve exact original quantity/polarity/scope signals with their
 // existing structural attachment, including signals outside the lexical
 // inventory. They are semantic obligations, not successful execution.
 let modifiers=scope.original_scope["attachedModifierHypotheses"].as_array().into_iter().flatten().map(|r|json!({"actualOriginalToken":r["token"],"originalNegativePolaritySignal":r["negativePolaritySignal"],"originalQuantitySignal":r["quantitySignal"],"originalLiteralInteger":r["literalInteger"],"originalScopeOrAttachmentSignal":r["scopeOrAttachmentSignal"],"actualModifierScopeInterpreted":false})).collect::<Vec<_>>();
 json!({"originalClauseId":scope.original_clause_id,"originalPredicate":scope.original_predicate,"originalPredicateSpan":scope.predicate_span,"actualOriginalScope":scope.original_scope,"actualOriginalDirectiveMorphology":scope.directive,"actualOriginalNegativeDirective":scope.negative,"actualOriginalModifierObligations":modifiers,"actualOriginalScopedQuantityRoleCandidates":scope.original_scope["actualOriginalScopedQuantityRoleCandidates"],"actualSourceRoleCount":scope.roles.len(),"candidateOperations":options,"uniquePredicateOperationReading":selected,"competingPredicateOperationReadings":predicate_operations,"actualNonDominatedOriginalScopeOperationReadings":undominated,"actualUniqueJointSourceScopeCandidate":scoped_candidate,"actualQualifiedReadOnlyArgumentOperationCandidate":argument_candidate,"actualReadOnlyArgumentOperationDoesNotAuthorizeEffects":true,"originalFullMeaningEstablished":false,"actualUnresolvedOperationScope":selected.is_none()&&scoped_candidate.is_none()&&argument_candidate.is_none(),"effectAuthorityGranted":false})
}
/// Reify an independently grounded original read request as a productive
/// operation-and-role representation. The observation answers its source
/// variables later. This does not claim that a parse failure was a success,
/// that any role value has been observed, or that effects were authorized.
pub fn compositional_read_only_operation_meaning(original:&str,source_span:[usize;2],scope:&Value,operation:&Value,contract:&Value)->Option<Value>{
 if contract["originalSha256"]!=hash(original.as_bytes())||contract["originalObjective"]!=original||scope["actualOriginalNegativeDirective"]==true||scope["actualUnresolvedOperationScope"]==true{return None;}
 let raw=original.get(source_span[0]..source_span[1])?;let r=&scope["actualOriginalScope"];let pred=span(&scope["originalPredicateSpan"])?;let mut spans=r["sourceSpans"].as_array()?.iter().filter_map(span).collect::<Vec<_>>();spans.push(pred);if [spans.iter().map(|x|x[0]).min()?,spans.iter().map(|x|x[1]).max()?]!=source_span{return None;}
 let force=super::discourse::original_clause_request_force(contract,r);if scope["actualOriginalDirectiveMorphology"]!=true&&force["actualPositiveOriginalRequestForceCandidate"]!=true{return None;}
 let id=operation["operationId"].as_str()?;if ![&scope["uniquePredicateOperationReading"],&scope["actualUniqueJointSourceScopeCandidate"],&scope["actualQualifiedReadOnlyArgumentOperationCandidate"]].iter().any(|v|v.as_str()==Some(id)){return None;}
 if scope["candidateOperations"].as_array().is_none_or(|rows|!rows.contains(operation)){return None;}
 let witnesses=operation["originalAcquiredRoleWitnesses"].as_array()?;if witnesses.is_empty()||!witnesses.iter().any(|w|w["sharedOriginalLexicalConceptIds"].as_array().is_some_and(|v|!v.is_empty())&&w["actualOriginalRoleAttachment"]!="competing-original-structural-role-head"){return None;}
 for w in witnesses{let p=span(&w["actualOriginalRoleSpan"])?;if p[0]<source_span[0]||p[1]>source_span[1]||original.get(p[0]..p[1])!=w["actualOriginalRoleText"].as_str()||w["answerEvidenceUsedToSelectMeaning"]!=false{return None;}}
 let roles=r["originalArgumentRoles"].as_array()?;for role in roles{let p=span(&role["originalSpan"])?;if p[0]<source_span[0]||p[1]>source_span[1]||original.get(p[0]..p[1])!=role["originalText"].as_str(){return None;}}
 Some(json!({"schema":"asterion.control.compositional-original-read-only-operation-meaning/1","act":"source-read-only-operation","actualOriginalClauseSpan":source_span,"actualOriginalClauseSha256":hash(raw.as_bytes()),"actualOriginalRequestedNativeOperation":id,"actualOriginalRequestForceWitness":force,"actualOriginalSemanticOperationScopeSha256":hash(&serde_json::to_vec(scope).ok()?),"actualOriginalAcquiredOperationRoleWitnesses":witnesses.iter().map(|w|json!({"actualOriginalRoleSpan":w["actualOriginalRoleSpan"],"actualOriginalRoleText":w["actualOriginalRoleText"],"actualSourceRole":w["actualSourceRole"],"actualOriginalRoleAttachment":w["actualOriginalRoleAttachment"],"actualSharedOriginalLexicalConceptIds":w["sharedOriginalLexicalConceptIds"],"actualNativeOntologyConcept":w["nativeOntologyConcept"]})).collect::<Vec<_>>(),"actualOriginalAcquiredArgumentRoles":roles,"actualOriginalModifierObligations":scope["actualOriginalModifierObligations"],"actualOriginalScopeAlternativeNotErased":true,"actualTypedOriginalRequestedOperationMeaning":true,"actualUnobservedOperandValuesNotAssumed":true,"actualSourceResultStillRequired":true,"externalEffectsAuthorized":false}))
}
/// Acquire actual semantic operation-role correspondences from an exact
/// original source contract. Callers may renew the returned checkpoint to
/// finish the same lexical acquisition. No answer, candidate output, or
/// expected result is an input to this process.
pub fn acquire(model:&StructureModel,original:&str,contract:&Value,ontology:&Value,checkpoint:Option<&Value>,work:u64,memory:u64,c:&AtomicBool)->Result<Value>{
 let input_pin=pin(&json!([model.language,model.revision,hash(original.as_bytes()),contract,ontology,crate::lexical_knowledge::ORIGINAL_SHA256]));
 let mut state=if let Some(cp)=checkpoint{
  if cp["digest"]!=pin(&cp["state"]){return Err("E_INTEGRITY: original operation grounding checkpoint identity".into());}
  let row:State=serde_json::from_value(cp["state"].clone()).map_err(|e|e.to_string())?;
  if row.schema!=SCHEMA||row.input_pin!=input_pin||row.anchor_at>row.anchors.len()||row.clause_at>row.scopes.len()||row.receipts.len()!=row.clause_at||row.scopes.get(row.clause_at).is_some_and(|scope|row.role_at>scope.roles.len())||row.pending_role_records.as_ref().map_or(row.pending_role_at!=0,|v|row.pending_role_at>v.len()){return Err("E_REVISION: original operation grounding checkpoint scope changed".into());}row
 }else{let(anchors,scopes)=compile(original,contract,ontology,model)?;State{schema:SCHEMA.into(),input_pin,anchors,anchor_at:0,scopes,clause_at:0,role_at:0,pending_role_records:None,pending_role_at:0,pending_hierarchy:None,current:vec![],receipts:vec![],total_work:0}};
 let mut blocked=Value::Null;let mut remaining=work;
 // The actual lexical record reader can stream a single source record.
 // Reserving the largest entire lexicon shard three times would reject
 // ordinary requests despite their small independent source footprints.
 let retained_extent=extent(&state)?.saturating_mul(8);
 let available=memory.saturating_sub(retained_extent);
 let active_bank_memory=if model.language=="en"{available/2}else{available/3};
 if retained_extent>=memory{blocked=json!({"kind":"memory","minimumMemoryBytes":retained_extent.saturating_add(1),"originalOperationScopeRetained":true});}
 let mut english=crate::lexical_knowledge::Bank::new(active_bank_memory);
 let mut foreign=crate::interlingual_bank::Bank::new(if model.language=="en"{0}else{active_bank_memory});
 while blocked.is_null()&&remaining>0&&state.anchor_at<state.anchors.len()&&!c.load(Ordering::Acquire){
  let anchor=&mut state.anchors[state.anchor_at];
  match original_anchor_domain(&anchor.lemma,&anchor.pos,&mut english,c){
   Ok(rows)=>{anchor.senses=rows;state.anchor_at+=1;remaining-=1;},
   Err(error)if error.starts_with("E_RESOURCE")=>{blocked=json!({"kind":"memory","actualSourceRecordBlocker":error,"originalOperationScopeRetained":true});break;},
   Err(error)if error.starts_with("E_CANCELLED")=>{blocked=json!({"kind":"interrupted","originalOperationScopeRetained":true});break;},
   Err(error)=>return Err(error),
  }
 }
 let mut index=BTreeMap::<String,Vec<usize>>::new();let mut labels=BTreeMap::<(String,String),Vec<usize>>::new();
 if state.anchor_at==state.anchors.len(){for(i,a)in state.anchors.iter().enumerate(){for id in &a.senses{index.entry(id.clone()).or_default().push(i);}labels.entry((a.lemma.clone(),a.pos.clone())).or_default().push(i);}}
 while blocked.is_null()&&state.anchor_at==state.anchors.len()&&state.clause_at<state.scopes.len()&&remaining>0&&!c.load(Ordering::Acquire){
  let clause=&state.scopes[state.clause_at];
  if state.role_at==clause.roles.len(){let rows=std::mem::take(&mut state.current);state.receipts.push(scope_receipt(clause,rows));state.clause_at+=1;state.role_at=0;remaining-=1;continue;}
  if let Some(records)=&state.pending_role_records{
   if state.pending_role_at==records.len(){state.pending_role_records=None;state.pending_role_at=0;if state.pending_hierarchy.is_none(){state.role_at+=1;}continue;}
   state.current.push(records[state.pending_role_at].clone());state.pending_role_at+=1;remaining-=1;continue;
  }
  let original_role=&clause.roles[state.role_at];
  // When no exact operation concept establishes a lexical reading, an
  // original lexical hierarchy may connect an unfamiliar, more specific
  // concept to a general actual native operation. Follow exact source
  // edges rather than spelling, guessed synonymy, or target answers.
  if let Some(frontier)=&state.pending_hierarchy{
   let Some(path)=frontier.pending.front().cloned()else{state.pending_hierarchy=None;state.role_at+=1;continue;};
   let source=match english.original_concept(&path.current,c){
    Ok(v)=>v,
    Err(error)if error.starts_with("E_RESOURCE")=>{blocked=json!({"kind":"memory","actualSourceRecordBlocker":error,"originalOperationScopeRetained":true});break;},
    Err(error)if error.starts_with("E_CANCELLED")=>{blocked=json!({"kind":"interrupted","originalOperationScopeRetained":true});break;},
    Err(error)=>return Err(error),
   };
   let mut records=Vec::new();
   if !path.edges.is_empty(){for &i in index.get(&path.current).into_iter().flatten(){let anchor=&state.anchors[i];if !compatible(anchor,original_role){continue;}
    records.push(json!({"operationId":anchor.operation,"nativeOntologyConcept":anchor.lemma,"nativeOntologyPartOfSpeech":anchor.pos,"actualSourceRole":original_role.role,"actualOriginalRoleSpan":original_role.original_span,"actualOriginalRoleScopeSpan":original_role.original_role_scope,"actualOriginalRoleAttachment":original_role.source_attachment,"actualOriginalRoleText":original_role.text,"actualOriginalTokenId":original_role.source_token_id,"sourceLanguage":model.language,"exactSourceConceptLabel":false,"sharedOriginalLexicalConceptIds":[],"actualOriginalSourceLemmaWitnesses":frontier.original_lemma_witnesses.get(&path.original_sense),"uniqueOriginalSourceSense":false,"actualOriginalSpecificLexicalConcept":path.original_sense,"actualOriginalGeneralOperationConcept":path.current,"actualOriginalLexicalHierarchyPath":path.edges,"originalLexicalSourceRoot":crate::lexical_knowledge::SOURCE_ROOT,"conditionalTaxonomicOperationCandidateOnly":true,"answerEvidenceUsedToSelectMeaning":false}));
   }}
   let mut next=Vec::<ConceptPath>::new();
   if let Some(source)=source{let exact=&source["originalSynset"];if matches!(exact["partOfSpeech"].as_str(),Some("n"|"v")){for kind in ["hypernym","instance_hypernym"]{
    for target in exact[kind].as_array().into_iter().flatten().filter_map(Value::as_str){let key=(path.original_sense.clone(),target.to_owned());if frontier.visited.contains(&key)||next.iter().any(|r|r.current==target){continue;}
     let mut edges=path.edges.clone();edges.push(json!({"originalFromSourceConcept":path.current,"originalToSourceConcept":target,"actualOriginalLexicalRelationship":kind,"originalLexicalSourceFileSha256":source["originalSynsetFileSha256"],"originalSourceRoot":source["sourceRoot"]}));next.push(ConceptPath{original_sense:path.original_sense.clone(),current:target.into(),edges});
    }
   }}}
   let required=extent(&state)?.saturating_mul(8).saturating_add(extent(&next)?.saturating_mul(8)).saturating_add(extent(&records)?.saturating_mul(8)).saturating_add(active_bank_memory.saturating_mul(if model.language=="en"{1}else{2}));
   if required>memory{blocked=json!({"kind":"memory","minimumMemoryBytes":required,"originalOperationScopeRetained":true});break;}
   let frontier=state.pending_hierarchy.as_mut().unwrap();frontier.pending.pop_front();for p in next{frontier.visited.insert((p.original_sense.clone(),p.current.clone()));frontier.pending.push_back(p);}
   remaining-=1;if !records.is_empty(){state.pending_role_records=Some(records);state.pending_role_at=0;}continue;
  }
  let senses=match sense_candidates(model,original_role,&mut english,&mut foreign,c){
   Ok(rows)=>rows,
   Err(error)if error.starts_with("E_RESOURCE")=>{blocked=json!({"kind":"memory","actualSourceRecordBlocker":error,"originalOperationScopeRetained":true});break;},
   Err(error)if error.starts_with("E_CANCELLED")=>{blocked=json!({"kind":"interrupted","originalOperationScopeRetained":true});break;},
   Err(error)=>return Err(error),
  };
  let mut matched=BTreeMap::<usize,BTreeSet<String>>::new();for sense in senses.keys(){if let Some(ids)=index.get(sense){for &i in ids{if compatible(&state.anchors[i],original_role){matched.entry(i).or_default().insert(sense.clone());}}}}
  let mut exact=BTreeSet::new();if model.language=="en"{for form in native_source_form(model,&original_role.text){if let Some(rows)=labels.get(&(form,original_role.pos.clone())){for &i in rows{if compatible(&state.anchors[i],original_role){matched.entry(i).or_default();exact.insert(i);}}}}}
  let mut records=Vec::new();
  for(i,shared)in matched{let a=&state.anchors[i];let source_forms=shared.iter().flat_map(|id|senses[id].iter().cloned()).collect::<BTreeSet<_>>();
   records.push(json!({"operationId":a.operation,"nativeOntologyConcept":a.lemma,"nativeOntologyPartOfSpeech":a.pos,"actualSourceRole":original_role.role,"actualOriginalRoleSpan":original_role.original_span,"actualOriginalRoleScopeSpan":original_role.original_role_scope,"actualOriginalRoleAttachment":original_role.source_attachment,"actualOriginalRoleText":original_role.text,"actualOriginalTokenId":original_role.source_token_id,"sourceLanguage":model.language,"exactSourceConceptLabel":exact.contains(&i),"sharedOriginalLexicalConceptIds":shared,"actualOriginalSourceLemmaWitnesses":source_forms,"uniqueOriginalSourceSense":senses.len()==1&&!shared.is_empty()&&original_role.source_attachment!="competing-original-structural-role-head","originalLexicalSourceRoot":crate::lexical_knowledge::SOURCE_ROOT,"answerEvidenceUsedToSelectMeaning":false}));}
  let hierarchy=if records.is_empty()&&matches!(original_role.pos.as_str(),"n"|"v")&&!senses.is_empty()&&(original_role.role=="predicate"||!state.current.iter().any(|r|r["actualSourceRole"]=="predicate"&&r["uniqueOriginalSourceSense"]==true)){
   let pending=senses.keys().map(|id|ConceptPath{original_sense:id.clone(),current:id.clone(),edges:vec![]}).collect::<VecDeque<_>>();
   let visited=senses.keys().map(|id|(id.clone(),id.clone())).collect::<BTreeSet<_>>();
   Some(Hierarchy{pending,visited,original_lemma_witnesses:(*senses).clone()})
  }else{None};
  let extra=extent(&records)?.saturating_add(extent(&hierarchy)?).saturating_mul(8);let needed=extent(&state)?.saturating_mul(8).saturating_add(extra).saturating_add(active_bank_memory.saturating_mul(if model.language=="en"{1}else{2}));
  if needed>memory{blocked=json!({"kind":"memory","minimumMemoryBytes":needed,"originalOperationScopeRetained":true});break;}
  state.pending_hierarchy=hierarchy;state.pending_role_records=Some(records);state.pending_role_at=0;remaining-=1;
 }
 state.total_work=state.total_work.saturating_add(work-remaining);
 let done=state.anchor_at==state.anchors.len()&&state.clause_at==state.scopes.len();
 if c.load(Ordering::Acquire){blocked=json!({"kind":"interrupted","originalOperationScopeRetained":true});}
 let cp=if done{None}else{let v=serde_json::to_value(&state).map_err(|e|e.to_string())?;Some(json!({"digest":pin(&v),"state":v}))};
 Ok(json!({"schema":SCHEMA,"originalObjectiveSha256":hash(original.as_bytes()),"originalSourceStructureRevision":model.revision,"sourceLanguage":model.language,"actualSourceClauseCount":state.scopes.len(),"actualExaminedOriginalClauses":state.clause_at,"actualNativeOperationReadings":state.receipts,"actualUnresolvedOriginalClauseScopes":state.scopes.iter().skip(state.clause_at).map(|s|json!({"originalClauseId":s.original_clause_id,"originalPredicateSpan":s.predicate_span,"actualOriginalScope":s.original_scope,"sourceRoleAcquisitionIncomplete":true})).collect::<Vec<_>>(),"actualOriginalMeaningNotAssumed":true,"actualWorkThisGrant":work-remaining,"totalWork":state.total_work,"complete":done,"blocker":blocked,"checkpoint":cp,"externalEffectsAuthorized":false}))
}
