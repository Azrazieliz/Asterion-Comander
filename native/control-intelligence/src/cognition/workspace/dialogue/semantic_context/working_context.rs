//! One exact request-local conversational working index. Original source
//! cohort order, role identity, proof groups and local owner-qualified
//! lexical aliases are jointly indexed; no private content survives the
//! native request boundary. A lexical correction is scoped to its exact
//! source relation and participant tuple, never a global entity synonym.
use super::*;
use std::{cell::RefCell,sync::Arc};
#[derive(Clone)]
pub(in crate::cognition::workspace::dialogue) struct WorkingContext{
 pub groups:Vec<Value>,pub order:Vec<String>,pub original_mentions:super::super::referent_context::source_occurrences::Occurrences,
 by_source:BTreeMap<String,Vec<usize>>,by_mention:BTreeMap<String,BTreeSet<usize>>,
 alias_by_group:BTreeMap<usize,Vec<Value>>,alias_by_atom:BTreeMap<String,Vec<Value>>,scoped_alias_by_spelling:BTreeMap<String,Vec<Value>>,scoped_alias_complete:bool,scoped_alias_receipt:Value,
}
struct Cache{depth:usize,key:String,index:Option<Arc<WorkingContext>>,role_contexts:BTreeMap<String,Value>,role_context_extent:u64,pattern_occurrences:BTreeMap<String,Arc<super::super::referent_context::source_occurrences::Occurrences>>,pattern_extent:u64}
thread_local!{static CONTEXT:RefCell<Cache>=const{RefCell::new(Cache{depth:0,key:String::new(),index:None,role_contexts:BTreeMap::new(),role_context_extent:0,pattern_occurrences:BTreeMap::new(),pattern_extent:0})};}
pub(super) struct Scope;
impl Drop for Scope{fn drop(&mut self){CONTEXT.with(|c|{let mut c=c.borrow_mut();c.depth=c.depth.saturating_sub(1);if c.depth==0{c.index=None;c.key.clear();c.role_contexts.clear();c.role_context_extent=0;c.pattern_occurrences.clear();c.pattern_extent=0;}});}}
pub(super) fn request_scope()->Scope{CONTEXT.with(|c|{let mut c=c.borrow_mut();if c.depth==0{c.index=None;c.key.clear();c.role_contexts.clear();c.role_context_extent=0;c.pattern_occurrences.clear();c.pattern_extent=0;}c.depth+=1;});Scope}
/// Exact current-source lexical/grammatical reference contexts are
/// shared across the original structural alternatives only while this
/// request is active. No owner text or context survives the scope.
pub(super) fn reference_role_context_get(key:&str)->Option<Value>{CONTEXT.with(|c|{let c=c.borrow();if c.depth>0{c.role_contexts.get(key).cloned()}else{None}})}
pub(super) fn reference_role_context_put(key:String,value:&Value,memory:u64){
 let extent=crate::cognition::workspace::serialized_extent(value).unwrap_or(u64::MAX).saturating_mul(8).saturating_add(key.len()as u64+128);let budget=memory/16;if extent>budget{return;}
 CONTEXT.with(|c|{let mut c=c.borrow_mut();if c.depth==0||c.role_contexts.contains_key(&key){return;}
  if c.role_context_extent.saturating_add(extent)>budget{c.role_contexts.clear();c.role_context_extent=0;}
  c.role_context_extent=c.role_context_extent.saturating_add(extent);c.role_contexts.insert(key,value.clone());
 });
}
fn scope_key(s:&Interaction)->Option<String>{
 let sealed_rows=|field:&str|s.discourse[field].as_array().into_iter().flatten().map(|r|json!([r["digest"],r["originalSource"],r["revisionSource"],r["actualOriginalSourceSpan"]])).collect::<Vec<_>>();
 digest("control.request-local-conversation-context",&json!([s.source,s.source_text_origin_offset,s.time,s.knowledge.revision,s.evidence.source_packet_lease(),s.evidence.declared_source_packet_lease(),super::super::super::meaning_context::project_identity(s),s.discourse["sourceNativeSemanticMeaningContext"]["digest"],sealed_rows("sourceConversationIntentGraph"),sealed_rows("sourceKnowledgeRevisionDiscourse"),sealed_rows("sourceVariableFactMemory"),s.evidence.roots().collect::<Vec<_>>()])).ok()
}
/// Widen just the current exact source-role pattern through older
/// original sources. Relevant competing alternatives use the same
/// source scope and cannot be dropped by an unrelated mention budget.
pub(super) fn reference_pattern_occurrences(s:&Interaction,patterns:&[Atom],only_sources:Option<&BTreeSet<String>>,cancel:Option<&AtomicBool>)->Option<Arc<super::super::referent_context::source_occurrences::Occurrences>>{
 if patterns.is_empty()||cancel.is_some_and(|c|c.load(Ordering::Acquire)){return None;}
 let key=scope_key(s).and_then(|scope|digest("control.exact-reference-pattern-occurrence-scope",&json!([scope,patterns,only_sources,s.meaning_memory_grant])).ok());
 if let Some(value)=key.as_ref().and_then(|key|CONTEXT.with(|c|{let c=c.borrow();if c.depth>0{c.pattern_occurrences.get(key).cloned()}else{None}})){return Some(value);}
 let graph=super::super::super::meaning_context::retained(s).ok().flatten()?;let conversation=super::super::conversation_graph::entries(s);
 let result=Arc::new(super::super::referent_context::source_occurrences::build_filtered(s,&graph,&conversation,patterns,only_sources,cancel));
 let extent=crate::cognition::workspace::serialized_extent(&result.by_source).unwrap_or(u64::MAX).saturating_add(crate::cognition::workspace::serialized_extent(&result.unresolved).unwrap_or(u64::MAX)).saturating_add(crate::cognition::workspace::serialized_extent(&result.actual_resource_deferred_sources).unwrap_or(u64::MAX)).saturating_mul(8);
 let budget=s.meaning_memory_grant/16;if extent<=budget&&!cancel.is_some_and(|c|c.load(Ordering::Acquire)){if let Some(key)=key{CONTEXT.with(|c|{let mut c=c.borrow_mut();if c.depth==0||c.pattern_occurrences.contains_key(&key){return;}
  if c.pattern_extent.saturating_add(extent)>budget{c.pattern_occurrences.clear();c.pattern_extent=0;}
  c.pattern_extent=c.pattern_extent.saturating_add(extent);c.pattern_occurrences.insert(key,result.clone());
 });}}
 Some(result)
}
fn build(s:&Interaction)->WorkingContext{
 let graph=super::super::super::meaning_context::retained(s).ok().flatten();let rows=super::super::conversation_graph::entries(s);let groups=super::all_proposition_groups_from_graph(s,graph.as_ref(),&rows);let mut order=Vec::<String>::new();let mut seen=BTreeSet::<String>::new();let original_mentions=graph.as_ref().map(|g|super::super::referent_context::source_occurrences::build(s,g,&rows)).unwrap_or_default();
 // The actual live conversational index carries even unresolved or
 // non-propositional owner turns. Do not silently skip an intervening live
 // topic in favour of an older durable proposition when the owner says it.
 if s.source.starts_with("transient:")&&s.evidence.source_packet_lease().is_some(){for row in &rows{if let Some(source)=row["originalSource"].as_str().filter(|v|v.starts_with("transient:")&&super::super::conversation_graph::live_row_current(s,row)){if seen.insert(source.into()){order.push(source.into());}}}}
 for root in graph.as_ref().map(super::super::super::meaning_context::source_order_from_graph).unwrap_or_default(){if super::contextual_root_available(s,&root)&&seen.insert(root.clone()){order.push(root);}}drop(graph);
 for row in rows{if let Some(source)=row["originalSource"].as_str().filter(|v|registered_utterance(v)||v.starts_with("transient:")&&super::contextual_root_available(s,v)){if seen.insert(source.into()){order.push(source.into());}}}
 for group in &groups{if let Some(source)=group["actualOriginalSource"].as_str().filter(|v|registered_utterance(v)||v.starts_with("transient:")&&super::contextual_root_available(s,v)){if seen.insert(source.into()){order.push(source.into());}}}
 let mut by_source=BTreeMap::<String,Vec<usize>>::new();let mut by_mention=BTreeMap::<String,BTreeSet<usize>>::new();let mut atom_slots=BTreeMap::<String,Vec<usize>>::new();
 for(i,g)in groups.iter().enumerate(){if let Some(source)=g["actualOriginalSource"].as_str(){by_source.entry(source.into()).or_default().push(i);}
  for name in super::participants(g){let name=super::normalized(&name);if !name.is_empty(){by_mention.entry(name).or_default().insert(i);}}
  for row in g["actualGroundedPropositions"].as_array().into_iter().flatten(){if let Ok(atom)=decode::<Atom>(&row["atom"],"actual retained source alias scope"){atom_slots.entry(atom.key()).or_default().push(i);}}
 }
 let mut alias_by_group=BTreeMap::<usize,Vec<Value>>::new();let mut alias_by_atom=BTreeMap::<String,Vec<Value>>::new();
 let (simple_corrections,scoped_aliases,scoped_alias_complete,scoped_alias_receipt)=super::super::source_revision_discourse::working_context_role_corrections(s);let mut scoped_alias_by_spelling=BTreeMap::<String,Vec<Value>>::new();
 for correction in simple_corrections{
  if correction["historicalConditionalOnly"]==true{continue;}
  let (Ok(original),Ok(target))=(decode::<Atom>(&correction["foreignAtom"],"actual owner original local role alias"),decode::<Atom>(&correction["targetAtom"],"actual owner canonical local role alias"))else{continue;};
  if original.arguments.len()!=target.arguments.len(){continue;}
  // Local source correction relation identity only: it is not permission
  // to install the same participant spelling as an alias in other domains.
  let Some(revision_source)=correction["revisionSource"].as_str().filter(|v|registered_utterance(v))else{continue;};
  let source_roots=correction["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();if !source_roots.contains(revision_source){continue;}
  for (slot,(a,b)) in original.arguments.iter().zip(&target.arguments).enumerate(){
   if target.predicate=="be"&&slot!=0||target.predicate.starts_with("event_"){continue;}
   let (Some(a),Some(b))=(a.as_str(),b.as_str())else{continue;};let norm=super::normalized(a);
   if norm.is_empty()||norm==super::normalized(b){continue;}
   let witness=json!({"actualOriginalOwnerRoleSpelling":a,"actualCanonicalParticipant":b,"actualOriginalRolePosition":slot,"actualOriginalSourceRelation":original,"actualCanonicalSourceRelation":target,"actualOwnerCorrectionSource":revision_source,"sourceRoots":source_roots,"actualQualifiedLocalOwnerCorrection":correction["originalRoleEvidence"],"historicalConditionalOnly":false,"actualNoGlobalEntityEquivalence":true,"actualIdentityNotAnswerSelected":true});
   for atom in [target.clone(),target.opposite()]{let key=atom.key();if let Some(indices)=atom_slots.get(&key){alias_by_atom.entry(key).or_default().push(witness.clone());for &i in indices{alias_by_group.entry(i).or_default().push(witness.clone());by_mention.entry(norm.clone()).or_default().insert(i);}}}
  }
 }
 if scoped_alias_complete{for witness in scoped_aliases{let Some(key)=witness["actualCanonicalScopedAtomKey"].as_str()else{continue;};let Some(spelling)=witness["actualOriginalOwnerRoleSpelling"].as_str()else{continue;};let name=super::normalized(spelling);if name.is_empty(){continue;}alias_by_atom.entry(key.to_owned()).or_default().push(witness.clone());if let Some(indices)=atom_slots.get(key){for &i in indices{alias_by_group.entry(i).or_default().push(witness.clone());by_mention.entry(name.clone()).or_default().insert(i);}}scoped_alias_by_spelling.entry(name).or_default().push(witness);}}
 WorkingContext{groups,order,original_mentions,by_source,by_mention,alias_by_group,alias_by_atom,scoped_alias_by_spelling,scoped_alias_complete,scoped_alias_receipt}
}
pub(super) fn acquire(s:&Interaction)->Arc<WorkingContext>{
 let key=scope_key(s);if let Some(key)=key.as_ref(){if let Some(index)=CONTEXT.with(|c|{let c=c.borrow();if c.depth>0&&&c.key==key{c.index.clone()}else{None}}){return index;}}
 let index=Arc::new(build(s));if let Some(key)=key{
  // Only an actual physical grant may retain a duplicate source index.
  let size=crate::cognition::workspace::serialized_extent(&index.groups).unwrap_or(u64::MAX).saturating_add(crate::cognition::workspace::serialized_extent(&index.alias_by_atom).unwrap_or(u64::MAX)).saturating_add(crate::cognition::workspace::serialized_extent(&index.alias_by_group).unwrap_or(u64::MAX)).saturating_add(crate::cognition::workspace::serialized_extent(&index.by_mention).unwrap_or(u64::MAX)).saturating_add(crate::cognition::workspace::serialized_extent(&index.scoped_alias_by_spelling).unwrap_or(u64::MAX)).saturating_add(crate::cognition::workspace::serialized_extent(&index.original_mentions.by_source).unwrap_or(u64::MAX)).saturating_add(crate::cognition::workspace::serialized_extent(&index.original_mentions.unresolved).unwrap_or(u64::MAX)).saturating_add(crate::cognition::workspace::serialized_extent(&index.original_mentions.actual_resource_deferred_sources).unwrap_or(u64::MAX)).saturating_mul(8);
  if size<=s.meaning_memory_grant/4{CONTEXT.with(|c|{let mut c=c.borrow_mut();if c.depth>0{c.key=key;c.index=Some(index.clone());}});}
 }index
}
impl WorkingContext{
 pub fn original_mention_available(&self,row:&Value)->bool{
  let Some(source)=row["actualOriginalSource"].as_str()else{return false;};let Some(key)=row["actualSourceRoleOccurrenceIdentity"].as_str()else{return false;};self.original_mentions.by_source.get(source).is_some_and(|rows|rows.iter().any(|r|{
   r["actualSourceRoleOccurrenceIdentity"]==key&&["entity","slot","actualOriginalRoleSpan","actualOriginalRoleOccurrence","actualOriginalOwnerSemanticSourcePin","actualOriginalMeaningDigest","actualOriginalMeaningExpression"].iter().all(|field|r[*field]==row[*field])&&
   row["sourceRoots"].as_array().is_some_and(|roots|roots.iter().all(|root|r["sourceRoots"].as_array().is_some_and(|v|v.contains(root))))&&
   (row["actualOriginalIndependentAdmittedMeaningOccurrence"]!=true||r["actualOriginalIndependentAdmittedMeaningOccurrence"]==true)&&
   (row["actualReferenceRoleOccurrenceInvariantAcrossCompleteReadings"]!=true||r["actualReferenceRoleOccurrenceInvariantAcrossCompleteReadings"]==true)
  }))
 }
 pub fn has_source_groups(&self,source:&str)->bool{self.by_source.get(source).is_some_and(|v|!v.is_empty())}
 pub fn source_groups(&self,source:&str)->Vec<Value>{self.by_source.get(source).into_iter().flatten().map(|&i|self.groups[i].clone()).collect()}
 pub fn iter_source_groups(&self,source:&str)->impl Iterator<Item=&Value>{self.by_source.get(source).into_iter().flatten().map(|&i|&self.groups[i])}
 pub fn match_mentions(&self,wanted:&BTreeSet<String>)->Vec<(Value,Vec<Value>)>{
  let mut sets=wanted.iter().filter_map(|name|self.by_mention.get(name));let Some(first)=sets.next()else{return vec![];};if wanted.iter().any(|name|!self.by_mention.contains_key(name)){return vec![];}
  let matches=sets.fold(first.clone(),|prior,next|prior.intersection(next).copied().collect());
  matches.into_iter().map(|i|{let aliases=self.alias_by_group.get(&i).into_iter().flatten().filter(|r|r["actualOriginalOwnerRoleSpelling"].as_str().is_some_and(|x|wanted.contains(&super::normalized(x)))).cloned().collect::<Vec<_>>();(self.groups[i].clone(),aliases)}).collect()
 }
 pub fn has_explicit_mention(&self,text:&str)->bool{let hay=format!(" {} ",super::normalized(text));self.by_mention.keys().any(|v|!v.is_empty()&&hay.contains(&format!(" {v} ")))}
 pub fn atom_aliases(&self,a:&Atom)->Vec<Value>{self.alias_by_atom.get(&a.key()).cloned().unwrap_or_default()}
 pub fn scoped_nominal_aliases(&self,spelling:&str,language:&str,slot:usize)->(Vec<Value>,Value){(self.scoped_alias_by_spelling.get(spelling).into_iter().flatten().filter(|row|self.scoped_alias_complete&&row["actualCanonicalScopedRoleSlot"].as_u64()==Some(slot as u64)&&(row["actualOriginalRoleSpellingLanguage"]==language||row["actualSourceScopedAliasKind"]=="original-proper-name")).cloned().collect(),self.scoped_alias_receipt.clone())}
}
