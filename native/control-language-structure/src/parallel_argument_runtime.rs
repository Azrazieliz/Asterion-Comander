//! Look up independently matched participants from actual original bilingual
//! passages. These are source occurrences, not a universal mapping for every
//! argument of this verb in every context.
use serde_json::{json,Value};use std::sync::OnceLock;
const SOURCE:&[u8]=include_bytes!("../assets/native-parallel-argument-examples.json");
static BANK:OnceLock<Result<Value,String>>=OnceLock::new();
pub fn lookup(language:&str,source:&str,target:&str,grant:u64)->Result<Option<Value>,String>{
 if !matches!(language,"fr"|"de"|"ja")||source.is_empty()||target.is_empty()||source.len()>256||target.len()>256{return Ok(None);}
 if grant<(SOURCE.len()as u64).saturating_mul(16).saturating_add(1<<20){return Err("E_RESOURCE: original bilingual participant evidence".into());}
 let b=source_bank()?;
 let pair=&b["byLanguage"][language][source.to_lowercase().trim()][target.to_lowercase().trim()];if !pair.is_object(){return Ok(None);}
 Ok(Some(json!({"schema":"asterion.control.actual-parallel-argument-occurrences/1","sourceLanguage":language,"targetLanguage":"en","observedSourcePredicate":source,"observedTargetPredicate":target,"actualSourceExamples":pair,"originalSourceAttribution":b["originalSourceAttribution"][language],"originalEnglishDictionarySha256":b["originalEnglishDictionarySha256"],"interlingualSourcePack":b["interlingualSourcePack"],"sourceRolesComparedOnlyAfterParticipantIdentity":true,"unmatchedSlotsAreNotNegativeFacts":true,"sameRolesOrSenseInCurrentUtteranceEstablished":false,"unconditionalTranslationQualified":false,"externalEffectsAuthorized":false})))
}

fn source_bank()->Result<&'static Value,String>{
 let b=BANK.get_or_init(||serde_json::from_slice::<Value>(SOURCE).map_err(|e|e.to_string()).and_then(|v|{
  if v["schema"]!="asterion.control.passage-anchored-original-argument-bank/1"||v["knownExamplesDoNotProveNewContext"]!=true{return Err("E_INTEGRITY: original parallel argument pack".into());}Ok(v)
 })).as_ref().map_err(Clone::clone)?;
 Ok(b)
}
/// Learn a structural proposal on original participant identities from
/// *other* predicates. No spelling or role label establishes participant
/// identity; both independently observed inventories must be complete.
/// Preserve conflicting bijections and source-disjoint provenance.
pub fn source_disjoint_role_proposals(language:&str,source:&str,target:&str,source_roles:&[String],target_roles:&[String],grant:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if !matches!(language,"fr"|"de"|"ja")||source_roles.is_empty()||source_roles.len()!=target_roles.len(){return Ok(None);}
 let required=(SOURCE.len()as u64).saturating_mul(16).saturating_add(1<<20);if grant<required{return Err("E_RESOURCE: source-disjoint participant evidence".into());}
 let bank=source_bank()?;let left=source_roles.iter().cloned().collect::<BTreeSet<_>>();let right=target_roles.iter().cloned().collect::<BTreeSet<_>>();if left.len()!=source_roles.len()||right.len()!=target_roles.len(){return Ok(None);}
 let mut mappings=BTreeMap::<BTreeMap<String,String>, Vec<Value>>::new();let mut retained=0u64;
 for (sl,pairs) in bank["byLanguage"][language].as_object().into_iter().flatten(){if sl==source{continue;}for(tl,pair)in pairs.as_object().into_iter().flatten(){if tl==target{continue;}
  for event in pair["shownEvents"].as_array().into_iter().flatten(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: source-disjoint participant role evidence".into());}
   if event["unmatchedSourceSlots"].as_array().is_none_or(|v|!v.is_empty())||event["unmatchedTargetSlots"].as_array().is_none_or(|v|!v.is_empty()){continue;}
   let Some(roles)=event["roles"].as_array()else{continue;};if roles.len()!=left.len(){continue;}
   let mut map=BTreeMap::new();let mut used=BTreeSet::new();let mut valid=true;
   for row in roles{let(Some(a),Some(b))=(row["sourceRole"].as_str(),row["targetRole"].as_str())else{valid=false;break;};if !(row["independentAnchor"].is_object()||row["independentIdentityWitness"].is_object())||map.insert(a.to_owned(),b.to_owned()).is_some()||!used.insert(b.to_owned()){valid=false;break;}}
   if !valid||map.keys().cloned().collect::<BTreeSet<_>>()!=left||used!=right{continue;}
   let witness=json!({"actualSourcePredicate":sl,"actualTargetPredicate":tl,"actualOriginalDocument":event["document"],"actualOriginalSentence":event["sentence"],"actualSourceTextSha256":event["sourceTextSha256"],"actualTargetTextSha256":event["targetTextSha256"],"actualOriginalRoleOccurrences":roles});
   let extent=(serde_json::to_vec(&witness).map_err(|e|e.to_string())?.len()as u64).saturating_mul(8);if retained.saturating_add(extent)>grant.saturating_sub(required){return Err("E_RESOURCE: source-disjoint role proposal witnesses".into());}retained+=extent;mappings.entry(map).or_default().push(witness);
  }
 }}
 let programs=mappings.into_iter().map(|(map,witnesses)|{let documents=witnesses.iter().filter_map(|r|r["actualOriginalDocument"].as_str()).collect::<BTreeSet<_>>();let pairs=witnesses.iter().map(|r|json!([r["actualSourcePredicate"],r["actualTargetPredicate"]]).to_string()).collect::<BTreeSet<_>>();json!({"actualMappedRoleInventory":map_rows(&map),"actualDistinctOriginalDocuments":documents.len(),"actualDistinctOtherPredicatePairs":pairs.len(),"actualOriginalSourceDisjointWitnesses":witnesses})}).collect::<Vec<_>>();
 if programs.is_empty(){return Ok(None);}
 Ok(Some(json!({"actualSourceLanguage":language,"actualTargetLanguage":"en","actualExcludedSourceLemma":source,"actualExcludedTargetLemma":target,"actualOriginalSourceRoleInventory":left,"actualOriginalTargetRoleInventory":right,"actualCompetingRolePrograms":programs,"actualCompleteSourceRoleInventoryRequired":true,"actualSourcePackSha256":crate::hash(SOURCE),"actualOriginalSourceAttribution":bank["originalSourceAttribution"][language],"actualPredicateMeaningNotEstablished":true,"externalEffectsAuthorized":false})))
}

