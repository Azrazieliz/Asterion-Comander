//! Induction over independently observed relational structure, not vocabulary
//! or previous outputs. Structural roles permit renamed source schemas, but
//! ambiguous mappings and held-out contradictions are explicit.
use super::*;
#[path="experience_principles/source_relations.rs"]
mod source_relations;
#[path="experience_principles/crossmodal_role_topology.rs"]
mod crossmodal_role_topology;
#[path="experience_principles/obligation_correspondence.rs"]
mod obligation_correspondence;
pub use obligation_correspondence::execute as execute_obligation_correspondence_law;
pub use crossmodal_role_topology::revalidate_prediction as revalidate_role_quotient_prediction;
#[path="experience_principles/informative_observations.rs"]
mod informative_observations;
#[path="experience_principles/relational_composition.rs"]
mod relational_composition;
#[path="experience_principles/concept_schema.rs"]
mod concept_schema;
#[path="experience_principles/contextual_delta.rs"]
mod contextual_delta;
#[path="experience_principles/conditional_applicability.rs"]
mod conditional_applicability;
pub use conditional_applicability::execute as execute_conditional_applicability_law;
pub use contextual_delta::execute as execute_context_revision_law;
#[derive(Clone)]
struct Table { source:String,pin:String,scope:Value,path:String,rows:Vec<BTreeMap<String,Value>>,roles:BTreeMap<String,String>, mappings:BTreeMap<(String,String),Vec<(String,String)>> }
fn kind(v:&Value)->String{match v{Value::Null=>"null".into(),Value::Bool(_)=>"bool".into(),Value::Number(_)=>"number".into(),Value::String(_)=>"string".into(),Value::Array(a)=>{
 let kinds=a.iter().map(kind).collect::<BTreeSet<_>>();format!("array:{kinds:?}")},Value::Object(o)=>{let mut children=o.values().map(kind).collect::<Vec<_>>();children.sort();format!("object:{children:?}")}}}
fn leaves(v:&Value,path:&str,context:&str,fields:&mut BTreeMap<String,(String,Value)>,depth:usize){if depth>8{return;}
 // The complete sibling object schema is not the identity of a source role.
 // Preserve exact pointer and local observed type. Composite values are also
 // legitimate role operands (e.g. actual/expected structured native results).
 let local=match v{Value::Object(_)=>"object".to_owned(),Value::Array(_)=>"array".to_owned(),_=>kind(v)};
 if !path.is_empty()&&!v.is_null(){fields.insert(path.into(),(format!("{context}/{local}"),v.clone()));}
 if let Value::Object(o)=v{for(k,x)in o{let path=format!("{path}/{}",k.replace('~',"~0").replace('/',"~1"));leaves(x,&path,&format!("{context}/object"),fields,depth+1);}}
}
fn find(v:&Value,path:&str,source:&Value,out:&mut Vec<Table>,depth:usize){if depth>8||out.len()>=32{return;}
 if let Some(rows)=v.as_array(){
 // A nested member collection remains an original observation at its exact
 // pointer; do not combine separate parent records into an invented table.
 for (i,row) in rows.iter().enumerate().take(128){if out.len()>=32{break;}if row.is_object()||row.is_array(){find(row,&format!("{path}/{i}"),source,out,depth+1);}}
 if out.len()>=32{return;}if (3..=128).contains(&rows.len())&&rows.iter().all(Value::is_object){
  let mut raw_records=Vec::new();let mut common:Option<BTreeSet<String>>=None;
  for row in rows{let mut fields=BTreeMap::new();leaves(row,"","",&mut fields,0);
   if fields.is_empty()||fields.len()>256{return;}
   let keys=fields.keys().cloned().collect::<BTreeSet<_>>();common=Some(common.map_or(keys.clone(),|prior|prior.intersection(&keys).cloned().collect()));raw_records.push(fields);}
  // Heterogeneous records still witness their common actual roles. Never
  // invent missing values, pad schema variants or discard all observations
  // solely because an unrelated sibling changes its type or shape.
  let mut paths=common.unwrap_or_default().into_iter().collect::<Vec<_>>();paths.sort_by_key(|p|(p.matches('/').count(),p.clone()));paths.truncate(32);if paths.len()<2{return;}
  let mut roles=BTreeMap::new();for path in &paths{let variants=raw_records.iter().map(|r|r[path].0.clone()).collect::<BTreeSet<_>>();let sig=if variants.len()==1{variants.first().unwrap().clone()}else{format!("observed-variant-role:{variants:?}")};roles.insert(path.clone(),sig);}
  let records=raw_records.into_iter().map(|r|paths.iter().map(|p|(p.clone(),r[p].1.clone())).collect::<BTreeMap<_,_>>()).collect::<Vec<_>>();
  let mut table=Table{source:source["sourceId"].as_str().unwrap_or("").into(),pin:source["sourceSha256"].as_str().unwrap_or("").into(),scope:source["sourceScopeDigest"].clone(),path:path.into(),rows:records,roles,mappings:BTreeMap::new()};
  let topology=role_topology(&table);let profiles=table.roles.keys().map(|p|(p.clone(),profile(&table,p))).collect::<BTreeMap<_,_>>();
  for a in table.roles.keys(){for b in table.roles.keys(){if a!=b{let key=(signature(&table,&profiles,&topology,a,b),signature(&table,&profiles,&topology,b,a));table.mappings.entry(key).or_default().push((a.clone(),b.clone()));}}}
  out.push(table);
 }}else if let Some(o)=v.as_object(){for(k,x)in o{find(x,&format!("{path}/{}",k.replace('~',"~0").replace('/',"~1")),source,out,depth+1);}}
}
fn tables(q:&Value,ids:&BTreeSet<String>,c:&AtomicBool)->R<Vec<Table>>{let mut out=Vec::new();for row in q["sourceObservations"].as_array().into_iter().flatten(){stop(c)?;if !row["sourceId"].as_str().is_some_and(|id|ids.contains(id)){continue;}
 let raw=st(row,"sourceJson")?;if sha(raw)!=row["sourceSha256"].as_str().unwrap_or("")||row["originalSourceSelected"]!=true||row["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: principle source identity changed".into());}
 let doc:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: relational observation source")?;
 if let Some(paths)=row.get("selectedPointers"){for p in paths.as_array().ok_or("E_SCOPE: relational selected pointers")?{let p=p.as_str().ok_or("E_SCOPE: relational pointer")?;find(doc.pointer(p).ok_or("E_SCOPE: relational observation pointer not available")?,p,row,&mut out,0);}}
 else{find(&doc,"",row,&mut out,0);}}
 Ok(out)}
