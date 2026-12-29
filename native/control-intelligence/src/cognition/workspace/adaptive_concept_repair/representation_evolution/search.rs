//! Infer missing representational coordinates from actual contradicting
//! source observations. A conflict clause means that two original rows
//! had identical incumbent coordinates yet different observed outcomes;
//! at least one further observed coordinate must distinguish them.
//! Inclusion-minimal hitting sets invent arbitrary-width representations,
//! not a fixed extra-role vocabulary or a historical answer table.
use super::{Source,Step,cell,hash,category};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};

fn esc(s:&str)->String{s.replace('~',"~0").replace('/',"~1")}
fn overlap(a:&str,b:&str)->bool{a==b||a.strip_prefix(b).is_some_and(|p|p.starts_with('/'))||b.strip_prefix(a).is_some_and(|p|p.starts_with('/'))}
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native representation invention".into())}else{Ok(())}}
fn key(row:&Value,roles:&[String])->Option<String>{Some(json!(roles.iter().map(|p|cell(row,p)).collect::<Option<Vec<_>>>()?).to_string())}
fn paths(value:&Value,p:&str,out:&mut BTreeSet<String>,work:&mut u64,c:&AtomicBool)->Result<(),String>{
 let mut agenda=vec![(p.to_owned(),value)];while let Some((path,node))=agenda.pop(){stop(c)?;if *work==0{return Err("E_RESOURCE: native context representation source feature scan".into());}*work-=1;if !path.is_empty()&&!node.is_null(){out.insert(path.clone());}if let Some(row)=node.as_object(){for(k,v)in row{agenda.push((format!("{path}/{}",esc(k)),v));}}}Ok(())
}
#[derive(Clone)]
pub(super) struct Column{pub path:String,pub descriptor:String}
pub(super) struct Problem{
 pub columns:Vec<Column>,pub clauses:Vec<BTreeSet<usize>>,pub conflict_groups:usize,pub known:usize,pub missing:usize,pub observation_gap:bool,pub indistinguishable:bool,pub identity:String,
 groups:BTreeMap<String,Vec<usize>>,
}
/// Input-side role descriptions capture how a variable behaves within the
/// incumbent representation, independent of concrete values or field names.
fn descriptor(src:&Source,groups:&BTreeMap<String,Vec<usize>>,path:&str)->Option<String>{
 let mut kinds=BTreeSet::new();let mut contexts=BTreeMap::<String,BTreeMap<String,usize>>::new();
 for (base,rows) in groups{let mut counts=BTreeMap::new();for i in rows{let value=cell(&src.rows[*i],path)?;kinds.insert(category(value));*counts.entry(value.to_string()).or_default()+=1;}contexts.insert(base.clone(),counts);}
 if kinds.len()!=1||contexts.values().filter(|v|v.len()>=2&&v.values().any(|n|*n>=2)).count()<2{return None;}
 let mut reused=BTreeMap::<String,usize>::new();for values in contexts.values(){for value in values.keys(){*reused.entry(value.clone()).or_default()+=1;}}
 Some(json!({"valueKind":kinds.first()?,"variesWithinIncumbentCoordinate":true,"repeatedPeerSupport":true,"valuesReusableAcrossIncumbentContexts":reused.values().any(|n|*n>=2)}).to_string())
}
pub(super) fn problem(src:&Source,step:&Step,work:&mut u64,memory:u64,construct:bool,c:&AtomicBool)->Result<Problem,String>{
 let mut groups=BTreeMap::<String,Vec<usize>>::new();let mut known=0;let mut missing=0;let mut observation_gap=false;let mut universe=BTreeSet::new();
 for (i,row)in src.rows.iter().enumerate(){stop(c)?;if *work==0{return Err("E_RESOURCE: native representation context indexing".into());}*work-=1;
  let Some(base)=key(row,&step.input)else{observation_gap=true;continue;};if cell(row,&step.output).is_some(){known+=1;groups.entry(base).or_default().push(i);}else{missing+=1;}
  paths(row,"",&mut universe,work,c)?;if universe.iter().map(|p|p.len()as u64*3+96).sum::<u64>()>memory{return Err("E_RESOURCE: native representation source field inventory memory".into());}
 }
 let mut columns=Vec::new();for path in universe{stop(c)?;if *work<known as u64{return Err("E_RESOURCE: native representation input role descriptors".into());}*work-=known as u64;
  if overlap(&path,&step.output)||step.input.iter().any(|p|overlap(&path,p)){continue;}if let Some(descriptor)=descriptor(src,&groups,&path){columns.push(Column{path,descriptor});}
 }
 let mut clauses=BTreeSet::<BTreeSet<usize>>::new();let mut clause_bytes=0u64;let mut conflict_groups=0;let mut indistinguishable=false;
 for rows in groups.values(){let mut conflict=false;for(i,a)in rows.iter().enumerate(){for b in rows.iter().skip(i+1){stop(c)?;
  if *work==0{return Err("E_RESOURCE: native representation conflict indexing".into());}*work-=1;
  if cell(&src.rows[*a],&step.output)==cell(&src.rows[*b],&step.output){continue;}conflict=true;if !construct{continue;}
  if *work<columns.len()as u64{return Err("E_RESOURCE: native representation conflict role differences".into());}*work-=columns.len()as u64;
  let differences=columns.iter().enumerate().filter(|(_,r)|cell(&src.rows[*a],&r.path)!=cell(&src.rows[*b],&r.path)).map(|(i,_)|i).collect::<BTreeSet<_>>();
  if differences.is_empty(){indistinguishable=true;}else{let extent=differences.len()as u64*40+96;if clauses.insert(differences){clause_bytes=clause_bytes.saturating_add(extent);}if clause_bytes>memory{return Err("E_RESOURCE: native representation original conflict clauses memory".into());}}
 }}if conflict{conflict_groups+=1;}}
 let mut clauses=clauses.into_iter().collect::<Vec<_>>();clauses.sort_by_key(|r|(r.len(),r.clone()));let mut minimal=Vec::<BTreeSet<usize>>::new();for clause in clauses{if !minimal.iter().any(|old|old.is_subset(&clause)){minimal.push(clause);}}
 let identity=hash(&json!([src.key,src.scope,step.rule,step.input,step.output,columns.iter().map(|r|json!([r.path,r.descriptor])).collect::<Vec<_>>(),minimal,known,missing,conflict_groups,indistinguishable]).to_string());
 Ok(Problem{columns,clauses:minimal,conflict_groups,known,missing,observation_gap,indistinguishable,identity,groups})
}
/// A role-set descriptor is a value-free multiset plus an interaction
/// topology. Pairwise asymmetry distinguishes coordinates that merely
/// repeat the same variable from independently varying contextual roles.
pub(super) fn specification(src:&Source,problem:&Problem,selected:&BTreeSet<usize>)->Option<Value>{
 let mut members=selected.iter().map(|i|problem.columns.get(*i).map(|p|p.descriptor.clone())).collect::<Option<Vec<_>>>()?;members.sort();
 let mut relations=Vec::new();let rows=problem.groups.values().flatten().copied().collect::<Vec<_>>();
 for(i,a)in selected.iter().enumerate(){for b in selected.iter().skip(i+1){let x=&problem.columns[*a];let y=&problem.columns[*b];if overlap(&x.path,&y.path){return None;}
  let mut xy=BTreeMap::<String,BTreeSet<String>>::new();let mut yx=BTreeMap::<String,BTreeSet<String>>::new();for ix in &rows{let u=cell(&src.rows[*ix],&x.path)?.to_string();let v=cell(&src.rows[*ix],&y.path)?.to_string();xy.entry(u.clone()).or_default().insert(v.clone());yx.entry(v).or_default().insert(u);}
  let forwards=xy.values().all(|v|v.len()==1);let backwards=yx.values().all(|v|v.len()==1);
  // Equivalent input coordinates cannot contribute two independent
  // distinctions; retaining both is a redundant representation.
  if forwards&&backwards{return None;}
  let mut pair=[x.descriptor.clone(),y.descriptor.clone()];let (forward,backward)=if pair[0]>pair[1]{pair.swap(0,1);(backwards,forwards)}else if pair[0]==pair[1]{(forwards||backwards,forwards&&backwards)}else{(forwards,backwards)};
  relations.push(json!({"coordinateKinds":pair,"firstDeterminesSecond":forward,"secondDeterminesFirst":backward}).to_string());
 }}relations.sort();Some(json!({"schema":"asterion.control.invented-context-coordinate-representation/1","contextCoordinateDescriptors":members,"actualPairwiseInputOnlyRelationTopology":relations,"outputRoleNotPartOfCoordinates":true,"historicalValuesRetained":false}))
}
#[derive(serde::Serialize,serde::Deserialize)]
struct Cursor{basis:String,pending:Vec<BTreeSet<usize>>,visited:BTreeSet<BTreeSet<usize>>,solutions:Vec<BTreeSet<usize>>,complete:bool}
pub(super) struct Fit{pub cursor:Value,pub solutions:Vec<BTreeSet<usize>>,pub complete:bool,pub used:u64,pub blocker:Value}
pub(super) fn search(problem:&Problem,prior:&Value,work:u64,memory:u64,c:&AtomicBool)->Result<Fit,String>{
 let mut cursor=if prior.is_null(){Cursor{basis:problem.identity.clone(),pending:vec![BTreeSet::new()],visited:BTreeSet::new(),solutions:Vec::new(),complete:false}}else{serde_json::from_value(prior.clone()).map_err(|_|"E_INTEGRITY: native representation invention frontier".to_owned())?};
 if cursor.basis!=problem.identity{return Err("E_SCOPE: original representation conflict identity changed".into());}
 if problem.clauses.is_empty()||problem.indistinguishable{cursor.pending.clear();cursor.complete=true;}
 let mut used=0;let mut blocker=Value::Null;
 while !cursor.complete&&used<work{stop(c)?;let Some(chosen)=cursor.pending.pop()else{cursor.complete=true;break;};used+=1;
  if cursor.visited.contains(&chosen)||cursor.solutions.iter().any(|s|s.is_subset(&chosen)){continue;}
  let clause=problem.clauses.iter().filter(|r|r.is_disjoint(&chosen)).min_by_key(|r|r.len());
  let mut next=Vec::new();if let Some(clause)=clause{for i in clause{if chosen.iter().any(|old|overlap(&problem.columns[*old].path,&problem.columns[*i].path)){continue;}let mut child=chosen.clone();child.insert(*i);next.push(child);}}
  else if !chosen.is_empty()&&chosen.iter().all(|i|problem.clauses.iter().any(|clause|clause.contains(i)&&clause.intersection(&chosen).count()==1)){
   cursor.solutions.retain(|old|!chosen.is_subset(old));cursor.solutions.push(chosen.clone());
  }
  let predicted_extent=(cursor.pending.iter().chain(&cursor.solutions).chain(cursor.visited.iter()).chain(&next).map(|r|r.len()as u64*24+96).sum::<u64>()).saturating_mul(3);
  if predicted_extent>memory{cursor.pending.push(chosen);blocker=json!({"kind":"memory","minimumMemoryBytes":predicted_extent});break;}
  cursor.visited.insert(chosen);cursor.pending.extend(next);
 }
 if cursor.pending.is_empty(){cursor.complete=true;}
 if !cursor.complete&&blocker.is_null(){blocker=json!({"kind":"work-grant"});}
 Ok(Fit{solutions:if cursor.complete{cursor.solutions.clone()}else{Vec::new()},complete:cursor.complete,cursor:json!(cursor),used,blocker})
}
/// Host-independent current role restoration. Search only structural
/// descriptors and original input-side variation. Held labels are not
/// used to choose among several plausible role interpretations.
pub(super) fn instantiate(src:&Source,problem:&Problem,spec:&Value,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Option<BTreeSet<usize>>,String>{
 let descriptors=spec["contextCoordinateDescriptors"].as_array().ok_or("E_INTEGRITY: original invented context role descriptor set")?;
 let mut required=BTreeMap::<String,usize>::new();for d in descriptors{let Some(d)=d.as_str()else{return Ok(None);};*required.entry(d.into()).or_default()+=1;}
 let mut by_descriptor=BTreeMap::<String,Vec<usize>>::new();for(i,col)in problem.columns.iter().enumerate(){if required.contains_key(&col.descriptor){by_descriptor.entry(col.descriptor.clone()).or_default().push(i);}}
 let roles=required.into_iter().collect::<Vec<_>>();if roles.iter().any(|(d,n)|by_descriptor.get(d).is_none_or(|a|a.len()<*n)){return Ok(None);}
 let total=descriptors.len();let mut pending=vec![(0usize,0usize,BTreeSet::<usize>::new())];let mut matched=None;
 while let Some((at,next,chosen))=pending.pop(){stop(c)?;if *work==0{return Err("E_RESOURCE: original held representation role hypotheses unresolved".into());}*work-=1;
  if at==roles.len(){let extent=(problem.known as u64).saturating_mul(chosen.len()as u64).saturating_mul(chosen.len()as u64);if extent>*work{return Err("E_RESOURCE: current representation interaction topology comparison".into());}*work-=extent;if chosen.len()==total&&specification(src,problem,&chosen).as_ref()==Some(spec){if matched.as_ref().is_some_and(|old|old!=&chosen){return Ok(None);}matched=Some(chosen);}continue;}
  let (descriptor,count)=&roles[at];let options=&by_descriptor[descriptor];let selected=chosen.iter().filter(|i|problem.columns[**i].descriptor==*descriptor).count();if selected==*count{pending.push((at+1,0,chosen));continue;}
  for index in (next..options.len()).rev(){let i=options[index];if chosen.iter().any(|old|overlap(&problem.columns[*old].path,&problem.columns[i].path)){continue;}let mut set=chosen.clone();set.insert(i);pending.push((at,index+1,set));if pending.iter().map(|(_,_,s)|s.len()as u64*24+96).sum::<u64>()>memory{return Err("E_RESOURCE: original held representation role frontier memory".into());}}
 }
 Ok(matched)
}
/// Execute the invented equality-key representation over original current
/// source rows. It is an executable relation, not a stored answer: every
/// target observation is excluded from its own peer set.
pub(super) fn assessment(src:&Source,step:&Step,problem:&Problem,selected:&BTreeSet<usize>,exact_candidate:Option<&str>)->Value{
 let mut roles=step.input.clone();roles.extend(selected.iter().map(|i|problem.columns[*i].path.clone()));
 type Peers=BTreeMap<String,BTreeMap<String,Vec<usize>>>;
 let index=|paths:&[String]|->Peers{let mut result=Peers::new();for(i,row)in src.rows.iter().enumerate(){let(Some(key),Some(value))=(key(row,paths),cell(row,&step.output))else{continue;};result.entry(key).or_default().entry(value.to_string()).or_default().push(i);}result};
 let prediction=|index:&Peers,key:&str,i:usize|->(Option<(Value,Vec<usize>)>,Vec<Value>){
  let candidates=index.get(key).into_iter().flatten().filter_map(|(v,ids)|{let rows=ids.iter().copied().filter(|n|*n!=i).collect::<Vec<_>>();(!rows.is_empty()).then_some((v,rows))}).collect::<Vec<_>>();
  let groups=if exact_candidate.is_some(){candidates.iter().map(|(value,rows)|json!({"actualPeerObservedOutcomeDigest":hash(value),"actualOriginalPeerRows":rows})).collect::<Vec<_>>()}else{Vec::new()};
  let resolved=if let [(v,rows)]=candidates.as_slice(){serde_json::from_str(v).ok().map(|value|(value,rows.clone()))}else{None};(resolved,groups)
 };
 let base=index(&step.input);let revised=index(&roles);let mut compared=0;let mut repaired=0;let mut preserved=0;let mut regressed=0;let mut unresolved=0;let mut variants=BTreeSet::new();let mut proof=Vec::new();let mut inferences=Vec::new();let mut exact_cases=Vec::new();
 let source=json!({"sourceRoot":src.id,"sourceSha256":super::source_pin(src),"sourceScopeDigest":src.scope,"originalIndependentContentPins":src.pins,"originalCollectionPointer":src.path});
 let baseline=crate::cognition::experience_kernel::representation_case_identity::baseline_artifact(&step.rule);
 let invented=exact_candidate;
 for(i,row)in src.rows.iter().enumerate(){let(Some(old_key),Some(new_key))=(key(row,&step.input),key(row,&roles))else{continue;};let (before,before_groups)=prediction(&base,&old_key,i);let (after,after_groups)=prediction(&revised,&new_key,i);
  if let Some(expected)=cell(row,&step.output){compared+=1;let old=before.as_ref().is_some_and(|(v,_)|v==expected);let new=after.as_ref().is_some_and(|(v,_)|v==expected);match(old,new){(false,true)=>repaired+=1,(true,true)=>preserved+=1,(true,false)=>regressed+=1,(false,false)=>unresolved+=1,}if new{variants.insert(expected.to_string());}
   proof.push(json!({"targetOriginalRowOrdinal":i,"incumbentMatched":old,"candidateMatched":new,"actualExpectedOutcomeDigest":hash(&expected.to_string()),"candidatePeerRows":after.as_ref().map(|(_,rows)|rows),"maskedTargetExcluded":true}));
   if let Some(invented)=invented{if let Some(case)=crate::cognition::experience_kernel::representation_case_identity::original_case(&source,&step.rule,row,i,&step.output,expected){
    let before=crate::cognition::experience_kernel::representation_case_identity::behavior(&case,&baseline,&hash(&old_key),before_groups,before.as_ref().map(|(v,_)|v));
    let after=crate::cognition::experience_kernel::representation_case_identity::behavior(&case,invented,&hash(&new_key),after_groups,after.as_ref().map(|(v,_)|v));
    if let(Some(before),Some(after))=(before,after){exact_cases.push(json!({"actualExactContextRepresentationCase":case,"actualIncumbentContextResolutionBehavior":before,"actualInventedContextResolutionBehavior":after}));}
   }}
  }else if let Some((value,rows))=after.filter(|(_,rows)|rows.len()>=2){inferences.push(json!({"targetOriginalRowOrdinal":i,"currentContextValues":roles.iter().filter_map(|p|cell(row,p)).collect::<Vec<_>>(),"currentContextRolePointers":roles,"inferredMissingOutcomeRolePointer":step.output,"conditionalInferredOutcomeValue":value,"actualIndependentCurrentPeerRows":rows,"directOutcomeObserved":false}));}
 }
 let exact=compared==problem.known&&compared>=4&&regressed==0&&unresolved==0&&variants.len()>=2&&(!exact_candidate.is_some()||exact_cases.len()==compared);
 let pass=exact&&problem.conflict_groups>=2&&repaired>=2;
 let contradictory=revised.values().any(|contexts|contexts.len()>1);
 json!({"actualIncumbentConflictingContextCount":problem.conflict_groups,"actualComparedRows":compared,"actualRepairedRows":repaired,"actualPreservedRows":preserved,"actualRegressedRows":regressed,"actualNeitherResolvedRows":unresolved,"candidateQualifiedOnCurrentOriginalSource":pass,"actualCurrentConditionalSourceRowsCompletelySupported":exact&&!contradictory,"actualAugmentedCoordinatesStillContradictory":contradictory,"actualMaskedOutcomeComparisonDigest":hash(&json!(proof).to_string()),"actualExactContextRepresentationCaseComparisons":exact_cases,"actualExactContextResolutionCaseCoverageComplete":exact_candidate.is_some()&&exact_cases.len()==compared,"actualOriginalIncumbentMechanismArtifactIdentity":baseline,"currentConditionalRepairedInferences":inferences,"predictionSearchComplete":true})
}
