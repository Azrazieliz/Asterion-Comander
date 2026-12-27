//! Requirement-conditioned source investigation. Exact declaration roles,
//! field structure and repository dependency evidence jointly determine the
//! investigation order. No lexical match or structural path is a proof of
//! intended behavior. Every selected declaration still requires native linkage.
use super::{digest,source_port_inventory::Declaration,words};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet,VecDeque};
type R<T>=Result<T,String>;
fn add_strings(set:&mut BTreeSet<String>,value:&Value){for s in value.as_array().into_iter().flatten().filter_map(Value::as_str){set.extend(words(s));}}
fn field_terms(shape:&Value,out:&mut BTreeSet<String>){if let Some(fields)=shape["fields"].as_object(){for(k,v)in fields{out.extend(words(k));field_terms(v,out);}}if let Some(item)=shape.get("items"){field_terms(item,out);}for branch in shape["options"].as_array().into_iter().flatten(){field_terms(branch,out);}}
#[derive(Default)]struct Requirement{identity:String,actions:BTreeSet<String>,entities:BTreeSet<String>}
fn requirements(q:&Value,all:&BTreeSet<String>)->Vec<Requirement>{
 let graph=&q["nativeOriginalRequirementGraph"]["body"];let entities=graph["entityRoleHypotheses"].as_array().into_iter().flatten().filter_map(|r|Some((r["roleId"].as_str()?,r))).collect::<BTreeMap<_,_>>();
 let mut out=vec![];for row in graph["originalRequirementNodes"].as_array().into_iter().flatten(){let Some(id)=row["requirementId"].as_str()else{continue;};let mut r=Requirement{identity:id.into(),..Default::default()};add_strings(&mut r.actions,&row["candidatePredicateForms"]);if r.actions.is_empty(){if let Some(s)=row["originalPredicate"].as_str(){r.actions.extend(words(s));}}
 for id in row["directEntityRoleCandidates"].as_array().into_iter().flatten().filter_map(Value::as_str){if let Some(entity)=entities.get(id){add_strings(&mut r.entities,&entity["sourceHeadForms"]);add_strings(&mut r.entities,&entity["compoundSourceRole"]);}}
 if !r.actions.is_empty()||!r.entities.is_empty(){out.push(r);}
 }
 if out.is_empty(){out.push(Requirement{identity:"original-objective-source-role".into(),actions:all.clone(),entities:BTreeSet::new()});}out
}
#[derive(Default)]struct Features{symbol:BTreeSet<String>,path:BTreeSet<String>,input:BTreeSet<String>,output:BTreeSet<String>}
fn features(d:&Declaration)->Features{let mut f=Features::default();for key in ["symbol","type"]{if let Some(s)=d.entry[key].as_str(){f.symbol.extend(words(s));}}for key in ["path","module"]{if let Some(s)=d.entry[key].as_str(){f.path.extend(words(s));}}
 let signature=&d.indexed["declaredValueSignature"];field_terms(&signature["inputProjection"]["shape"],&mut f.input);field_terms(&signature["returnProjection"]["shape"],&mut f.output);for k in ["parameters","positional","parameterNames"]{for p in signature[k].as_array().into_iter().flatten(){if let Some(s)=p.as_str().or_else(||p["name"].as_str()){f.input.extend(words(s));}}}
 f
}
fn add_edge(graph:&mut BTreeMap<String,BTreeSet<String>>,a:&str,z:&str){if a!=z{graph.entry(a.into()).or_default().insert(z.into());graph.entry(z.into()).or_default().insert(a.into());}}
fn graph(index:&Value)->BTreeMap<String,BTreeSet<String>>{let mut result=BTreeMap::new();for row in index["links"].as_array().into_iter().flatten(){let Some(from)=row["path"].as_str()else{continue;};for to in row["candidateSourcePaths"].as_array().into_iter().flatten().filter_map(Value::as_str){add_edge(&mut result,from,to);}for to in row["candidateSymbols"].as_array().into_iter().flatten().filter_map(|v|v["path"].as_str()){add_edge(&mut result,from,to);}}result}
#[derive(Clone,Default)]struct Evidence{direct:u64,per_requirement:BTreeMap<String,u64>,structural:u64,nearest:Option<(String,usize)>,typed_bridge:u64}
fn score_intersect(a:&BTreeSet<String>,z:&BTreeSet<String>,frequency:&BTreeMap<String,u64>,extent:u64)->u64{a.intersection(z).map(|t|(extent.saturating_mul(16)/frequency.get(t).copied().unwrap_or(1).max(1)).clamp(1,256)).sum()}
fn relation(a:&Value,z:&Value)->bool{a.is_object()&&z.is_object()&&control_source_compiler::value_projection::implies(a,z).unwrap_or(false)}
/// Select a diverse source investigation order, rather than spending the
/// whole budget on lexical duplicates in one familiar module. Unnamed typed
/// producer/consumer ports and actual linked dependencies can compete.
pub(super) fn rank(q:&Value,all:&BTreeSet<String>,declarations:Vec<Declaration>,index:&Value,binary:&BTreeSet<(String,String)>,limit:usize)->R<(Vec<Declaration>,Value)>{
 let reqs=requirements(q,all);let fs=declarations.iter().map(features).collect::<Vec<_>>();let count=fs.len()as u64;
 let mut frequency=BTreeMap::<String,u64>::new();for f in &fs{let unique=f.symbol.iter().chain(&f.path).chain(&f.input).chain(&f.output).collect::<BTreeSet<_>>();for t in unique{*frequency.entry(t.clone()).or_default()+=1;}}
 let mut evs=vec![];let mut anchors=BTreeMap::<String,u64>::new();for(d,f)in declarations.iter().zip(&fs){let mut e=Evidence::default();for r in &reqs{let action=score_intersect(&r.actions,&f.symbol,&frequency,count)*8;let entity=(score_intersect(&r.entities,&f.symbol,&frequency,count)*3+score_intersect(&r.entities,&f.input,&frequency,count)*4+score_intersect(&r.entities,&f.output,&frequency,count)*5);let path=score_intersect(&r.actions,&f.path,&frequency,count)+score_intersect(&r.entities,&f.path,&frequency,count);let score=action+entity+path;if score>0{e.per_requirement.insert(r.identity.clone(),score);e.direct=e.direct.max(score);}}
 e.direct=e.direct.max(score_intersect(all,&f.symbol,&frequency,count)*3+score_intersect(all,&f.input,&frequency,count)+score_intersect(all,&f.output,&frequency,count));
 let path=d.entry["path"].as_str().unwrap_or("");let symbol=d.entry["symbol"].as_str().unwrap_or("");if binary.contains(&(path.into(),symbol.into())){e.direct=e.direct.saturating_add(100_000);}
 if e.direct>0{let a=anchors.entry(path.into()).or_default();*a=(*a).max(e.direct);}evs.push(e);}
 let graph=graph(index);let mut nearest=BTreeMap::<String,(String,usize,u64)>::new();let mut queue=VecDeque::new();let mut sorted=anchors.into_iter().collect::<Vec<_>>();sorted.sort_by(|a,b|b.1.cmp(&a.1).then(a.0.cmp(&b.0)));for (path,s) in sorted{nearest.insert(path.clone(),(path.clone(),0,s));queue.push_back(path);}
 while let Some(path)=queue.pop_front(){let (root,depth,score)=nearest[&path].clone();for neighbor in graph.get(&path).into_iter().flatten(){if !nearest.contains_key(neighbor){nearest.insert(neighbor.clone(),(root.clone(),depth+1,score));queue.push_back(neighbor.clone());}}}
 for (d,e) in declarations.iter().zip(&mut evs){let path=d.entry["path"].as_str().unwrap_or("");if let Some((root,depth,score))=nearest.get(path){e.structural=score/(2+*depth as u64);e.nearest=Some((root.clone(),*depth));}}
 // Index exact typed field producers by original role name, then compare
 // admitted shape implication only along a shared name. This avoids
 // quadratic all-candidate comparisons and does not infer a runtime edge.
 let mut producers=BTreeMap::<String,BTreeMap<String,(&Value,Vec<(u64,usize)>)>>::new();for(i,d)in declarations.iter().enumerate(){let score=evs[i].direct.max(evs[i].structural);if score==0{continue;}if let Some(fields)=d.indexed["declaredValueSignature"]["returnProjection"]["shape"]["fields"].as_object(){for (k,v)in fields{let type_pin=digest("control.source.requirement-port-shape",v)?;let (_,best)=producers.entry(k.clone()).or_default().entry(type_pin).or_insert((v,vec![]));best.push((score,i));best.sort_unstable_by(|a,b|b.cmp(a));best.truncate(2);}}}
 let mut compatibility=BTreeMap::<(String,String),bool>::new();
 for (i,d)in declarations.iter().enumerate(){let Some(fields)=d.indexed["declaredValueSignature"]["inputProjection"]["shape"]["fields"].as_object()else{continue;};for(k,v)in fields{if let Some(rows)=producers.get(k){let consumer=digest("control.source.requirement-port-shape",v)?;let mut relevant=0;for(pin,(shape,best))in rows{let compatible=*compatibility.entry((pin.clone(),consumer.clone())).or_insert_with(||relation(shape,v));if compatible{if let Some((score,_))=best.iter().find(|(_,j)|*j!=i){relevant=relevant.max(*score/4);}}}evs[i].typed_bridge=evs[i].typed_bridge.max(relevant);}}}
 let mut coverage=BTreeMap::<String,u64>::new();let mut selected=vec![];let mut seen=BTreeSet::<usize>::new();let mut path_count=BTreeMap::<String,u64>::new();
 while selected.len()<limit{
 let best=evs.iter().enumerate().filter(|(i,e)|!seen.contains(i)&&(e.direct>0||e.structural>0||e.typed_bridge>0)).map(|(i,e)|{
 let novelty=e.per_requirement.iter().map(|(k,s)|s/(1+coverage.get(k).copied().unwrap_or(0))).max().unwrap_or(0);let path=declarations[i].entry["path"].as_str().unwrap_or("");let duplicate=path_count.get(path).copied().unwrap_or(0);let score=e.direct.saturating_add(novelty.saturating_mul(3)).saturating_add(e.structural).saturating_add(e.typed_bridge)/(1+duplicate/2);(i,score)}).max_by(|a,z|a.1.cmp(&z.1).then_with(||declarations[z.0].name.cmp(&declarations[a.0].name)));
 let Some((i,_))=best else{break;};seen.insert(i);selected.push(i);let path=declarations[i].entry["path"].as_str().unwrap_or("");*path_count.entry(path.into()).or_default()+=1;for k in evs[i].per_requirement.keys(){*coverage.entry(k.clone()).or_default()+=1;}}
 // A source-only inventory can discover an unfamiliar unnamed callable
 // even when no objective tokens match. Such entries remain exploratory,
 // never reported as established role candidates. Diversify source modules.
 while selected.len()<limit&&selected.len()<declarations.len(){let best=(0..declarations.len()).filter(|i|!seen.contains(i)).min_by_key(|i|{let path=declarations[*i].entry["path"].as_str().unwrap_or("");(path_count.get(path).copied().unwrap_or(0),declarations[*i].name.as_str())});let Some(i)=best else{break;};seen.insert(i);selected.push(i);let path=declarations[i].entry["path"].as_str().unwrap_or("");*path_count.entry(path.into()).or_default()+=1;}
 let unanchored=selected.iter().filter(|i|{let e=&evs[**i];e.direct==0&&e.structural==0&&e.typed_bridge==0}).count();
 let rows=selected.iter().map(|i|{let e=&evs[*i];json!({"actualOriginalEntry":declarations[*i].entry,"actualRequirementRoleRankEvidence":e.per_requirement,"actualDirectEvidence":e.direct,"actualStaticSourceNeighborhoodEvidence":e.structural,"actualNearestSourceAnchor":e.nearest,"actualTypedProducerConsumerRoleEvidence":e.typed_bridge,"actualOriginalSemanticRoleEstablished":false})}).collect::<Vec<_>>();
 let omitted=evs.iter().enumerate().filter(|(i,e)|!seen.contains(i)&&(e.direct>0||e.structural>0||e.typed_bridge>0)).map(|(i,e)|json!({"entry":declarations[i].entry,"direct":e.direct,"structural":e.structural,"typedBridge":e.typed_bridge})).collect::<Vec<_>>();
 let report=json!({"actualInventoryMode":"original-requirement-typed-source-dependency-investigation","actualOriginalRepositoryIndexDigest":index["snapshotDigest"],"actualOriginalRequirementGraphDigest":q["nativeOriginalRequirementGraph"]["digest"],"actualDeclaredRoleCount":declarations.len(),"actualSelectedRoleCount":selected.len(),"actualSelectedSourceRoleRanking":rows,"actualRelevantRolesUninvestigated":omitted.len(),"actualUninvestigatedRoleFrontierDigest":digest("control.source.requirement-uninvestigated-frontier",&json!(omitted))?,"actualNoEvidenceRoleCount":declarations.len().saturating_sub(selected.len()-unanchored+omitted.len()),"actualExploratoryUnanchoredSourceRoleCount":unanchored,"actualOriginalRequirementInvestigationCoverage":coverage,"globalRepositoryUnderstandingEstablished":false,"actualStaticDependencyIsNotRuntimeAuthority":true});
 Ok((selected.into_iter().map(|i|declarations[i].clone()).collect(),report))
}
