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

pub const SCHEMA:&str="asterion.control.native-meaning-graph/1";


fn digest(domain:&str,v:&Value)->Result<String,String>{asterion_store::operative::digest(domain,v).map_err(|e|e.to_string())}
fn body<T:Serialize>(v:&T)->Result<Value,String>{serde_json::to_value(v).map_err(|e|e.to_string())}
fn key<T:Serialize>(domain:&str,v:&T)->Result<String,String>{digest(domain,&body(v)?)}
fn hex64(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn stopped(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native semantic context".into())}else{Ok(())}}

#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="kebab-case")]
pub enum Modality{OwnerUtterance,NativeKnowledge,OriginalDocument,Image,Video,Audio,Screen,StructuredWork,LearnedSource,Unknown}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct SourcePin{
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
pub enum ScopeMode{NativeContext,SourceAttributed,Hypothetical,Desired,Observation,Reported,Unresolved}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct ContextScope{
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
pub enum TermKind{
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
pub struct TermNode{pub scope:String,pub term:TermKind}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="kebab-case")]
pub enum Qualification{NativeAdmittedMeaning,ExplicitOwnerStatement,SourceAttributed,ObservedSourceMeasurement,ProofBacked,Hypothetical,Desired,CompetingInterpretation,Unresolved}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(rename_all="kebab-case")]
pub enum SpeechForce{Assert,Question,Explain,Correct,Goal,Plan,Compare,Count,Alternative,Report,Other}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(tag="kind",rename_all="kebab-case")]
pub enum Expression{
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
pub struct SourceRole{pub role:String,pub term:String,pub original_span:Option<[u64;2]>,pub span_coordinate:String}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct TypeConstraint{pub variable_term:String,pub class_term:String,pub original_descriptor:Value,pub original_role_position:Option<u64>}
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
pub struct ProofReference{pub atom:Atom,pub belief_id:String,pub source_roots:BTreeSet<String>,pub original_time:Option<i64>,pub epistemic:Value,pub valid_interval:Value}
impl ProofReference{
 pub fn current(&self,knowledge:&ReasonState,time:Option<i64>)->bool{
  knowledge.live_relation_beliefs(&self.atom.predicate,self.atom.arguments.len(),time).any(|b|b.id==self.belief_id&&b.atom==self.atom&&b.sources==self.source_roots&&!b.epistemic.conditional()&&body(&b.epistemic).ok().as_ref()==Some(&self.epistemic)&&body(&b.valid).ok().as_ref()==Some(&self.valid_interval))
 }
}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct ExpressionNode{
 pub scope:ContextScope,pub expression:Expression,pub qualification:Qualification,
 pub source_pins:BTreeSet<String>,
 pub source_support_sets:Vec<BTreeSet<String>>,
 #[serde(default,skip_serializing_if="Vec::is_empty")]pub proof_references:Vec<ProofReference>,
}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="kebab-case")]
pub enum Admission{IndependentlyAdmitted,CompetingCompleteReading,StructuralAlternative,Unresolved}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct Alternative{
 pub expression:String,pub original_source_pin:String,pub original_meaning_digest:String,pub admission:Admission,pub turn_position:u64,
 #[serde(default,skip_serializing_if="Option::is_none")]pub original_span:Option<[u64;2]>,
}
#[derive(Clone,Copy,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="kebab-case")]
pub enum ContextLinkKind{ExactSemanticContent,SharedCanonicalTerm,SourceDependency,ExplicitCorrection,TemporalContinuation,DerivedFrom,SupportingEvidence,ContraryEvidence}
#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct ContextLink{pub from:String,pub to:String,pub kind:ContextLinkKind,pub source_pins:BTreeSet<String>}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct MeaningGraph{
 pub schema:String,pub sources:BTreeMap<String,SourcePin>,pub terms:BTreeMap<String,TermNode>,pub expressions:BTreeMap<String,ExpressionNode>,
 pub alternatives:Vec<Alternative>,#[serde(default)]pub context_links:Vec<ContextLink>,
 #[serde(skip)]admission_limit:Option<u64>,#[serde(skip)]admitted_bytes:u64,
 #[serde(skip)]links_by_source:BTreeMap<String,Vec<usize>>,#[serde(skip)]indexed_link_count:usize,
 #[serde(skip)]alternatives_by_expression:BTreeMap<String,Vec<usize>>,#[serde(skip)]indexed_alternative_count:usize,
}
impl Default for MeaningGraph{fn default()->Self{Self{schema:SCHEMA.into(),sources:BTreeMap::new(),terms:BTreeMap::new(),expressions:BTreeMap::new(),alternatives:vec![],context_links:vec![],admission_limit:None,admitted_bytes:0,links_by_source:BTreeMap::new(),indexed_link_count:0,alternatives_by_expression:BTreeMap::new(),indexed_alternative_count:0}}}
impl PartialEq for MeaningGraph{fn eq(&self,other:&Self)->bool{self.schema==other.schema&&self.sources==other.sources&&self.terms==other.terms&&self.expressions==other.expressions&&self.alternatives==other.alternatives&&self.context_links==other.context_links}}
impl Eq for MeaningGraph{}
fn extent<T:Serialize>(v:&T)->Result<u64,String>{struct Count(u64);impl std::io::Write for Count{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0=self.0.checked_add(bytes.len()as u64).ok_or_else(||std::io::Error::other("meaning graph extent overflow"))?;Ok(bytes.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}let mut count=Count(0);serde_json::to_writer(&mut count,v).map_err(|e|e.to_string())?;Ok(count.0)}
impl MeaningGraph{
 /// Runtime-only, renewable serialized allocation share. No field, role,
 /// graph node, source or alternative count defines semantic expressivity.
 pub fn set_resource_budget(&mut self,serialized_bytes:u64)->Result<(),String>{self.admitted_bytes=extent(self)?;self.admission_limit=Some(serialized_bytes);Ok(())}
 fn reserve<T:Serialize>(&mut self,row:&T)->Result<(),String>{if let Some(limit)=self.admission_limit{let next=self.admitted_bytes.saturating_add(extent(row)?).saturating_add(96);if next>limit{return Err(format!("E_RESOURCE: native meaning graph requires at least {next} serialized bytes of renewable allocation"));}self.admitted_bytes=next;}Ok(())}
 // Native graph lookup indexes are derived from exact serialized rows.
 // They are never evidence, are not serialized, and are rebuilt after
 // source withdrawal or pruning. Repeated source scopes no longer require
 // scanning each unrelated relationship or alternative.
 fn ensure_link_index(&mut self){
  if self.indexed_link_count==self.context_links.len(){return;}self.links_by_source.clear();
  for (i,l) in self.context_links.iter().enumerate(){self.links_by_source.entry(l.from.clone()).or_default().push(i);}self.indexed_link_count=self.context_links.len();
 }
 fn ensure_alternative_index(&mut self){
  if self.indexed_alternative_count==self.alternatives.len(){return;}self.alternatives_by_expression.clear();
  for(i,a)in self.alternatives.iter().enumerate(){self.alternatives_by_expression.entry(a.expression.clone()).or_default().push(i);}self.indexed_alternative_count=self.alternatives.len();
 }
 fn insert_link_row(&mut self,row:ContextLink,charge:bool)->Result<bool,String>{
  self.ensure_link_index();
  if self.links_by_source.get(&row.from).is_some_and(|indices|indices.iter().any(|i|self.context_links[*i]==row)){return Ok(false);}
  if charge{self.reserve(&row)?;}self.links_by_source.entry(row.from.clone()).or_default().push(self.context_links.len());self.context_links.push(row);self.indexed_link_count=self.context_links.len();Ok(true)
 }
 fn insert_alternative_row(&mut self,row:Alternative,charge:bool)->Result<bool,String>{
  self.ensure_alternative_index();if self.alternatives_by_expression.get(&row.expression).is_some_and(|indices|indices.iter().any(|i|self.alternatives[*i]==row)){return Ok(false);}
  if charge{self.reserve(&row)?;}self.alternatives_by_expression.entry(row.expression.clone()).or_default().push(self.alternatives.len());self.alternatives.push(row);self.indexed_alternative_count=self.alternatives.len();Ok(true)
 }
 fn linked_from<'a>(&'a self,expression:&'a str)->Box<dyn Iterator<Item=&'a ContextLink>+'a>{
  if self.indexed_link_count==self.context_links.len(){Box::new(self.links_by_source.get(expression).into_iter().flatten().map(|i|&self.context_links[*i]))}
  else{Box::new(self.context_links.iter().filter(move|l|l.from==expression))}
 }
 pub fn add_source(&mut self,source:SourcePin)->Result<String,String>{let id=source.identity()?;if !self.sources.contains_key(&id){self.reserve(&source)?;}if self.sources.get(&id).is_some_and(|v|v!=&source){return Err("E_INTEGRITY: conflicting source pin identity".into());}self.sources.insert(id.clone(),source);Ok(id)}
 pub fn add_term(&mut self,scope:&ContextScope,term:TermKind)->Result<String,String>{
  scope.validate()?;let node=TermNode{scope:if let TermKind::Variable{binder,..}=&term{binder.clone()}else{scope.identity.clone()},term};let id=key("control.meaning.term",&node)?;
  if !self.terms.contains_key(&id){self.reserve(&node)?;}
  if let TermKind::Proposition{expression}=&node.term{if !self.expressions.contains_key(expression){return Err("E_INTEGRITY: proposition term has no expression".into());}}
  self.terms.insert(id.clone(),node);Ok(id)
 }
 fn term(&mut self,scope:&ContextScope,v:&Value,role:Option<&str>,pin:&str,q:Qualification,_depth:usize)->Result<String,String>{
  enum Task<'a>{Visit(&'a Value,Option<String>),Structure(&'a Value,Vec<String>),Proposition(Atom,usize)}
  let mut pending=vec![Task::Visit(v,role.map(str::to_owned))];let mut built=Vec::<String>::new();
  while let Some(task)=pending.pop(){match task{
   Task::Visit(value,role)=>{
    if let Some(name)=super::terms::variable(value){built.push(self.add_term(scope,TermKind::Variable{name:name.into(),binder:scope.binding_scope.clone().unwrap_or_else(||scope.identity.clone())})?);continue;}
    if let Some(inner)=value.as_object().filter(|o|o.len()==1).and_then(|o|o.get("proposition")){
     let atom:Atom=serde_json::from_value(inner.clone()).map_err(|e|format!("E_TYPE: proposition term: {e}"))?;atom.validate(false)?;
     let count=atom.arguments.len();let actual=inner.get("arguments").or_else(||inner.get("args")).and_then(Value::as_array).map(Vec::as_slice).unwrap_or(&[]);
     if actual.len()!=count{return Err("E_INTEGRITY: original proposition argument extent".into());}let children=actual.iter().enumerate().map(|(i,v)|(v,Self::atom_arg_role(&atom,i).map(str::to_owned))).collect::<Vec<_>>();
     pending.push(Task::Proposition(atom,count));for(child,role)in children.into_iter().rev(){pending.push(Task::Visit(child,role));}continue;
    }
    if let Some(t)=value.as_str(){let kind=match role.as_deref(){Some("concept")=>{let(namespace,_)=t.split_once(':').unwrap_or(("native-class",t));TermKind::Concept{namespace:namespace.into(),identity:t.into()}},Some("event")=>TermKind::Event{identity:t.into()},_=>TermKind::Entity{canonical:value.clone()}};built.push(self.add_term(scope,kind)?);}
    else if value.is_object()||value.is_array(){let children=if let Some(o)=value.as_object(){o.iter().map(|(k,v)|(k.clone(),v)).collect::<Vec<_>>()}else{value.as_array().unwrap().iter().enumerate().map(|(i,v)|(i.to_string(),v)).collect()};let keys=children.iter().map(|(k,_)|k.clone()).collect();pending.push(Task::Structure(value,keys));for(_,child)in children.into_iter().rev(){pending.push(Task::Visit(child,None));}}
    else{built.push(self.add_term(scope,TermKind::Literal{value:value.clone()})?);}
   },
   Task::Structure(value,keys)=>{if built.len()<keys.len(){return Err("E_INTEGRITY: structured term construction stack".into());}let ids=built.split_off(built.len()-keys.len());let components=keys.into_iter().zip(ids).collect();built.push(self.add_term(scope,TermKind::Structure{value:value.clone(),components})?);},
   Task::Proposition(atom,count)=>{if built.len()<count{return Err("E_INTEGRITY: proposition term construction stack".into());}let terms=built.split_off(built.len()-count);let expr=self.atom_with_terms(scope,&atom,terms,pin,q.clone())?;built.push(self.add_term(scope,TermKind::Proposition{expression:expr})?);}
  }}
  if built.len()!=1{return Err("E_INTEGRITY: native term construction stack".into());}Ok(built.pop().unwrap())
 }
 fn atom_arg_role(atom:&Atom,i:usize)->Option<&'static str>{if atom.predicate=="be"&&i==1{Some("concept")}else if atom.predicate.starts_with("event_")&&i==0||matches!(atom.predicate.as_str(),"event_before"|"event_overlap"|"event_reported_cause"|"event_reported_contrast"|"event_temporal_association")&&i==1{Some("event")}else if atom.predicate=="event_relation"&&i==1{Some("concept")}else{None}}
 fn atom_with_terms(&mut self,scope:&ContextScope,atom:&Atom,terms:Vec<String>,pin:&str,q:Qualification)->Result<String,String>{
  let(namespace,_)=atom.predicate.split_once(':').unwrap_or(("native-predicate",atom.predicate.as_str()));let predicate=self.add_term(scope,TermKind::Concept{namespace:namespace.into(),identity:atom.predicate.clone()})?;
  self.add_expression(scope,Expression::Atom{atom:atom.clone(),predicate_term:predicate,argument_terms:terms},q,BTreeSet::from([pin.into()]))
 }
 fn atom_inner(&mut self,scope:&ContextScope,atom:&Atom,pin:&str,q:Qualification,_depth:usize)->Result<String,String>{
  atom.validate(false)?;let mut terms=vec![];for(i,v)in atom.arguments.iter().enumerate(){terms.push(self.term(scope,v,Self::atom_arg_role(atom,i),pin,q.clone(),0)?);}self.atom_with_terms(scope,atom,terms,pin,q)
 }
 pub fn add_atom(&mut self,scope:&ContextScope,atom:&Atom,pin:&str,q:Qualification)->Result<String,String>{self.atom_inner(scope,atom,pin,q,0)}
 pub fn add_expression(&mut self,scope:&ContextScope,expression:Expression,qualification:Qualification,source_pins:BTreeSet<String>)->Result<String,String>{
  scope.validate()?;if source_pins.is_empty()||source_pins.iter().any(|id|!self.sources.contains_key(id)){return Err("E_SOURCE: expression source pin missing".into());}
  if expression.children().iter().any(|id|!self.expressions.contains_key(*id))||expression.terms().iter().any(|id|!self.terms.contains_key(*id)){return Err("E_INTEGRITY: expression references unadmitted meaning node".into());}
  let id=key("control.meaning.expression",&json!([scope,expression,qualification]))?;

  if self.expressions.contains_key(&id){let is_new=!self.expressions[&id].source_support_sets.contains(&source_pins);if is_new{self.reserve(&source_pins)?;let old=self.expressions.get_mut(&id).unwrap();old.source_support_sets.push(source_pins.clone());old.source_pins.extend(source_pins);}return Ok(id);}
  let node=ExpressionNode{scope:scope.clone(),expression,qualification,source_pins:source_pins.clone(),source_support_sets:vec![source_pins],proof_references:vec![]};self.reserve(&node)?;self.expressions.insert(id.clone(),node);Ok(id)
 }
 pub fn add_conjunction(&mut self,scope:&ContextScope,children:Vec<String>,q:Qualification,pin:&str)->Result<String,String>{
  if children.is_empty(){return Err("E_SCOPE: empty semantic conjunction".into());}if children.len()==1{return Ok(children[0].clone());}
  self.add_expression(scope,Expression::All{children},q,BTreeSet::from([pin.into()]))
 }
 pub fn admit_alternative(&mut self,expression:String,pin:String,meaning_digest:String,admission:Admission,turn_position:u64,span:Option<[u64;2]>)->Result<(),String>{
  if !self.expressions.contains_key(&expression)||!self.sources.contains_key(&pin)||!hex64(&meaning_digest)||span.is_some_and(|[a,b]|a>=b){return Err("E_INTEGRITY: original semantic alternative binding".into());}
  let a=Alternative{expression,original_source_pin:pin,original_meaning_digest:meaning_digest,admission,turn_position,original_span:span};
  self.insert_alternative_row(a,true)?;Ok(())
 }
 pub fn attach_live_proof(&mut self,expression:&str,witness:&Value,knowledge:&ReasonState,time:Option<i64>)->Result<bool,String>{
  let Some(row)=self.expressions.get(expression)else{return Ok(false);};let Expression::Atom{atom,..}=&row.expression else{return Ok(false);};
  if !matches!(row.scope.mode,ScopeMode::NativeContext|ScopeMode::Observation)||matches!(row.qualification,Qualification::Hypothetical|Qualification::Desired|Qualification::SourceAttributed|Qualification::Unresolved){return Ok(false);}
  let Some(id)=witness["belief"].as_str().or_else(||witness["id"].as_str())else{return Ok(false);};
  let Some(b)=knowledge.live_relation_beliefs(&atom.predicate,atom.arguments.len(),time).find(|b|b.id==id&&b.atom==*atom&&!b.epistemic.conditional()&&witness["sources"]==json!(b.sources))else{return Ok(false);};
  let proof=ProofReference{atom:atom.clone(),belief_id:b.id.clone(),source_roots:b.sources.clone(),original_time:time,epistemic:body(&b.epistemic)?,valid_interval:body(&b.valid)?};
  if !row.proof_references.contains(&proof){self.reserve(&proof)?;self.expressions.get_mut(expression).unwrap().proof_references.push(proof);}Ok(true)
 }
 pub fn link(&mut self,from:&str,to:&str,kind:ContextLinkKind,pins:BTreeSet<String>)->Result<bool,String>{
  if from==to||!self.expressions.contains_key(from)||!self.expressions.contains_key(to)||pins.iter().any(|p|!self.sources.contains_key(p)){return Ok(false);}
  let row=ContextLink{from:from.into(),to:to.into(),kind,source_pins:pins};self.insert_link_row(row,true)
 }
 pub fn require_source_dependencies(&mut self,root:&str,pins:&BTreeSet<String>)->Result<(),String>{
  if pins.iter().any(|id|!self.sources.contains_key(id)){return Err("E_SOURCE: required semantic dependency has no source pin".into());}
  let row=self.expressions.get(root).ok_or("E_INTEGRITY: required semantic dependency expression")?;
  let additional=row.source_support_sets.iter().map(|set|pins.difference(set).cloned().collect::<BTreeSet<_>>()).collect::<Vec<_>>();
  if additional.iter().any(|set|!set.is_empty()){self.reserve(&additional)?;}let row=self.expressions.get_mut(root).unwrap();
  for support in &mut row.source_support_sets{support.extend(pins.iter().cloned());}row.source_pins.extend(pins.iter().cloned());Ok(())
 }
 pub fn roots(&self)->BTreeSet<String>{let mut r=self.sources.values().map(|s|s.root.clone()).collect::<BTreeSet<_>>();for n in self.expressions.values(){for proof in &n.proof_references{r.extend(proof.source_roots.clone());}}r}
}

