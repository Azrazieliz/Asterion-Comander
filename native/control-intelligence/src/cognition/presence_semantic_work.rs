//! Source-bound outcome-role projection for the common native initiative
//! selector. This is owner review preference, not task correctness or
//! owner satisfaction, and transfers abstract role shape rather than prose.
use serde_json::{json,Value};
use std::collections::BTreeSet;
fn hash(text:&str)->String{asterion_store::persistence::hash(text.as_bytes())}
fn pin(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))}
fn feature(v:Value)->String{hash(&v.to_string())}
#[derive(Clone)]
pub(super) struct Scope{pub(super) roles:BTreeSet<String>,dimensions:[String;5]}
fn string(v:&Value)->Option<&str>{v.as_str().filter(|s|!s.is_empty()&&!s.chars().any(char::is_control))}
fn range(v:&Value)->bool{v.as_array().is_some_and(|a|a.len()==2&&a[0].as_u64().zip(a[1].as_u64()).is_some_and(|(x,y)|x<=y))}
fn outcome_state(v:&Value)->bool{matches!(v.as_str(),Some("fulfilled"|"conditional"|"unresolved"|"conflicting"|"deferred"|"awaiting-action"))}
fn argument_shape(s:&str)->bool{
 matches!(s,"entity"|"number"|"boolean"|"sequence"|"structured"|"unknown")||s.strip_prefix("variable:").is_some_and(|v|!v.is_empty()&&v.bytes().all(|b|b.is_ascii_digit())&&v.parse::<usize>().is_ok())
}
fn clause_features(row:&Value,roles:&mut BTreeSet<String>)->Option<()>{
 let kind=string(&row["kind"])?;let m=&row["meaning"];let act=m["act"].as_str().unwrap_or("");
 let mut structure=BTreeSet::new();
 for r in m["originalArgumentRoles"].as_array().into_iter().flatten(){
  if let Some(role)=string(&r["role"]).or_else(||string(&r["dependentRole"])){
   structure.insert((role,r["partOfSpeech"].as_str().unwrap_or(""),r["parentRelation"].as_str().unwrap_or("")));
  }
 }
 if !structure.is_empty(){
  roles.insert(feature(json!(["native-source-structural-obligation",kind,act,m["parentRelation"],m["directiveMorphology"],m["negativeDirectiveSignal"],structure])));
  if let Some(predicate)=string(&m["originalPredicate"]){roles.insert(feature(json!(["original-source-role-relation",kind,predicate,structure,m["negativeDirectiveSignal"]])));}
 }
 for a in m["actualNativeAtomRoleShapes"].as_array().into_iter().flatten(){
  let predicate=string(&a["predicate"])?;let negative=a["negative"].as_bool()?;
  let shapes=a["argumentRoleShapes"].as_array()?.iter().map(|v|v.as_str().filter(|s|argument_shape(s))).collect::<Option<Vec<_>>>()?;
  roles.insert(feature(json!(["native-original-atom-role-shape",kind,act,negative,shapes])));
  roles.insert(feature(json!(["native-original-atom-predicate-role-shape",kind,act,predicate,negative,shapes])));
 }
 Some(())
}
impl Scope{
 pub(super) fn from_host(encoded:Option<&str>,sha:Option<&str>,expected_result:&str)->Option<Self>{
  let(encoded,sha)=(encoded?,sha?);if hash(encoded)!=sha{return None;}
  let body:Value=serde_json::from_str(encoded).ok()?;
  if body["schema"]!="asterion.control.reviewed-semantic-work-initiative-scope/1"||body["actualResultDigest"]!=expected_result||!pin(&body["actualOriginalOutcomeSha256"])||!pin(&body["actualOriginalOwnerTextSha256"])||
     body["actualOnlyNativeOutcomeRoleShapes"]!=true||body["externalEffectsAuthorized"]!=false{return None;}
  let dimensions=["processing","answerState","fulfillment","effect","qualification"].map(|k|string(&body[k]).map(str::to_owned));
  let [Some(processing),Some(answer),Some(fulfillment),Some(effect),Some(qualification)]=dimensions else{return None;};
  if !matches!(processing.as_str(),"answered"|"unresolved"|"awaiting-action"|"suspended")||!matches!(answer.as_str(),"meaningful"|"partial"|"none")||
     !matches!(fulfillment.as_str(),"complete"|"partial"|"unresolved"|"awaiting-action"|"in-progress")||!matches!(effect.as_str(),"none"|"planned"|"observed"|"verified")||
     !matches!(qualification.as_str(),"unqualified"|"scoped"|"transfer-qualified"){return None;}
  let mut roles=BTreeSet::new();let mut ids=BTreeSet::new();let mut required=0;let mut fulfilled=0;
  for row in body["actualOriginalObligations"].as_array()?{
   let id=string(&row["id"])?;if !ids.insert(id)||!range(&row["originalSpan"])||!pin(&row["originalClauseSha256"])||!outcome_state(&row["state"]){return None;}
   if row["required"].as_bool()?{required+=1;if row["state"]=="fulfilled"{fulfilled+=1;}}
   clause_features(row,&mut roles)?;
  }
  if body["actualRequiredObligations"].as_u64()!=Some(required)||body["actualFulfilledObligations"].as_u64()!=Some(fulfilled)||
     fulfillment=="complete"&&(required==0||required!=fulfilled)||roles.is_empty(){return None;}
  Some(Self{roles,dimensions:[processing,answer,fulfillment,effect,qualification]})
 }
 /// Equal status alone is not semantic similarity. Shared native source
 /// clauses/roles are required; actual outcome dimensions then condition
 /// the relevance of the independently observed open/dismiss experience.
 pub(super) fn similarity(&self,other:&Self)->f64{
  let shared=self.roles.intersection(&other.roles).count();if shared==0{return 0.;}
  let structural=shared as f64/self.roles.union(&other.roles).count()as f64;
  let compatible=self.dimensions.iter().zip(&other.dimensions).filter(|(a,b)|a==b).count();
  structural*(1.+compatible as f64)/(1.+self.dimensions.len()as f64)
 }
}
