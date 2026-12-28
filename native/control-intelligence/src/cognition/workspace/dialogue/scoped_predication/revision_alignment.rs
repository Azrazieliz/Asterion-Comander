//! Renewable whole-source correction alignment. The original replacement
//! may use another language, grammatical realization or lexical paraphrase.
//! Every unchanged slot needs independent native source evidence; exactly
//! one changed slot and one original entity anchor are required. The exact
//! source tree and role-correspondence frontiers survive renewable grants.
use super::*;

fn owner_entity(v:&Value)->Option<&Value>{matches!(v["mode"].as_str(),Some("named-entity"|"source-resolved-entity"|"exact-entity"|"source-literal")).then_some(&v["term"]).filter(|v|v.is_string()||v.is_number()||v.is_boolean())}
fn canonical_operand(v:&Value)->Value{let mut x=v.clone();if let Some(row)=x.as_object_mut(){row.remove("display");row.remove("actualNominalHeadPartOfSpeech");}x}
fn roles(v:&Atom)->Option<Vec<(&str,&Value)>>{let mut rows=vec![];for row in v.arguments.get(1)?["roles"].as_array()?{rows.push((row["role"].as_str()?,&row["operand"]));}Some(rows)}
fn compatible_number(a:&Value,b:&Value)->bool{a["grammaticalNumber"]==b["grammaticalNumber"]||a["grammaticalNumber"].is_null()||b["grammaticalNumber"].is_null()}
fn same_entity(a:&Value,b:&Value)->bool{owner_entity(a).is_some()&&owner_entity(a)==owner_entity(b)&&(a["mode"]=="source-literal")== (b["mode"]=="source-literal")&&compatible_number(a,b)}
fn changed_entity(a:&Value,b:&Value)->bool{owner_entity(a).is_some()&&owner_entity(b).is_some()&&owner_entity(a)!=owner_entity(b)&&compatible_number(a,b)&&a["constraints"]==b["constraints"]}
fn tree_join(a:&Value,b:&Value)->Option<nested_query::Join>{if a.as_array().is_none_or(|v|v.is_empty())||b.as_array().is_none_or(|v|v.is_empty()){return None;}nested_query::start(&json!({"mandatorySourceModifiers":a}),&json!({"mandatorySourceModifiers":b}),true)}
fn scope_change_allowed(field:&str)->bool{matches!(field,"tenseAlternatives"|"aspectAlternatives"|"mandatorySourceModifiers"|"particleOperators")}

