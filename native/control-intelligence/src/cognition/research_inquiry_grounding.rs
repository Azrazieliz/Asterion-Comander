//! Exact current-goal term matching and content-cohort evidence needs.
//! Structural correspondences are candidates only; they cannot establish
//! a relation identity, causal direction or independently verified truth.
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn variable(v:&Value)->Option<&str>{v.as_object().filter(|o|o.len()==1)?.get("var")?.as_str()}
fn term(v:&Value)->Value{
 if let Some(n)=variable(v){return json!({"variableIdentity":hash(&json!(n))});}
 match v{
  Value::Object(o)=>json!({"termDigest":hash(v),"fields":o.iter().map(|(k,x)|(hash(&json!(k)),term(x))).collect::<BTreeMap<_,_>>() }),
  Value::Array(a)=>json!({"termDigest":hash(v),"members":a.iter().map(term).collect::<Vec<_>>()}),
  _=>json!({"termDigest":hash(v)})
 }
}
/// Current exact semantic scope, no concrete argument stored in the ledger.
pub(in crate::cognition) fn pattern(atom:&Value)->Option<Value>{
 Some(json!({"predicate":atom["predicate"].as_str()?,"arguments":atom["arguments"].as_array()?.iter().map(term).collect::<Vec<_>>(),"negative":atom["negative"]==true}))
}
fn matches_term(pattern:&Value,claim:&Value,bindings:&mut BTreeMap<String,String>)->bool{
 if let Some(v)=pattern["variableIdentity"].as_str(){let Some(d)=claim["termDigest"].as_str()else{return false;};return bindings.entry(v.into()).or_insert_with(||d.into()).as_str()==d;}
 if let Some(p)=pattern["fields"].as_object(){let Some(a)=claim["fields"].as_object()else{return false;};return p.len()==a.len()&&p.iter().all(|(k,v)|a.get(k).is_some_and(|x|matches_term(v,x,bindings)));}
 if let Some(p)=pattern["members"].as_array(){let Some(a)=claim["members"].as_array()else{return false;};return p.len()==a.len()&&p.iter().zip(a).all(|(p,a)|matches_term(p,a,bindings));}
 pattern["termDigest"].is_string()&&pattern["termDigest"]==claim["termDigest"]
}
fn match_scope(p:&Value,a:&Value)->Option<BTreeMap<String,String>>{
 if p["predicate"].as_str()?!=a["predicate"].as_str()?{return None;}let p=p["arguments"].as_array()?;let a=a["arguments"].as_array()?;if p.len()!=a.len(){return None;}
 let mut b=BTreeMap::new();p.iter().zip(a).all(|(p,a)|matches_term(p,a,&mut b)).then_some(b)
}
fn shape_compatible(p:&Value,a:&Value)->bool{
 let pk=p["structuralType"]["kind"].as_str().or_else(||p["kind"].as_str());
 let ak=a["structuralType"]["kind"].as_str().or_else(||a["kind"].as_str());
 if matches!(pk,Some("unknown-variable"|"unbound-source-variable")){return true;}
 if pk!=ak{return false;}
 if let Some(p)=p["structuralType"]["fields"].as_object(){let Some(a)=a["structuralType"]["fields"].as_object()else{return false;};return p.len()==a.len()&&p.iter().all(|(k,v)|a.get(k).is_some_and(|x|shape_compatible(v,x)));}
 if let Some(p)=p["structuralType"]["members"].as_array(){let Some(a)=a["structuralType"]["members"].as_array()else{return false;};return p.len()==a.len()&&p.iter().zip(a).all(|(p,a)|shape_compatible(p,a));}
 pk.is_some()
}
fn compatible(p:&Value,a:&Value)->bool{
 let Some(p)=p["orderedAnonymousArgumentRoles"].as_array()else{return false;};let Some(a)=a["orderedAnonymousArgumentRoles"].as_array()else{return false;};
 if p.len()!=a.len(){return false;}
 p.iter().zip(a).all(|(x,y)|shape_compatible(x,y))&&p.iter().enumerate().all(|(i,x)|p.iter().enumerate().all(|(j,y)|x["sameRoleIdentityClass"]!=y["sameRoleIdentityClass"]||a[i]["sameRoleIdentityClass"]==a[j]["sameRoleIdentityClass"]))
}
fn scoped_role(i:&Value)->&Value{
 let basis=&i["exactOriginalRequirementBasis"];if basis["unfulfilledObjectiveRole"].is_object(){&basis["unfulfilledObjectiveRole"]}else if basis["possibleRequiredRole"].is_object(){&basis["possibleRequiredRole"]}else if basis["actualSpecificBackwardRequiredRole"].is_object(){&basis["actualSpecificBackwardRequiredRole"]}else{basis}
}
pub(super) fn required_arity(i:&Value)->Option<usize>{let r=scoped_role(i);r["actualValueFreeRelationalRoleSignature"]["orderedAnonymousArgumentRoles"].as_array().or_else(||r["actualExactCurrentInquiryPattern"]["arguments"].as_array()).map(Vec::len)}
pub(super) fn relation_scope(i:&Value,claim:&Value)->(u8,Value){
 let scoped_role=scoped_role(i);let current=&scoped_role["actualExactCurrentInquiryPattern"];
 if !current.is_null(){
  if let Some(bindings)=match_scope(current,&claim["actualExactSourceRelationPattern"]){return (3,json!(bindings));}
  // A scoped exact current question must not silently be replaced by
  // a similarly named relation about different entities.
  if compatible(&scoped_role["actualValueFreeRelationalRoleSignature"],&claim["actualValueFreeRelationalRoleSignature"]){return (1,Value::Null);}
  return (0,Value::Null);
 }
 if i["logicalRole"]==claim["typedRelation"]["predicate"]{
  let roles=&scoped_role["actualValueFreeRelationalRoleSignature"];
  if roles.is_null(){return (2,Value::Null);}
  if compatible(roles,&claim["actualValueFreeRelationalRoleSignature"]){return (2,Value::Null);}
 }
 if compatible(&scoped_role["actualValueFreeRelationalRoleSignature"],&claim["actualValueFreeRelationalRoleSignature"]){return (1,Value::Null);}
 (0,Value::Null)
}
pub(super) fn cohort(rows:&[&Value])->Value{
 let mut p=BTreeSet::<String>::new();let mut n=BTreeSet::<String>::new();let mut provenance=BTreeMap::<String,BTreeSet<String>>::new();
 for r in rows{let Some(pin)=r["sourceTextSha256"].as_str()else{continue;};let sign=if r["attributedPolarity"]==true{&mut n}else{&mut p};sign.insert(pin.into());
  let line=provenance.entry(pin.into()).or_default();line.insert(pin.into());line.extend(r["originalContentLineagePins"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 }
 let independent_opposition=p.iter().any(|a|n.iter().any(|b|a!=b&&provenance[a].is_disjoint(&provenance[b])));
 json!({"actualAffirmingContentPins":p,"actualOpposingContentPins":n,"actualDistinctContentCohortCount":provenance.len(),"actualLineageDisjointOpposition":independent_opposition,"actualSameContentAlternatingPolarity":!p.is_disjoint(&n),"sourceAuthorshipIndependenceEstablished":false})
}
/// Resource-based selection after all admitted typed inquiries are ranked.
/// No first-N ceiling; return exact deferred identities when retained
/// alternatives exceed the real result budget.
pub(super) fn admit(rows:Vec<Value>,budget:u64,c:&AtomicBool)->Result<(Vec<Value>,Vec<String>),String>{
 let mut out=Vec::new();let mut deferred=Vec::new();let mut used=0u64;
 for r in rows{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native inquiry selection".into());}let cost=r.to_string().len() as u64;
  if used.saturating_add(cost)>budget{deferred.push(r["inquiryDigest"].as_str().unwrap_or("").to_owned());continue;}
  used+=cost;out.push(r);
 }
 Ok((out,deferred))
}
