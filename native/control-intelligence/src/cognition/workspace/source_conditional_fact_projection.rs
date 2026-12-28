//! Reopen exact current native source proof roles as a private conditional
//! execution input. This never introduces a world Fact, asserts source
//! identity, or converts a learned/competing reading into an observation.
use super::super::*;
use semantic::meaning_graph::{ContextScope,Modality,ScopeMode,TermKind};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
pub(super) struct Projection{
 pub facts:Vec<Fact>,pub exact:BTreeMap<String,Value>,pub lineage:BTreeMap<String,BTreeSet<String>>,pub report:Value
}
fn role_value(t:&TermKind)->Option<Value>{Some(match t{
 TermKind::Entity{canonical}=>canonical.clone(),TermKind::Concept{identity,..}|TermKind::Event{identity}=>json!(identity),
 TermKind::Literal{value}|TermKind::Structure{value,..}=>value.clone(),_=>return None
})}
pub(super) fn project(s:&Interaction,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Projection,String>{
 let mut out=Projection{facts:vec![],exact:BTreeMap::new(),lineage:BTreeMap::new(),report:Value::Null};
 let Some((graph,rows))=super::super::super::source_rule_dialogue::current_source_proof_inventory(s,None,work,c)?else{return Ok(out);};
 // Source local terms that share the same spelling are not globally
 // identical. Exact graph IDs retain local occurrence identity. Literals
 // may be shared by value; structured entity records cannot be merged.
 let mut identities=BTreeMap::<String,BTreeSet<String>>::new();for row in &rows{for id in strings(&row["actualExactArgumentTermIds"]){let Some(node)=graph.terms.get(&id)else{continue;};if matches!(node.term,TermKind::Literal{..}){continue;}if let Some(v)=role_value(&node.term){identities.entry(v.to_string()).or_default().insert(id);}}}
 let mut bytes=0u64;let mut deferred=Vec::new();let mut seen=BTreeSet::new();
 for row in rows{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: current source conditional premise projection".into());}if *work==0{deferred.push(row["actualOriginalAtomExpression"].clone());continue;}*work-=1;
  let grade=row["actualOrdinarySourceProofGrade"].as_str().unwrap_or("");if !matches!(grade,"source-attributed"|"exact-source-measurement"|"current-native-proof-reference"){continue;}
  let Some(root)=row["actualOriginalSourceRoot"].as_str()else{continue;};let pin_ids=strings(&row["actualCurrentSourcePinIds"]);if pin_ids.is_empty(){continue;}
  let scope:ContextScope=match serde_json::from_value(row["actualSourceScope"].clone()){Ok(v)=>v,Err(_)=>continue};
  if matches!(scope.mode,ScopeMode::Hypothetical|ScopeMode::Desired|ScopeMode::Unresolved)||scope.time.is_some()&&s.time.is_some()&&scope.time!=s.time{continue;}
  let mut roots=BTreeSet::new();let mut content=BTreeMap::<String,BTreeSet<String>>::new();let mut exact_primary=false;let mut valid=true;
  for pid in &pin_ids{let Some(pin)=graph.sources.get(pid)else{valid=false;break;};if matches!(pin.modality,Modality::LearnedSource|Modality::Unknown){valid=false;break;}roots.insert(pin.root.clone());if let Some(sha)=pin.sha256.as_ref(){content.entry(pin.root.clone()).or_default().insert(sha.clone());exact_primary|=pin.root==root&&!matches!(pin.modality,Modality::OwnerUtterance|Modality::NativeKnowledge);}else if pin.modality!=Modality::NativeKnowledge{valid=false;break;}
  }if !valid||!exact_primary||roots.iter().any(|r|!content.contains_key(r)){continue;}
  let Ok(mut atom)=serde_json::from_value::<Atom>(row["actualExactNativeAtom"].clone())else{continue;};let ids=row["actualExactArgumentTermIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();if atom.arguments.len()!=ids.len(){continue;}
  atom.negative=row["actualSourcePolarity"]==true;let mut typed=Vec::new();let mut complete=true;
  for (arg,id) in atom.arguments.iter_mut().zip(ids){let Some(node)=graph.terms.get(id)else{complete=false;break;};let Some(value)=role_value(&node.term)else{complete=false;break;};
   if *arg!=value{complete=false;break;}
   let ambiguous=!matches!(node.term,TermKind::Literal{..})&&identities.get(&value.to_string()).is_some_and(|set|set.len()>1);
   if ambiguous{*arg=json!(format!("source-role:{id}"));}
   typed.push(json!({"actualExactSourceTermId":id,"actualSourceTermScope":node.scope,"actualSourceRoleType":row["actualExactRoleTypes"][typed.len()],"actualAmbiguousSameSurfaceKeptSeparate":ambiguous,"actualOriginalRoleValueDigest":hash(&value)}));
  }if !complete||atom.validate(true).is_err(){continue;}
  let interval=match scope.time{Some(t)=>{let Some(until)=t.checked_add(1)else{continue;};Interval{from:Some(t),until:Some(until)}},None=>Interval::default()};if !interval.contains(s.time){continue;}
  let id=format!("source-conditional:{}",hash(&json!([row["actualOriginalAtomExpression"],atom,roots,pin_ids,interval])));
  if !seen.insert(id.clone()){continue;}
  let witness=json!({"actualProjectedFactId":id,"actualSourceExpression":row["actualSourceExpression"],"actualOriginalAtomExpression":row["actualOriginalAtomExpression"],"actualExactSourceTermRoles":typed,"actualCurrentSourcePinIds":pin_ids,"actualCurrentSourceRoots":roots,"actualSourceScope":scope,"actualSourceProofGrade":grade,"actualOriginalSourceProofDigest":hash(&row["actualOrdinarySourceProof"]),"actualSourceAttributedConditionalOnly":true,"worldFactEstablished":false});
  let fact=Fact{id:id.clone(),atom,epistemic:Epistemic::Hypothesis,sources:roots.into_iter().collect(),valid:interval};
  let required=(witness.to_string().len()+serde_json::to_string(&fact).map_err(|e|e.to_string())?.len())as u64;
  if bytes.saturating_add(required)>memory{deferred.push(row["actualOriginalAtomExpression"].clone());continue;}bytes+=required;
  out.facts.push(fact);out.exact.insert(id,witness);for(root,pins)in content{out.lineage.entry(root).or_default().extend(pins);}
 }
 out.report=json!({"actualCurrentOriginalSourceProofCount":out.facts.len(),"actualCurrentExactConditionalFactWitnesses":out.exact,"actualCurrentResourceDeferredExactSourceExpressions":deferred,"actualSourceProjectionCompleteWithinGrant":deferred.is_empty()&&*work>0,"actualPrivateSourceExecutionInputsOnly":true,"actualNativeWorldFactStoreModified":false,"actualResourceBytes":bytes});
 Ok(out)
}
pub(super) fn usable(f:&Fact,exact:&BTreeMap<String,Value>)->bool{matches!(f.epistemic,Epistemic::Observed|Epistemic::Trusted)||exact.contains_key(&f.id)}
