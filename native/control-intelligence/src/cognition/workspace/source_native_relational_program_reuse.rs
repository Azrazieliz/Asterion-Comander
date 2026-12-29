//! Execute the actual independently qualified native program, not a rule
//! reconstructed from its name or a historical expected answer. Current
//! relation cohorts must admit an entire signed typed role interface.
use super::*;
use crate::cognition::{experience_kernel::{relational_application_contract as contract,executable_case_identity},native_skill,engineering,continuation};
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::{AtomicBool,Ordering};
fn program(cap:&Value)->Option<(Value,String)>{native_skill::validate_capsule(cap).ok()?;let stages=cap["body"]["stages"].as_array().filter(|a|a.len()==1)?;let mut p=stages[0]["program"].clone();if p["body"]["op"]!="record"{return None;}
 let inner=p["body"]["fields"].as_object().filter(|o|o.len()==1)?.values().next()?.clone();p["body"]=inner;
 let digest=engineering::digest("control.engineering.source",&p).ok()?;Some((p,digest))}
fn spend(work:&mut u64,c:&AtomicBool)->bool{if *work==0||c.load(Ordering::Acquire){false}else{*work-=1;true}}
/// Exhaustive correspondence search under the caller's actual grant.
/// Return none rather than silently accepting the first ambiguous layout.
fn mapped_inputs(profile:&Value,q:&Atom,facts:&[&Fact],work:&mut u64,memory:u64,c:&AtomicBool)->Option<Vec<(Value,Value,Atom)>>{
 let b=&profile["body"];let patterns=b["premises"].as_array()?;if patterns.len()!=facts.len(){return Some(vec![]);}
 let fact_role=b["factRole"].as_str()?;let query_role=b["queryRole"].as_str()?;
 let mut head=contract::Correspondence::default();let mut unsigned=q.clone();unsigned.negative=false;
 if !contract::seed_query(&b["query"],&unsigned,&mut head){return Some(vec![]);}
 let mut bytes=head.estimated_resident_bytes()+128;if bytes>memory{return None;}let mut agenda=vec![(0usize,head,Vec::<usize>::new(),bytes)];let mut out=BTreeMap::new();let mut vocab=BTreeSet::new();
 while let Some((i,mut m,used,extent))=agenda.pop(){bytes=bytes.saturating_sub(extent);if !spend(work,c){return None;}if i==patterns.len(){
  let mut ordered=Vec::new();for(index,slot)in used.iter().enumerate(){let mut f=facts[*slot].atom.clone();f.predicate=patterns[index]["predicate"].as_str()?.into();ordered.push(f);}
  let Some(ground)=contract::instantiate_query(&b["query"],&unsigned,&mut m).ok()?else{continue;};
  let mut native=ground.clone();native.predicate=b["query"]["predicate"].as_str()?.into();let input=json!({(fact_role):ordered,(query_role):native});let mapping=json!(m.predicates);
  let mut result=ground;result.negative=q.negative;
  vocab.insert(hash(&mapping));let id=hash(&input);if !out.contains_key(&id){
   bytes=bytes.saturating_add((input.to_string().len()+mapping.to_string().len()+result.key().len())as u64+128);if bytes>memory{return None;}out.insert(id,(input,mapping,result));}continue;}
 for(index,f)in facts.iter().enumerate(){if !spend(work,c){return None;}if used.contains(&index){continue;}let mut child=m.clone();if contract::match_atom(&patterns[i],&f.atom,&mut child){let mut path=used.clone();path.push(index);let extent=child.estimated_resident_bytes().saturating_add((path.len()as u64)*8+128);bytes=bytes.saturating_add(extent);if bytes>memory{return None;}agenda.push((i+1,child,path,extent));}}
 }
 // Multiple whole-interface predicate assignments imply unresolved
 // semantics even if a lucky program execution would produce an answer.
 if vocab.len()>1{
  // Exact complete symbol identity is stronger than an analogical
  // correspondence. Do not select among competing renamed vocabularies.
  out.retain(|_,(_,mapping,_)|mapping.as_object().is_some_and(|o|o.iter().all(|(k,v)|v.as_str()==Some(k.as_str()))));
  if out.is_empty(){return None;}
 }Some(out.into_values().collect())
}
fn fresh<'a>(facts:&[&'a Fact],live:&BTreeSet<String>,lineage:&BTreeMap<String,BTreeSet<String>>,prior:&BTreeSet<String>,q:&Atom)->Vec<&'a Fact>{
 let eligible=if q.validate(true).is_ok(){independent_premise_inputs(facts,q,lineage)}else{facts.to_vec()};
 eligible.into_iter().filter(|f|!f.sources.is_empty()&&f.sources.iter().all(|r|live.contains(r)&&lineage.get(r).is_some_and(|p|!p.is_empty()&&p.is_disjoint(prior)))).collect()
}
fn cohorts<'a>(facts:&[&'a Fact],source_world:bool)->Vec<Vec<&'a Fact>>{
 let mut groups=BTreeMap::<BTreeSet<String>,BTreeMap<(String,String),&Fact>>::new();let mut all=BTreeMap::new();
 for f in facts{let roots=f.sources.iter().cloned().collect();let key=(f.atom.key(),f.id.clone());groups.entry(roots).or_default().entry(key.clone()).or_insert(*f);all.entry(key).or_insert(*f);}
 let mut result=groups.into_values().map(|g|g.into_values().collect::<Vec<_>>()).collect::<Vec<_>>();let whole=all.into_values().collect::<Vec<_>>();if !source_world&&!result.iter().any(|g|g.len()==whole.len()){result.push(whole);}result
}
pub(super) fn observe(s:&mut Interaction,memory:&Value,queries:&[Atom],facts:&[Fact],exact:&BTreeMap<String,Value>,live:&BTreeSet<String>,lineage:&BTreeMap<String,BTreeSet<String>>,work:&mut u64,allow_response:bool,c:&AtomicBool)->Result<(),String>{
 if *work==0{return Ok(());}let allow_response=allow_response&&matches!(s.answers["status"].as_str(),Some("unknown"|"conditional"));
 let caps=super::super::project_competence_dialogue::skills(s);let revalidated=s.evidence.reopened_ordinary_native_comparisons()?.into_iter().filter_map(|w|w["witnessDigest"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 let rows=memory["body"]["witnesses"].as_array().into_iter().flatten().filter(|w|{
  let mut raw=(*w).clone();let Some(seal)=raw.as_object_mut().and_then(|b|b.remove("witnessDigest"))else{return false;};
  seal==hash(&raw)&&w["kind"]=="native-executable-outcome"&&w["independentQualificationEstablished"]==true&&w["historicalValuesRetained"]==false&&w["externalEffectsAuthorized"]==false&&(strings(&w["sourceDependencies"]).iter().all(|r|!r.starts_with("reviewed-")||live.contains(r))||w["witnessDigest"].as_str().is_some_and(|p|revalidated.contains(p)))
 }).collect::<Vec<_>>();
 let mut candidates=Vec::new();let mut historical_inputs=BTreeMap::<String,BTreeSet<String>>::new();let mut counters=Vec::<(String,Value)>::new();
 for w in &rows{let e=&w["originalEvidenceReceipt"];
  let fresh=&e["actualFreshRelationalApplicationComparison"];if fresh["actualMatched"]==false&&w["epistemicState"]=="independently-observed-native-relational-application-counterexample"&&contract::valid(&e["actualRelationalApplicationProfile"]){if let Some(d)=e["actualEvaluatedProgramDigest"].as_str(){counters.push((d.into(),e["actualRelationalApplicationProfile"].clone()));}}
  let fit=strings(&e["constructionContentPins"]);let held=strings(&e["independentHeldContentPins"]);for row in e["actualCompactIndependentExecutableCaseComparisons"].as_array().into_iter().flatten(){
  let profile=&row["actualRelationalApplicationProfile"];if !contract::valid(profile){continue;}let Some((_,_,passed))=executable_case_identity::verified_pin(row,&fit,&held)else{continue;};
  if profile["body"]["originalInputDigest"]!=row["actualExactIndependentExecutableCase"]["body"]["actualSelectedOriginalInputDigest"]{continue;}
  if let (Some(d),Some(i))=(row["actualEvaluatedProgramDigest"].as_str(),profile["body"]["originalInputDigest"].as_str()){historical_inputs.entry(d.to_owned()).or_default().insert(i.to_owned());}
  let signature=hash(&json!([row["actualEvaluatedProgramDigest"],profile["body"]["query"],profile["body"]["premises"]]));
  if !passed{if let Some(d)=row["actualEvaluatedProgramDigest"].as_str(){counters.push((d.to_owned(),profile.clone()));}continue;}candidates.push((*w,row,signature));
 }}
 let mut predictions=Vec::<Value>::new();let mut report_bytes=0u64;let mut exhausted=false;let mut selected=BTreeSet::new();let mut studies=BTreeSet::new();
 for(w,row,signature)in candidates{
  if !spend(work,c){exhausted=true;break;}
  if !strings(&w["sourceDependencies"]).iter().all(|r|live.contains(r)){continue;}
  let Some(primary)=rows.iter().find(|p|strings(&p["sourceDependencies"]).iter().all(|r|live.contains(r))&&p["artifactIdentity"]==w["artifactIdentity"]&&p["epistemicState"]=="independent-native-success"&&p["originalEvidenceReceipt"]["actualExactExecutableCaseCoverageEstablished"]==true&&p["originalEvidenceReceipt"]["actualAssessmentDigest"]==w["originalEvidenceReceipt"]["actualNativeAssessmentDigest"])else{continue;};
  let Some(cap)=caps.as_object().into_iter().flatten().find(|(_,cap)|cap["digest"]==primary["artifactIdentity"]).map(|(_,cap)|cap)else{continue;};
  let Some((p,digest))=program(cap)else{continue;};if row["actualEvaluatedProgramDigest"]!=digest{continue;}
  let profile=&row["actualRelationalApplicationProfile"];let mut prior=strings(&primary["originalEvidenceContentPins"]);prior.extend(strings(&w["originalEvidenceContentPins"]));if prior.is_empty()||!studies.insert(hash(&json!([signature,prior]))){continue;}
  for source_world in [false,true]{
   let base=facts.iter().filter(|f|f.atom.validate(true).is_ok()&&f.valid.contains(s.time)&&super::source_projection::usable(f,exact)&&exact.contains_key(&f.id)==source_world).collect::<Vec<_>>();
   for query in queries{
    if !allow_response&&!base.iter().any(|f|is_candidate_outcome(query,&f.atom)){continue;}
    let eligible=fresh(&base,live,lineage,&prior,query);
    for cohort in cohorts(&eligible,source_world){
     let Some(window)=cohort.iter().try_fold(Interval::default(),|i,f|i.intersect(&f.valid))else{continue;};
     let Some(mapped)=mapped_inputs(profile,query,&cohort,work,s.meaning_memory_grant/8,c)else{exhausted=true;break;};
     for(input,mapping,instance)in mapped{
      // Open patterns may refer to a predicate also present in their
      // original relational premises. Only after binding the actual
      // target can we independently remove its exact outcome lineage.
      let separated=fresh(&base,live,lineage,&prior,&instance);
      if cohort.iter().any(|f|!separated.iter().any(|a|a.id==f.id)){continue;}
      let mut contested=false;for(d,other)in &counters{if d!=&digest{continue;}match mapped_inputs(other,&instance,&cohort,work,s.meaning_memory_grant/8,c){Some(rows)if rows.is_empty()=>{},_=>{contested=true;break;}}}if contested{exhausted=true;continue;}
       if historical_inputs.get(&digest).is_some_and(|p|p.contains(&hash(&input)))||!selected.insert(hash(&json!([digest,input,instance,query,cohort.iter().map(|f|&f.id).collect::<Vec<_>>()]))){continue;}
       if *work==0||s.meaning_memory_grant==0{exhausted=true;break;}
       let allowance=(*work/2).max(1);let Ok(actual)=continuation::run(&p,&input,&json!({"steps":allowance,"memoryBytes":s.meaning_memory_grant/8}),c)else{exhausted=true;continue;};*work=work.saturating_sub(actual["receipt"]["stepsThisGrant"].as_u64().unwrap_or(allowance));
       let Some(polarity)=actual["result"].as_bool().filter(|_|actual["state"]=="completed")else{exhausted=true;continue;};
       let mut conclusion=instance.clone();conclusion.negative=!polarity;
       let contrary=base.iter().any(|f|f.atom==conclusion.opposite()&&window.intersect(&f.valid).is_some());
       // A current independent actual contrary source must never be
       // discarded just because it was excluded from the input cohort.
       let roots=cohort.iter().flat_map(|f|f.sources.iter().cloned()).collect::<BTreeSet<_>>();
       let Some(content)=source_pins(&roots,lineage)else{continue;};
       let independent=base.iter().filter(|f|(f.atom==conclusion||f.atom==conclusion.opposite())&&window.intersect(&f.valid).is_some()).filter_map(|f|{
        let sources=f.sources.iter().cloned().collect::<BTreeSet<_>>();let pins=source_pins(&sources,lineage)?;
        (!sources.is_empty()&&sources.is_disjoint(&roots)&&pins.is_disjoint(&content)&&pins.is_disjoint(&prior)).then_some((*f,sources,pins))
       }).collect::<Vec<_>>();
       let signs=independent.iter().map(|(f,_,_)|f.atom==conclusion).collect::<BTreeSet<_>>();
       let comparison=if signs.len()==1{json!({"actualMatched":signs.first(),"actualCurrentIndependentOutcomeSourceRoots":independent.iter().flat_map(|(_,r,_)|r.iter().cloned()).collect::<BTreeSet<_>>(),"actualCurrentIndependentOutcomeContentPins":independent.iter().flat_map(|(_,_,p)|p.iter().cloned()).collect::<BTreeSet<_>>(),"actualIndependentOutcomeWitnessDigests":independent.iter().map(|(f,_,_)|hash(&json!([f.id,f.atom,f.valid]))).collect::<Vec<_>>()})}else{Value::Null};
       let prediction=json!({"actualOriginalOwnerQueryPattern":query,"actualCurrentGroundedConclusion":conclusion,"actualCurrentIndependentOutcomeCompared":comparison.is_object(),"actualCurrentIndependentComparison":comparison,"actualCurrentInputContentPins":content,"actualHistoricalOriginContentPins":prior,"actualRetainedCapsuleDigest":cap["digest"],"actualPrimaryHistoricalWitnessDigest":primary["witnessDigest"],"actualCurrentPremiseFactSnapshotDigest":semantic::relational_context_identity::fact_snapshot_pin(&cohort.iter().map(|f|(**f).clone()).collect::<Vec<_>>()),"actualCurrentCommonValidity":window,"actualCurrentContraryOutcomeObserved":contrary,"actualIndependentSourceProgramDigest":digest,"actualHistoricalInterfaceProfileDigest":profile["digest"],"actualHistoricalInterfaceProfile":profile,"actualHistoricalExperienceWitnessDigest":w["witnessDigest"],"actualCurrentTypedPredicateCorrespondence":mapping,"actualSourceRootCohort":roots,"actualCurrentInputDigest":hash(&input),"actualCurrentExecutionReceipt":actual["receipt"],"actualWorldTruthEstablished":false,"actualIndependentDestinationOutcomeStillRequired":!comparison.is_object()});report_bytes=report_bytes.saturating_add(prediction.to_string().len()as u64);if report_bytes>s.meaning_memory_grant/8{exhausted=true;break;}predictions.push(prediction);
     }
    }
   }
  }
 }
 if predictions.is_empty(){return Ok(());}
 let report=json!({"actualCurrentPredictions":predictions,"actualSearchIncomplete":exhausted,"actualCurrentOriginalOwnerSource":s.source,"actualHistoricalValuesReused":false,"actualWorldTruthEstablished":false,"externalEffectsAuthorized":false});
 s.answers["actualOrdinaryNativeAcquiredRelationalPrograms"]=json!({"digest":hash(&report),"body":report});
 if !allow_response||exhausted||predictions.iter().any(|p|p["actualCurrentContraryOutcomeObserved"]==true){return Ok(());}
 // The same open variable in multiple original obligations is one
 // binding, not independent per-clause guesses. Join all accepted
 // conclusions under one substitution and preserve the resulting tuples.
 let mut alternatives=Vec::<Vec<Atom>>::new();
 for query in queries{
  let matching=predictions.iter().filter(|p|p["actualOriginalOwnerQueryPattern"]==json!(query));
  let mut unique=BTreeMap::<String,Atom>::new();for p in matching{let a:Atom=serde_json::from_value(p["actualCurrentGroundedConclusion"].clone()).map_err(|e|e.to_string())?;
   if unique.contains_key(&a.opposite().key()){return Ok(());}unique.insert(a.key(),a);}
  let accepted=unique.into_values().filter(|a|a.negative==query.negative||query.validate(true).is_ok()).collect::<Vec<_>>();
  if accepted.is_empty(){return Ok(());}alternatives.push(accepted);
 }
 let mut tuples=Vec::new();let mut agenda=vec![(0usize,Bindings::new(),Vec::<Atom>::new())];
 while let Some((i,b,chosen))=agenda.pop(){if !spend(work,c){return Ok(());}if i==queries.len(){tuples.push(chosen);continue;}
  for a in &alternatives[i]{if !spend(work,c){return Ok(());}let mut comparison=a.clone();comparison.negative=queries[i].negative;
   let mut bindings=b.clone();if semantic::unify_atom(&queries[i],&comparison,&mut bindings)?{let mut tuple=chosen.clone();tuple.push(a.clone());agenda.push((i+1,bindings,tuple));}}
 }
 let mut clauses=Vec::new();let mut seen=BTreeSet::new();let count=tuples.iter().map(Vec::len).sum::<usize>() as u64;
 if count==0||*work<count{return Ok(());}let per_turn=(*work/count).max(1);
 for tuple in tuples{if !seen.insert(hash(&json!(tuple))){continue;}let mut expressed=Vec::new();
  for a in tuple{let Some(text)=dialogue::realize_document_conclusion(s,&json!(a),&json!({"work":per_turn,"steps":per_turn,"memoryBytes":s.meaning_memory_grant/8}),c)?else{return Ok(());};expressed.push(text);}
  clauses.push(expressed.join(" / "));
 }
 if clauses.is_empty(){return Ok(());}
 let joined=clauses.join("\n• ");let text=match s.language.as_str(){"fr"=>format!("Le calcul appris, appliqué aux prémisses actuelles, prédit :\n• {joined}\nCes résultats restent conditionnels."),"de"=>format!("Das gelernte Verfahren sagt aus den aktuellen Prämissen bedingt voraus:\n• {joined}"),"ja"=>format!("現在の前提に学習済みの計算を適用した条件付き予測：\n• {joined}"),_=>format!("The learned computation applied to the current source premises predicts:\n• {joined}\nThese are conditional predictions, not independently established facts.")};
 s.responses.push(json!({"text":text,"basis":"native-typed-next-inquiry","actualSourceDocumentConceptProofPlan":true,"actualAcquiredRelationalProgramConditionalPredictions":true,"actualAllOriginalClausesConditionallyCovered":true,"actualCurrentWorldTruthEstablished":false}));Ok(())
}