#[derive(Clone,Serialize,Deserialize)]struct OperandPending{origin:Value,join:nested_query::Join}
enum OperandStart{Equivalent(Value),Pending(OperandPending),Different}
fn operand_start(a:&Value,b:&Value,banks:&mut concept_projection::Banks,c:&AtomicBool)->Result<OperandStart,String>{
 if canonical_operand(a)==canonical_operand(b){return Ok(OperandStart::Equivalent(json!({"actualOriginalCanonicalOperandEqual":true})));}
 let origin=if same_entity(a,b){json!({"actualExactSameSourceResolvedEntity":a["term"],"actualNamedAndResolvedRoleRepresentationsEquivalent":true})}
 else if a["mode"]==b["mode"]&&matches!(a["mode"].as_str(),Some("existential-description"|"definite-description"|"source-bare-description"))&&a["grammaticalNumber"]==b["grammaticalNumber"]&&a["actualNominalHeadPartOfSpeech"]==b["actualNominalHeadPartOfSpeech"]{
  let Some(part)=a["actualNominalHeadPartOfSpeech"].as_str()else{return Ok(OperandStart::Different);};let Some(head)=banks.exact_tree_lexical(&a["head"],&b["head"],part,c)?else{return Ok(OperandStart::Different);};json!({"actualExactOriginalDescriptionConcept":head,"actualDescriptionScopeUnchangedNotEntityIdentity":true})
 }else{return Ok(OperandStart::Different);};
 if a["constraints"]==b["constraints"]{let mut proof=origin;proof["actualExactOriginalQualifierScope"]=json!(true);return Ok(OperandStart::Equivalent(proof));}
 let Some(join)=tree_join(&a["constraints"],&b["constraints"])else{return Ok(OperandStart::Different);};Ok(OperandStart::Pending(OperandPending{origin,join}))
}
#[derive(Clone,Serialize,Deserialize)]struct Assignment{at:usize,used:BTreeSet<usize>,same:Vec<Value>,changes:Vec<Value>,anchors:Vec<Value>}
#[derive(Clone,Serialize,Deserialize)]struct Expansion{row:Assignment,next:usize}
#[derive(Clone,Serialize,Deserialize)]pub(super) struct Alignment{
 predicate:Value,phase:String,scope_at:usize,scope_join:Option<nested_query::Join>,scope_same:Vec<Value>,scope_changes:Vec<Value>,
 pair_left:usize,pair_right:usize,pair_pending:Option<OperandPending>,equivalent:BTreeMap<String,Value>,
 frontier:Vec<Assignment>,expansion:Option<Expansion>,results:BTreeMap<String,Value>,work:u64,
}
pub(super) enum Progress{Pending,Absent,Complete(Vec<Value>)}
impl Alignment{
 pub(super) fn start(a:&Atom,b:&Atom)->Option<Self>{
  let (p,q)=a.arguments.first().zip(b.arguments.first())?;let predicate=evaluation::predicate_identity(p,q)?;let(ar,br)=roles(a).zip(roles(b))?;if ar.len()!=br.len(){return None;}
  let mut ac=BTreeMap::new();let mut bc=BTreeMap::new();for(r,_)in &ar{*ac.entry(*r).or_insert(0usize)+=1;}for(r,_)in &br{*bc.entry(*r).or_insert(0usize)+=1;}if ac!=bc{return None;}
  // Unrelated topic/role scopes require no expensive lexical alignment.
  if !ar.iter().any(|(r,x)|br.iter().any(|(k,y)|r==k&&same_entity(x,y))){return None;}
  let (old,new)=a.arguments[1]["scope"].as_object().zip(b.arguments[1]["scope"].as_object())?;if old.keys().ne(new.keys()){return None;}
  let scope_changes=if a.negative!=b.negative{vec![json!({"kind":"polarity","actualPriorOperand":a.negative,"actualReplacementOperand":b.negative})]}else{vec![]};
  Some(Self{predicate,phase:"scope".into(),scope_at:0,scope_join:None,scope_same:vec![],scope_changes,pair_left:0,pair_right:0,pair_pending:None,equivalent:BTreeMap::new(),frontier:vec![],expansion:None,results:BTreeMap::new(),work:0})
 }
 fn change_scope(&mut self,field:&str,a:&Value,b:&Value)->bool{if !scope_change_allowed(field)||!self.scope_changes.is_empty(){return false;}self.scope_changes.push(json!({"kind":"predication-scope","role":field,"actualPriorOperand":a,"actualReplacementOperand":b}));true}
 fn next_pair(&mut self,total:usize){self.pair_pending=None;self.pair_right+=1;if self.pair_right==total{self.pair_right=0;self.pair_left+=1;}}
 fn pair_key(i:usize,j:usize)->String{format!("{i}:{j}")}
 fn remember_pair(&mut self,proof:Value,total:usize){self.equivalent.insert(Self::pair_key(self.pair_left,self.pair_right),proof);self.next_pair(total);}
 /// One exact source tree/operand/assignment action. No inferred fact is
 /// written here. Source resource errors leave the current frontier intact.
 pub(super) fn step(&mut self,a:&Atom,b:&Atom,banks:&mut concept_projection::Banks,c:&AtomicBool)->Result<Progress,String>{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source correction role alignment".into());}self.work=self.work.saturating_add(1);
  let (ar,br)=roles(a).zip(roles(b)).ok_or("E_SCOPE: original scoped correction roles")?;
  if self.phase=="scope"{
   let (old,new)=a.arguments[1]["scope"].as_object().zip(b.arguments[1]["scope"].as_object()).ok_or("E_SCOPE: original correction scope")?;
   let Some((field,left))=old.iter().nth(self.scope_at)else{self.phase="pairs".into();return Ok(Progress::Pending);};let right=new.get(field).ok_or("E_SCOPE: correction scope field changed")?;
   if let Some(join)=self.scope_join.as_mut(){match join.step(banks,c)?{
    nested_query::Progress::Pending=>return Ok(Progress::Pending),nested_query::Progress::Complete=>{self.scope_join=None;if !self.change_scope(field,left,right){return Ok(Progress::Absent);}},
    nested_query::Progress::Binding{bindings,unresolved,proofs}=>{if !bindings.is_empty()||unresolved{return Ok(Progress::Pending);}self.scope_same.push(json!({"actualOriginalScopeField":field,"actualIndependentScopeEquivalence":proofs,"actualCompleteSourceTreeStructurePreserved":true}));self.scope_join=None;}
   }}else if left==right{}else if matches!(field.as_str(),"mandatorySourceModifiers"|"mandatoryEmbeddedClauseScopes"){
    if let Some(join)=tree_join(left,right){self.scope_join=Some(join);return Ok(Progress::Pending);}if !self.change_scope(field,left,right){return Ok(Progress::Absent);}
   }else if !self.change_scope(field,left,right){return Ok(Progress::Absent);}
   self.scope_at+=1;return Ok(Progress::Pending);
  }
  if self.phase=="pairs"{
   if self.pair_left>=ar.len(){self.phase="assign".into();self.frontier.push(Assignment{at:0,used:BTreeSet::new(),same:vec![],changes:self.scope_changes.clone(),anchors:vec![]});return Ok(Progress::Pending);}
   let Some((role,x))=ar.get(self.pair_left).copied()else{return Err("E_INTEGRITY: correction prior role index".into());};let Some((other,y))=br.get(self.pair_right).copied()else{return Err("E_INTEGRITY: correction replacement role index".into());};if role!=other{self.next_pair(br.len());return Ok(Progress::Pending);}
   if let Some(pending)=self.pair_pending.as_mut(){match pending.join.step(banks,c)?{
    nested_query::Progress::Pending=>{},nested_query::Progress::Complete=>self.next_pair(br.len()),nested_query::Progress::Binding{bindings,unresolved,proofs}=>{if bindings.is_empty()&&!unresolved{let mut proof=pending.origin.clone();proof["actualCompleteDescriptionQualifierEquivalence"]=json!(proofs);self.remember_pair(proof,br.len());}}
   }}else{match operand_start(x,y,banks,c)?{OperandStart::Equivalent(proof)=>self.remember_pair(proof,br.len()),OperandStart::Different=>self.next_pair(br.len()),OperandStart::Pending(p)=>self.pair_pending=Some(p)}}
   return Ok(Progress::Pending);
  }
  if self.phase!="assign"{return Err("E_INTEGRITY: unknown native correction alignment phase".into());}
  if let Some(mut exp)=self.expansion.take(){let i=exp.row.at;let j=exp.next;if j>=br.len(){return Ok(Progress::Pending);}exp.next+=1;let role=ar[i].0;let x=ar[i].1;let y=br[j].1;
   if !exp.row.used.contains(&j)&&role==br[j].0&&!(0..j).any(|k|!exp.row.used.contains(&k)&&br[k].0==role&&canonical_operand(br[k].1)==canonical_operand(y)){
    let mut next=exp.row.clone();let proof=self.equivalent.get(&Self::pair_key(i,j));if let Some(proof)=proof{let evidence=json!({"role":role,"actualPriorOperand":x,"actualReplacementOperand":y,"actualIndependentOriginalMeaningEquivalence":proof});if same_entity(x,y){next.anchors.push(evidence.clone());}next.same.push(evidence);next.at+=1;next.used.insert(j);self.frontier.push(next);}
    else if next.changes.is_empty()&&changed_entity(x,y){next.changes.push(json!({"kind":"argument-role","role":role,"actualPriorOperand":x,"actualReplacementOperand":y}));next.at+=1;next.used.insert(j);self.frontier.push(next);}
   }
   if exp.next<br.len(){self.expansion=Some(exp);}return Ok(Progress::Pending);
  }
  let Some(row)=self.frontier.pop()else{return Ok(if self.results.is_empty(){Progress::Absent}else{let mut proofs=std::mem::take(&mut self.results).into_values().collect::<Vec<_>>();for proof in &mut proofs{proof["actualAllAdmissibleSourceRoleCorrespondencesExamined"]=json!(true);proof["actualOriginalNativeAlignmentWork"]=json!(self.work);}Progress::Complete(proofs)});};
  if row.at<ar.len(){self.expansion=Some(Expansion{row,next:0});return Ok(Progress::Pending);}
  if row.changes.is_empty(){// The same source meaning is still a valid reading, not an actual change.
   return Ok(Progress::Absent);
  }
  let [change]=row.changes.as_slice()else{return Ok(Progress::Pending);};if row.anchors.is_empty(){return Ok(Progress::Pending);}
  let key=json!([change,row.same.iter().map(|r|json!([r["role"],canonical_operand(&r["actualPriorOperand"]),canonical_operand(&r["actualReplacementOperand"])]).to_string()).collect::<BTreeSet<_>>()]).to_string();
  let receipt=json!({"actualSharedPredicateIdentity":self.predicate,"actualExactUnchangedOriginalArgumentRoles":row.same,"actualUnchangedEntityIdentityAnchors":row.anchors,"actualSingleChangedSourceSlot":change,"actualIndependentUnchangedSourceScopeProofs":self.scope_same,"actualUnresolvedDefiniteDescriptionIdentity":row.same.iter().any(|r|r["actualPriorOperand"]["mode"]=="definite-description"&&r["actualIndependentOriginalMeaningEquivalence"]["actualDescriptionScopeUnchangedNotEntityIdentity"]==true),"actualAllAdmissibleSourceRoleCorrespondencesExamined":false,"actualNoOtherSourceMeaningChanged":true,"actualNoRecencyOrAnswerBasedTargetSelection":true});self.results.entry(key).or_insert(receipt);Ok(Progress::Pending)
 }
}
