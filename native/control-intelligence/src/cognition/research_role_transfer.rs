//! Transport a previously qualified relation program to an unfamiliar
//! original relation vocabulary. Fit is a search over typed role maps from
//! destination input graphs only; independent destination outcomes never
//! construct a map or add a premise. An assessment remains conditional.
use super::super::semantic::{Atom,Bindings,Rule,unify_atom,original_relational_input_pin,predict_conditional_relational_hypothesis_measured};
use serde_json::{json,Value};
use serde::{Serialize,Deserialize};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
type R<T>=Result<T,String>;
type Role=(String,usize);
type Map=BTreeMap<Role,(String,Vec<usize>)>;
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn sig(a:&Atom)->Role{(a.predicate.clone(),a.arguments.len())}
fn rowmap(m:&Map)->Value{json!(m.iter().map(|((from,arity),(to,pos))|json!({"priorPredicate":from,"arity":arity,"currentPredicate":to,"priorArgumentAtCurrentPosition":pos})).collect::<Vec<_>>())}
fn mapped(a:&Atom,m:&Map)->Option<Atom>{let(p,perm)=m.get(&sig(a))?;Some(Atom{predicate:p.clone(),arguments:perm.iter().map(|&i|a.arguments[i].clone()).collect(),negative:a.negative})}
struct Budget<'a>{left:u64,c:&'a AtomicBool,exhausted:bool}
impl Budget<'_>{fn take(&mut self)->R<bool>{if self.c.load(Ordering::Acquire){return Err("E_CANCELLED: native structural transfer".into());}if self.left==0{self.exhausted=true;Ok(false)}else{self.left-=1;Ok(true)}}}
fn next_permutation(p:&mut [usize])->bool{let Some(i)=(0..p.len().saturating_sub(1)).rev().find(|&i|p[i]<p[i+1])else{return false;};let j=(i+1..p.len()).rev().find(|&j|p[i]<p[j]).unwrap();p.swap(i,j);p[i+1..].reverse();true}
type MapRows=Vec<(Role,(String,Vec<usize>))>;
#[derive(Clone,Serialize,Deserialize)]struct Frame{index:usize,mapped:MapRows,bindings:Bindings,fact:usize,permutation:Option<Vec<usize>>}
#[derive(Clone,Serialize,Deserialize)]struct Frontier{fit_index:usize,head_permutation:Option<Vec<usize>>,head_done:bool,frames:Vec<Frame>,maps:BTreeMap<String,MapRows>}
fn frame(i:usize,m:&Map,bindings:Bindings)->Frame{Frame{index:i,mapped:m.iter().map(|(k,v)|(k.clone(),v.clone())).collect(),bindings,fact:0,permutation:None}}
fn valid_map(m:&MapRows)->bool{m.iter().all(|((_,n),(_,perm))|perm.len()==*n&&perm.iter().copied().collect::<BTreeSet<_>>()==(0..*n).collect())}
fn map_rows(m:&Map)->MapRows{m.iter().map(|(k,v)|(k.clone(),v.clone())).collect()}
#[derive(Clone)]
struct Record{source:Value,pointer:String,facts:Vec<Atom>,target:Atom,input:String,expected:bool}
fn identity(r:&Record)->Value{json!({"sourceId":r.source["sourceId"],"sourceSha256":r.source["sourceSha256"],"sourceScopeDigest":r.source["sourceScopeDigest"],"originalIndependentWitnessSha256s":r.source["originalIndependentWitnessSha256s"],"actualOriginalRecordPointer":r.pointer,"actualInputDigest":r.input})}
fn line(r:&Record)->BTreeSet<String>{r.source["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).chain(r.source["sourceSha256"].as_str()).map(str::to_owned).collect()}
fn collect(w:&Value,rule:&Rule,current:&[(&Value,String,Value)])->R<BTreeMap<Role,Vec<Record>>>{
 let e=&w["originalEvidenceReceipt"];let history=w["originalEvidenceContentPins"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let prior_roots=e["originalSourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();let prior_inputs=e["originalFitInputRelationPins"].as_array().into_iter().flatten().filter_map(Value::as_str).chain(e["originalIndependentHeldInputRelationPins"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect::<BTreeSet<_>>();let mut groups=BTreeMap::<Role,Vec<Record>>::new();if prior_inputs.is_empty(){return Ok(groups);}
 for(s,p,row)in current{if s["sourceId"].as_str().is_some_and(|x|prior_roots.contains(x))||s["sourceRoot"].as_str().is_some_and(|x|prior_roots.contains(x)){continue;}let Ok(outcome)=serde_json::from_value::<Atom>(row["outcome"].clone())else{continue;};if outcome.arguments.len()!=rule.conclusion.arguments.len()||outcome.predicate==rule.conclusion.predicate{continue;}let Ok(facts)=serde_json::from_value::<Vec<Atom>>(row["facts"].clone())else{continue;};if outcome.validate(true).is_err()||facts.iter().any(|a|a.validate(true).is_err()||a==&outcome||a==&outcome.opposite()){continue;}
 let input=original_relational_input_pin(&facts)?;if prior_inputs.contains(input.as_str()){continue;}let r=Record{source:(*s).clone(),pointer:p.clone(),facts,target:Atom{negative:false,..outcome.clone()},expected:!outcome.negative,input};if !line(&r).iter().all(|p|!history.contains(p.as_str())){continue;}groups.entry(sig(&r.target)).or_default().push(r);}
 Ok(groups)
}
fn advance(rule:&Rule,fit:&[&Record],state:&mut Frontier,b:&mut Budget)->R<bool>{
 while state.fit_index<fit.len(){if !b.take()?{return Ok(false);}let r=fit[state.fit_index];
 if let Some(mut f)=state.frames.pop(){let m:Map=f.mapped.iter().cloned().collect();if f.index==rule.premises.len(){state.maps.entry(hash(&rowmap(&m))).or_insert_with(||map_rows(&m));continue;}
 if f.fact>=r.facts.len(){continue;}let a=&rule.premises[f.index];let key=sig(a);let fact=&r.facts[f.fact];let next_index=f.index+1;let mut bindings=f.bindings.clone();
 if fact.negative!=a.negative||fact.arguments.len()!=a.arguments.len(){f.fact+=1;f.permutation=None;state.frames.push(f);continue;}
 if let Some((dest,_))=m.get(&key){f.fact+=1;f.permutation=None;state.frames.push(f);if dest==&fact.predicate&&unify_atom(&mapped(a,&m).unwrap(),fact,&mut bindings)?{state.frames.push(frame(next_index,&m,bindings));}continue;}
 if m.iter().any(|((_,arity),(dest,_))|*arity==a.arguments.len()&&dest==&fact.predicate){f.fact+=1;f.permutation=None;state.frames.push(f);continue;}
 let mut perm=f.permutation.take().unwrap_or_else(||(0..a.arguments.len()).collect());let mut candidate=m.clone();candidate.insert(key,(fact.predicate.clone(),perm.clone()));if next_permutation(&mut perm){f.permutation=Some(perm);}else{f.fact+=1;}state.frames.push(f);if unify_atom(&mapped(a,&candidate).unwrap(),fact,&mut bindings)?{state.frames.push(frame(next_index,&candidate,bindings));}continue;
 }
 if state.head_done{state.fit_index+=1;state.head_done=false;state.head_permutation=None;continue;}
 let mut perm=state.head_permutation.take().unwrap_or_else(||(0..rule.conclusion.arguments.len()).collect());let map=BTreeMap::from([(sig(&rule.conclusion),(r.target.predicate.clone(),perm.clone()))]);if next_permutation(&mut perm){state.head_permutation=Some(perm);}else{state.head_done=true;}let mut bindings=Bindings::new();if unify_atom(&mapped(&rule.conclusion,&map).unwrap(),&r.target,&mut bindings)?{state.frames.push(frame(0,&map,bindings));}
 }Ok(true)
}
pub(super) fn study(w:&Value,rule:&Rule,current:&[(&Value,String,Value)],prior:&[Value],grant:u64,c:&AtomicBool)->R<Vec<Value>>{
 let mut b=Budget{left:grant,c,exhausted:false};let mut reports=Vec::new();
 for(target,mut records)in collect(w,rule,current)?{if !b.take()?{break;}records.sort_by_key(|r|(r.source["sourceSha256"].to_string(),r.input.clone(),r.pointer.clone()));
 let Some(first)=records.first()else{continue;};let fit_id=first.source["sourceId"].clone();let fit=records.iter().filter(|r|r.source["sourceId"]==fit_id).collect::<Vec<_>>();
 let fit_line=fit.iter().flat_map(|r|line(r)).collect::<BTreeSet<_>>();let fit_inputs=fit.iter().map(|r|r.input.as_str()).collect::<BTreeSet<_>>();
 let mut held_seen=BTreeSet::new();let held=records.iter().filter(|r|r.source["sourceId"]!=fit_id&&line(r).is_disjoint(&fit_line)&&!fit_inputs.contains(r.input.as_str())&&held_seen.insert(r.input.clone())).collect::<Vec<_>>();
 if held.is_empty(){continue;}
 let fit_sources=fit.iter().map(|r|identity(r)).collect::<Vec<_>>();let held_sources=held.iter().map(|r|identity(r)).collect::<Vec<_>>();let revision=hash(&json!([w["witnessDigest"],w["actualSupportingAndCounterexampleWitnessDigests"],target,fit_sources,held_sources]));
 let saved=prior.iter().find(|v|v["actualTransferEvidenceRevision"]==revision&&v["actualRetainedExperienceWitnessDigest"]==w["witnessDigest"]);let mut state=saved.and_then(|v|{let v=&v["pendingSearch"];if v["digest"]!=hash(&v["body"]){return None;}serde_json::from_value::<Frontier>(v["body"].clone()).ok()}).unwrap_or(Frontier{fit_index:0,head_permutation:None,head_done:false,frames:vec![],maps:BTreeMap::new()});
 if state.fit_index>fit.len()||state.head_permutation.as_ref().is_some_and(|p|p.iter().copied().collect::<BTreeSet<_>>()!=(0..rule.conclusion.arguments.len()).collect()||p.len()!=rule.conclusion.arguments.len())||state.maps.values().any(|m|!valid_map(m))||state.frames.iter().any(|f|!valid_map(&f.mapped)||f.index>rule.premises.len()||f.permutation.as_ref().is_some_and(|p|f.index>=rule.premises.len()||p.len()!=rule.premises[f.index].arguments.len()||p.iter().any(|i|*i>=p.len()))){return Err("E_INTEGRITY: retained structural role frontier extent".into());}
 let fit_finished=advance(rule,&fit,&mut state,&mut b)?;let maps=state.maps.iter().map(|(id,rows)|(id.clone(),rows.iter().cloned().collect::<Map>())).collect::<BTreeMap<_,_>>();
 let frontier=serde_json::to_value(&state).map_err(|e|e.to_string())?;
 let manifest=hash(&json!(maps.keys().collect::<Vec<_>>()));let mut assessments=saved.filter(|v|v["actualFrozenCandidateMappingManifest"]==manifest).and_then(|v|v["actualIndependentMappingAssessments"].as_array().cloned()).unwrap_or_default();let mut finished=fit_finished;let mut pending_assessment=saved.filter(|v|v["actualFrozenCandidateMappingManifest"]==manifest).map(|v|v["pendingAssessment"].clone()).unwrap_or(Value::Null);
 // Only now inspect held polarity; map generation saw target arguments and
 // actual input topology, never the fit or held observed labels.
 let contrasting=held.iter().any(|r|r.expected)&&held.iter().any(|r|!r.expected);
 if finished&&contrasting{for(id,m)in &maps{if assessments.iter().any(|a|a["mappingDigest"]==id.as_str()){continue;}let mut translated=rule.clone();translated.id=format!("source-role-map:{id}");translated.conclusion=mapped(&rule.conclusion,m).ok_or("E_STATE: mapped conclusion")?;translated.premises=rule.premises.iter().map(|a|mapped(a,m).ok_or_else(||"E_STATE: mapped premise".to_owned())).collect::<R<Vec<_>>>()?;
 let mut comparisons=if pending_assessment["mappingDigest"]==id.as_str(){pending_assessment["comparisons"].as_array().cloned().unwrap_or_default()}else{Vec::new()};if comparisons.len()>held.len(){return Err("E_INTEGRITY: retained structural assessment position".into());}for observed in held.iter().skip(comparisons.len()){if !b.take()?{finished=false;break;}let quantum=b.left;if quantum==0{finished=false;break;}let(predicted,used)=predict_conditional_relational_hypothesis_measured(&translated,&observed.facts,&observed.target,quantum,c)?;b.left=b.left.saturating_sub(used);let Some(predicted)=predicted else{finished=false;break;};comparisons.push(json!({"source":identity(observed),"actualFrozenPrediction":predicted,"actualOriginalObservedOutcomePolarity":observed.expected,"actualPredictionMatched":predicted==observed.expected}));}
 if comparisons.len()!=held.len(){pending_assessment=json!({"mappingDigest":id,"comparisons":comparisons});finished=false;break;}pending_assessment=Value::Null;let pass=comparisons.iter().all(|r|r["actualPredictionMatched"]==true);assessments.push(json!({"mappingDigest":id,"actualMappedRoles":rowmap(m),"conditionalCandidateRule":translated,"actualIndependentOutcomeComparisons":comparisons,"allIndependentObservedOutcomesMatched":pass}));}}
 let matches=assessments.iter().filter(|r|r["allIndependentObservedOutcomesMatched"]==true).count();
 reports.push(json!({"actualRetainedExperienceWitnessDigest":w["witnessDigest"],"actualRetainedExperienceId":w["experienceId"],"priorSourceDependencies":w["sourceDependencies"],"actualHistoricalSourceCompetition":w["actualScopedCompetenceCompetition"],"actualSupportingAndCounterexampleWitnessDigests":w["actualSupportingAndCounterexampleWitnessDigests"],"logicalRole":target.0,"actualTargetArity":target.1,"actualInputOnlyRoleCorrespondenceSourceRecords":fit_sources,"actualIndependentDestinationAssessmentSourceRecords":held_sources,"actualTransferEvidenceRevision":revision,"pendingSearch":{"digest":hash(&frontier),"body":frontier},"pendingAssessment":pending_assessment,"pendingCursorContainsCurrentSourceBindings":!fit_finished,"pendingCursorReusableOnlyWithExactCurrentSourceRevision":true,"actualFrozenCandidateMappingManifest":manifest,"actualCandidateMapCount":maps.len(),"actualFrozenStructuralRoleAlternatives":maps.iter().map(|(id,m)|json!({"mappingDigest":id,"roles":rowmap(m)})).collect::<Vec<_>>(),"actualIndependentMappingAssessments":assessments,"actualSupportedConditionalMappingCount":matches,"actualRejectedConditionalMappingCount":assessments.len()-matches,"actualSearchAndAssessmentComplete":finished&&contrasting,"actualContrastingIndependentOriginalOutcomesAvailable":contrasting,"sourceAndInputDisjointFromPriorAndDestinationConstruction":true,"outcomeUsedToConstructRoleMapping":false,"actualCurrentWorldTruthEstablished":false,"automaticRetentionAuthorized":false,"externalEffectsAuthorized":false}));
 }
 Ok(reports)
}
