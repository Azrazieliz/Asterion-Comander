//! Unified native meaning representation. The same typed term, proposition,
//! scope and alternative graph receives independently acquired language,
//! source document and multimodal meanings. It is not a second factual
//! database: actual truth is evaluated by the existing native proof engine.
//! Every source-scoped expression carries its original admission scope;
//! neither a semantic edge nor a context link grants action authority.
use super::{Atom,Bindings,ReasonState};
use serde::{Deserialize,Serialize};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};

pub(crate) const SCHEMA:&str="asterion.control.native-meaning-graph/1";
const MAX_TERMS:usize=512;
const MAX_EXPRESSIONS:usize=512;
const MAX_SOURCES:usize=128;
const MAX_ALTERNATIVES:usize=64;
const MAX_DEPTH:usize=24;

fn digest(domain:&str,v:&Value)->Result<String,String>{asterion_store::operative::digest(domain,v).map_err(|e|e.to_string())}
fn body<T:Serialize>(v:&T)->Result<Value,String>{serde_json::to_value(v).map_err(|e|e.to_string())}
fn key<T:Serialize>(domain:&str,v:&T)->Result<String,String>{digest(domain,&body(v)?)}
fn hex64(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn stopped(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native semantic context".into())}else{Ok(())}}

#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="kebab-case")]
pub(crate) enum Modality{OwnerUtterance,NativeKnowledge,OriginalDocument,Image,Video,Audio,Screen,StructuredWork,LearnedSource,Unknown}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(crate) struct SourcePin{
 pub root:String,pub modality:Modality,
 #[serde(default,skip_serializing_if="Option::is_none")]pub sha256:Option<String>,
 #[serde(default,skip_serializing_if="Option::is_none")]pub sha256_kind:Option<String>,
 #[serde(default,skip_serializing_if="Option::is_none")]pub scope_digest:Option<String>,
 #[serde(default,skip_serializing_if="Option::is_none")]pub original_byte_span:Option<[u64;2]>,
 #[serde(default,skip_serializing_if="Option::is_none")]pub original_time_interval_us:Option<[i64;2]>,
 #[serde(default,skip_serializing_if="Option::is_none")]pub model_revision:Option<String>,
 #[serde(default,skip_serializing_if="Option::is_none")]pub receipt_digest:Option<String>,
}
impl SourcePin{
 pub fn validate(&self)->Result<(),String>{
  if self.root.is_empty()||self.root.len()>512||self.sha256.as_ref().is_some_and(|v|!hex64(v))||self.scope_digest.as_ref().is_some_and(|v|v.is_empty()||v.len()>512)||self.receipt_digest.as_ref().is_some_and(|v|!hex64(v))||self.original_byte_span.is_some_and(|[a,b]|a>=b)||self.original_time_interval_us.is_some_and(|[a,b]|a>=b){return Err("E_SOURCE: invalid native meaning source pin".into());}
  // Original external material is only source-qualified when its exact
  // identity and permission scope are available. Native knowledge proofs
  // carry original roots and are independently revalidated below.
  if matches!(self.modality,Modality::OriginalDocument|Modality::Image|Modality::Video|Modality::Audio|Modality::Screen|Modality::StructuredWork)&&self.sha256.is_none(){return Err("E_SOURCE: original modality requires a source byte digest".into());}
  Ok(())
 }
 pub fn identity(&self)->Result<String,String>{self.validate()?;key("control.meaning.source-pin",self)}
}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="kebab-case")]
pub(crate) enum ScopeMode{NativeContext,SourceAttributed,Hypothetical,Desired,Observation,Reported,Unresolved}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(crate) struct ContextScope{
 pub mode:ScopeMode,pub identity:String,
 #[serde(default,skip_serializing_if="Option::is_none")]pub original_source:Option<String>,
 #[serde(default,skip_serializing_if="Option::is_none")]pub project_identity:Option<String>,
 #[serde(default,skip_serializing_if="Option::is_none")]pub language:Option<String>,
 #[serde(default,skip_serializing_if="Option::is_none")]pub time:Option<i64>,
 #[serde(default,skip_serializing_if="Option::is_none")]pub binding_scope:Option<String>,
}
impl ContextScope{pub fn validate(&self)->Result<(),String>{if self.identity.is_empty()||self.identity.len()>512||self.binding_scope.as_ref().is_some_and(|v|v.is_empty()||v.len()>512){return Err("E_SCOPE: native meaning context identity".into());}if self.mode!=ScopeMode::NativeContext&&self.original_source.as_ref().is_none_or(String::is_empty){return Err("E_SCOPE: source-specific meaning requires original source".into());}Ok(())}}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(tag="kind",rename_all="kebab-case")]
pub(crate) enum TermKind{
 Entity{canonical:Value},
 Concept{namespace:String,identity:String},
 Event{identity:String},
 Variable{name:String,binder:String},
 Literal{value:Value},
 Structure{value:Value,components:BTreeMap<String,String>},
 Proposition{expression:String},
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(crate) struct TermNode{pub scope:String,pub term:TermKind}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="kebab-case")]
pub(crate) enum Qualification{NativeAdmittedMeaning,ExplicitOwnerStatement,SourceAttributed,ObservedSourceMeasurement,ProofBacked,Hypothetical,Desired,CompetingInterpretation,Unresolved}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="kebab-case")]
pub(crate) enum SpeechForce{Assert,Question,Explain,Correct,Goal,Plan,Compare,Count,Alternative,Report,Other}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(tag="kind",rename_all="kebab-case")]
pub(crate) enum Expression{
 Atom{atom:Atom,predicate_term:String,argument_terms:Vec<String>},
 All{children:Vec<String>},
 Any{children:Vec<String>},
 Not{child:String},
 Conditional{guard:String,consequence:String,source_operator:Option<String>,necessary_only:bool},
 Hypothetical{assumptions:Option<String>,retract:Option<String>,query:String,replace_opposites:bool,query_excluded:Option<Value>,purpose_queries:Vec<String>},
 Quantified{operator:String,binder:String,restriction:String,conclusion:String,outer_negative:bool},
 Modal{forces:Vec<String>,content:String,negation_scopes:Vec<String>,condition:Option<String>,authority_term:Option<String>},
 Attributed{content:String,attribution:String},
 RoleEquivalence{original:String,projected:String,original_mapping_digest:String,source_disjoint_qualified:bool},
 Speech{force:SpeechForce,content:String,original_act:String},
 Answer{content:String,original_query:String,bindings:Bindings},
 QueryScope{content:String,class_constraints:Vec<TypeConstraint>,excluded_binding:Option<Value>},
 Goal{desired:String,conditions:Vec<String>,constraints:Vec<String>},
 Temporal{relation:String,left:String,right:String},
 Causal{causes:Vec<String>,result:String,reported_only:bool,identification_receipt:Option<String>},
 SourceObservation{content:Option<String>,modality:Modality,occurrence:Option<String>,receipt_digest:String},
 SourceRole{predicate:String,roles:Vec<SourceRole>,original_scope_digest:String},
 Unresolved{original_scope_digest:String,reason:String},
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(crate) struct SourceRole{pub role:String,pub term:String,pub original_span:Option<[u64;2]>,pub span_coordinate:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(crate) struct TypeConstraint{pub variable_term:String,pub class_term:String,pub original_descriptor:Value,pub original_role_position:Option<u64>}
impl Expression{
 pub fn children(&self)->Vec<&str>{match self{
  Self::Atom{..}|Self::SourceRole{..}|Self::Unresolved{..}=>vec![],
  Self::All{children}|Self::Any{children}=>children.iter().map(String::as_str).collect(),
  Self::Not{child}=>vec![child],
  Self::Conditional{guard,consequence,..}=>vec![guard,consequence],
  Self::Hypothetical{assumptions,retract,query,purpose_queries,..}=>std::iter::once(query.as_str()).chain(assumptions.as_deref()).chain(retract.as_deref()).chain(purpose_queries.iter().map(String::as_str)).collect(),
  Self::Quantified{restriction,conclusion,..}=>vec![restriction,conclusion],
  Self::Modal{content,condition,..}=>std::iter::once(content.as_str()).chain(condition.as_deref()).collect(),
  Self::Attributed{content,..}|Self::Speech{content,..}=>vec![content],
  Self::RoleEquivalence{original,projected,..}=>vec![original,projected],
  Self::Answer{content,original_query,..}=>vec![content,original_query],
  Self::QueryScope{content,..}=>vec![content],
  Self::Goal{desired,conditions,constraints}=>std::iter::once(desired.as_str()).chain(conditions.iter().map(String::as_str)).chain(constraints.iter().map(String::as_str)).collect(),
  Self::Temporal{left,right,..}=>vec![left,right],
  Self::Causal{causes,result,..}=>causes.iter().map(String::as_str).chain(std::iter::once(result.as_str())).collect(),
  Self::SourceObservation{content,..}=>content.as_deref().into_iter().collect(),
 }}
 pub fn terms(&self)->Vec<&str>{match self{
  Self::Atom{predicate_term,argument_terms,..}=>std::iter::once(predicate_term.as_str()).chain(argument_terms.iter().map(String::as_str)).collect(),
  Self::Quantified{binder,..}=>vec![binder],
  Self::QueryScope{class_constraints,..}=>class_constraints.iter().flat_map(|r|[r.variable_term.as_str(),r.class_term.as_str()]).collect(),
  Self::Modal{authority_term,..}=>authority_term.as_deref().into_iter().collect(),
  Self::SourceRole{roles,..}=>roles.iter().map(|r|r.term.as_str()).collect(),
  Self::SourceObservation{occurrence,..}=>occurrence.as_deref().into_iter().collect(),
  _=>vec![],
 }}
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(crate) struct ProofReference{pub atom:Atom,pub belief_id:String,pub source_roots:BTreeSet<String>,pub original_time:Option<i64>,pub epistemic:Value,pub valid_interval:Value}
impl ProofReference{
 pub fn current(&self,knowledge:&ReasonState,time:Option<i64>)->bool{
  knowledge.live_relation_beliefs(&self.atom.predicate,self.atom.arguments.len(),time).any(|b|b.id==self.belief_id&&b.atom==self.atom&&b.sources==self.source_roots&&!b.epistemic.conditional()&&body(&b.epistemic).ok().as_ref()==Some(&self.epistemic)&&body(&b.valid).ok().as_ref()==Some(&self.valid_interval))
 }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(crate) struct ExpressionNode{
 pub scope:ContextScope,pub expression:Expression,pub qualification:Qualification,
 pub source_pins:BTreeSet<String>,
 pub source_support_sets:Vec<BTreeSet<String>>,
 #[serde(default,skip_serializing_if="Vec::is_empty")]pub proof_references:Vec<ProofReference>,
}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="kebab-case")]
pub(crate) enum Admission{IndependentlyAdmitted,CompetingCompleteReading,StructuralAlternative,Unresolved}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(crate) struct Alternative{
 pub expression:String,pub original_source_pin:String,pub original_meaning_digest:String,pub admission:Admission,pub turn_position:u64,
 #[serde(default,skip_serializing_if="Option::is_none")]pub original_span:Option<[u64;2]>,
}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="kebab-case")]
pub(crate) enum ContextLinkKind{ExactSemanticContent,SharedCanonicalTerm,SourceDependency,ExplicitCorrection,TemporalContinuation,DerivedFrom,SupportingEvidence,ContraryEvidence}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(crate) struct ContextLink{pub from:String,pub to:String,pub kind:ContextLinkKind,pub source_pins:BTreeSet<String>}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub(crate) struct MeaningGraph{
 pub schema:String,pub sources:BTreeMap<String,SourcePin>,pub terms:BTreeMap<String,TermNode>,pub expressions:BTreeMap<String,ExpressionNode>,
 pub alternatives:Vec<Alternative>,#[serde(default)]pub context_links:Vec<ContextLink>,
}
impl Default for MeaningGraph{fn default()->Self{Self{schema:SCHEMA.into(),sources:BTreeMap::new(),terms:BTreeMap::new(),expressions:BTreeMap::new(),alternatives:vec![],context_links:vec![]}}}
impl MeaningGraph{
 pub fn add_source(&mut self,source:SourcePin)->Result<String,String>{let id=source.identity()?;if self.sources.len()>=MAX_SOURCES&&!self.sources.contains_key(&id){return Err("E_RESOURCE: meaning source pin bound".into());}if self.sources.get(&id).is_some_and(|v|v!=&source){return Err("E_INTEGRITY: conflicting source pin identity".into());}self.sources.insert(id.clone(),source);Ok(id)}
 pub fn add_term(&mut self,scope:&ContextScope,term:TermKind)->Result<String,String>{
  scope.validate()?;let node=TermNode{scope:if let TermKind::Variable{binder,..}=&term{binder.clone()}else{scope.identity.clone()},term};let id=key("control.meaning.term",&node)?;
  if self.terms.len()>=MAX_TERMS&&!self.terms.contains_key(&id){return Err("E_RESOURCE: meaning term bound".into());}
  if let TermKind::Proposition{expression}=&node.term{if !self.expressions.contains_key(expression){return Err("E_INTEGRITY: proposition term has no expression".into());}}
  self.terms.insert(id.clone(),node);Ok(id)
 }
 fn term(&mut self,scope:&ContextScope,v:&Value,role:Option<&str>,pin:&str,q:Qualification,depth:usize)->Result<String,String>{
  if depth>MAX_DEPTH{return Err("E_RESOURCE: nested semantic term".into());}
  let kind=if let Some(name)=super::terms::variable(v){TermKind::Variable{name:name.into(),binder:scope.binding_scope.clone().unwrap_or_else(||scope.identity.clone())}}
  else if let Some(inner)=v.as_object().filter(|o|o.len()==1).and_then(|o|o.get("proposition")){let a:Atom=serde_json::from_value(inner.clone()).map_err(|e|format!("E_TYPE: proposition term: {e}"))?;let expr=self.atom_inner(scope,&a,pin,q,depth+1)?;TermKind::Proposition{expression:expr}}
  else if let Some(t)=v.as_str(){if role==Some("concept"){let(namespace,_)=t.split_once(':').unwrap_or(("native-class",t));TermKind::Concept{namespace:namespace.into(),identity:t.into()}}else if role==Some("event"){TermKind::Event{identity:t.into()}}else{TermKind::Entity{canonical:v.clone()}}}
  else if v.is_object()||v.is_array(){let mut components=BTreeMap::new();if let Some(values)=v.as_object(){if values.len()>32{return Err("E_RESOURCE: structured semantic term members".into());}for(k,value)in values{components.insert(k.clone(),self.term(scope,value,None,pin,q.clone(),depth+1)?);}}else if let Some(values)=v.as_array(){if values.len()>32{return Err("E_RESOURCE: structured semantic term members".into());}for(i,value)in values.iter().enumerate(){components.insert(i.to_string(),self.term(scope,value,None,pin,q.clone(),depth+1)?);}}TermKind::Structure{value:v.clone(),components}}else{TermKind::Literal{value:v.clone()}};
  self.add_term(scope,kind)
 }
 fn atom_inner(&mut self,scope:&ContextScope,atom:&Atom,pin:&str,q:Qualification,depth:usize)->Result<String,String>{
  atom.validate(false)?;if atom.arguments.len()>16||atom.predicate.len()>256||depth>MAX_DEPTH{return Err("E_RESOURCE: typed semantic atom bound".into());}
  let(namespace,_)=atom.predicate.split_once(':').unwrap_or(("native-predicate",atom.predicate.as_str()));
  let predicate=self.add_term(scope,TermKind::Concept{namespace:namespace.into(),identity:atom.predicate.clone()})?;
  let mut terms=vec![];for(i,v)in atom.arguments.iter().enumerate(){let role=if atom.predicate=="be"&&i==1{Some("concept")}else if atom.predicate.starts_with("event_")&&i==0||matches!(atom.predicate.as_str(),"event_before"|"event_overlap"|"event_reported_cause"|"event_reported_contrast"|"event_temporal_association")&&i==1{Some("event")}else if atom.predicate=="event_relation"&&i==1{Some("concept")}else{None};terms.push(self.term(scope,v,role,pin,q.clone(),depth+1)?);}
  self.add_expression(scope,Expression::Atom{atom:atom.clone(),predicate_term:predicate,argument_terms:terms},q,BTreeSet::from([pin.into()]))
 }
 pub fn add_atom(&mut self,scope:&ContextScope,atom:&Atom,pin:&str,q:Qualification)->Result<String,String>{self.atom_inner(scope,atom,pin,q,0)}
 pub fn add_expression(&mut self,scope:&ContextScope,expression:Expression,qualification:Qualification,source_pins:BTreeSet<String>)->Result<String,String>{
  scope.validate()?;if source_pins.is_empty()||source_pins.iter().any(|id|!self.sources.contains_key(id)){return Err("E_SOURCE: expression source pin missing".into());}
  if expression.children().iter().any(|id|!self.expressions.contains_key(*id))||expression.terms().iter().any(|id|!self.terms.contains_key(*id)){return Err("E_INTEGRITY: expression references unadmitted meaning node".into());}
  let id=key("control.meaning.expression",&json!([scope,expression,qualification]))?;
  if self.expressions.len()>=MAX_EXPRESSIONS&&!self.expressions.contains_key(&id){return Err("E_RESOURCE: meaning expression bound".into());}
  if let Some(old)=self.expressions.get_mut(&id){if !old.source_support_sets.contains(&source_pins){if old.source_support_sets.len()>=16{return Err("E_RESOURCE: expression independent source support sets".into());}old.source_support_sets.push(source_pins.clone());}old.source_pins.extend(source_pins);return Ok(id);}
  self.expressions.insert(id.clone(),ExpressionNode{scope:scope.clone(),expression,qualification,source_pins:source_pins.clone(),source_support_sets:vec![source_pins],proof_references:vec![]});Ok(id)
 }
 pub fn add_conjunction(&mut self,scope:&ContextScope,children:Vec<String>,q:Qualification,pin:&str)->Result<String,String>{
  if children.is_empty(){return Err("E_SCOPE: empty semantic conjunction".into());}if children.len()==1{return Ok(children[0].clone());}
  self.add_expression(scope,Expression::All{children},q,BTreeSet::from([pin.into()]))
 }
 pub fn admit_alternative(&mut self,expression:String,pin:String,meaning_digest:String,admission:Admission,turn_position:u64,span:Option<[u64;2]>)->Result<(),String>{
  if !self.expressions.contains_key(&expression)||!self.sources.contains_key(&pin)||!hex64(&meaning_digest)||span.is_some_and(|[a,b]|a>=b){return Err("E_INTEGRITY: original semantic alternative binding".into());}
  let a=Alternative{expression,original_source_pin:pin,original_meaning_digest:meaning_digest,admission,turn_position,original_span:span};
  if !self.alternatives.contains(&a){if self.alternatives.len()>=MAX_ALTERNATIVES{return Err("E_RESOURCE: semantic alternative bound".into());}self.alternatives.push(a);}Ok(())
 }
 pub fn attach_live_proof(&mut self,expression:&str,witness:&Value,knowledge:&ReasonState,time:Option<i64>)->Result<bool,String>{
  let Some(row)=self.expressions.get_mut(expression)else{return Ok(false);};let Expression::Atom{atom,..}=&row.expression else{return Ok(false);};
  if !matches!(row.scope.mode,ScopeMode::NativeContext|ScopeMode::Observation)||matches!(row.qualification,Qualification::Hypothetical|Qualification::Desired|Qualification::SourceAttributed|Qualification::Unresolved){return Ok(false);}
  let Some(id)=witness["belief"].as_str().or_else(||witness["id"].as_str())else{return Ok(false);};
  let Some(b)=knowledge.live_relation_beliefs(&atom.predicate,atom.arguments.len(),time).find(|b|b.id==id&&b.atom==*atom&&!b.epistemic.conditional()&&witness["sources"]==json!(b.sources))else{return Ok(false);};
  let proof=ProofReference{atom:atom.clone(),belief_id:b.id.clone(),source_roots:b.sources.clone(),original_time:time,epistemic:body(&b.epistemic)?,valid_interval:body(&b.valid)?};
  if !row.proof_references.contains(&proof)&&row.proof_references.len()<8{row.proof_references.push(proof);}Ok(true)
 }
 pub fn link(&mut self,from:&str,to:&str,kind:ContextLinkKind,pins:BTreeSet<String>)->Result<bool,String>{
  if from==to||!self.expressions.contains_key(from)||!self.expressions.contains_key(to)||pins.iter().any(|p|!self.sources.contains_key(p)){return Ok(false);}
  if self.context_links.len()>=256{return Ok(false);}let row=ContextLink{from:from.into(),to:to.into(),kind,source_pins:pins};if self.context_links.contains(&row){return Ok(false);}self.context_links.push(row);Ok(true)
 }
 pub fn require_source_dependencies(&mut self,root:&str,pins:&BTreeSet<String>)->Result<(),String>{
  if pins.iter().any(|id|!self.sources.contains_key(id)){return Err("E_SOURCE: required semantic dependency has no source pin".into());}
  let row=self.expressions.get_mut(root).ok_or("E_INTEGRITY: required semantic dependency expression")?;
  for support in &mut row.source_support_sets{support.extend(pins.iter().cloned());}row.source_pins.extend(pins.iter().cloned());Ok(())
 }
 pub fn roots(&self)->BTreeSet<String>{let mut r=self.sources.values().map(|s|s.root.clone()).collect::<BTreeSet<_>>();for n in self.expressions.values(){for proof in &n.proof_references{r.extend(proof.source_roots.clone());}}r}
}

