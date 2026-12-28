//! Native research cohort and typed role binding, before reading any
//! assessment outcome. An unlabelled but uniquely constrained correspondence
//! is a typed binding hypothesis, not a claim of semantic equivalence.
use super::*;
fn token(s:&str)->String{s.chars().filter(|c|c.is_alphanumeric()).flat_map(char::to_lowercase).collect()}
fn lineage(view:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();for t in view["sourceTables"].as_array().into_iter().flatten(){
 if let Some(id)=t["sourceId"].as_str(){out.insert(format!("source:{id}"));}if let Some(pin)=t["sourceSha256"].as_str(){out.insert(format!("content:{pin}"));}for p in t["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str){out.insert(format!("content:{p}"));}
 }out}
/// A polynomial exact bipartite matching. Remove each selected edge in
/// turn and re-solve; any second complete matching means the role schema
/// remains ambiguous. No numeric outcome ever enters role selection.
fn matching(edges:&BTreeMap<String,Vec<String>>,exclude:Option<(&str,&str)>,work:&mut u64,c:&AtomicBool)->Result<Option<BTreeMap<String,String>>,String>{
 fn augment(role:&str,edges:&BTreeMap<String,Vec<String>>,excluded:Option<(&str,&str)>,owned:&mut BTreeMap<String,String>,seen:&mut BTreeSet<String>,work:&mut u64,c:&AtomicBool)->Result<bool,String>{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native research role matching".into());}
  for field in edges.get(role).into_iter().flatten(){if *work==0{return Ok(false);}*work-=1;if excluded.is_some_and(|(r,f)|r==role&&f==field)||!seen.insert(field.clone()){continue;}
   let previous=owned.get(field).cloned();if previous.is_none()||augment(previous.as_deref().unwrap_or(""),edges,excluded,owned,seen,work,c)?{owned.insert(field.clone(),role.into());return Ok(true);}
  }Ok(false)
 }
 let mut order=edges.keys().cloned().collect::<Vec<_>>();order.sort_by_key(|r|(edges[r].len(),r.clone()));let mut owned=BTreeMap::new();
 for r in order{if !augment(&r,edges,exclude,&mut owned,&mut BTreeSet::new(),work,c)?{return Ok(None);}}
 Ok(Some(owned.into_iter().map(|(f,r)|(r,f)).collect()))
}
pub(super) fn unique_role_mapping(view:&Value,method:&Value,explicit_method:bool,work:&mut u64,c:&AtomicBool)->Result<Option<(Value,Value)>,String>{
 if view["sameEpisodeIdentityRequiresOwnerReview"]!=false{return Ok(None);}let b=&method["body"];
 let (Some(target),Some(target_type),Some(fields),Some(evidence))=(b["targetRole"].as_str(),b["targetType"].as_str(),view["fields"].as_object(),view["actualOriginalFieldRoleEvidence"].as_array())else{return Ok(None);};
 let mut roles=BTreeMap::<String,String>::from([(target.into(),target_type.into())]);for r in b["typedExplanatoryRoles"].as_array().into_iter().flatten(){let(Some(role),Some(t))=(r["role"].as_str(),r["type"].as_str())else{return Ok(None);};if roles.insert(role.into(),t.into()).is_some(){return Ok(None);}}
 if roles.len()<2||roles.len()>fields.len(){return Ok(None);}
 let target_candidates=view["targetChoices"].as_array().into_iter().flatten().filter_map(|t|t["fieldRole"].as_str()).collect::<BTreeSet<_>>();
 let mut edges=BTreeMap::<String,Vec<String>>::new();let mut anchors=BTreeSet::new();
 for (role,kind) in &roles{
  let mut compatible=fields.iter().filter(|(field,t)|t.as_str()==Some(kind.as_str())&&evidence.iter().any(|e|e["fieldRole"].as_str()==Some(field.as_str())&&e["observedDistinctValues"].as_u64().unwrap_or(0)>1)).map(|(f,_)|f.clone()).collect::<Vec<_>>();
  if role==target{if !target_candidates.is_empty(){compatible.retain(|f|target_candidates.contains(f.as_str()));}else if !explicit_method{return Ok(None);}}
  let exact=compatible.iter().filter(|f|token(f)==token(role)).cloned().collect::<Vec<_>>();if !exact.is_empty(){compatible=exact;anchors.insert(role.clone());}
  if compatible.is_empty(){return Ok(None);}edges.insert(role.clone(),compatible);
 }
 if *work==0{return Ok(None);}let Some(map)=matching(&edges,None,work,c)?else{return Ok(None);};
 for(r,f)in &map{if *work==0{return Ok(None);}if matching(&edges,Some((r,f)),work,c)?.is_some(){return Ok(None);}}
 if *work==0{return Ok(None);}
 Ok(Some((json!(map),json!({"actualTypedSourceRoleCompatibilityGraph":edges,"actualUniqueInjectiveCompleteRoleCorrespondence":true,"actualExactSameNameRoleAnchors":anchors,"actualOriginalTargetChoices":target_candidates,"historicalValuesReused":false,"actualIndependentOutcomeNotUsedToSelectRoleMapping":true,"semanticEquivalenceIndependentlyEstablished":false,"externalEffectsAuthorized":false}))))
}
/// Freeze one construction cohort and every separate, compatible original
/// assessment cohort. Overlapping provenance is a review requirement rather
/// than silently treating alternate views of the same observations as new data.
pub(super) fn partition(mapped:&[(Value,Value)],target:&str)->Option<Value>{
 if mapped.is_empty(){return None;}let mut rows=mapped.iter().collect::<Vec<_>>();rows.sort_by(|a,b|a.0["viewDigest"].as_str().cmp(&b.0["viewDigest"].as_str()));
 let mut used=BTreeSet::new();for(v,_)in &rows{if v["sameEpisodeIdentityRequiresOwnerReview"]!=false{return None;}let p=lineage(v);if p.is_empty()||!p.is_disjoint(&used){return None;}used.extend(p);}
 let (fit,map)=rows[0];let independent=rows.iter().skip(1).map(|(v,m)|json!({"assessmentViewDigest":v["viewDigest"],"assessmentRoleBindings":m})).collect::<Vec<_>>();
 let mut selected=json!({"fitViewDigest":fit["viewDigest"],"targetRole":target,"researchRoleBindings":map,"actualFitAssignmentFrozenByOriginalViewIdentity":true});
 if !independent.is_empty(){selected["independentAssessmentViews"]=json!(independent);}
 Some(selected)
}
/// Original fresh research with the same exact target and full typed field
/// schema across all independently selected observations.
pub(super) fn original_partition(preview:&Value)->Option<Value>{
 let views=preview["views"].as_array()?;let mut groups=BTreeMap::<String,(String,Vec<(Value,Value)>)>::new();
 for v in views{if v["sameEpisodeIdentityRequiresOwnerReview"]!=false{continue;}let Some(targets)=v["targetChoices"].as_array().filter(|a|a.len()==1)else{continue;};let Some(target)=targets[0]["fieldRole"].as_str()else{continue;};
  let Some(fields)=v["fields"].as_object().filter(|f|f.len()>1)else{continue;};
  if v["actualOriginalFieldRoleEvidence"].as_array().is_none_or(|rows|fields.keys().any(|k|!rows.iter().any(|r|r["fieldRole"]==*k&&r["observedDistinctValues"].as_u64().unwrap_or(0)>1))){continue;}
  let key=json!([target,fields]).to_string();let map=json!(fields.keys().map(|k|(k.clone(),k.clone())).collect::<BTreeMap<_,_>>());groups.entry(key).or_insert_with(||(target.into(),vec![])).1.push((v.clone(),map));
 }
 let mut qualified=groups.into_values().filter(|(_,r)|r.len()>1).filter_map(|(target,r)|partition(&r,&target)).collect::<Vec<_>>();
 if qualified.len()!=1{return None;}let mut result=qualified.pop().unwrap();result.as_object_mut()?.remove("researchRoleBindings");Some(result)
}
