//! Compose independently emitted boundary implementations around the same
//! exact native public computation. A new complete package can require
//! arbitrarily many independent source routes: persistence, background
//! execution, interface, service adapters and project-specific mechanisms.
//! Source content, original obligation scope and actual dependency closure
//! are retained separately. No guessed cross-program adapter is admitted.
use super::*;

struct Route<'a>{
 index:usize,group:String,pin:String,files:BTreeMap<String,&'a Value>,
 roles:BTreeSet<String>,clauses:BTreeSet<u64>,
}
#[derive(Clone,Default)]
struct Assembly{
 group:String,selected:BTreeSet<usize>,manifest:BTreeMap<String,String>,
 shared:BTreeSet<String>,roles:BTreeSet<String>,clauses:BTreeSet<u64>,
}
fn source_unit(path:&str)->bool{
 !path.ends_with(".json")&&!path.ends_with(".md")&&!path.ends_with(".txt")&&!path.ends_with(".lock")&&!path.ends_with(".yaml")&&!path.ends_with(".yml")&&!path.ends_with(".toml")&&!path.ends_with(".css")&&!path.ends_with(".svg")&&!path.ends_with(".png")&&!path.ends_with(".jpg")&&!path.ends_with(".webp")
}
fn manifest(route:&Route<'_>)->BTreeMap<String,String>{
 route.files.iter().filter_map(|(p,row)|Some((p.clone(),row["sha256"].as_str()?.to_owned()))).collect()
}
fn seed(route:&Route<'_>)->Assembly{Assembly{
 group:route.group.clone(),selected:BTreeSet::from([route.index]),manifest:manifest(route),
 shared:BTreeSet::new(),roles:route.roles.clone(),clauses:route.clauses.clone(),
}}
fn attach(state:&Assembly,route:&Route<'_>)->Option<Assembly>{
 if state.group!=route.group||state.selected.contains(&route.index){return None;}
 let files=manifest(route);let mut shared=BTreeSet::new();
 for(p,pin)in &files{if let Some(prior)=state.manifest.get(p){if prior!=pin{return None;}if source_unit(p){shared.insert(p.clone());}}}
 if shared.is_empty(){return None;}
 let mut next=state.clone();next.selected.insert(route.index);next.manifest.extend(files);next.shared.extend(shared);next.roles.extend(route.roles.iter().cloned());next.clauses.extend(route.clauses.iter().copied());Some(next)
}
fn scope(row:&Value)->BTreeSet<u64>{
 row["actualOriginalRequirementSourceScope"]["actualOriginalScopedMechanismRequirements"].as_array().into_iter().flatten().filter(|r|r["actualExactSourceMechanismScope"]==true).filter_map(|r|r["actualOriginalRequirement"].as_u64()).collect()
}
fn improvement(state:&Assembly,inventory:&BTreeMap<usize,Route<'_>>)->bool{
 state.selected.len()>1&&state.selected.iter().all(|i|{
  let route=&inventory[i];!state.roles.is_subset(&route.roles)||!state.clauses.is_subset(&route.clauses)
 })
}
fn estimated(state:&Assembly)->u64{
 state.manifest.iter().map(|(p,pin)|(p.len()+pin.len()+96)as u64).sum::<u64>()
  .saturating_add((state.selected.len()+state.clauses.len())as u64*40)
  .saturating_add(state.shared.iter().chain(&state.roles).map(|p|(p.len()+64)as u64).sum::<u64>()).saturating_add(384)
}
fn actual_connection(coverage:&Value,state:&Assembly)->Option<Value>{
 let graph=&coverage["actualSourceIntegrationGraph"];
 let operational=graph["actualSourceUnitBoundaryEvidence"].as_array()?.iter().filter(|r|r["actualSourceOperationSites"].as_array().is_some_and(|a|!a.is_empty())).filter_map(|r|r["path"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 if operational.is_empty()||graph["actualSourceUnitsPendingLexicalEvidence"].as_array().is_some_and(|a|!a.is_empty()){return None;}
 let mut links=BTreeMap::<String,BTreeSet<String>>::new();
 for edge in graph["actualStaticSourceDependencyCandidates"].as_array().into_iter().flatten(){
  let(Some(from),Some(to))=(edge["from"].as_str(),edge["to"].as_str())else{continue;};
  if state.manifest.contains_key(from)&&state.manifest.contains_key(to){links.entry(from.into()).or_default().insert(to.into());links.entry(to.into()).or_default().insert(from.into());}
 }
 // One actual source-connected component must contain the entire
 // operational package. Several unconnected shared helper files do not
 // make independent source fragments an integrated application.
 let mut visited=BTreeSet::<String>::new();
 for anchor in &state.shared{if visited.contains(anchor){continue;}let mut connected=BTreeSet::new();let mut queue=vec![anchor.clone()];
  while let Some(p)=queue.pop(){if !connected.insert(p.clone()){continue;}queue.extend(links.get(&p).into_iter().flatten().filter(|v|!connected.contains(*v)).cloned());}
  visited.extend(connected.iter().cloned());
  if operational.is_subset(&connected){
   return Some(json!({"actualConnectedSourceUnits":connected,"actualOperationalSourceUnits":operational,"actualSharedSourceAnchor":anchor,"actualUnattachedSharedNonOperationalSourceUnits":state.shared.difference(&connected).collect::<Vec<_>>(),"actualUnattachedOperationalSourceUnits":[],"actualStaticSourceClosureObserved":true,"actualOriginalRuntimeBindingEstablished":false}));
  }
 }
 None
}
fn candidate(plan:&Value,routes:&[Value],inventory:&BTreeMap<usize,Route<'_>>,state:&Assembly)->Result<Value,String>{
 let first=*state.selected.iter().next().ok_or("E_INTEGRITY: empty application composition state")?;
 let(ap,ai,ao)=public_core(&routes[first]["result"]).ok_or("E_INTEGRITY: application composition public core missing")?;
 let mut merged=BTreeMap::<String,Value>::new();let mut provenance=BTreeMap::<String,Vec<Value>>::new();
 for i in &state.selected{let route=&inventory[i];
  let(p,input,output)=public_core(&routes[*i]["result"]).ok_or("E_INTEGRITY: application composition source core missing")?;
  if p!=ap||input!=ai||output!=ao{return Err("E_INTEGRITY: application composition core changed".into());}
  for(path,row)in &route.files{
   if state.manifest.get(path).map(String::as_str)!=row["sha256"].as_str(){return Err("E_INTEGRITY: source composition candidate path pin changed".into());}
   provenance.entry(path.clone()).or_default().push(json!({"route":routes[*i]["route"],"actualOriginalCandidateSourceDigest":route.pin,"actualSourceSha256":row["sha256"]}));
   merged.entry(path.clone()).or_insert_with(||(**row).clone());
  }
 }
 let manifest=state.manifest.iter().map(|(p,pin)|json!({"path":p,"sha256":pin})).collect::<Vec<_>>();
 let pin=digest("control.application.complementary-source-composition",&json!({"originalBoundaryPlan":plan["digest"],"exactPublicProgram":ap,"sourceManifest":manifest}))?;
 Ok(json!({"schema":"asterion.control.complementary-application-source-construction/1","state":"native-integrated-application-source-proposed","program":ap,"derivedPublicInputInterface":ai,"derivedPublicOutputInterface":ao,"generatedFiles":merged.into_values().collect::<Vec<_>>(),"frozenSourceCandidateDigest":pin,"actualComplementaryOriginalRoutes":state.selected.iter().map(|i|routes[*i]["route"].clone()).collect::<Vec<_>>(),"actualSharedExactSourceUnits":state.shared,"actualOriginalCandidateSourceDigests":state.selected.iter().map(|i|inventory[i].pin.clone()).collect::<BTreeSet<_>>(),"actualExactSourceUnitOwnership":provenance,"actualComplementaryOriginalScopedRequirementHypotheses":state.clauses,"actualIndependentOriginalWholeObjectiveBehaviorEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
}
pub(super) fn construct(plan:&Value,routes:&[Value],q:&Value,b:&mut Budget,c:&AtomicBool)->Result<Vec<(Value,Value)>,String>{
 let mut inventory=BTreeMap::<usize,Route<'_>>::new();
 for(i,row)in routes.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: complementary application source inventory".into());}
  let source=&row["result"];if source["schema"]=="asterion.control.complementary-application-source-construction/1"{continue;}let Some((p,input,output))=public_core(source)else{continue;};let Some(pin)=row["sourceCoverage"]["actualCandidateSourceContentDigest"].as_str()else{continue;};
  let Some(rows)=source["generatedFiles"].as_array()else{continue;};let mut files=BTreeMap::new();let mut valid=true;
  for file in rows{let(Some(path),Some(text),Some(sha))=(file["path"].as_str(),file["source"].as_str(),file["sha256"].as_str())else{valid=false;break;};
   if !super::super::super::super::repository::path_ok(path)||hash(text)!=sha||files.insert(path.to_owned(),file).is_some(){valid=false;break;}
  }
  if !valid||files.is_empty(){continue;}
  // The participant content digest used to transfer source obligation
  // coverage must prove exactly these source bytes, not a larger candidate
  // snapshot that also contained omitted source mechanisms.
  let exact_manifest=files.iter().map(|(path,row)|json!({"path":path,"sha256":row["sha256"]})).collect::<Vec<_>>();
  if digest("control.application-integrated-source-content",&json!(exact_manifest))?!=pin||source["candidateSnapshot"]["files"].as_array().into_iter().flatten().any(|row|{
   let(Some(path),Some(text))=(row["path"].as_str(),row["source"].as_str())else{return true;};
   files.get(path).is_none_or(|prior|prior["sha256"].as_str()!=Some(hash(text).as_str()))
  }){continue;}
  let group=digest("control.application.exact-public-computation-identity",&json!([p,input,output]))?;
  inventory.insert(i,Route{index:i,group,pin:pin.to_owned(),files,roles:roles(&row["sourceCoverage"]),clauses:scope(row)});
 }
 if inventory.len()<2{return Ok(vec![]);}
 // Explore exact connected compatible subsets with compact manifests.
 // Source order is only a deterministic traversal order; it cannot
 // rule out an assembly whose third boundary connects the first two.
 let mut frontier=inventory.values().map(seed).collect::<Vec<_>>();let mut seen=BTreeSet::new();for row in &frontier{seen.insert(row.selected.clone());}
 let mut possible=vec![];let mut resident=frontier.iter().map(estimated).sum::<u64>();let mut seen_bytes=seen.iter().map(|ids|(ids.len()as u64).saturating_mul(32).saturating_add(64)).sum::<u64>();let mut expanded=0u64;let mut complete=true;
 let mut search=b.investigation_slice(3)?;
 while let Some(state)=frontier.pop(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: connected native application architecture alternatives".into());}
  if search.remaining_steps()==0||search.remaining_primitive()<inventory.len()as u64{frontier.push(state);complete=false;break;}
  search.spend(1,inventory.len()as u64)?;expanded=expanded.saturating_add(1);resident=resident.saturating_sub(estimated(&state));
  let mut children=vec![];for route in inventory.values(){if let Some(next)=attach(&state,route){if seen.insert(next.selected.clone()){seen_bytes=seen_bytes.saturating_add((next.selected.len()as u64).saturating_mul(32).saturating_add(64));children.push(next);}}}
  // Keep completed source hypotheses even when later branches need
  // renewed memory/work. An incomplete traversal is never unique proof.
  let extra=children.iter().map(estimated).sum::<u64>();let retained=if improvement(&state,&inventory){estimated(&state)}else{0};
  if resident.saturating_add(extra).saturating_add(retained).saturating_add(seen_bytes)>search.memory_limit()/8{if retained>0{possible.push(state.clone());}frontier.push(state);complete=false;break;}
  if retained>0{resident=resident.saturating_add(retained);possible.push(state);}
  resident=resident.saturating_add(extra);children.sort_by_key(|s|(s.roles.len()+s.clauses.len(),s.selected.len()));frontier.extend(children);
 }
 b.settle_investigation(&search)?;
 // Evaluate stronger hypotheses first using actual merged source bytes,
 // not just unioned role flags. Preserve more than one distinct viable
 // assembly when source evidence has not selected an ultimate outcome.
 possible.sort_by(|a,z|(z.roles.len()+z.clauses.len()).cmp(&(a.roles.len()+a.clauses.len())).then_with(||z.selected.len().cmp(&a.selected.len())).then_with(||a.manifest.cmp(&z.manifest)));
 let mut alternatives=vec![];let mut inspected=BTreeSet::new();let mut retained_bytes=0u64;let mut actual_inspections=0usize;
 for state in possible{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: actual complementary application source integration".into());}
  if !inspected.insert(state.manifest.clone()){continue;}
  let mut assembled=candidate(plan,routes,&inventory,&state)?;
  let actual=match b.investigation_slice(2){
   Ok(mut child)=>{let actual=inspect(plan,&assembled,q,&mut child,c);b.settle_investigation(&child)?;actual},
   Err(e)=>Err(e)
  };
  let coverage=match actual{
   Ok(v)=>{actual_inspections+=1;v},
   Err(e)if e.starts_with("E_RESOURCE")=>json!({"actualSourceDependencyIntegrationIncomplete":true,"actualSourceIntegrationResourceRenewalRequired":e,"actualAllRequiredBoundarySourceProposalsPresent":false,"actualWholeOriginalObjectiveFulfilled":false}),
   Err(e)=>return Err(e)
  };
  if coverage["actualSourceDependencyIntegrationIncomplete"]==true{
   // Keep exact combined source bytes as a source-only proposal. It is
   // not yet an integrated package: no inherited boundary status or
   // achieved original obligation may substitute for dependency closure.
   complete=false;assembled["state"]=json!("native-integrated-application-source-connection-unresolved");
   assembled["actualComplementarySourceDependencyConnection"]=json!({"actualExactSharedSourceAnchors":state.shared,"actualStaticSourceClosureObserved":false,"actualSourceIndexResourceRenewalRequired":true,"actualOriginalRuntimeBindingEstablished":false});
  }else{
   let improved=roles(&coverage);if !state.selected.iter().all(|i|!improved.is_subset(&inventory[i].roles)||!state.clauses.is_subset(&inventory[i].clauses)){continue;}
   let Some(connection)=actual_connection(&coverage,&state)else{continue;};assembled["actualComplementarySourceDependencyConnection"]=connection;
  }
  let bytes=(assembled.to_string().len()as u64).saturating_add(coverage.to_string().len()as u64).saturating_mul(4);
  if retained_bytes.saturating_add(bytes)>b.memory_limit()/4{complete=false;break;}retained_bytes=retained_bytes.saturating_add(bytes);
  alternatives.push((assembled,coverage));
 }
 for(candidate,_)in &mut alternatives{candidate["actualComplementarySourceArchitectureSearch"]=json!({"actualConnectedCompatibleSourceAssemblyStatesExpanded":expanded,"actualDistinctMergedSourcePackagesInspected":actual_inspections,"actualRemainingConnectedAssemblyFrontierCount":frontier.len(),"actualSearchComplete":complete,"actualCompetingSourcePackagesRetained":true,"actualWholeOriginalObjectiveFulfilled":false});}
 if alternatives.is_empty()&&!complete{return Err("E_RESOURCE: complementary original application package composition requires renewed native search/source integration grants".into());}
 Ok(alternatives)
}