impl MeaningGraph{
 fn walk_expression(&self,id:&str,expressions:&mut BTreeSet<String>,terms:&mut BTreeSet<String>,active:&mut BTreeSet<String>,depth:usize)->Result<(),String>{
  if depth>MAX_DEPTH||!active.insert(format!("e:{id}")){return Err("E_INTEGRITY: cyclic or excessively nested meaning graph".into());}
  if expressions.insert(id.into()){
   let row=self.expressions.get(id).ok_or("E_INTEGRITY: meaning expression reference")?;
   for child in row.expression.children(){self.walk_expression(child,expressions,terms,active,depth+1)?;}
   for term in row.expression.terms(){self.walk_term(term,expressions,terms,active,depth+1)?;}
  }
  active.remove(&format!("e:{id}"));Ok(())
 }
 fn walk_term(&self,id:&str,expressions:&mut BTreeSet<String>,terms:&mut BTreeSet<String>,active:&mut BTreeSet<String>,depth:usize)->Result<(),String>{
  if depth>MAX_DEPTH||!active.insert(format!("t:{id}")){return Err("E_INTEGRITY: cyclic or excessively nested meaning term".into());}
  if terms.insert(id.into()){
   let row=self.terms.get(id).ok_or("E_INTEGRITY: meaning term reference")?;
   match &row.term{TermKind::Proposition{expression}=>self.walk_expression(expression,expressions,terms,active,depth+1)?,TermKind::Structure{components,..}=>for child in components.values(){self.walk_term(child,expressions,terms,active,depth+1)?;},_=>{}}
  }
  active.remove(&format!("t:{id}"));Ok(())
 }
 fn term_value(&self,id:&str)->Option<Value>{match &self.terms.get(id)?.term{
  TermKind::Entity{canonical}=>Some(canonical.clone()),TermKind::Event{identity}=>Some(json!(identity)),TermKind::Variable{name,..}=>Some(json!({"var":name})),TermKind::Literal{value}|TermKind::Structure{value,..}=>Some(value.clone()),
  TermKind::Concept{identity,..}=>Some(json!(identity)),
  TermKind::Proposition{expression}=>{let n=self.expressions.get(expression)?;let Expression::Atom{atom,..}=&n.expression else{return None;};Some(json!({"proposition":atom}))}
 }}
 pub fn validate(&self)->Result<(),String>{
  if self.schema!=SCHEMA||self.terms.len()>MAX_TERMS||self.expressions.len()>MAX_EXPRESSIONS||self.sources.len()>MAX_SOURCES||self.alternatives.len()>MAX_ALTERNATIVES||self.context_links.len()>256{return Err("E_RESOURCE: native meaning graph extent".into());}
  for(id,row)in &self.sources{if row.identity()?!=*id{return Err("E_INTEGRITY: native meaning source digest".into());}}
  for(id,row)in &self.terms{if key("control.meaning.term",row)?!=*id{return Err("E_INTEGRITY: native meaning term digest".into());}}
  let mut visited_expr=BTreeSet::new();let mut visited_term=BTreeSet::new();let mut active=BTreeSet::new();
  for(id,row)in &self.expressions{
   row.scope.validate()?;if key("control.meaning.expression",&json!([row.scope,row.expression,row.qualification]))?!=*id||row.source_pins.is_empty()||row.source_pins.iter().any(|p|!self.sources.contains_key(p))||row.source_support_sets.is_empty()||row.source_support_sets.len()>16||row.source_support_sets.iter().any(|p|p.is_empty()||!p.is_subset(&row.source_pins))||row.source_support_sets.iter().flat_map(|p|p.iter().cloned()).collect::<BTreeSet<_>>()!=row.source_pins{return Err("E_INTEGRITY: native expression digest or source pins".into());}
   if let Expression::Atom{atom,argument_terms,predicate_term}= &row.expression{atom.validate(false)?;if atom.arguments.len()!=argument_terms.len()||self.term_value(predicate_term)!=Some(json!(atom.predicate))||argument_terms.iter().zip(&atom.arguments).any(|(term,value)|self.term_value(term).as_ref()!=Some(value)){return Err("E_INTEGRITY: atom/typed argument correspondence".into());}}
   if row.proof_references.len()>8||row.proof_references.iter().any(|p|!matches!(&row.expression,Expression::Atom{atom,..}if *atom==p.atom)){return Err("E_INTEGRITY: expression proof witness target".into());}
   self.walk_expression(id,&mut visited_expr,&mut visited_term,&mut active,0)?;
  }
  for id in self.terms.keys(){self.walk_term(id,&mut visited_expr,&mut visited_term,&mut active,0)?;}
  for a in &self.alternatives{if !self.expressions.contains_key(&a.expression)||!self.sources.contains_key(&a.original_source_pin)||!hex64(&a.original_meaning_digest)||a.original_span.is_some_and(|[x,y]|x>=y){return Err("E_INTEGRITY: retained semantic alternative".into());}}
  for l in &self.context_links{if !self.expressions.contains_key(&l.from)||!self.expressions.contains_key(&l.to)||l.source_pins.iter().any(|p|!self.sources.contains_key(p)){return Err("E_INTEGRITY: retained context edge".into());}}
  Ok(())
 }
 fn retain_reachable(&mut self)->Result<(),String>{
  let mut expressions=BTreeSet::new();let mut terms=BTreeSet::new();let mut active=BTreeSet::new();
  for a in &self.alternatives{if self.expressions.contains_key(&a.expression){self.walk_expression(&a.expression,&mut expressions,&mut terms,&mut active,0)?;}}
  // Only actual derivation/correction links retain their dependency
  // targets. Lexical adjacency cannot keep unrelated source state alive.
  for _ in 0..4{let old=expressions.len();for l in &self.context_links{if expressions.contains(&l.from)&&matches!(l.kind,ContextLinkKind::DerivedFrom|ContextLinkKind::ExplicitCorrection|ContextLinkKind::SourceDependency|ContextLinkKind::SupportingEvidence|ContextLinkKind::ContraryEvidence)&&self.expressions.contains_key(&l.to){self.walk_expression(&l.to,&mut expressions,&mut terms,&mut active,0)?;}}if expressions.len()==old{break;}}
  self.expressions.retain(|id,_|expressions.contains(id));self.terms.retain(|id,_|terms.contains(id));self.context_links.retain(|l|expressions.contains(&l.from)&&expressions.contains(&l.to));
  let mut pins=self.expressions.values().flat_map(|r|r.source_pins.iter().cloned()).collect::<BTreeSet<_>>();pins.extend(self.alternatives.iter().map(|r|r.original_source_pin.clone()));pins.extend(self.context_links.iter().flat_map(|l|l.source_pins.iter().cloned()));self.sources.retain(|id,_|pins.contains(id));Ok(())
 }
 pub fn merge_recent(&mut self,other:&MeaningGraph,keep_turns:usize)->Result<(),String>{
  other.validate()?;
  for(id,p)in &other.sources{if self.sources.get(id).is_some_and(|v|v!=p){return Err("E_INTEGRITY: context merge source identity".into());}self.sources.insert(id.clone(),p.clone());}
  for(id,t)in &other.terms{if self.terms.get(id).is_some_and(|v|v!=t){return Err("E_INTEGRITY: context merge term identity".into());}self.terms.insert(id.clone(),t.clone());}
  for(id,e)in &other.expressions{if let Some(old)=self.expressions.get_mut(id){if old.scope!=e.scope||old.expression!=e.expression||old.qualification!=e.qualification{return Err("E_INTEGRITY: context merge expression identity".into());}for set in &e.source_support_sets{if !old.source_support_sets.contains(set){if old.source_support_sets.len()>=16{return Err("E_RESOURCE: retained expression source alternatives".into());}old.source_support_sets.push(set.clone());}}old.source_pins.extend(e.source_pins.iter().cloned());for p in &e.proof_references{if !old.proof_references.contains(p)&&old.proof_references.len()<8{old.proof_references.push(p.clone());}}}else{self.expressions.insert(id.clone(),e.clone());}}
  for a in &other.alternatives{if !self.alternatives.contains(a){self.alternatives.push(a.clone());}}
  for l in &other.context_links{if !self.context_links.contains(l){self.context_links.push(l.clone());}}
  // Retain full current source alternatives together; never truncate one
  // selected reading merely to fit a finite context. Older cohorts expire.
  let current=other.alternatives.iter().map(|v|v.turn_position).max().unwrap_or(0);
  let mut turns=self.alternatives.iter().map(|a|a.turn_position).collect::<BTreeSet<_>>().into_iter().rev().collect::<Vec<_>>();turns.truncate(keep_turns.max(1));
  self.alternatives.retain(|a|turns.contains(&a.turn_position));self.retain_reachable()?;
  while self.terms.len()>MAX_TERMS||self.expressions.len()>MAX_EXPRESSIONS||self.sources.len()>MAX_SOURCES||self.alternatives.len()>MAX_ALTERNATIVES{
   let Some(old)=self.alternatives.iter().map(|a|a.turn_position).filter(|v|*v!=current).min()else{return Err("E_RESOURCE: complete current meaning cohort exceeds context bound".into());};
   self.alternatives.retain(|a|a.turn_position!=old);self.retain_reachable()?;
  }
  if self.context_links.len()>256{self.context_links.retain(|l|matches!(l.kind,ContextLinkKind::DerivedFrom|ContextLinkKind::ExplicitCorrection|ContextLinkKind::SourceDependency|ContextLinkKind::SupportingEvidence|ContextLinkKind::ContraryEvidence));self.context_links.truncate(256);}
  self.validate()
 }
 pub fn surviving(&self,removed:&BTreeSet<String>)->Result<Self,String>{
  let mut next=self.clone();let pins=next.sources.iter().filter(|(_,r)|removed.contains(&r.root)).map(|(id,_)|id.clone()).collect::<BTreeSet<_>>();
  next.sources.retain(|id,_|!pins.contains(id));
  next.expressions.retain(|_,r|{
   // A relation that requires both source views loses that joint support
   // when either is withdrawn, while a separately acquired identical
   // proposition can retain its independent source support set.
   r.source_support_sets.retain(|set|set.is_disjoint(&pins));r.source_pins=r.source_support_sets.iter().flat_map(|set|set.iter().cloned()).collect();r.proof_references.retain(|p|p.source_roots.is_disjoint(removed));!r.source_pins.is_empty()&&!r.scope.original_source.as_ref().is_some_and(|v|removed.contains(v))
  });
  // Removing original source scope propagates to all dependent expressions
  // and nested proposition terms, not just immediate adjacency edges.
  for _ in 0..MAX_DEPTH{
   let expr=next.expressions.keys().cloned().collect::<BTreeSet<_>>();let term=next.terms.keys().cloned().collect::<BTreeSet<_>>();
   let before=(expr.len(),term.len());next.terms.retain(|_,t|match &t.term{TermKind::Proposition{expression}=>expr.contains(expression),TermKind::Structure{components,..}=>components.values().all(|v|term.contains(v)),_=>true});
   let live_terms=next.terms.keys().cloned().collect::<BTreeSet<_>>();
   next.expressions.retain(|_,r|r.expression.children().iter().all(|v|expr.contains(*v))&&r.expression.terms().iter().all(|v|live_terms.contains(*v)));
   if before==(next.expressions.len(),next.terms.len()){break;}
  }
  let live_expressions=next.expressions.keys().cloned().collect::<BTreeSet<_>>();let live_pins=next.sources.keys().cloned().collect::<BTreeSet<_>>();
  next.alternatives.retain(|a|live_expressions.contains(&a.expression)&&live_pins.contains(&a.original_source_pin));next.context_links.retain(|l|live_expressions.contains(&l.from)&&live_expressions.contains(&l.to)&&l.source_pins.is_disjoint(&pins));next.retain_reachable()?;next.validate()?;Ok(next)
 }
 pub fn exact_atoms(&self,root:&str)->Option<Vec<Atom>>{
  let row=self.expressions.get(root)?;match &row.expression{
   Expression::Atom{atom,..}=>Some(vec![atom.clone()]),
   Expression::All{children}=>{let mut atoms=vec![];for child in children{atoms.extend(self.exact_atoms(child)?);if atoms.len()>16{return None;}}Some(atoms)},
   Expression::Speech{content,..}=>self.exact_atoms(content),
   _=>None,
  }
 }
 pub fn native_atoms(&self,root:&str)->Option<Vec<Atom>>{
  let row=self.expressions.get(root)?;if row.scope.mode!=ScopeMode::NativeContext||matches!(row.qualification,Qualification::SourceAttributed|Qualification::Hypothetical|Qualification::Desired|Qualification::Unresolved){return None;}
  match &row.expression{Expression::Atom{atom,..}=>Some(vec![atom.clone()]),Expression::All{children}=>{let mut atoms=vec![];for child in children{atoms.extend(self.native_atoms(child)?);if atoms.len()>16{return None;}}Some(atoms)},Expression::Speech{content,..}=>self.native_atoms(content),Expression::QueryScope{content,class_constraints,..}if class_constraints.is_empty()=>self.native_atoms(content),_=>None}
 }
 pub fn exact_native_query(&self,root:&str)->Option<(SpeechForce,Vec<Atom>)>{
  let row=self.expressions.get(root)?;if row.scope.mode!=ScopeMode::NativeContext{return None;}
  let Expression::Speech{force,content,..}=&row.expression else{return None;};
  if !matches!(force,SpeechForce::Question|SpeechForce::Explain|SpeechForce::Count|SpeechForce::Alternative){return None;}
  let child=self.expressions.get(content)?;if child.scope.mode!=ScopeMode::NativeContext{return None;}
  Some((force.clone(),self.native_atoms(content)?))
 }
 /// Exact semantic adjacency that can drive context activation. It never
 /// establishes identity of distinct source-scoped terms or lexical senses.
 pub fn relate_current(&mut self,current:&BTreeSet<String>)->Result<(),String>{
  let roots=self.alternatives.iter().map(|a|a.expression.clone()).collect::<BTreeSet<_>>();let mut links=vec![];
  for a in current{let Some(ar)=self.expressions.get(a)else{continue;};let Some(aa)=self.exact_atoms(a)else{continue;};let members=aa.iter().flat_map(|atom|atom.arguments.iter().filter(|v|super::variables(v).is_empty()).map(Value::to_string)).collect::<BTreeSet<_>>();
   for b in roots.iter().filter(|r|!current.contains(*r)){let Some(br)=self.expressions.get(b)else{continue;};if ar.scope.project_identity!=br.scope.project_identity{continue;}let Some(bb)=self.exact_atoms(b)else{continue;};let mut exact=false;for x in &aa{for y in &bb{if x==y{exact=true;break;}}if exact{break;}}
    let kind=if exact{Some(ContextLinkKind::ExactSemanticContent)}else if ar.scope.mode==ScopeMode::NativeContext&&br.scope.mode==ScopeMode::NativeContext&&bb.iter().flat_map(|atom|atom.arguments.iter().filter(|v|super::variables(v).is_empty()).map(Value::to_string)).any(|v|members.contains(&v)){Some(ContextLinkKind::SharedCanonicalTerm)}else{None};
    if let Some(kind)=kind{let pins=ar.source_pins.union(&br.source_pins).cloned().collect();links.push((a.clone(),b.clone(),kind,pins));if links.len()>=64{break;}}
   }if links.len()>=64{break;}
  }
  for(a,b,kind,pins)in links{self.link(&a,&b,kind,pins)?;}Ok(())
 }
 /// Return exact current source-backed reference participants, never a
 /// winner by recency. A caller applies the original grammatical profile
 /// and preserves every surviving alternative.
 pub fn live_entity_candidates(&self,knowledge:&ReasonState,time:Option<i64>,project:Option<&str>)->BTreeMap<String,Value>{
  let mut out=BTreeMap::<String,Value>::new();let newest=self.alternatives.iter().map(|a|a.turn_position).max();
  for a in self.alternatives.iter().filter(|a|Some(a.turn_position)==newest){
   let mut nodes=BTreeSet::new();let mut terms=BTreeSet::new();if self.walk_expression(&a.expression,&mut nodes,&mut terms,&mut BTreeSet::new(),0).is_err(){continue;}
   for id in nodes{let Some(n)=self.expressions.get(&id)else{continue;};if n.scope.project_identity.as_deref()!=project||n.scope.mode!=ScopeMode::NativeContext{continue;}
    let Expression::Atom{atom,..}=&n.expression else{continue;};let witnesses=n.proof_references.iter().filter(|p|p.current(knowledge,time)&&!knowledge.live_relation_beliefs(&p.atom.predicate,p.atom.arguments.len(),time).any(|b|b.atom==p.atom.opposite())).collect::<Vec<_>>();if witnesses.is_empty(){continue;}
    for(i,v)in atom.arguments.iter().enumerate(){if atom.predicate=="be"&&i==1||matches!(atom.predicate.as_str(),"event_relation"|"event_grammatical_tense"|"event_source_statement")||atom.predicate=="event_argument"&&i!=2{continue;}let Some(entity)=v.as_str()else{continue;};let row=out.entry(entity.into()).or_insert_with(||json!({"entity":entity,"actualTypedMeaningExpressionIds":[],"actualLiveSourceProofs":[],"canonicalIdentityNotInferredFromLexicalSimilarity":true}));
     let ids=row["actualTypedMeaningExpressionIds"].as_array_mut().unwrap();if !ids.contains(&json!(id)){ids.push(json!(id));}
     let ps=row["actualLiveSourceProofs"].as_array_mut().unwrap();for p in &witnesses{let value=json!(p);if !ps.contains(&value){ps.push(value);}}
    }
   }
  }
  out
 }
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub(crate) struct TruthSupport{pub yes:bool,pub no:bool}
impl TruthSupport{
 pub fn status(self)->&'static str{match(self.yes,self.no){(true,true)=>"inconsistent",(true,false)=>"supported",(false,true)=>"refuted",_=>"unknown"}}
 pub fn from_status(v:&Value)->Self{match v.as_str(){Some("supported")=>Self{yes:true,no:false},Some("refuted")=>Self{yes:false,no:true},Some("inconsistent")=>Self{yes:true,no:true},_=>Self::default()}}
 pub fn negate(self)->Self{Self{yes:self.no,no:self.yes}}
 pub fn combine(values:&[Self],all:bool)->Self{if values.is_empty(){return Self::default();}if all{Self{yes:values.iter().all(|v|v.yes),no:values.iter().any(|v|v.no)}}else{Self{yes:values.iter().any(|v|v.yes),no:values.iter().all(|v|v.no)}}}
}
/// A solver request is generated only from actually admitted typed
/// expression structure, not the original words or response sentences.
#[derive(Clone,Debug)]
pub(crate) enum ProofRequest{
 Ground(Atom),Joined(Vec<Atom>),All(Vec<ProofRequest>),Any(Vec<ProofRequest>),Not(Box<ProofRequest>),
 Quantified{operator:String,binder:String,restriction:Vec<Atom>,conclusion:Atom,outer_negative:bool},
 Hypothetical{assumptions:Vec<Atom>,conclusions:Vec<Atom>},
 ReportedScope{expression:String},Unresolved{expression:String},
}
impl MeaningGraph{
 pub fn proof_request(&self,root:&str,depth:usize)->Option<ProofRequest>{
  if depth>MAX_DEPTH{return None;}let n=self.expressions.get(root)?;
  // Source-attributed and desired meanings require separate source proofs;
  // their bare content cannot be treated as an observed proposition.
  if n.scope.mode!=ScopeMode::NativeContext||matches!(n.qualification,Qualification::SourceAttributed|Qualification::Desired|Qualification::Unresolved){return Some(ProofRequest::ReportedScope{expression:root.into()});}
  match &n.expression{
   Expression::Atom{atom,..}=>Some(if atom.validate(true).is_ok(){ProofRequest::Ground(atom.clone())}else{ProofRequest::Joined(vec![atom.clone()])}),
   Expression::All{children}=>{if let Some(atoms)=self.exact_atoms(root){if atoms.iter().any(|a|a.validate(true).is_err()){return Some(ProofRequest::Joined(atoms));}}Some(ProofRequest::All(children.iter().map(|v|self.proof_request(v,depth+1)).collect::<Option<Vec<_>>>()?))},
   Expression::Any{children}=>Some(ProofRequest::Any(children.iter().map(|v|self.proof_request(v,depth+1)).collect::<Option<Vec<_>>>()?)),
   Expression::Not{child}=>Some(ProofRequest::Not(Box::new(self.proof_request(child,depth+1)?))),
   Expression::Speech{force,content,..} if matches!(force,SpeechForce::Question|SpeechForce::Explain|SpeechForce::Count|SpeechForce::Alternative)=>self.proof_request(content,depth+1),
   Expression::QueryScope{content,class_constraints,excluded_binding}if class_constraints.is_empty()&&excluded_binding.is_none()=>self.proof_request(content,depth+1),
   Expression::Quantified{operator,binder,restriction,conclusion,outer_negative}=>{let term=self.terms.get(binder)?;let TermKind::Variable{name,..}=&term.term else{return None;};let premises=self.exact_atoms(restriction)?;let conclusions=self.exact_atoms(conclusion)?;let [a]=conclusions.as_slice()else{return None;};Some(ProofRequest::Quantified{operator:operator.clone(),binder:name.clone(),restriction:premises,conclusion:a.clone(),outer_negative:*outer_negative})},
   Expression::Conditional{guard,consequence,necessary_only:false,..}=>{let assumptions=self.exact_atoms(guard)?;let conclusions=self.exact_atoms(consequence)?;if assumptions.iter().any(|a|a.validate(true).is_err()){return Some(ProofRequest::Unresolved{expression:root.into()});}Some(ProofRequest::Hypothetical{assumptions,conclusions})},
   _=>Some(ProofRequest::ReportedScope{expression:root.into()}),
  }
 }
 pub fn evaluate_ground(&self,request:&ProofRequest,knowledge:&ReasonState,time:Option<i64>,work:&mut u64,c:&AtomicBool)->Result<(TruthSupport,Value),String>{
  stopped(c)?;if *work==0{return Ok((TruthSupport::default(),json!({"status":"unknown","boundedIncomplete":true})));}*work-=1;
  match request{
   ProofRequest::Ground(atom)=>{let actual=knowledge.query(atom,time)?;let exact_complete=knowledge.query_complete(std::slice::from_ref(atom));let support=if exact_complete&&actual["closureComplete"]==true{TruthSupport::from_status(&actual["status"])}else{TruthSupport::default()};Ok((support,json!({"status":support.status(),"actualNativeProof":actual,"requestedAtom":atom,"actualNativeQueryDependencyClosureComplete":exact_complete,"globalClosureComplete":knowledge.complete(),"absenceNotFalse":true})))},
   ProofRequest::All(children)|ProofRequest::Any(children)=>{let all=matches!(request,ProofRequest::All(_));let mut states=vec![];let mut proof=vec![];for row in children{let(s,p)=self.evaluate_ground(row,knowledge,time,work,c)?;states.push(s);proof.push(p);}let state=TruthSupport::combine(&states,all);Ok((state,json!({"status":state.status(),"kind":if all{"all"}else{"any"},"actualIndependentScopedProofs":proof})))},
   ProofRequest::Not(child)=>{let(s,p)=self.evaluate_ground(child,knowledge,time,work,c)?;let state=s.negate();Ok((state,json!({"status":state.status(),"actualNegatedScopeProof":p,"absenceNotFalse":true})))},
   ProofRequest::Joined(atoms)=>Ok((TruthSupport::default(),json!({"status":"unknown","actualNativeJoinedQueryRequired":atoms,"variableBindingNotAssumed":true}))),
   ProofRequest::Quantified{operator,binder,restriction,conclusion,outer_negative}=>Ok((TruthSupport::default(),json!({"status":"unknown","actualNativeQuantifiedQueryRequired":{"operator":operator,"binder":binder,"restriction":restriction,"conclusion":conclusion,"outerNegative":outer_negative}}))),
   ProofRequest::Hypothetical{assumptions,conclusions}=>Ok((TruthSupport::default(),json!({"status":"unknown","actualNativeIsolatedBranchRequired":{"assumptions":assumptions,"conclusions":conclusions},"materialImplicationNotUsed":true}))),
   ProofRequest::ReportedScope{expression}|ProofRequest::Unresolved{expression}=>Ok((TruthSupport::default(),json!({"status":"unknown","sourceQualifiedScope":expression,"actualWorldTruthNotEstablished":true}))),
  }
 }
}

impl MeaningGraph{
 /// Evaluate the source-qualified meaning itself. Current exact source
 /// permissions/byte witnesses are supplied by the actual source adapter;
 /// a measurement can support a projected relation, not world identity.
 pub fn source_qualified_proof(&self,expression:&str,current_pins:&BTreeSet<String>)->Option<Value>{
  let node=self.expressions.get(expression)?;
  if !node.source_support_sets.iter().any(|set|set.is_subset(current_pins)){return Some(json!({"expression":expression,"status":"original-source-scope-unavailable","worldTruthEstablished":false}));}
  let supported=self.context_links.iter().filter(|l|l.from==expression&&l.kind==ContextLinkKind::SupportingEvidence&&l.source_pins.is_subset(current_pins)).map(|l|l.to.clone()).collect::<Vec<_>>();
  let contrary=self.context_links.iter().filter(|l|l.from==expression&&l.kind==ContextLinkKind::ContraryEvidence&&l.source_pins.is_subset(current_pins)).map(|l|l.to.clone()).collect::<Vec<_>>();
  let requirements=self.context_links.iter().filter(|l|l.from==expression&&l.kind==ContextLinkKind::SourceDependency).collect::<Vec<_>>();
  let unresolved_dependency=requirements.iter().any(|l|!l.source_pins.is_subset(current_pins)||self.expressions.get(&l.to).is_none());
  let status=if !supported.is_empty()&&!contrary.is_empty(){"source-interpretation-contested"}else if unresolved_dependency{"source-dependency-unresolved"}else{match node.qualification{Qualification::ObservedSourceMeasurement=>"exact-source-measurement-supported",Qualification::CompetingInterpretation=>"competing-source-interpretation",Qualification::SourceAttributed=>"source-attributed",Qualification::Hypothetical=>"conditional-source-interpretation",_=>"source-meaning-not-established-as-observation"}};
  Some(json!({"actualNativeMeaningExpression":expression,"actualQualification":node.qualification,"status":status,"actualSourcePinIds":node.source_pins,"actualSourceSupportExpressionIds":supported,"actualSourceContraryExpressionIds":contrary,"actualSourceDependencyExpressionIds":requirements.iter().map(|l|&l.to).collect::<Vec<_>>(),"sourcePermissionNotInferredFromHistory":true,"physicalIdentityEstablished":false,"worldTruthEstablished":false,"externalEffectsAuthorized":false}))
 }
}