#[derive(Clone,Ord,PartialOrd,Eq,PartialEq)]
struct Rule {a:String,b:String,op:&'static str}
const OPS:[&str;9]=["identity","strict-order","implication","membership","same-cardinality","functional-determination","varying-within-group","ordered-change-cooccurrence","next-observed-change-correspondence"];
fn relation(op:&str,a:&Value,b:&Value)->Option<bool>{match op{
 "identity"=>Some(a==b),
 "strict-order"=>Some(a.as_f64()?<b.as_f64()?),
 "implication"=>Some(!a.as_bool()?||b.as_bool()?),
 "membership"=>Some(b.as_array()?.contains(a)),
 "same-cardinality"=>Some(a.as_array()?.len()==b.as_array()?.len()),_=>None}}
fn profile(t:&Table,p:&str)->String{
 let values=t.rows.iter().map(|r|&r[p]).collect::<Vec<_>>();
 let counts=values.iter().fold(BTreeMap::<String,usize>::new(),|mut m,v|{*m.entry(v.to_string()).or_default()+=1;m});
 let repetition=if counts.len()==1{"constant"}else if counts.len()==values.len(){"unique"}else if counts.values().all(|n|*n>1){"all-repeated"}else{"mixed-repetition"};
 let equal_adjacent=values.windows(2).filter(|w|w[0]==w[1]).count();
 let sequence=if equal_adjacent+1==values.len(){"unchanging"}else if equal_adjacent==0{"always-changing"}else{"intermittent-change"};
 // Sequence stability describes observed order only, not inferred time.
 format!("{repetition}/{sequence}")
}
/// Relation topology to other fields supplies a value-free fingerprint. Never
/// include the other endpoint of the proposed relation; heldout outcomes must
/// not participate in choosing the mapping for the relation under evaluation.
fn role_topology(t:&Table)->BTreeMap<(String,String),Vec<String>>{
 let mut topology=BTreeMap::new();for p in t.roles.keys(){for other in t.roles.keys().filter(|x|*x!=p){
  let mut edges=Vec::new();for op in &OPS[..5]{for (tag,a,b) in [("out",p.as_str(),other.as_str()),("in",other.as_str(),p.as_str())]{
   if let Some(results)=t.rows.iter().map(|r|relation(op,&r[a],&r[b])).collect::<Option<Vec<_>>>(){
    let n=results.iter().filter(|v|**v).count();if n==results.len(){edges.push(format!("{tag}:{op}:all"));}else if n==0{edges.push(format!("{tag}:{op}:none"));}else{edges.push(format!("{tag}:{op}:mixed"));}
   }
  }}edges.sort();topology.insert((p.clone(),other.clone()),edges);
 }}topology}
fn signature(t:&Table,profiles:&BTreeMap<String,String>,topology:&BTreeMap<(String,String),Vec<String>>,p:&str,exclude:&str)->String{
 let mut neighbors=Vec::new();for other in t.roles.keys().filter(|x|x.as_str()!=p&&x.as_str()!=exclude){let edges=&topology[&(p.to_owned(),other.clone())];neighbors.push(format!("{}:{}:{edges:?}",t.roles[other],profiles[other]));}
 neighbors.sort();format!("{}:{}:{neighbors:?}",t.roles[p],profiles[p])
}
fn pairs(t:&Table,r:&Rule)->Vec<(String,String)>{t.mappings.get(&(r.a.clone(),r.b.clone())).cloned().unwrap_or_default()}
fn pair_evidence(t:&Table,r:&Rule,a:&str,b:&str)->Option<Value>{
 let varying=|p:&str|t.rows.iter().map(|row|row[p].to_string()).collect::<BTreeSet<_>>().len()>1;
 let outcomes=if matches!(r.op,"ordered-change-cooccurrence"|"next-observed-change-correspondence"){
  let first=t.rows.windows(2).map(|w|w[0][a]!=w[1][a]).collect::<Vec<_>>();let second=t.rows.windows(2).map(|w|w[0][b]!=w[1][b]).collect::<Vec<_>>();
  let (left,right)=if r.op=="ordered-change-cooccurrence"{(&first[..],&second[..])}else{(&first[..first.len()-1],&second[1..])};
  // Demand both observed change and observed persistence, not a pattern
  // satisfied solely because all values differ at every observation.
  if left.len()<4||!left.contains(&true)||!left.contains(&false)||!right.contains(&true)||!right.contains(&false){return None;}
  left.iter().zip(right).map(|(x,y)|x==y).collect::<Vec<_>>()
 }else if matches!(r.op,"functional-determination"|"varying-within-group"){
  let mut groups=BTreeMap::<String,Vec<String>>::new();for row in &t.rows{groups.entry(row[a].to_string()).or_default().push(row[b].to_string());}
  // Repeated independent observations of each key are needed. Uniqueness alone
  // never establishes stability, and constant attributes are not evidence.
  if groups.len()<2||groups.values().filter(|v|v.len()>=2).count()<2||!varying(b){return None;}
  groups.values().filter(|v|v.len()>=2).map(|v|{let stable=v.iter().all(|x|x==&v[0]);if r.op=="functional-determination"{stable}else{!stable}}).collect::<Vec<_>>()
 }else{t.rows.iter().map(|row|relation(r.op,&row[a],&row[b])).collect::<Option<Vec<_>>>()?};
 let positive=outcomes.iter().filter(|x|**x).count();
 Some(json!({"sourceId":t.source,"sourceSha256":t.pin,"sourceScopeDigest":t.scope,"recordCollection":t.path,"firstRolePath":a,"secondRolePath":b,"cases":outcomes.len(),"satisfied":positive,"contradicted":outcomes.len()-positive,"varyingRoles":varying(a)&&varying(b),"firstRoleObservationProfile":profile(t,a),"secondRoleObservationProfile":profile(t,b),"observationOrderOnly":matches!(r.op,"ordered-change-cooccurrence"|"next-observed-change-correspondence"),"temporalCausalityEstablished":false}))
}
fn evaluate(t:&Table,r:&Rule)->Option<Value>{let maps=pairs(t,r);if maps.is_empty(){return None;}
 if maps.len()!=1{return Some(json!({"sourceId":t.source,"sourceSha256":t.pin,"sourceScopeDigest":t.scope,"recordCollection":t.path,"mappingAmbiguous":true,"competingRoleMappings":maps}));}
 let (a,b)=&maps[0];pair_evidence(t,r,a,b)
}
fn hypotheses(t:&Table)->BTreeSet<Rule>{let mut out=BTreeSet::new();for ((sa,sb),maps) in &t.mappings{if maps.len()!=1{continue;}let (a,b)=&maps[0];
 for op in OPS{if matches!(op,"identity"|"same-cardinality"|"ordered-change-cooccurrence")&&sa>sb{continue;}let r=Rule{a:sa.clone(),b:sb.clone(),op};if pair_evidence(t,&r,a,b).is_some_and(|e|e["contradicted"]==0&&e["varyingRoles"]==true){out.insert(r);}}
 }out}
/// A conditioned relationship separates recurring context from an observed
/// variation and its associated outcome. It does not confuse observational
/// dependence with causality: no intervention flag is inferred from data.
#[derive(Clone,Ord,PartialOrd,Eq,PartialEq)]
struct Conditional {context:String,contrast:String,outcome:String}
fn conditional_maps(t:&Table)->BTreeMap<Conditional,Vec<(String,String,String)>>{
 let mut result=BTreeMap::<Conditional,Vec<(String,String,String)>>::new();
 // Enumerating every possible three-way mapping has a cubic bound.
 if t.roles.len()>12{return result;}
 let profiles=t.roles.keys().map(|p|(p.clone(),profile(t,p))).collect::<BTreeMap<_,_>>();let topology=role_topology(t);
 let sig=|p:&String,a:&String,b:&String|{
  let mut neighbors=Vec::new();for other in t.roles.keys().filter(|x|*x!=p&&*x!=a&&*x!=b){let e=&topology[&(p.clone(),other.clone())];neighbors.push(format!("{}:{}:{e:?}",t.roles[other],profiles[other]));}
  neighbors.sort();format!("{}:{}:{neighbors:?}",t.roles[p],profiles[p])
 };
 for a in t.roles.keys(){for b in t.roles.keys(){for z in t.roles.keys(){if a==b||a==z||b==z{continue;}
  let rule=Conditional{context:sig(a,b,z),contrast:sig(b,a,z),outcome:sig(z,a,b)};
  result.entry(rule).or_default().push((a.clone(),b.clone(),z.clone()));
 }}}result
}
fn conditional_evidence(t:&Table,roles:&(String,String,String))->Option<Value>{
 let(a,b,z)=roles;let mut groups=BTreeMap::<String,BTreeMap<String,Vec<String>>>::new();
 for row in &t.rows{groups.entry(row[a].to_string()).or_default().entry(row[b].to_string()).or_default().push(row[z].to_string());}
 // A contrast needs repeated observations in each condition; permit several
 // conditions but every condition must be represented more than once.
 let mut supported=0usize;let mut contradicted=0usize;let mut unobserved=0usize;
 for conditions in groups.values(){if conditions.len()<2||conditions.values().any(|v|v.len()<2){unobserved+=1;continue;}
  let stable=conditions.values().all(|v|v.iter().all(|x|x==&v[0]));
  let distinct=conditions.values().map(|v|&v[0]).collect::<BTreeSet<_>>().len();
  if stable&&distinct==conditions.len(){supported+=1;}else{contradicted+=1;}
 }
 if supported+contradicted<2{return None;}
 Some(json!({"sourceId":t.source,"sourceSha256":t.pin,"sourceScopeDigest":t.scope,"recordCollection":t.path,"contextRolePath":a,"contrastRolePath":b,"outcomeRolePath":z,"supportedIndependentContextGroups":supported,"contradictedContextGroups":contradicted,"insufficientlyRepeatedContexts":unobserved,"allObservedContextGroupsSupported":contradicted==0&&unobserved==0,"interventionCausalityEstablished":false}))
}
fn conditional_reports(fit:&[Table],fresh:&[Table],c:&AtomicBool)->R<Vec<Value>>{
 let fm=fit.iter().map(conditional_maps).collect::<Vec<_>>();let em=fresh.iter().map(conditional_maps).collect::<Vec<_>>();let mut candidates=BTreeSet::new();
 for(m,t)in fm.iter().zip(fit){stop(c)?;for(rule,mappings)in m{if mappings.len()==1&&conditional_evidence(t,&mappings[0]).is_some_and(|e|e["allObservedContextGroupsSupported"]==true){candidates.insert(rule.clone());}}}
 let mut reports=Vec::new();for rule in candidates{stop(c)?;let mut train=Vec::new();let mut reject=false;
  for(m,t)in fm.iter().zip(fit){if let Some(maps)=m.get(&rule){if maps.len()!=1{reject=true;break;}if let Some(e)=conditional_evidence(t,&maps[0]){if e["allObservedContextGroupsSupported"]!=true{reject=true;break;}train.push(e);}}}
  let pins=train.iter().filter_map(|e|e["sourceSha256"].as_str()).collect::<BTreeSet<_>>();if reject||pins.len()<2{continue;}
  let mut observations=Vec::new();let mut ambiguous=false;for(m,t)in em.iter().zip(fresh){if pins.contains(t.pin.as_str()){continue;}if let Some(maps)=m.get(&rule){if maps.len()!=1{ambiguous=true;observations.push(json!({"sourceId":t.source,"sourceSha256":t.pin,"sourceScopeDigest":t.scope,"competingRoleMappings":maps,"mappingAmbiguous":true}));}else if let Some(e)=conditional_evidence(t,&maps[0]){observations.push(e);}}}
  let passed=!ambiguous&&!observations.is_empty()&&observations.iter().all(|e|e["allObservedContextGroupsSupported"]==true);
  reports.push(json!({"relation":"conditioned-contrast-outcome-stability","contextStructuralRole":rule.context,"contrastStructuralRole":rule.contrast,"outcomeStructuralRole":rule.outcome,"fitEvidence":train,"freshActualEvidence":observations,"freshActualEvaluationPassed":passed,"interventionCausalityEstablished":false,"state":if passed{"source-disjoint-observed-invariant"}else if ambiguous||observations.is_empty(){"fresh-structural-correspondence-unresolved"}else{"fresh-outcome-rejected"},"historicalValuesReused":false}));
  if reports.len()>=256{break;}
 }Ok(reports)
}
/// Discover source-local graph correspondence from actual references. A key
/// candidate is a unique varying scalar column, whereas a reference candidate
/// may consist of scalar or array-valued foreign identities. No field name or
/// historical identifier survives as a learned role.
#[derive(Clone,Ord,PartialOrd,Eq,PartialEq)]
struct GraphRule {from:String,to:String,relation:&'static str}
#[derive(Clone)]
struct GraphMapping {from_table:usize,to_table:usize,from_role:String,to_role:String}
fn scalar_type(v:&Value)->Option<&'static str>{if v.is_string(){Some("string")}else if v.is_number(){Some("number")}else{None}}
fn graph_role(t:&Table,p:&str)->Option<(String,&'static str,bool)>{let first=&t.rows.first()?[p];let(ty,array)=if let Some(a)=first.as_array(){(scalar_type(a.first()?)?,true)}else{(scalar_type(first)?,false)};
 if !t.rows.iter().all(|r|if array{r[p].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(|x|scalar_type(x)==Some(ty)))}else{scalar_type(&r[p])==Some(ty)}){return None;}
 // Leaf type, cardinality pattern and scalar/collection form survive nesting
 // changes and renamed schemas. Richer local topology is evidence, not a
 // vocabulary-dependent hard requirement for graph-role transfer.
 Some((format!("{ty}/{}:{}",if array{"array"}else{"scalar"},profile(t,p)),ty,array))}
fn graph_mappings(tables:&[Table])->BTreeMap<GraphRule,Vec<GraphMapping>>{
 let mut out=BTreeMap::<GraphRule,Vec<GraphMapping>>::new();for(i,a)in tables.iter().enumerate(){for(j,b)in tables.iter().enumerate(){if i==j||a.source!=b.source||a.pin!=b.pin||a.path==b.path{continue;}
 for x in a.roles.keys(){let Some((xr,xt,xa))=graph_role(a,x)else{continue;};for y in b.roles.keys(){let Some((yr,yt,ya))=graph_role(b,y)else{continue;};if xt!=yt||ya||b.rows.iter().map(|r|r[y].to_string()).collect::<BTreeSet<_>>().len()!=b.rows.len(){continue;}
  for relation in ["reference-resolution","reversible-correspondence"]{if relation=="reversible-correspondence"&&xa{continue;}
   let rule=GraphRule{from:xr.clone(),to:yr.clone(),relation};out.entry(rule).or_default().push(GraphMapping{from_table:i,to_table:j,from_role:x.clone(),to_role:y.clone()});}
 }}
 }}out}
fn graph_evidence(tables:&[Table],m:&GraphMapping,r:&GraphRule)->Value{let a=&tables[m.from_table];let b=&tables[m.to_table];let x=&m.from_role;let y=&m.to_role;
 let target=b.rows.iter().map(|row|row[y].to_string()).collect::<BTreeSet<_>>();let mut seen=BTreeSet::new();let mut count=0usize;let mut missing=0usize;
 for row in &a.rows{let references=row[x].as_array().map(|v|v.iter().collect::<Vec<_>>()).unwrap_or_else(||vec![&row[x]]);for value in references{let id=value.to_string();count+=1;if !target.contains(&id){missing+=1;}seen.insert(id);}}
 let reverse=missing==0&&count==seen.len()&&seen==target;
 let supported=seen.len()>=2&&missing==0&&if r.relation=="reversible-correspondence"{reverse}else{true};
 json!({"sourceId":a.source,"sourceSha256":a.pin,"sourceScopeDigest":a.scope,"fromCollectionPointer":a.path,"fromRolePointer":x,"toCollectionPointer":b.path,"toRolePointer":y,"referenceCount":count,"distinctObservedReferences":seen.len(),"unresolvedReferenceCount":missing,"unreferencedTargets":target.difference(&seen).count(),"reversibleMappingEstablished":reverse,"relationObserved":supported,"historicalIdentityValuesRetained":false})}
fn graph_reports(fit:&[Table],fresh:&[Table],c:&AtomicBool)->R<Vec<Value>>{
 let fm=graph_mappings(fit);let em=graph_mappings(fresh);let mut out=Vec::new();for(rule,mappings)in &fm{stop(c)?;
  // Fit may disambiguate by actual relation observations. Fresh role mapping
  // never selects by outcome: retain and report all ambiguous alternatives.
  let mut by_source=BTreeMap::<String,Vec<&GraphMapping>>::new();for m in mappings{by_source.entry(fit[m.from_table].pin.clone()).or_default().push(m);}
  let mut train=Vec::new();for choices in by_source.values(){let supported=choices.iter().map(|m|graph_evidence(fit,m,rule)).filter(|e|e["relationObserved"]==true).collect::<Vec<_>>();if supported.len()==1{train.push(supported[0].clone());}}
  let roots=train.iter().filter_map(|x|x["sourceSha256"].as_str()).collect::<BTreeSet<_>>();if roots.len()<2{continue;}
  let mut eval_by_root=BTreeMap::<String,Vec<&GraphMapping>>::new();for m in em.get(rule).into_iter().flatten(){let t=&fresh[m.from_table];if !roots.contains(t.pin.as_str()){eval_by_root.entry(t.pin.clone()).or_default().push(m);}}
  let mut evidence=Vec::new();let mut ambiguous=false;for choices in eval_by_root.values(){if choices.len()==1{evidence.push(graph_evidence(fresh,choices[0],rule));}else{ambiguous=true;let options=choices.iter().map(|m|json!({"fromCollectionPointer":fresh[m.from_table].path,"fromRolePointer":m.from_role,"toCollectionPointer":fresh[m.to_table].path,"toRolePointer":m.to_role})).collect::<Vec<_>>();evidence.push(json!({"sourceSha256":fresh[choices[0].from_table].pin,"sourceId":fresh[choices[0].from_table].source,"sourceScopeDigest":fresh[choices[0].from_table].scope,"competingRoleMappings":options,"mappingAmbiguous":true}));}}
  let passed=!ambiguous&&!evidence.is_empty()&&evidence.iter().all(|e|e["relationObserved"]==true);
  out.push(json!({"relation":rule.relation,"referenceStructuralRole":rule.from,"referentStructuralRole":rule.to,"fitEvidence":train,"freshActualEvidence":evidence,"freshActualEvaluationPassed":passed,"state":if passed{"source-disjoint-graph-correspondence"}else if ambiguous||evidence.is_empty(){"fresh-structural-correspondence-unresolved"}else{"fresh-outcome-rejected"},"historicalValuesReused":false}));if out.len()>=256{break;}
 }Ok(out)
}
/// Retain only abstract descriptors from observed study results. Cases,
/// historical field names and values are not copied into portable principles.
fn uncompressed_capsule(report:&Value)->Value{
 let mut rules=Vec::new();let mut dependencies=BTreeMap::<String,Value>::new();
 for (family,key,fields) in [("binary","principles",vec!["firstStructuralRole","secondStructuralRole"]),("conditional","conditionedPrinciples",vec!["contextStructuralRole","contrastStructuralRole","outcomeStructuralRole"]),("graph","graphCorrespondencePrinciples",vec!["referenceStructuralRole","referentStructuralRole"]),("projected-graph","crossDomainProjectedRelationPrinciples",vec!["firstStructuralRole","secondStructuralRole"]),("composition","sourceDisjointExecutableCompositionPrinciples",vec!["originStructuralRole","intermediateStructuralRole","endpointStructuralRole"]),("joint-concept","sourceDisjointJointConceptPrinciples",vec!["firstContextStructuralRole","secondContextStructuralRole","outcomeStructuralRole"]),("context-revision","sourceDisjointContextRevisionPrinciples",vec!["baseStructuralRole","changeStructuralRole","outcomeStructuralRole"]),("conditional-applicability","sourceDisjointConditionalApplicabilityPrinciples",vec!["firstConditionStructuralRole","secondConditionStructuralRole","applicabilityStructuralRole","consequenceStructuralRole"]),("cross-modal-role-quotient","sourceDisjointCrossModalRoleQuotientPrinciples",vec!["originAbstractRoleComponents","counterpartAbstractRole"]),("obligation-correspondence","sourceDisjointObligationCorrespondencePrinciples",vec!["requirementStructuralRole","observationStructuralRole","abstractAlignedRoleComponents","outcomeStructuralRole"]) ]{
  for p in report[key].as_array().into_iter().flatten().filter(|p|p["freshActualEvaluationPassed"]==true).take(64){
   let mut pins=BTreeSet::new();for row in p["fitEvidence"].as_array().into_iter().flatten().chain(p["freshActualEvidence"].as_array().into_iter().flatten()){
    if let(Some(id),Some(pin))=(row["sourceId"].as_str(),row["sourceSha256"].as_str()){pins.insert(pin.to_owned());dependencies.insert(pin.to_owned(),json!({"sourceId":id,"sourceSha256":pin,"sourceScopeDigest":row["sourceScopeDigest"],"originalIndependentWitnessSha256s":row["originalIndependentWitnessSha256s"]}));}}
   if pins.len()<3{continue;}
   let roles=fields.iter().map(|name|p[*name].clone()).collect::<Vec<_>>();
   let mut body=json!({"family":family,"relation":p["relation"],"roles":roles,"sourcePins":pins,"qualifiedOnObservedSourceDisjointCases":true});
   if family=="joint-concept"{body["predecessorCandidate"]=json!({"mechanism":"single-context-determines-role","actualIndependentMarginalConflictEvidenceDigest":sha(&p["freshActualEvidence"].to_string()),"retainedAsRecoverableHypothesisOnly":true,"activationAuthorized":false});}
   rules.push(json!({"body":body,"digest":sha(&body.to_string())}));if rules.len()>=256{break;}
  }if rules.len()>=256{break;}
 }
 let body=json!({"schema":"asterion.control.portable-observed-principle-capsule/1","rules":rules,"sourceDependencies":dependencies.into_values().collect::<Vec<_>>(),"historicalValuesRetained":false,"activationAuthorized":false,"externalEffectsAuthorized":false});json!({"body":body,"digest":sha(&body.to_string())})
}
/// Collapse logically redundant finite relation descriptions only when all
/// actual fit and independent evaluation witnesses describe the same pairs.
/// A broader rule is not discarded merely because another rule shares a name.
fn consolidates(strong:&str,weak:&str)->bool{if let(Some((a,x)),Some((b,y)))=(strong.split_once('/'),weak.split_once('/')){return a==b&&matches!((x,y),("guard-and-predicate"|"guard-equivalent-predicate","only-when-guard")|("guard-or-predicate"|"guard-exclusive-predicate","only-when-not-guard"));}matches!((strong,weak),
 ("paired-value-identity","forward-functional"|"inverse-functional"|"reversible-functional")|
 ("reversible-functional","forward-functional"|"inverse-functional")|
 ("reversible-correspondence","reference-resolution")|("unique-step-endpoint-composition","convergent-endpoint-composition")|("shallow-explicit-context-overlay","recursive-explicit-context-overlay"|"shallow-null-removing-context-overlay"|"recursive-null-removing-context-overlay")|("recursive-explicit-context-overlay","recursive-null-removing-context-overlay")|("shallow-null-removing-context-overlay","recursive-null-removing-context-overlay")|("any-observed-role","set-role-coverage"|"distinct-witness-role-coverage"|"exact-role-multiset"|"ordered-role-coverage"|"exact-role-sequence")|("set-role-coverage","distinct-witness-role-coverage"|"exact-role-multiset"|"ordered-role-coverage"|"exact-role-sequence")|("distinct-witness-role-coverage","exact-role-multiset"|"ordered-role-coverage"|"exact-role-sequence")|("ordered-role-coverage"|"exact-role-multiset","exact-role-sequence"))}
fn observed_mapping_signature(p:&Value)->Value{
 let rows=|key:&str|{let mut evidence=p[key].as_array().into_iter().flatten().map(|r|json!({"sourceId":r["sourceId"],"sourceSha256":r["sourceSha256"],"sourceScopeDigest":r["sourceScopeDigest"],"originalIndependentWitnessSha256s":r["originalIndependentWitnessSha256s"],"originalObservationCollection":r["originalObservationCollection"],"originalFirstRolePointer":r["originalFirstRolePointer"],"originalSecondRolePointer":r["originalSecondRolePointer"],"recordCollection":r["recordCollection"],"fromCollectionPointer":r["fromCollectionPointer"],"fromRolePointer":r["fromRolePointer"],"toCollectionPointer":r["toCollectionPointer"],"toRolePointer":r["toRolePointer"],"firstRolePath":r["firstRolePath"],"secondRolePath":r["secondRolePath"],"pairCount":r["pairCount"],"referenceCount":r["referenceCount"],"cases":if let Some(n)=r["actualOutOfScopeOriginalCases"].as_u64(){json!(r["cases"].as_u64().unwrap_or(0)+n)}else{r["cases"].clone()},"actualCompositionRoleMappings":r["actualRoleMappings"]})).collect::<Vec<_>>();evidence.sort_by_key(Value::to_string);evidence};
 json!({"fitMappings":rows("fitEvidence"),"independentEvaluationMappings":rows("freshActualEvidence")})
}
fn rule_report<'a>(report:&'a Value,rule:&Value)->Option<&'a Value>{let b=&rule["body"];let (key,names)=match b["family"].as_str()?{
 "binary"=>("principles",vec!["firstStructuralRole","secondStructuralRole"]),"conditional"=>("conditionedPrinciples",vec!["contextStructuralRole","contrastStructuralRole","outcomeStructuralRole"]),"graph"=>("graphCorrespondencePrinciples",vec!["referenceStructuralRole","referentStructuralRole"]),"projected-graph"=>("crossDomainProjectedRelationPrinciples",vec!["firstStructuralRole","secondStructuralRole"]),"composition"=>("sourceDisjointExecutableCompositionPrinciples",vec!["originStructuralRole","intermediateStructuralRole","endpointStructuralRole"]),"context-revision"=>("sourceDisjointContextRevisionPrinciples",vec!["baseStructuralRole","changeStructuralRole","outcomeStructuralRole"]),"conditional-applicability"=>("sourceDisjointConditionalApplicabilityPrinciples",vec!["firstConditionStructuralRole","secondConditionStructuralRole","applicabilityStructuralRole","consequenceStructuralRole"]),"cross-modal-role-quotient"=>("sourceDisjointCrossModalRoleQuotientPrinciples",vec!["originAbstractRoleComponents","counterpartAbstractRole"]),"obligation-correspondence"=>("sourceDisjointObligationCorrespondencePrinciples",vec!["requirementStructuralRole","observationStructuralRole","abstractAlignedRoleComponents","outcomeStructuralRole"]),_=>return None};
 report[key].as_array()?.iter().find(|p|p["relation"]==b["relation"]&&json!(names.iter().map(|n|p[*n].clone()).collect::<Vec<_>>())==b["roles"]&&p["freshActualEvaluationPassed"]==true)
}
fn actual_rival_shortfall(family:&str,e:&Value)->bool{
 if family=="composition"||family=="context-revision"||family=="conditional-applicability"||family=="obligation-correspondence"{return e["mappingAmbiguous"]!=true&&(e["contradicted"].as_u64().unwrap_or(0)>0||e["cases"].as_u64().unwrap_or(0)>0&&e["unresolved"].as_u64().unwrap_or(0)>0);}
 e["state"]=="contradicted-on-observed-pairs"||e["relationObserved"]==false||e["contradicted"].as_u64().unwrap_or(0)>0||e["contradictedContextGroups"].as_u64().unwrap_or(0)>0
}
fn capsule(report:&Value)->Value{
 let original=uncompressed_capsule(report);let mut b=original["body"].clone();let candidates=b["rules"].as_array().cloned().unwrap_or_default();let mut retained=Vec::new();let mut suppressed=Vec::new();
 for weak in &candidates{let w=&weak["body"];let matching=candidates.iter().filter(|strong|{let s=&strong["body"];s["family"]==w["family"]&&s["roles"]==w["roles"]&&s["sourcePins"]==w["sourcePins"]&&consolidates(s["relation"].as_str().unwrap_or(""),w["relation"].as_str().unwrap_or(""))&&rule_report(report,strong).zip(rule_report(report,weak)).is_some_and(|(a,b)|observed_mapping_signature(a)==observed_mapping_signature(b))}).collect::<Vec<_>>();
  if matching.is_empty(){retained.push(weak.clone());}else{let strong=matching.iter().find(|r|r["body"]["relation"]=="paired-value-identity").copied().unwrap_or(matching[0]);suppressed.push(json!({"redundantRuleDigest":weak["digest"],"retainedStrongerRuleDigest":strong["digest"],"relation":w["relation"],"reason":if w["family"]=="composition"{"same independently observed functional composition scope; retain the simpler actually equivalent endpoint inference mechanism"}else if w["family"]=="context-revision"{"same independently observed context transition outcomes; retain the simpler actually equivalent scope-preserving mechanism"}else if w["family"]=="conditional-applicability"{"same actual condition roles and original outcomes; retain the independently validated procedure that extends the narrower applicability law"}else if w["family"]=="obligation-correspondence"{"same actual requirement/observation mapping and assessed outcomes; retain the least restrictive supported fulfillment law within observed scope"}else{"same actual source-disjoint pair evidence and stronger finite relation logically subsumes weaker correspondence"},"distinctCompetenceCountIncreased":false}));}
 }
 // Materially distinct rivals are compared only on identical original role
 // mappings and frozen independent assessment extents. Retain one losing
 // predecessor descriptor (not its output values) if the actual evaluation
 // distinguished the winner; an unresolved rival cannot authorize execution.
 let mut competitions=Vec::new();for winner in &retained{let w=&winner["body"];let Some(report_w)=rule_report(report,winner)else{continue;};let (key,names)=match w["family"].as_str().unwrap_or(""){
  "binary"=>("principles",vec!["firstStructuralRole","secondStructuralRole"]),"conditional"=>("conditionedPrinciples",vec!["contextStructuralRole","contrastStructuralRole","outcomeStructuralRole"]),"graph"=>("graphCorrespondencePrinciples",vec!["referenceStructuralRole","referentStructuralRole"]),"projected-graph"=>("crossDomainProjectedRelationPrinciples",vec!["firstStructuralRole","secondStructuralRole"]),"composition"=>("sourceDisjointExecutableCompositionPrinciples",vec!["originStructuralRole","intermediateStructuralRole","endpointStructuralRole"]),"context-revision"=>("sourceDisjointContextRevisionPrinciples",vec!["baseStructuralRole","changeStructuralRole","outcomeStructuralRole"]),"conditional-applicability"=>("sourceDisjointConditionalApplicabilityPrinciples",vec!["firstConditionStructuralRole","secondConditionStructuralRole","applicabilityStructuralRole","consequenceStructuralRole"]),"cross-modal-role-quotient"=>("sourceDisjointCrossModalRoleQuotientPrinciples",vec!["originAbstractRoleComponents","counterpartAbstractRole"]),"obligation-correspondence"=>("sourceDisjointObligationCorrespondencePrinciples",vec!["requirementStructuralRole","observationStructuralRole","abstractAlignedRoleComponents","outcomeStructuralRole"]),_=>continue};
  let mapping=observed_mapping_signature(report_w);let mut rivals=report[key].as_array().into_iter().flatten().filter(|p|p["relation"]!=w["relation"]&&p["freshActualEvaluationPassed"]==false&&json!(names.iter().map(|n|p[*n].clone()).collect::<Vec<_>>())==w["roles"]&&observed_mapping_signature(p)==mapping&&p["freshActualEvidence"].as_array().is_some_and(|v|!v.is_empty())).collect::<Vec<_>>();
  rivals.sort_by_key(|r|r["freshActualEvidence"].as_array().map_or(usize::MAX,|a|a.iter().filter(|e|actual_rival_shortfall(w["family"].as_str().unwrap_or(""),e)).count()));
  if let Some(rival)=rivals.first().filter(|r|r["freshActualEvidence"].as_array().is_some_and(|a|a.iter().any(|e|actual_rival_shortfall(w["family"].as_str().unwrap_or(""),e)))){competitions.push(json!({"retainedQualifiedRuleDigest":winner["digest"],"predecessorCandidateRelation":rival["relation"],"predecessorCandidateEvidenceDigest":sha(&rival.to_string()),"sameIndependentAssessmentRoleWitnesses":true,"actualFrozenIndependentOutcomeDifferentiatedCandidates":true,"predecessorActivated":false}));}
 }
 b["rules"]=json!(retained);b["actualEvidenceRuleConsolidation"]=json!({"originalCandidateRuleCount":candidates.len(),"retainedQualifiedRuleCount":retained.len(),"subsumedRuleCount":suppressed.len(),"subsumedRuleProvenance":suppressed,"materiallyDistinctCandidateCompetitions":competitions,"sameObservedSourcePairsRequired":true,"newExecutableCompetenceEstablished":false,"historicalValuesRetained":false});json!({"body":b,"digest":sha(&b.to_string())})
}
fn table_for(tables:&[Table],role:&Value)->Option<usize>{tables.iter().position(|t|role["sourceId"]==t.source&&role["sourceSha256"]==t.pin&&role["sourceScopeDigest"]==t.scope&&role["collectionPointer"]==t.path)}
fn fresh_assessment(tables:&[Table],family:&str,relation:&str,m:&[Value])->Option<Value>{
 let first=table_for(tables,m.first()?)?;let second=table_for(tables,m.get(1)?)?;let a=m[0]["currentRolePointer"].as_str()?;let b=m[1]["currentRolePointer"].as_str()?;
 let evidence=match family{
  "binary" if first==second=>{let op=*OPS.iter().find(|x|**x==relation)?;pair_evidence(&tables[first],&Rule{a:String::new(),b:String::new(),op},a,b)?},
  "conditional" if first==second&&table_for(tables,m.get(2)?)?==first=>conditional_evidence(&tables[first],&(a.into(),b.into(),m[2]["currentRolePointer"].as_str()?.into()))?,
  "graph"=>{let relation=match relation{"reference-resolution"=>"reference-resolution","reversible-correspondence"=>"reversible-correspondence",_=>return None};graph_evidence(tables,&GraphMapping{from_table:first,to_table:second,from_role:a.into(),to_role:b.into()},&GraphRule{from:String::new(),to:String::new(),relation})},_=>return None};
 let status=match family{
 "binary" if evidence["contradicted"].as_u64().unwrap_or(0)>0=>"contradicted-on-current-observations",
 "binary" if evidence["varyingRoles"]==true=>"supported-on-current-observations",
 "conditional" if evidence["contradictedContextGroups"].as_u64().unwrap_or(0)>0=>"contradicted-on-current-observations",
 "conditional" if evidence["allObservedContextGroupsSupported"]==true=>"supported-on-current-observations",
 "graph" if evidence["relationObserved"]==true=>"supported-on-current-observations",
 "graph" if evidence["unresolvedReferenceCount"].as_u64().unwrap_or(0)>0||relation=="reversible-correspondence"&&evidence["reversibleMappingEstablished"]==false=>"contradicted-on-current-observations",
 _=>"insufficient-current-observation-variation"};
 Some(json!({"state":status,"actualCurrentObservationRelationAssessment":evidence,"freshSourceRelationEstablishedOnlyForObservedCases":status=="supported-on-current-observations","generalizationBeyondObservedCasesEstablished":false,"historicalValuesReused":false}))
}
/// Apply previously qualified descriptors to current structural observations.
/// The result is a planning check list with actual role candidates, not an
/// execution receipt or an answer. Mapping never tests its proposed relation.
/// Inverse and composition are derived only for relations with the requisite
/// structural semantics; composition still requires checking fresh evidence.
pub fn apply_principle_capsule(cap:&Value,q:&Value,current:&BTreeSet<String>,c:&AtomicBool)->R<Value>{
 let b=&cap["body"];if cap["digest"].as_str()!=Some(sha(&b.to_string()).as_str())||b["schema"]!="asterion.control.portable-observed-principle-capsule/1"||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||b["activationAuthorized"]!=false{return Err("E_INTEGRITY: portable observed principle capsule changed".into());}
 let rules=b["rules"].as_array().filter(|v|v.len()<=256).ok_or("E_SCOPE: portable principle extent")?;
 let history=b["sourceDependencies"].as_array().ok_or("E_SCOPE: portable principle source lineage")?.iter().filter_map(|x|x["sourceSha256"].as_str()).collect::<BTreeSet<_>>();
 let historical_ids=b["sourceDependencies"].as_array().into_iter().flatten().filter_map(|x|x["sourceId"].as_str()).collect::<BTreeSet<_>>();
 let admissible=q["sourceObservations"].as_array().into_iter().flatten().filter(|row|row["providerReportedOnly"]!=true&&row["sourceKind"]!="reviewed-partner-outcome-observation"&&row["sourceId"].as_str().is_some_and(|id|!historical_ids.contains(id))&&row["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).all(|p|!history.contains(p))).cloned().collect::<Vec<_>>();
 let current_tables=tables(&json!({"sourceObservations":admissible}),current,c)?.into_iter().filter(|t|!history.contains(t.pin.as_str())).collect::<Vec<_>>();
 let projected=source_relations::project(q,current,c)?;let historical_witnesses=b["sourceDependencies"].as_array().into_iter().flatten().flat_map(|x|std::iter::once(x["sourceSha256"].as_str()).flatten().chain(x["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str))).collect::<BTreeSet<_>>();
 let graph=graph_mappings(&current_tables);let conditioned=current_tables.iter().map(conditional_maps).collect::<Vec<_>>();let mut checks=Vec::new();let mut edges=Vec::<(Value,Value,String,String)>::new();
 for p in rules{stop(c)?;let r=&p["body"];if p["digest"].as_str()!=Some(sha(&r.to_string()).as_str())||r["qualifiedOnObservedSourceDisjointCases"]!=true||r["sourcePins"].as_array().is_none_or(|a|a.len()<3||a.iter().any(|id|!id.as_str().is_some_and(|id|history.contains(id)))){return Err("E_INTEGRITY: portable principle rule provenance changed".into());}
  let relation=st(r,"relation")?;let family=st(r,"family")?;let roles=r["roles"].as_array().ok_or("E_SCOPE: abstract roles")?;let role=|i:usize|roles.get(i).and_then(Value::as_str).map(str::to_owned).ok_or("E_TYPE: abstract role".to_owned());
  if family=="obligation-correspondence"{match obligation_correspondence::apply(&json!({"sourceObservations":admissible}),current,&historical_witnesses,p,c){Ok(v)=>checks.push(v),Err(e) if e.starts_with("E_RESOURCE")=>checks.push(json!({"ruleDigest":p["digest"],"relation":relation,"state":"current-structural-observation-needed","currentPredictionSearchComplete":false,"freshRelationEstablished":false,"historicalValuesReused":false,"externalEffectsAuthorized":false})),Err(e)=>return Err(e)}continue;}
  if family=="cross-modal-role-quotient"{checks.push(crossmodal_role_topology::apply(&json!({"sourceObservations":admissible}),&projected,&historical_witnesses,p,c)?);continue;}
  if family=="conditional-applicability"{match conditional_applicability::apply(&json!({"sourceObservations":admissible}),current,&historical_witnesses,p,c){Ok(v)=>checks.push(v),Err(e) if e.starts_with("E_RESOURCE")=>checks.push(json!({"ruleDigest":p["digest"],"relation":relation,"state":"current-structural-observation-needed","currentPredictionSearchComplete":false,"freshRelationEstablished":false,"historicalValuesReused":false,"externalEffectsAuthorized":false})),Err(e)=>return Err(e)}continue;}
  if family=="context-revision"{match contextual_delta::apply(&json!({"sourceObservations":admissible}),current,&historical_witnesses,p,c){Ok(v)=>checks.push(v),Err(e) if e.starts_with("E_RESOURCE")=>checks.push(json!({"ruleDigest":p["digest"],"relation":relation,"state":"current-structural-observation-needed","currentPredictionSearchComplete":false,"freshRelationEstablished":false,"historicalValuesReused":false,"externalEffectsAuthorized":false})),Err(e)=>return Err(e)}continue;}
  if family=="joint-concept"{match concept_schema::apply(&json!({"sourceObservations":admissible}),current,&historical_witnesses,p,c){Ok(v)=>checks.push(v),Err(e) if e.starts_with("E_RESOURCE")=>checks.push(json!({"ruleDigest":p["digest"],"relation":relation,"state":"current-structural-observation-needed","currentPredictionSearchComplete":false,"freshRelationEstablished":false,"historicalValuesReused":false,"externalEffectsAuthorized":false})),Err(e)=>return Err(e)}continue;}
  if family=="composition"{checks.push(relational_composition::apply(&json!({"sourceObservations":admissible}),current,&historical_witnesses,p,c)?);continue;}
  if family=="projected-graph"{if !source_relations::RELATIONS.contains(&relation){return Err("E_TYPE: abstract projected graph principle".into());}
   let counts=projected.iter().fold(BTreeMap::<String,usize>::new(),|mut m,p|{*m.entry(p.pin.clone()).or_default()+=1;m});let mut assessments=Vec::new();let mut mappings=Vec::new();let mut ambiguous=Vec::new();let mut seen=BTreeSet::<String>::new();for projection in &projected{if historical_ids.contains(projection.source.as_str())||projection.witness_pins.iter().any(|w|historical_witnesses.contains(w.as_str())||seen.contains(w)){continue;}seen.extend(projection.witness_pins.clone());if counts[&projection.pin]!=1{ambiguous.push(json!({"sourceId":projection.source,"sourceSha256":projection.pin,"sourceScopeDigest":projection.scope,"competingProjectionCount":counts[&projection.pin],"mappingAmbiguous":true}));continue;}let evidence=source_relations::assess(projection,relation);
    let state=match evidence["state"].as_str(){Some("supported-on-observed-pairs")=>"supported-on-current-observations",Some("contradicted-on-observed-pairs")=>"contradicted-on-current-observations",_=>"insufficient-current-observation-variation"};
    let role_node=|path:&str|json!({"sourceId":projection.source,"sourceSha256":projection.pin,"sourceScopeDigest":projection.scope,"collectionPointer":projection.path,"currentRolePointer":path,"exactObservedProjectionRole":true});
    mappings.push(json!([role_node(&projection.first_role),role_node(&projection.second_role)]));assessments.push(json!({"state":state,"actualCurrentObservationRelationAssessment":evidence,"freshSourceRelationEstablishedOnlyForObservedCases":state=="supported-on-current-observations","generalizationBeyondObservedCasesEstablished":false,"historicalValuesReused":false}));}
   let supported=assessments.iter().filter(|a|a["state"]=="supported-on-current-observations").count();let contradicted=assessments.iter().filter(|a|a["state"]=="contradicted-on-current-observations").count();let counterexamples=informative_observations::counterexample_proposals(&assessments,relation);checks.push(json!({"ruleDigest":p["digest"],"relation":relation,"currentRoleMappings":mappings,"competingProjectionMappings":ambiguous,"counterfactualRevisionProposals":counterexamples,"state":if assessments.is_empty()&&!ambiguous.is_empty(){"current-role-disambiguation-needed"}else if assessments.is_empty(){"current-structural-observation-needed"}else{"current-relation-check-proposed"},"freshRelationEstablished":false,"currentRelationAssessments":assessments,"supportedIndependentCurrentSources":supported,"contradictingIndependentCurrentSources":contradicted,"historicalValuesReused":false}));continue;
  }
  let mut matches=Vec::<Vec<Value>>::new();let node=|t:&Table,path:&str|json!({"sourceId":t.source,"sourceSha256":t.pin,"sourceScopeDigest":t.scope,"collectionPointer":t.path,"currentRolePointer":path});
  match family{
   "binary"=>{let op=*OPS.iter().find(|x|**x==relation).ok_or("E_TYPE: portable binary relation")?;let rule=Rule{a:role(0)?,b:role(1)?,op};for t in &current_tables{for(a,b)in pairs(t,&rule){matches.push(vec![node(t,&a),node(t,&b)]);}}},
   "conditional"=>{if relation!="conditioned-contrast-outcome-stability"{return Err("E_TYPE: portable conditioned relation".into());}let rule=Conditional{context:role(0)?,contrast:role(1)?,outcome:role(2)?};for(t,m)in current_tables.iter().zip(&conditioned){for(a,b,z)in m.get(&rule).into_iter().flatten(){matches.push(vec![node(t,a),node(t,b),node(t,z)]);}}},
   "graph"=>{let relation=match relation{"reference-resolution"=>"reference-resolution","reversible-correspondence"=>"reversible-correspondence",_=>return Err("E_TYPE: portable graph relation".into())};let rule=GraphRule{from:role(0)?,to:role(1)?,relation};for m in graph.get(&rule).into_iter().flatten(){matches.push(vec![node(&current_tables[m.from_table],&m.from_role),node(&current_tables[m.to_table],&m.to_role)]);}},
   _=>return Err("E_TYPE: portable principle family".into())
  }
  let mut by_source=BTreeMap::<String,Vec<&Vec<Value>>>::new();for m in &matches{if let Some(pin)=m[0]["sourceSha256"].as_str(){by_source.entry(pin.to_owned()).or_default().push(m);}}
  let unique=!matches.is_empty()&&by_source.values().all(|v|v.len()==1);let digest=st(p,"digest")?;
  let mut assessments=Vec::new();for group in by_source.values(){if group.len()!=1{continue;}if let Some(e)=fresh_assessment(&current_tables,family,relation,group[0]){assessments.push(e);}}
  let supported=assessments.iter().filter(|a|a["state"]=="supported-on-current-observations").count();let contradicted=assessments.iter().filter(|a|a["state"]=="contradicted-on-current-observations").count();
  if unique&&matches!(relation,"identity"|"strict-order"|"reference-resolution"|"reversible-correspondence"){
   for m in &matches{if fresh_assessment(&current_tables,family,relation,m).is_none_or(|a|a["state"]!="supported-on-current-observations"){continue;}edges.push((m[0].clone(),m[1].clone(),relation.to_owned(),digest.to_owned()));if matches!(relation,"identity"|"reversible-correspondence"){edges.push((m[1].clone(),m[0].clone(),relation.to_owned(),digest.to_owned()));}}
  }
  let informative=informative_observations::proposals(&current_tables,family,relation,&by_source);let counterexamples=informative_observations::counterexample_proposals(&assessments,relation);
  checks.push(json!({"ruleDigest":digest,"relation":relation,"currentRoleMappings":matches,"informativeObservationProposals":informative,"counterfactualRevisionProposals":counterexamples,"state":if unique{"current-relation-check-proposed"}else if matches.is_empty(){"current-structural-observation-needed"}else{"current-role-disambiguation-needed"},"freshRelationEstablished":false,"currentRelationAssessments":assessments,"supportedIndependentCurrentSources":supported,"contradictingIndependentCurrentSources":contradicted,"reverseDirectionPermittedAsHypothesis":matches!(relation,"identity"|"reversible-correspondence"),"historicalValuesReused":false}));
 }
 let mut compositions=Vec::new();for(a,b,ar,ad)in &edges{for(x,z,zr,zd)in &edges{if b!=x||a==z||ar!=zr{continue;}if !matches!(ar.as_str(),"identity"|"strict-order"|"reversible-correspondence"){continue;}
  let family=if ar=="reversible-correspondence"{"graph"}else{"binary"};let assessment=fresh_assessment(&current_tables,family,ar,&[a.clone(),z.clone()]);
  compositions.push(json!({"relation":ar,"from":a,"sharedIntermediateRole":b,"to":z,"componentPrinciples":[ad,zd],"state":if assessment.as_ref().is_some_and(|e|e["state"]=="supported-on-current-observations"){"fresh-composite-relation-observed"}else{"fresh-composite-relation-check-proposed"},"freshRelationEstablished":false,"componentRelationsObserved":true,"directCurrentCompositeAssessment":assessment}));if compositions.len()>=128{break;}}
 if compositions.len()>=128{break;}}
 let body=json!({"schema":"asterion.control.fresh-principle-planning-obligations/1","originalCapsuleDigest":cap["digest"],"currentRoleChecks":checks,"compositeChecks":compositions,"historicalValuesReused":false,"freshOutcomeEstablished":false,"externalEffectsAuthorized":false});Ok(json!({"body":body,"digest":sha(&body.to_string())}))
}
pub fn study(q:&Value,fit:&BTreeSet<String>,heldout:&BTreeSet<String>,c:&AtomicBool)->R<Value>{
 if fit.len()<2||heldout.is_empty()||!fit.is_disjoint(heldout){return Ok(json!({"state":"independent-principle-examples-needed"}));}
 let fit_tables=tables(q,fit,c)?;let evaluation=tables(q,heldout,c)?;
 let mut candidates=BTreeSet::new();let mut raw_candidate_extent_truncated=false;for t in &fit_tables{stop(c)?;for candidate in hypotheses(t){if candidates.contains(&candidate){continue;}if candidates.len()>=1024{raw_candidate_extent_truncated=true;continue;}candidates.insert(candidate);}}
 let mut reports=Vec::new();for rule in candidates{stop(c)?;
  let train=fit_tables.iter().filter_map(|t|evaluate(t,&rule)).collect::<Vec<_>>();
  let roots=train.iter().filter_map(|r|r["sourceSha256"].as_str()).collect::<BTreeSet<_>>();
  if roots.len()<2||train.iter().any(|e|e["contradicted"]!=0||e["varyingRoles"]!=true){continue;}
  let fresh=evaluation.iter().filter(|t|!roots.contains(t.pin.as_str())).filter_map(|t|evaluate(t,&rule)).collect::<Vec<_>>();
  let ambiguous=fresh.iter().any(|e|e["mappingAmbiguous"]==true);
  let passed=!fresh.is_empty()&&!ambiguous&&fresh.iter().all(|e|e["contradicted"]==0&&e["varyingRoles"]==true);
  reports.push(json!({"relation":rule.op,"firstStructuralRole":rule.a,"secondStructuralRole":rule.b,"fitEvidence":train,"freshActualEvidence":fresh,"state":if passed{"source-disjoint-observed-invariant"}else if fresh.is_empty()||ambiguous{"fresh-structural-correspondence-unresolved"}else{"fresh-outcome-rejected"},"freshActualEvaluationPassed":passed,"historicalValuesReused":false}));
 }
 let conditioned=conditional_reports(&fit_tables,&evaluation,c)?;
 let graph=graph_reports(&fit_tables,&evaluation,c)?;
 let fit_projected=source_relations::project(q,fit,c)?;let held_projected=source_relations::project(q,heldout,c)?;let projected=source_relations::study(&fit_projected,&held_projected);
 let quotients=crossmodal_role_topology::study(&fit_projected,&held_projected,c)?;
 let composition=relational_composition::study(q,fit,heldout,c)?;
 let obligations=match obligation_correspondence::study(q,fit,heldout,c){Ok(v)=>v,Err(e) if e.starts_with("E_RESOURCE")=>vec![],Err(e)=>return Err(e)};
 let applicability=match conditional_applicability::study(q,fit,heldout,c){Ok(v)=>v,Err(e) if e.starts_with("E_RESOURCE")=>vec![],Err(e)=>return Err(e)};
 let revisions=match contextual_delta::study(q,fit,heldout,c){Ok(v)=>v,Err(e) if e.starts_with("E_RESOURCE")=>vec![],Err(e)=>return Err(e)};
 let concepts=match concept_schema::study(q,fit,heldout,c){Ok(v)=>v,Err(e) if e.starts_with("E_RESOURCE")=>vec![],Err(e)=>return Err(e)};
 let mut body=json!({"schema":"asterion.control.source-relational-principle-evidence/1","principles":reports,"conditionedPrinciples":conditioned,"graphCorrespondencePrinciples":graph,"crossDomainProjectedRelationPrinciples":projected,"rawRelationalCandidateExtentTruncated":raw_candidate_extent_truncated,"fitSourceIds":fit,"independentEvaluationSourceIds":heldout,"externalEffectsAuthorized":false,"activationAuthorized":false,"generalizationBeyondObservedCasesEstablished":false});
 if !composition.is_empty(){body["sourceDisjointExecutableCompositionPrinciples"]=json!(composition);}
 if !concepts.is_empty(){body["sourceDisjointJointConceptPrinciples"]=json!(concepts);}
 if !revisions.is_empty(){body["sourceDisjointContextRevisionPrinciples"]=json!(revisions);}
 if !applicability.is_empty(){body["sourceDisjointConditionalApplicabilityPrinciples"]=json!(applicability);}
 if !quotients.is_empty(){body["sourceDisjointCrossModalRoleQuotientPrinciples"]=json!(quotients);}
 if !obligations.is_empty(){body["sourceDisjointObligationCorrespondencePrinciples"]=json!(obligations);}
 let portable=capsule(&body);let predecessor=uncompressed_capsule(&body);
 Ok(json!({"body":body,"digest":sha(&body.to_string()),"portablePrincipleCapsule":portable,"preConsolidationCapsuleDigest":predecessor["digest"]}))
}

#[cfg(test)]
mod tests {
 use super::*;
 fn source(id:&str,fields:(&str,&str),negative:bool)->Value{
  let rows=(0..4).map(|i|{let a=format!("{id}-{i}");let b=if negative{format!("other-{i}")}else{a.clone()};let mut row=serde_json::Map::new();row.insert(fields.0.into(),json!(a));row.insert(fields.1.into(),json!([b]));Value::Object(row)}).collect::<Vec<_>>();
  let raw=json!({"records":rows}).to_string();json!({"sourceId":id,"sourceJson":raw,"sourceSha256":sha(&raw),"originalSourceSelected":true,"externalEffectsAuthorized":false})
 }
 #[test]fn renamed_roles_retain_observed_membership(){let f=BTreeSet::from(["code".to_owned(),"document".to_owned()]);let h=BTreeSet::from(["vision".to_owned()]);let mut q=json!({"sourceObservations":[source("code",("member","container"),false),source("document",("word","phrase"),false),source("vision",("object","region"),false)]});let c=AtomicBool::new(false);
 let result=study(&q,&f,&h,&c).unwrap();assert!(result["body"]["principles"].as_array().unwrap().iter().any(|r|r["relation"]=="membership"&&r["freshActualEvaluationPassed"]==true));
 q["sourceObservations"][2]=source("vision",("object","region"),true);let result=study(&q,&f,&h,&c).unwrap();assert!(result["body"]["principles"].as_array().unwrap().iter().any(|r|r["relation"]=="membership"&&r["state"]=="fresh-outcome-rejected"));}
 #[test]fn same_type_distinct_roles_are_mapped_by_observed_repetition(){
  let create=|id:&str,keys:(&str,&str,&str)|{
   let rows=(0..6).map(|i|{let mut r=serde_json::Map::new();r.insert(keys.0.into(),json!(format!("{id}-{i}")));r.insert(keys.1.into(),json!(format!("{id}-attribute-{}",i%2)));r.insert(keys.2.into(),json!([format!("{id}-{i}")]));Value::Object(r)}).collect::<Vec<_>>();
   let raw=json!({"records":rows}).to_string();json!({"sourceId":id,"sourceJson":raw,"sourceSha256":sha(&raw),"originalSourceSelected":true,"externalEffectsAuthorized":false})};
  let q=json!({"sourceObservations":[create("a",("id","color","group")),create("b",("symbol","attribute","container")),create("c",("object","texture","region"))]});
  let f=BTreeSet::from(["a".to_owned(),"b".to_owned()]);let h=BTreeSet::from(["c".to_owned()]);let result=study(&q,&f,&h,&AtomicBool::new(false)).unwrap();
  assert!(result["body"]["principles"].as_array().unwrap().iter().any(|r|r["relation"]=="membership"&&r["freshActualEvaluationPassed"]==true&&r["freshActualEvidence"][0]["firstRolePath"]=="/object"));
 }

 #[test]fn conditioned_contrasts_transfer_without_causal_claim(){
  let create=|id:&str,keys:(&str,&str,&str),bad:bool|{
   let mut rows=Vec::new();for context in 0..3{for contrast in [false,true]{for repeat in 0..2{let mut row=serde_json::Map::new();row.insert(keys.0.into(),json!(format!("{id}-{context}")));row.insert(keys.1.into(),json!(contrast));row.insert(keys.2.into(),json!(context*10+if contrast{1}else{0}+if bad&&repeat==1&&context==0{5}else{0}));rows.push(Value::Object(row));}}}
   let raw=json!({"records":rows}).to_string();json!({"sourceId":id,"sourceJson":raw,"sourceSha256":sha(&raw),"originalSourceSelected":true,"externalEffectsAuthorized":false})};
  let q=json!({"sourceObservations":[create("a",("state","mode","count"),false),create("b",("scene","switch","score"),false),create("c",("subject","condition","measure"),false)]});let f=BTreeSet::from(["a".to_owned(),"b".to_owned()]);let h=BTreeSet::from(["c".to_owned()]);let result=study(&q,&f,&h,&AtomicBool::new(false)).unwrap();
  assert!(result["body"]["conditionedPrinciples"].as_array().unwrap().iter().any(|r|r["freshActualEvaluationPassed"]==true&&r["interventionCausalityEstablished"]==false));
 }

 #[test]fn nested_graph_reference_resolution_transfers_without_identifiers(){
  let create=|id:&str,keys:(&str,&str,&str,&str),bad:bool|{
   let nodes=(0..4).map(|i|json!({(keys.0):format!("{id}-{i}")})).collect::<Vec<_>>();
   let edges=(0..4).map(|i|json!({(keys.1):[format!("{id}-{i}"),if bad&&i==0{"absent".into()}else{format!("{id}-{}",(i+1)%4)}]})).collect::<Vec<_>>();
   let doc=json!({"outer":[{"nested":{(keys.2):nodes,(keys.3):edges}}]});let raw=doc.to_string();json!({"sourceId":id,"sourceJson":raw,"sourceSha256":sha(&raw),"originalSourceSelected":true,"externalEffectsAuthorized":false})};
  let f=BTreeSet::from(["code".to_owned(),"document".to_owned()]);let h=BTreeSet::from(["vision".to_owned()]);let mut q=json!({"sourceObservations":[create("code",("id","dependencies","declarations","calls"),false),create("document",("ref","citations","paragraphs","mentions"),false),create("vision",("object","members","detections","regions"),false)]});let c=AtomicBool::new(false);
  let result=study(&q,&f,&h,&c).unwrap();assert!(result["body"]["graphCorrespondencePrinciples"].as_array().unwrap().iter().any(|r|r["relation"]=="reference-resolution"&&r["freshActualEvaluationPassed"]==true));
  q["sourceObservations"][2]=create("vision",("object","members","detections","regions"),true);let result=study(&q,&f,&h,&c).unwrap();assert!(result["body"]["graphCorrespondencePrinciples"].as_array().unwrap().iter().any(|r|r["state"]=="fresh-outcome-rejected"));
 }

 #[test]fn portable_principle_plans_new_role_check_without_historical_value(){
  let f=BTreeSet::from(["code".to_owned(),"document".to_owned()]);let h=BTreeSet::from(["vision".to_owned()]);let q=json!({"sourceObservations":[source("code",("member","container"),false),source("document",("word","phrase"),false),source("vision",("object","region"),false)]});let c=AtomicBool::new(false);
  let studied=study(&q,&f,&h,&c).unwrap();let cap=&studied["portablePrincipleCapsule"];
  let fresh=json!({"sourceObservations":[source("new",("item","collection"),true)]});let a=apply_principle_capsule(cap,&fresh,&BTreeSet::from(["new".into()]),&c).unwrap();
  assert!(a["body"]["currentRoleChecks"].as_array().unwrap().iter().any(|r|r["relation"]=="membership"&&r["state"]=="current-relation-check-proposed"&&r["freshRelationEstablished"]==false&&r["contradictingIndependentCurrentSources"]==1&&r["currentRelationAssessments"][0]["state"]=="contradicted-on-current-observations"));
  let overlap=apply_principle_capsule(cap,&q,&h,&c).unwrap();assert!(overlap["body"]["currentRoleChecks"].as_array().unwrap().iter().all(|r|r["state"]=="current-structural-observation-needed"));
  assert!(!cap.to_string().contains("code-0"));
 }

}