/// A role graph node is a language plus its complete exact grammatical
/// inventory. Two partial inventories never become a complete mapping
/// through spelling, semantic similarity, or target availability.
use std::collections::{BTreeMap,BTreeSet,VecDeque};
use std::sync::atomic::{AtomicBool,Ordering};
type Inventory=Vec<String>;
type Mapping=BTreeMap<String,String>;
#[derive(Clone,Debug,Ord,PartialOrd,Eq,PartialEq)]
struct RoleNode{language:String,roles:Inventory}
struct Edge<'a>{from:RoleNode,to:RoleNode,map:Mapping,program:&'a Value,report:&'a Value,reverse:bool}
#[derive(Clone)]
struct Path{node:RoleNode,map:Mapping,steps:Vec<usize>,languages:BTreeSet<String>,roots:BTreeSet<String>}
pub struct RoleProgramTransport{pub programs:Vec<Value>,pub work:u64,pub deferred:usize}
struct Grant<'a>{initial:u64,work:u64,memory:u64,retained:u64,deferred:usize,cancel:&'a AtomicBool}
impl Grant<'_>{
 fn take(&mut self,cost:u64)->Result<bool,String>{if self.cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original multilingual role transport".into());}if cost>self.work{self.deferred=self.deferred.saturating_add(1);return Ok(false);}self.work-=cost;Ok(true)}
 fn reserve(&mut self,cost:u64)->bool{if self.retained.saturating_add(cost)>self.memory{self.deferred=self.deferred.saturating_add(1);return false;}self.retained+=cost;true}
 fn release(&mut self,cost:u64){self.retained=self.retained.saturating_sub(cost);}
}
fn hex(v:&Value)->bool{v.as_str().is_some_and(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit()))}
fn inventory(v:&Value)->Option<Inventory>{
 let values=v.as_array()?.iter().map(|r|r.as_str().filter(|v|!v.is_empty()).map(str::to_owned)).collect::<Option<Vec<_>>>()?;
 if values.len()<2||values.windows(2).any(|p|p[0]>=p[1]){return None;}Some(values)
}
fn lower(correct:u64,total:u64)->f64{if total==0{0.}else{let n=total as f64;let p=correct as f64/n;let z=1.96;(p+z*z/(2.*n)-z*(p*(1.-p)/n+z*z/(4.*n*n)).sqrt())/(1.+z*z/n)}}
fn qualified_program(p:&Value)->Result<(Inventory,Inventory,Mapping),String>{
 let source=inventory(&p["sourceRoles"]).ok_or("E_INTEGRITY: original role program source inventory")?;
 let target=inventory(&p["targetRoles"]).ok_or("E_INTEGRITY: original role program target inventory")?;
 let digest=crate::hash(serde_json::to_string(&json!([p["sourceRoles"],p["targetRoles"],p["actualBijection"]])).map_err(|e|e.to_string())?.as_bytes());
 if p["programDigest"]!=digest{return Err("E_INTEGRITY: original role program content changed".into());}
 let docs=|name:&str|p[name].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let fit=docs("fitDocuments");let held=docs("heldFreshDocuments");
 let predicates=|name:&str|p[name].as_array().into_iter().flatten().map(Value::to_string).collect::<BTreeSet<_>>();
 let fit_pred=predicates("fitPredicatePairs");let held_pred=predicates("heldFreshPredicatePairs");
 let fit_support=p["fitSupport"].as_u64().unwrap_or(0);let fit_opposition=p["fitOpposingPrograms"].as_u64().unwrap_or(u64::MAX);let held_support=p["heldFreshPredicateSupport"].as_u64().unwrap_or(0);
 if fit.len()<2||held.len()<2||!fit.is_disjoint(&held)||fit_pred.len()<2||held_pred.len()<2||!fit_pred.is_disjoint(&held_pred)||fit_support<3||lower(fit_support,fit_support.saturating_add(fit_opposition))<0.5||held_support<2||lower(held_support,held_support)<0.5||p["heldFreshPredicateOppositions"]!=0||p["heldKnownPredicateOppositions"]!=0||!["actualFitWitnessDigest","actualIndependentFreshWitnessDigest","actualOpposingFreshWitnessDigest"].iter().all(|field|hex(&p[*field])){return Err("E_INTEGRITY: original structural role program independent evidence changed".into());}
 let mut map=Mapping::new();let mut seen=BTreeSet::new();
 for row in p["actualBijection"].as_array().into_iter().flatten(){
  let x=row["sourceRole"].as_str().ok_or("E_INTEGRITY: original role program source label")?;let y=row["targetRole"].as_str().ok_or("E_INTEGRITY: original role program target label")?;
  if map.insert(x.into(),y.into()).is_some()||!seen.insert(y.to_owned()){return Err("E_INTEGRITY: original role program not bijective".into());}
 }
 if map.keys().cloned().collect::<Vec<_>>()!=source||seen.into_iter().collect::<Vec<_>>()!=target{return Err("E_INTEGRITY: original role program omitted source or target obligation".into());}
 Ok((source,target,map))
}
fn eligible_report(r:&Value)->bool{
 r["schema"]=="asterion.control.reviewed-native-compositional-role-programs/1"&&r["hostOriginalParallelCorpusBytesRevalidated"]==true&&r["roleLabelsWereNotIdentityAnchors"]==true&&r["predicateMeaningOrWorldIdentityEstablished"]==false&&r["externalEffectsAuthorized"]==false&&
 r["sourceRoot"].as_str().is_some_and(|v|v.starts_with("reviewed-work:"))&&hex(&r["resultDigest"])&&hex(&r["sourceOriginalSha256"])&&hex(&r["targetOriginalSha256"])&&r["sourceOriginalSha256"]!=r["targetOriginalSha256"]
}
fn eligible_program(p:&Value)->bool{
 p["schema"]=="asterion.control.original-compositional-role-program/1"&&p["actualFitFrozenBeforeHeldout"]==true&&p["actualFreshPredicateRoleProgramQualified"]==true&&p["partialRoleEvidenceNotTreatedAsComplete"]==true&&p["predicateMeaningOrWorldIdentityEstablished"]==false&&p["externalEffectsAuthorized"]==false
}
fn map_rows(map:&Mapping)->Vec<Value>{map.iter().map(|(x,y)|json!({"sourceRole":x,"targetRole":y})).collect()}
fn edge_witness(e:&Edge<'_>)->Value{json!({"actualOriginalRoleProgram":e.program,"actualSourceLanguage":e.from.language,"actualTargetLanguage":e.to.language,"actualSourceRoles":e.from.roles,"actualTargetRoles":e.to.roles,"actualMappedRoleInventory":map_rows(&e.map),"actualReverseProgramDirection":e.reverse,"actualOriginalReviewedWorkSourceRoot":e.report["sourceRoot"],"actualOriginalReviewedWorkResultDigest":e.report["resultDigest"],"actualOriginalCorpusPins":[e.report["sourceOriginalSha256"],e.report["targetOriginalSha256"]],"actualIndependentlyQualifiedConstituent":true,"externalEffectsAuthorized":false})}
fn compose(map:&Mapping,edge:&Edge<'_>)->Option<Mapping>{
 let mut out=Mapping::new();let mut seen=BTreeSet::new();
 for(k,v)in map{let target=edge.map.get(v)?.clone();if !seen.insert(target.clone()){return None;}out.insert(k.clone(),target);}
 (out.len()==edge.map.len()).then_some(out)
}
fn path_extent(path:&Path)->u64{
 (path.steps.len()as u64).saturating_mul(16).saturating_add(path.map.iter().map(|(a,b)|a.len()as u64+b.len()as u64+128).sum::<u64>()).saturating_add(path.languages.iter().chain(&path.roots).chain(&path.node.roles).map(|v|v.len()as u64+64).sum::<u64>()).saturating_add(512)
}
fn emit(path:&Path,edges:&[Edge<'_>],original:&RoleNode)->Result<Value,String>{
 let mut corpus=BTreeSet::new();let mut repeated_corpus=false;let mut witnesses=Vec::new();let mut compact=Vec::new();
 for &i in &path.steps{let e=&edges[i];for v in [&e.report["sourceOriginalSha256"],&e.report["targetOriginalSha256"]]{if let Some(pin)=v.as_str(){if !corpus.insert(pin){repeated_corpus=true;}}}
  compact.push(json!([e.report["sourceRoot"],e.report["resultDigest"],e.program["programDigest"],e.from.language,e.to.language,e.reverse]));let mut witness=edge_witness(e);
  if path.steps.len()==1{witness.as_object_mut().map(|m|m.remove("actualOriginalRoleProgram"));witness["actualOriginalRoleProgramAtTopLevel"]=json!(true);}
  witnesses.push(witness);
 }
 let identity=crate::hash(serde_json::to_string(&json!([original.language,original.roles,path.node.language,path.node.roles,map_rows(&path.map),compact])).map_err(|e|e.to_string())?.as_bytes());
 let direct=path.steps.len()==1;
 let single=if direct{Some(&edges[path.steps[0]])}else{None};
 Ok(json!({"actualRoleProgramIdentity":identity,"actualOriginalRoleProgram":single.map(|e|e.program),"actualMappedRoleInventory":map_rows(&path.map),
  "actualSourceLanguage":original.language,"actualTargetLanguage":path.node.language,"actualSourceRoles":original.roles,"actualTargetRoles":path.node.roles,
  "actualReverseProgramDirection":single.map(|e|e.reverse),"actualOriginalReviewedWorkSourceRoot":single.map(|e|&e.report["sourceRoot"]),"actualOriginalReviewedWorkResultDigest":single.map(|e|&e.report["resultDigest"]),
  "actualOriginalReviewedWorkSourceRoots":path.roots,"actualOriginalCorpusPins":single.map(|e|json!([e.report["sourceOriginalSha256"],e.report["targetOriginalSha256"]])).unwrap_or_else(||json!(corpus)),"actualOriginalConstituentRolePrograms":witnesses,
  "actualConstituentProgramsIndependentlyQualified":true,"actualIndependentlyTransferredStructuralProgram":direct,
  "actualComposedStructuralRolePath":!direct,"actualComposedPathIndependentlyQualified":false,"actualConstituentCorpusOverlap":repeated_corpus,
  "actualCompleteCurrentRoleInventoryMapped":true,"actualCurrentPredicateOrParticipantIdentityEstablished":false,"externalEffectsAuthorized":false}))
}
/// Compose actual independently reviewed bijections through exact complete
/// intermediate role inventories. Multiple paths are alternative hypotheses,
/// never an independently demonstrated end-to-end linguistic model.
/// Direct qualification remains intact, including disagreement. Work,
/// memory and cancellation govern a renewable source search.
pub fn contextual_role_transport(reports:&[Value],source:&str,target:&str,source_roles:&[String],target_roles:Option<&[String]>,work:u64,memory:u64,cancel:&AtomicBool)->Result<RoleProgramTransport,String>{
 let mut expected=source_roles.to_vec();expected.sort();
 let requested=target_roles.map(|r|{let mut v=r.to_vec();v.sort();v});
 if source==target||source.is_empty()||target.is_empty()||expected.len()<2||expected.windows(2).any(|p|p[0]==p[1])||requested.as_ref().is_some_and(|v|v.len()!=expected.len()||v.windows(2).any(|p|p[0]==p[1])){return Ok(RoleProgramTransport{programs:vec![],work:0,deferred:0});}
 let original=RoleNode{language:source.into(),roles:expected};
 let mut grant=Grant{initial:work,work,memory,retained:0,deferred:0,cancel};
 let mut edges=Vec::<Edge<'_>>::new();let mut seen_edges=BTreeSet::new();let edge_memory=memory/3;
 let mut programs=vec![];let mut identities=BTreeSet::new();
 // Direct programs receive admission priority before wider structural
 // transport. They continue to work if the optional wider graph defers.
 for direct_only in [true,false]{let search_work_reserve=if direct_only{0}else{grant.work/2};'inventory:for report in reports{
  if grant.work<=search_work_reserve{grant.deferred=grant.deferred.saturating_add(1);break;}if !grant.take(1)?{break;}
  if !eligible_report(report){continue;}
  let(Some(a),Some(b))=(report["sourceLanguage"].as_str(),report["targetLanguage"].as_str())else{continue;};
  if a==b||a.is_empty()||b.is_empty(){continue;}
  let direct=(a==source&&b==target)||(b==source&&a==target);if direct!=direct_only{continue;}
  for p in report["actualQualifiedRolePrograms"].as_array().into_iter().flatten(){
   if !eligible_program(p){continue;}
   if p["sourceRoles"].as_array().is_none_or(|v|v.len()!=original.roles.len())||p["targetRoles"].as_array().is_none_or(|v|v.len()!=original.roles.len()){continue;}
   let extent=p["actualBijection"].as_array().map_or(0,Vec::len).saturating_add(p["fitDocuments"].as_array().map_or(0,Vec::len)).saturating_add(p["heldFreshDocuments"].as_array().map_or(0,Vec::len));
   let cost=(extent as u64).saturating_add(1);if grant.work.saturating_sub(search_work_reserve)<cost{grant.deferred=grant.deferred.saturating_add(1);break 'inventory;}if !grant.take(cost)?{break 'inventory;}
   let (left,right,map)=qualified_program(p)?;
   // Complete intermediate inventories must have the same arity as the
   // original objective. Different arity cannot be salvaged by omission.
   if left.len()!=original.roles.len()||right.len()!=original.roles.len(){continue;}
   let first=RoleNode{language:a.into(),roles:left};let second=RoleNode{language:b.into(),roles:right};
   if direct&&!(first==original||second==original){continue;}
   let reversed=map.iter().map(|(x,y)|(y.clone(),x.clone())).collect::<Mapping>();
   for(from,to,map,reverse)in [(first.clone(),second.clone(),map,false),(second,first,reversed,true)]{
    let key=json!([report["sourceRoot"],report["resultDigest"],p["programDigest"],reverse]).to_string();if seen_edges.contains(&key){continue;}
    if direct{
     if from!=original||to.language!=target||requested.as_ref().is_some_and(|v|v!=&to.roles){continue;}
     // Deliver exact direct alternatives now. Optional wider closure must
     // not consume the work or memory needed to preserve the admitted
     // original single-program behavior.
     let path=Path{node:to.clone(),map:map.clone(),steps:vec![0],languages:BTreeSet::from([source.to_owned(),target.to_owned()]),roots:BTreeSet::from([report["sourceRoot"].as_str().unwrap().to_owned()])};
     let estimate=(p.to_string().len()as u64).saturating_mul(4).saturating_add(4096);
     if !grant.reserve(estimate){continue;}
     let row=emit(&path,&[Edge{from,to,map,program:p,report,reverse}],&original)?;
     let actual=(row.to_string().len()as u64).saturating_mul(4).saturating_add(512);
     if actual>estimate&&!grant.reserve(actual-estimate){grant.release(estimate);continue;}
     if actual<estimate{grant.release(estimate-actual);}
     if let Some(id)=row["actualRoleProgramIdentity"].as_str(){if identities.insert(id.to_owned()){programs.push(row);}else{grant.release(actual);}}
     seen_edges.insert(key);continue;
    }
    let charge=map.iter().map(|(a,b)|a.len()as u64+b.len()as u64+128).sum::<u64>().saturating_add((from.language.len()+to.language.len())as u64).saturating_add(1024);
    if grant.retained.saturating_add(charge)>edge_memory{grant.deferred=grant.deferred.saturating_add(1);continue;}if !grant.reserve(charge){continue;}seen_edges.insert(key);edges.push(Edge{from,to,map,program:p,report,reverse});
   }
  }
 }}
 let mut outgoing=BTreeMap::<RoleNode,Vec<usize>>::new();for(i,e)in edges.iter().enumerate(){outgoing.entry(e.from.clone()).or_default().push(i);}
 let initial=Path{node:original.clone(),map:original.roles.iter().map(|r|(r.clone(),r.clone())).collect(),steps:vec![],languages:BTreeSet::from([source.to_owned()]),roots:BTreeSet::new()};
 let mut queue=VecDeque::new();let first_extent=path_extent(&initial);if outgoing.contains_key(&original)&&grant.reserve(first_extent){queue.push_back((initial,first_extent));}
 while let Some((path,extent))=queue.pop_front(){if !grant.take(1)?{grant.release(extent);grant.deferred=grant.deferred.saturating_add(queue.len());break;}
  for &i in outgoing.get(&path.node).into_iter().flatten(){let e=&edges[i];if path.languages.contains(&e.to.language){continue;}
   let Some(root)=e.report["sourceRoot"].as_str()else{continue;};if path.roots.contains(root){continue;}
   if !grant.take((path.map.len()as u64).saturating_add(1))?{grant.deferred=grant.deferred.saturating_add(queue.len());break;}
   let Some(map)=compose(&path.map,e)else{continue;};
   let mut next=path.clone();next.node=e.to.clone();next.map=map;next.steps.push(i);next.languages.insert(e.to.language.clone());next.roots.insert(root.into());
   if next.node.language==target{
    if requested.as_ref().is_some_and(|v|v!=&next.node.roles){continue;}
    // Admit the actual original constituent receipt extent, not only
    // the small derived path. No unmeasured composed qualification.
    let estimate=next.steps.iter().map(|&j|(edges[j].program.to_string().len()as u64).saturating_mul(4).saturating_add(2048)).fold(0u64,u64::saturating_add);
    if !grant.reserve(estimate){continue;}
    let row=emit(&next,&edges,&original)?;let actual=(row.to_string().len()as u64).saturating_mul(4).saturating_add(512);
    if actual>estimate&&!grant.reserve(actual-estimate){grant.release(estimate);continue;}
    if actual<estimate{grant.release(estimate-actual);}
    if let Some(id)=row["actualRoleProgramIdentity"].as_str(){if identities.insert(id.to_owned()){programs.push(row);}else{grant.release(actual);}}
   }else{
    let charge=path_extent(&next);if grant.reserve(charge){queue.push_back((next,charge));}
   }
  }grant.release(extent);
 }
 // Breadth-first retains direct programs before longer chains. Conflicting
 // maps and independent source paths remain separate, not averaged.
 Ok(RoleProgramTransport{programs,work:grant.initial.saturating_sub(grant.work),deferred:grant.deferred})
}
/// Legacy public entry point retains authored direct programs and also
/// admits source-bound complete conditional transport within a physical
/// default grant. Ordinary production passes its actual interaction grant.
pub fn contextual_role_programs(reports:&[Value],source:&str,target:&str,source_roles:&[String],target_roles:Option<&[String]>)->Result<Vec<Value>,String>{
 Ok(contextual_role_transport(reports,source,target,source_roles,target_roles,100_000,64<<20,&AtomicBool::new(false))?.programs)
}