impl MeaningGraph{
 fn walk_from(&self,is_expression:bool,id:&str,expressions:&mut BTreeSet<String>,terms:&mut BTreeSet<String>,active:&mut BTreeSet<String>)->Result<(),String>{
  let mut pending=vec![(false,is_expression,id.to_owned())];
  while let Some((exit,is_expr,id))=pending.pop(){let active_key=format!("{}:{id}",if is_expr{"e"}else{"t"});
   if exit{active.remove(&active_key);continue;}
   if active.contains(&active_key){return Err("E_INTEGRITY: cyclic native meaning graph".into());}
   if is_expr{
    if !expressions.insert(id.clone()){continue;}
    let row=self.expressions.get(&id).ok_or("E_INTEGRITY: meaning expression reference")?;active.insert(active_key);pending.push((true,true,id));
    for term in row.expression.terms(){pending.push((false,false,term.to_owned()));}for child in row.expression.children(){pending.push((false,true,child.to_owned()));}
   }else{
    if !terms.insert(id.clone()){continue;}
    let row=self.terms.get(&id).ok_or("E_INTEGRITY: meaning term reference")?;active.insert(active_key);pending.push((true,false,id));
    match &row.term{TermKind::Proposition{expression}=>pending.push((false,true,expression.clone())),TermKind::Structure{components,..}=>for child in components.values(){pending.push((false,false,child.clone()));},_=>{}}
   }
  }Ok(())
 }
 fn walk_expression(&self,id:&str,expressions:&mut BTreeSet<String>,terms:&mut BTreeSet<String>,active:&mut BTreeSet<String>,_depth:usize)->Result<(),String>{self.walk_from(true,id,expressions,terms,active)}
 fn walk_term(&self,id:&str,expressions:&mut BTreeSet<String>,terms:&mut BTreeSet<String>,active:&mut BTreeSet<String>,_depth:usize)->Result<(),String>{self.walk_from(false,id,expressions,terms,active)}
 fn term_value(&self,id:&str)->Option<Value>{match &self.terms.get(id)?.term{
  TermKind::Entity{canonical}=>Some(canonical.clone()),TermKind::Event{identity}=>Some(json!(identity)),TermKind::Variable{name,..}=>Some(json!({"var":name})),TermKind::Literal{value}|TermKind::Structure{value,..}=>Some(value.clone()),
  TermKind::Concept{identity,..}=>Some(json!(identity)),
  TermKind::Proposition{expression}=>{let n=self.expressions.get(expression)?;let Expression::Atom{atom,..}=&n.expression else{return None;};Some(json!({"proposition":atom}))}
 }}
 pub fn validate(&self)->Result<(),String>{
  if self.schema!=SCHEMA{return Err("E_INTEGRITY: native meaning graph schema".into());}
  for(id,row)in &self.sources{if row.identity()?!=*id{return Err("E_INTEGRITY: native meaning source digest".into());}}
  for(id,row)in &self.terms{if key("control.meaning.term",row)?!=*id{return Err("E_INTEGRITY: native meaning term digest".into());}}
  let mut visited_expr=BTreeSet::new();let mut visited_term=BTreeSet::new();let mut active=BTreeSet::new();
  for(id,row)in &self.expressions{
   row.scope.validate()?;if key("control.meaning.expression",&json!([row.scope,row.expression,row.qualification]))?!=*id||row.source_pins.is_empty()||row.source_pins.iter().any(|p|!self.sources.contains_key(p))||row.source_support_sets.is_empty()||row.source_support_sets.iter().any(|p|p.is_empty()||!p.is_subset(&row.source_pins))||row.source_support_sets.iter().flat_map(|p|p.iter().cloned()).collect::<BTreeSet<_>>()!=row.source_pins{return Err("E_INTEGRITY: native expression digest or source pins".into());}
   if let Expression::Atom{atom,argument_terms,predicate_term}= &row.expression{atom.validate(false)?;if atom.arguments.len()!=argument_terms.len()||self.term_value(predicate_term)!=Some(json!(atom.predicate))||argument_terms.iter().zip(&atom.arguments).any(|(term,value)|self.term_value(term).as_ref()!=Some(value)){return Err("E_INTEGRITY: atom/typed argument correspondence".into());}}
   if row.proof_references.iter().any(|p|!matches!(&row.expression,Expression::Atom{atom,..}if *atom==p.atom)){return Err("E_INTEGRITY: expression proof witness target".into());}
   self.walk_expression(id,&mut visited_expr,&mut visited_term,&mut active,0)?;
  }
  for id in self.terms.keys(){self.walk_term(id,&mut visited_expr,&mut visited_term,&mut active,0)?;}
  for a in &self.alternatives{if !self.expressions.contains_key(&a.expression)||!self.sources.contains_key(&a.original_source_pin)||!hex64(&a.original_meaning_digest)||a.original_span.is_some_and(|[x,y]|x>=y){return Err("E_INTEGRITY: retained semantic alternative".into());}}
  for l in &self.context_links{if !self.expressions.contains_key(&l.from)||!self.expressions.contains_key(&l.to)||l.source_pins.iter().any(|p|!self.sources.contains_key(p)){return Err("E_INTEGRITY: retained context edge".into());}}
  Ok(())
 }
 fn retain_reachable(&mut self)->Result<(),String>{
  self.ensure_link_index();let mut expressions=BTreeSet::new();let mut terms=BTreeSet::new();
  let mut pending=self.alternatives.iter().filter(|a|self.expressions.contains_key(&a.expression)).map(|a|(true,a.expression.clone())).collect::<Vec<_>>();
  // Dependency closure across syntactic nodes and actual context links.
  // Each node is visited once, including long inference/visual dependency
  // chains; lexical proximity alone cannot retain an unrelated context.
  while let Some((is_expression,id))=pending.pop(){
   if is_expression{
    if !expressions.insert(id.clone()){continue;}let row=self.expressions.get(&id).ok_or("E_INTEGRITY: retained meaning expression reference")?;
    pending.extend(row.expression.terms().into_iter().map(|v|(false,v.to_owned())));pending.extend(row.expression.children().into_iter().map(|v|(true,v.to_owned())));
    for link in self.linked_from(&id){if matches!(link.kind,ContextLinkKind::DerivedFrom|ContextLinkKind::ExplicitCorrection|ContextLinkKind::SourceDependency|ContextLinkKind::SupportingEvidence|ContextLinkKind::ContraryEvidence)&&self.expressions.contains_key(&link.to){pending.push((true,link.to.clone()));}}
   }else{
    if !terms.insert(id.clone()){continue;}let row=self.terms.get(&id).ok_or("E_INTEGRITY: retained meaning term reference")?;
    match &row.term{TermKind::Proposition{expression}=>pending.push((true,expression.clone())),TermKind::Structure{components,..}=>pending.extend(components.values().cloned().map(|v|(false,v))),_=>{}}
   }
  }
  self.expressions.retain(|id,_|expressions.contains(id));self.terms.retain(|id,_|terms.contains(id));self.context_links.retain(|l|expressions.contains(&l.from)&&expressions.contains(&l.to));self.links_by_source.clear();self.indexed_link_count=0;self.alternatives_by_expression.clear();self.indexed_alternative_count=0;
  let mut pins=self.expressions.values().flat_map(|r|r.source_pins.iter().cloned()).collect::<BTreeSet<_>>();pins.extend(self.alternatives.iter().map(|r|r.original_source_pin.clone()));pins.extend(self.context_links.iter().flat_map(|l|l.source_pins.iter().cloned()));self.sources.retain(|id,_|pins.contains(id));Ok(())
 }
 /// Resource use of the current immutable semantic cohort, without cloning
 /// or serializing it into an intermediate buffer.
 pub fn admitted_extent(&self)->Result<u64,String>{if self.admission_limit.is_some(){Ok(self.admitted_bytes)}else{extent(self)}}
 /// Admit an independently constructed modality transaction. Unlike historical
 /// cohort replacement, this operation cannot evict current owner meaning or
 /// validated proof. Only touched expression rows are journaled for rollback.
 pub fn merge_preserving(&mut self,other:MeaningGraph,serialized_bytes:u64)->Result<(),String>{
  other.validate()?;
  for(id,p)in &other.sources{if self.sources.get(id).is_some_and(|v|v!=p){return Err("E_INTEGRITY: modality source identity".into());}}
  for(id,t)in &other.terms{if self.terms.get(id).is_some_and(|v|v!=t){return Err("E_INTEGRITY: modality term identity".into());}}
  for(id,e)in &other.expressions{if self.expressions.get(id).is_some_and(|old|old.scope!=e.scope||old.expression!=e.expression||old.qualification!=e.qualification){return Err("E_INTEGRITY: modality expression identity".into());}}
  let mut new_sources=Vec::new();let mut new_terms=Vec::new();let mut old_expressions=BTreeMap::new();let mut new_expressions=Vec::new();
  let original_alternatives=self.alternatives.len();let original_links=self.context_links.len();
  for(id,p)in other.sources{if !self.sources.contains_key(&id){new_sources.push(id.clone());self.sources.insert(id,p);}}
  for(id,t)in other.terms{if !self.terms.contains_key(&id){new_terms.push(id.clone());self.terms.insert(id,t);}}
  for(id,e)in other.expressions{
   if let Some(old)=self.expressions.get_mut(&id){
    if *old==e{continue;}old_expressions.insert(id,old.clone());
    for set in e.source_support_sets{if !old.source_support_sets.contains(&set){old.source_support_sets.push(set);}}
    old.source_pins.extend(e.source_pins);for p in e.proof_references{if !old.proof_references.contains(&p){old.proof_references.push(p);}}
   }else{new_expressions.push(id.clone());self.expressions.insert(id,e);}
  }
  let result=(||->Result<u64,String>{
   for a in other.alternatives{self.insert_alternative_row(a,false)?;}
   for l in other.context_links{self.insert_link_row(l,false)?;}
   let n=extent(self)?;if n>serialized_bytes{return Err("E_RESOURCE: optional semantic modality requires larger renewable grant".into());}
   self.validate()?;Ok(n)
  })();
  match result{Ok(n)=>{self.admission_limit=Some(serialized_bytes);self.admitted_bytes=n;Ok(())},Err(error)=>{
   for id in new_sources{self.sources.remove(&id);}for id in new_terms{self.terms.remove(&id);}for id in new_expressions{self.expressions.remove(&id);}for(id,row)in old_expressions{self.expressions.insert(id,row);}
   self.alternatives.truncate(original_alternatives);self.context_links.truncate(original_links);
   self.links_by_source.clear();self.indexed_link_count=0;self.alternatives_by_expression.clear();self.indexed_alternative_count=0;Err(error)
  }}
 }
 pub fn merge_resource_scoped(&mut self,other:&MeaningGraph,serialized_bytes:u64)->Result<Vec<Value>,String>{
  other.validate()?;
  for(id,p)in &other.sources{if self.sources.get(id).is_some_and(|v|v!=p){return Err("E_INTEGRITY: context merge source identity".into());}self.sources.insert(id.clone(),p.clone());}
  for(id,t)in &other.terms{if self.terms.get(id).is_some_and(|v|v!=t){return Err("E_INTEGRITY: context merge term identity".into());}self.terms.insert(id.clone(),t.clone());}
  for(id,e)in &other.expressions{if let Some(old)=self.expressions.get_mut(id){if old.scope!=e.scope||old.expression!=e.expression||old.qualification!=e.qualification{return Err("E_INTEGRITY: context merge expression identity".into());}for set in &e.source_support_sets{if !old.source_support_sets.contains(set){old.source_support_sets.push(set.clone());}}old.source_pins.extend(e.source_pins.iter().cloned());for p in &e.proof_references{if !old.proof_references.contains(p){old.proof_references.push(p.clone());}}}else{self.expressions.insert(id.clone(),e.clone());}}
  for a in &other.alternatives{self.insert_alternative_row(a.clone(),false)?;}
  for l in &other.context_links{self.insert_link_row(l.clone(),false)?;}
  // Preserve every current alternative together; older active cohorts leave
  // this in-memory projection only if the actual serialized grant requires
  // it. Report exact evicted turn identities for source re-acquisition.
  let current=other.alternatives.iter().map(|v|v.turn_position).max().unwrap_or(0);let mut evicted=vec![];
  self.retain_reachable()?;
  while extent(self)?>serialized_bytes{
   let Some(old)=self.alternatives.iter().map(|a|a.turn_position).filter(|v|*v!=current).min()else{return Err("E_RESOURCE: current complete semantic cohort requires larger renewable memory grant".into());};
   for a in self.alternatives.iter().filter(|a|a.turn_position==old){if let Some(source)=self.sources.get(&a.original_source_pin){evicted.push(json!({"turnPosition":old,"originalSource":source,"originalMeaningDigest":a.original_meaning_digest,"sourcePermissionMustBeRevalidatedBeforeReacquisition":true}));}}
   self.alternatives.retain(|a|a.turn_position!=old);self.retain_reachable()?;
  }
  self.set_resource_budget(serialized_bytes)?;self.validate()?;Ok(evicted)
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
  loop{
   let expr=next.expressions.keys().cloned().collect::<BTreeSet<_>>();let term=next.terms.keys().cloned().collect::<BTreeSet<_>>();
   let before=(expr.len(),term.len());next.terms.retain(|_,t|match &t.term{TermKind::Proposition{expression}=>expr.contains(expression),TermKind::Structure{components,..}=>components.values().all(|v|term.contains(v)),_=>true});
   let live_terms=next.terms.keys().cloned().collect::<BTreeSet<_>>();
   next.expressions.retain(|_,r|r.expression.children().iter().all(|v|expr.contains(*v))&&r.expression.terms().iter().all(|v|live_terms.contains(*v)));
   if before==(next.expressions.len(),next.terms.len()){break;}
  }
  let live_expressions=next.expressions.keys().cloned().collect::<BTreeSet<_>>();let live_pins=next.sources.keys().cloned().collect::<BTreeSet<_>>();
  next.alternatives.retain(|a|live_expressions.contains(&a.expression)&&live_pins.contains(&a.original_source_pin));next.context_links.retain(|l|live_expressions.contains(&l.from)&&live_expressions.contains(&l.to)&&l.source_pins.is_disjoint(&pins));next.indexed_link_count=usize::MAX;next.indexed_alternative_count=usize::MAX;next.retain_reachable()?;next.validate()?;Ok(next)
 }
 fn conjunction_atoms(&self,root:&str,native:bool)->Option<Vec<Atom>>{
  let mut result=Vec::new();let mut pending=vec![(false,root)];let mut active=BTreeSet::new();
  while let Some((exit,id))=pending.pop(){if exit{active.remove(id);continue;}if !active.insert(id){return None;}let row=self.expressions.get(id)?;
   if native&&(row.scope.mode!=ScopeMode::NativeContext||matches!(row.qualification,Qualification::SourceAttributed|Qualification::Hypothetical|Qualification::Desired|Qualification::Unresolved)){return None;}
   pending.push((true,id));match &row.expression{Expression::Atom{atom,..}=>result.push(atom.clone()),Expression::All{children}=>pending.extend(children.iter().rev().map(|v|(false,v.as_str()))),Expression::Speech{content,..}=>pending.push((false,content)),Expression::QueryScope{content,class_constraints,..}if native&&class_constraints.is_empty()=>pending.push((false,content)),_=>return None}
  }Some(result)
 }
 pub fn exact_atoms(&self,root:&str)->Option<Vec<Atom>>{self.conjunction_atoms(root,false)}
 pub fn native_atoms(&self,root:&str)->Option<Vec<Atom>>{self.conjunction_atoms(root,true)}
 pub fn exact_native_query(&self,root:&str)->Option<(SpeechForce,Vec<Atom>)>{
  let row=self.expressions.get(root)?;if row.scope.mode!=ScopeMode::NativeContext{return None;}
  let Expression::Speech{force,content,..}=&row.expression else{return None;};
  if !matches!(force,SpeechForce::Question|SpeechForce::Explain|SpeechForce::Count|SpeechForce::Alternative){return None;}
  let child=self.expressions.get(content)?;if child.scope.mode!=ScopeMode::NativeContext{return None;}
  Some((force.clone(),self.native_atoms(content)?))
 }
 /// Exact semantic adjacency that can drive context activation. It never
 /// establishes identity of distinct source-scoped terms or lexical senses.
 pub fn relate_current(&mut self,current:&BTreeSet<String>)->Result<BTreeSet<String>,String>{
  // Indexed exact atom/term postings eliminate pairwise cross-turn scans.
  // Optional adjacency is only a retrieval aid; source dependency links
  // are separately retained in their entirety.
  let roots=self.alternatives.iter().map(|a|a.expression.clone()).collect::<BTreeSet<_>>();
  type PostingKey=(Option<String>,String);let mut atoms=BTreeMap::<PostingKey,BTreeSet<String>>::new();let mut terms=BTreeMap::<PostingKey,BTreeSet<String>>::new();
  let positions=self.alternatives.iter().fold(BTreeMap::<String,u64>::new(),|mut m,a|{let v=m.entry(a.expression.clone()).or_default();*v=(*v).max(a.turn_position);m});
  for root in &roots{
   let Some(node)=self.expressions.get(root)else{continue;};let Some(rows)=self.exact_atoms(root)else{continue;};let project=node.scope.project_identity.clone();
   for atom in rows{atoms.entry((project.clone(),atom.key())).or_default().insert(root.clone());
    if node.scope.mode==ScopeMode::NativeContext{for v in atom.arguments.iter().filter(|v|super::variables(v).is_empty()){terms.entry((project.clone(),v.to_string())).or_default().insert(root.clone());}}
   }
  }
  let mut deferred=BTreeSet::<String>::new();
  for root in current{
   let Some(node)=self.expressions.get(root)else{continue;};let Some(rows)=self.exact_atoms(root)else{continue;};let project=node.scope.project_identity.clone();let pins=node.source_pins.clone();
   let mut candidates=BTreeMap::<String,ContextLinkKind>::new();
   for atom in rows{
    if let Some(matches)=atoms.get(&(project.clone(),atom.key())){for candidate in matches{candidates.insert(candidate.clone(),ContextLinkKind::ExactSemanticContent);}}
    if node.scope.mode==ScopeMode::NativeContext{for v in atom.arguments.iter().filter(|v|super::variables(v).is_empty()){if let Some(matches)=terms.get(&(project.clone(),v.to_string())){for candidate in matches{candidates.entry(candidate.clone()).or_insert(ContextLinkKind::SharedCanonicalTerm);}}}}
   }
   for (candidate,kind) in candidates{if candidate==*root||positions.get(&candidate)>=positions.get(root){continue;}let target=&self.expressions[&candidate];let source_pins=pins.union(&target.source_pins).cloned().collect();
    match self.link(root,&candidate,kind,source_pins){Ok(_)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{deferred.insert(root.clone());},Err(e)=>return Err(e)}
   }
  }Ok(deferred)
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
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Serialize,Deserialize)]
pub struct TruthSupport{pub yes:bool,pub no:bool}
impl TruthSupport{
 pub fn status(self)->&'static str{match(self.yes,self.no){(true,true)=>"inconsistent",(true,false)=>"supported",(false,true)=>"refuted",_=>"unknown"}}
 pub fn from_status(v:&Value)->Self{match v.as_str(){Some("supported")=>Self{yes:true,no:false},Some("refuted")=>Self{yes:false,no:true},Some("inconsistent")=>Self{yes:true,no:true},_=>Self::default()}}
 pub fn negate(self)->Self{Self{yes:self.no,no:self.yes}}
 pub fn combine(values:&[Self],all:bool)->Self{if values.is_empty(){return Self::default();}if all{Self{yes:values.iter().all(|v|v.yes),no:values.iter().any(|v|v.no)}}else{Self{yes:values.iter().any(|v|v.yes),no:values.iter().all(|v|v.no)}}}
}
/// A solver request is generated only from actually admitted typed
/// expression structure, not the original words or response sentences.
#[derive(Clone,Debug)]
pub enum ProofRequest{
 Ground(Atom),Joined(Vec<Atom>),All(Vec<ProofRequest>),Any(Vec<ProofRequest>),Not(Box<ProofRequest>),
 Quantified{operator:String,binder:String,restriction:Vec<Atom>,conclusion:Atom,outer_negative:bool},
 Hypothetical{assumptions:Vec<Atom>,conclusions:Vec<Atom>},
 ReportedScope{expression:String},Unresolved{expression:String},
}
#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
struct GroundDagCursor{schema:String,source_graph:String,knowledge_revision:String,root:String,time:Option<i64>,pending:Vec<(bool,String)>,visiting:BTreeSet<String>,evaluated:BTreeMap<String,TruthSupport>,receipts:Vec<Value>,all_dependencies_closed:bool}
impl MeaningGraph{
 /// Evaluate the actually admitted ground Boolean DAG once per distinct
 /// semantic expression, rather than recursively expanding shared
 /// propositions into a potentially exponential proof tree.
 pub fn evaluate_ground_dag(&self,root:&str,knowledge:&ReasonState,time:Option<i64>,checkpoint:Option<&Value>,work:&mut u64,c:&AtomicBool)->Result<Option<(TruthSupport,Value,Option<Value>)>,String>{
  let graph_pin=key("control.meaning.ground-proof-graph",self)?;
  let cursor_pin=|state:&Value|digest("control.meaning.ground-proof-cursor",state);
  let state=if let Some(cp)=checkpoint{if cp["digest"]!=cursor_pin(&cp["state"])?{return Err("E_INTEGRITY: original ground proof cursor".into());}let state:GroundDagCursor=serde_json::from_value(cp["state"].clone()).map_err(|e|e.to_string())?;
   if state.schema!="asterion.control.ground-proof-cursor/1"||state.source_graph!=graph_pin||state.knowledge_revision!=knowledge.revision||state.root!=root||state.time!=time||state.pending.iter().any(|(_,id)|!self.expressions.contains_key(id))||state.evaluated.keys().any(|id|!self.expressions.contains_key(id)){return Err("E_REVISION: original ground proof scope changed".into());}state
  }else{GroundDagCursor{schema:"asterion.control.ground-proof-cursor/1".into(),source_graph:graph_pin.clone(),knowledge_revision:knowledge.revision.clone(),root:root.into(),time,pending:vec![(false,root.into())],visiting:BTreeSet::new(),evaluated:BTreeMap::new(),receipts:vec![],all_dependencies_closed:true}};
  let(mut pending,mut visiting,mut evaluated,mut receipts,mut complete)=(state.pending,state.visiting,state.evaluated,state.receipts,state.all_dependencies_closed);
  let reserve=self.admission_limit.unwrap_or(u64::MAX);let mut receipt_bytes=extent(&receipts)?;let mut required_memory=None;
  while !pending.is_empty()&&*work>0&&!c.load(Ordering::Acquire){
   let(exit,id)=pending.pop().unwrap();*work-=1;if evaluated.contains_key(&id){continue;}
   let n=self.expressions.get(&id).ok_or("E_INTEGRITY: original ground proof graph expression missing")?;
   if n.scope.mode!=ScopeMode::NativeContext||matches!(n.qualification,Qualification::SourceAttributed|Qualification::Desired|Qualification::Unresolved|Qualification::Hypothetical){return Ok(None);}
   if !exit{
    if !visiting.insert(id.clone()){return Err("E_INTEGRITY: cyclic original ground proof graph".into());}
    let children=match &n.expression{
     Expression::Atom{atom,..}if !atom.predicate.starts_with("event_")&&atom.validate(true).is_ok()=>vec![],
     Expression::All{children}|Expression::Any{children}=>children.iter().map(String::as_str).collect(),
     Expression::Not{child}=>vec![child.as_str()],
     Expression::Speech{force,content,..}if matches!(force,SpeechForce::Question|SpeechForce::Explain|SpeechForce::Count|SpeechForce::Alternative)=>vec![content.as_str()],
     Expression::QueryScope{content,class_constraints,excluded_binding}if class_constraints.is_empty()&&excluded_binding.is_none()=>vec![content.as_str()],
     _=>return Ok(None)
    };
    pending.push((true,id));for child in children.into_iter().rev(){if !evaluated.contains_key(child){pending.push((false,child.to_owned()));}}continue;
   }
   visiting.remove(&id);
   let (support,proof)=match &n.expression{
    Expression::Atom{atom,..}=>{let actual=knowledge.query(atom,time)?;let closed=knowledge.query_complete(std::slice::from_ref(atom))&&actual["closureComplete"]==true;let v=if closed{TruthSupport::from_status(&actual["status"])}else{complete=false;TruthSupport::default()};(v,json!({"kind":"ground","status":v.status(),"proofs":[{"atom":atom,"status":v.status(),"actualCurrentProof":actual,"actualHypotheticalDerivation":[]}],"actualExactDependencyClosureComplete":closed}))},
    Expression::All{children}|Expression::Any{children}=>{let all=matches!(&n.expression,Expression::All{..});let values=children.iter().map(|id|evaluated.get(id).copied()).collect::<Option<Vec<_>>>().ok_or("E_INTEGRITY: ground proof child unavailable")?;let v=TruthSupport::combine(&values,all);(v,json!({"kind":if all{"all"}else{"any"},"status":v.status(),"childExpressionIds":children}))},
    Expression::Not{child}=>{let v=evaluated.get(child).copied().ok_or("E_INTEGRITY: ground negation child unavailable")?.negate();(v,json!({"kind":"not","status":v.status(),"childExpressionId":child,"absenceNotFalse":true}))},
    Expression::Speech{content,..}|Expression::QueryScope{content,..}=>{let v=evaluated.get(content).copied().ok_or("E_INTEGRITY: ground speech content unavailable")?;(v,json!({"kind":"scope-alias","status":v.status(),"childExpressionId":content}))},
    _=>return Ok(None)
   };
   let row=json!({"expressionId":id,"proof":proof});let next=receipt_bytes.saturating_add(extent(&row)?).saturating_add(128);
   if next>reserve{required_memory=Some(next);visiting.insert(id.clone());pending.push((true,id));break;}
   receipt_bytes=next;evaluated.insert(id,support);receipts.push(row);
  }
  let support=evaluated.get(root).copied().unwrap_or_default();
  let proof=json!({"kind":"canonical-proof-dag","status":support.status(),"actualCanonicalMeaningProof":true,"rootExpressionId":root,"actualProofNodes":if pending.is_empty(){json!(receipts)}else{Value::Null},"evaluatedDistinctExpressionCount":evaluated.len(),"boundedIncomplete":!pending.is_empty()||!complete||!evaluated.contains_key(root),"actualGroundProofFrontierRetained":!pending.is_empty(),"minimumSerializedProofMemory":required_memory,"worldTruthNotInferredFromSourceAttribution":true});
  let resumed=if pending.is_empty(){None}else{let state=body(&GroundDagCursor{schema:"asterion.control.ground-proof-cursor/1".into(),source_graph:graph_pin,knowledge_revision:knowledge.revision.clone(),root:root.into(),time,pending,visiting,evaluated,receipts,all_dependencies_closed:complete})?;Some(json!({"digest":cursor_pin(&state)?,"state":state}))};
  Ok(Some((support,proof,resumed)))
 }
}
impl MeaningGraph{
 pub fn proof_request(&self,root:&str,depth:usize)->Option<ProofRequest>{
  if depth>self.expressions.len(){return None;}let n=self.expressions.get(root)?;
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

#[path="source_composition_proof.rs"]
mod source_composition_proof;
#[path="source_rule_discovery.rs"]
mod source_rule_discovery;

impl MeaningGraph{
 /// Evaluate exact current source-scoped content, not an asserted world
 /// fact. A separate evidence channel prevents an embedded disjunction,
 /// negation or conditional from authorizing its constituent propositions.
 pub fn source_qualified_proof(&self,expression:&str,current_pins:&BTreeSet<String>)->Option<Value>{
  source_composition_proof::evaluate(self,expression,current_pins,None,None)
 }
 pub fn source_qualified_proofs(&self,roots:&BTreeSet<String>,current_pins:&BTreeSet<String>)->BTreeMap<String,Value>{
  source_composition_proof::evaluate_many(self,roots,current_pins,None,None)
 }
 pub fn source_qualified_proofs_with_live_knowledge(&self,roots:&BTreeSet<String>,current_pins:&BTreeSet<String>,knowledge:&ReasonState,time:Option<i64>)->BTreeMap<String,Value>{
  source_composition_proof::evaluate_many(self,roots,current_pins,Some(knowledge),time)
 }
 /// Independently qualify connected signed source rules, then execute
 /// them to closure over the exact target source terms. No world facts
 /// or newly inferred source observation are inserted into the graph.
 pub fn infer_source_rules(&self,queries:&BTreeSet<String>,current_pins:&BTreeSet<String>,target_pins:&BTreeSet<String>,knowledge:&ReasonState,time:Option<i64>,work:&mut u64,cancel:&AtomicBool)->Result<BTreeMap<String,Value>,String>{
  source_rule_discovery::infer_many(self,queries,current_pins,target_pins,Some(knowledge),time,work,cancel,&Value::Null,self.admission_limit.unwrap_or(u64::MAX)).map(|(result,_)|result)
 }
 pub fn independently_grounded_source_roles(&self,current_pins:&BTreeSet<String>,knowledge:&ReasonState,time:Option<i64>,work:&mut u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
  source_rule_discovery::role_inventory(self,current_pins,knowledge,time,work,cancel)
 }
 pub fn declared_source_operator_inventory(&self,current_pins:&BTreeSet<String>,knowledge:&ReasonState,time:Option<i64>,work:&mut u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{source_rule_discovery::declared_inventory(self,current_pins,knowledge,time,work,cancel)}
 pub fn hypothetical_source_rule_branch(&self,queries:&BTreeSet<String>,current_pins:&BTreeSet<String>,target_pins:&BTreeSet<String>,knowledge:&ReasonState,time:Option<i64>,work:&mut u64,cancel:&AtomicBool,prior:&Value,bank_bytes:u64,assumptions:&BTreeSet<String>,retract:&BTreeSet<String>,replace_opposites:bool)->Result<(BTreeMap<String,Value>,Value),String>{source_rule_discovery::infer_branch(self,queries,current_pins,target_pins,Some(knowledge),time,work,cancel,prior,bank_bytes,Some((assumptions,retract,replace_opposites)))}
 pub fn infer_source_rules_retained(&self,queries:&BTreeSet<String>,current_pins:&BTreeSet<String>,target_pins:&BTreeSet<String>,knowledge:&ReasonState,time:Option<i64>,work:&mut u64,cancel:&AtomicBool,prior:&Value,bank_bytes:u64)->Result<(BTreeMap<String,Value>,Value),String>{
  source_rule_discovery::infer_many(self,queries,current_pins,target_pins,Some(knowledge),time,work,cancel,prior,bank_bytes)
 }
 /// Evaluate typed open source queries against the same independently
 /// learned, declared and exact source-grounded closure as ground queries.
 /// Every projected tuple binds actual canonical source term identities.
 pub fn infer_source_rule_projections_retained(&self,queries:&BTreeSet<String>,projection_kinds:&BTreeMap<String,Vec<String>>,current_pins:&BTreeSet<String>,target_pins:&BTreeSet<String>,knowledge:&ReasonState,time:Option<i64>,work:&mut u64,cancel:&AtomicBool,prior:&Value,bank_bytes:u64)->Result<(BTreeMap<String,Value>,Value),String>{
  source_rule_discovery::infer_projected(self,queries,projection_kinds,current_pins,target_pins,Some(knowledge),time,work,cancel,prior,bank_bytes)
 }
 pub fn validate_source_rule_bank(bank:&Value)->Result<(),String>{source_rule_discovery::validate_bank(bank)}
 pub fn surviving_source_rule_bank(bank:&Value,removed:&BTreeSet<String>)->Result<Value,String>{source_rule_discovery::surviving_bank(bank,removed)}
 pub fn source_qualified_proof_with_live_knowledge(&self,expression:&str,current_pins:&BTreeSet<String>,knowledge:&ReasonState,time:Option<i64>)->Option<Value>{
  source_composition_proof::evaluate(self,expression,current_pins,Some(knowledge),time)
 }
}
