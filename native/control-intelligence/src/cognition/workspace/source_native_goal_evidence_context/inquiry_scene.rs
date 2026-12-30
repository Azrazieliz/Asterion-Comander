//! Exact read-only prior inquiry projection into the existing conditional
//! source-world binder. A hypothesis about what a reviewed image/recording
//! depicts is not an admitted world fact, nor a desired goal. Preserve the
//! original variable projection, conjunct scopes, polarity, exclusions and
//! alternative source interpretations when composing its usable answer.
use super::*;
#[path="quantified_scene.rs"] mod quantified_scene;
const ASSESSMENTS:&str="actualConditionalSourceInquiryAssessments";
const DIGEST:&str="actualConditionalSourceInquiryAssessmentsDigest";
fn scope(r:&Value)->String{hash(&r["actualOriginalRetainedQuery"])}
fn query_atoms(r:&Value)->Vec<Atom>{serde_json::from_value(r["actualOriginalRetainedQuery"]["atoms"].clone()).unwrap_or_default()}
fn vars(v:&Value,out:&mut BTreeSet<String>){if let Some(name)=variable(v){out.insert(name.to_owned());return;}match v{Value::Array(a)=>for x in a{vars(x,out)},Value::Object(o)=>for x in o.values(){vars(x,out)},_=>{}}}
fn variables(atoms:&[Atom])->BTreeSet<String>{let mut out=BTreeSet::new();for a in atoms{for v in &a.arguments{vars(v,&mut out);}}out}
pub(super) fn inquiries(s:&Interaction)->Vec<Value>{
 let mut rows=dialogue::live_source_inquiry_projection(s);rows.retain(|r|{
  let q=&r["actualOriginalRetainedQuery"];let atoms=query_atoms(r);let source=r["originalSource"].as_str().unwrap_or("");
  !dialogue::live_intent_lifecycle_blocked(s,"question",r["identity"].as_str().unwrap_or(""),source,r["originalTextSha256"].as_str())&&r["actualVolatileSourceInquiryProjectionOnly"]==true&&r["actualLiveInquiryLease"].as_str()==s.evidence.source_packet_lease()&&r["actualOriginalInquiryTime"]==json!(s.time)&&source!=s.source&&
  ((q["exactNativeQueryScopeVerified"]==true&&matches!(q["act"].as_str(),Some("query"|"count-query"))&&crate::cognition::workspace::query::validate_exclusion(&atoms,q.get("excludedBinding").filter(|v|!v.is_null())).is_ok())||quantified_scene::normalized_readings(q).is_some())&&
  !atoms.is_empty()&&atoms.iter().all(|a|a.validate(false).is_ok())&&
  !s.answers["conversationPurposeUpdates"].as_array().into_iter().flatten().chain(s.answers["actualReviewedSourcePurposeInitiatives"].as_array().into_iter().flatten()).any(|u|u["originalQuestionIdentity"]==r["identity"])
 });rows
}
pub(super) fn signatures(rows:&[Value])->BTreeSet<(String,usize)>{rows.iter().flat_map(query_atoms).map(|a|(a.predicate,a.arguments.len())).collect()}
pub(super) fn retained(s:&Interaction,live:&Live,docs:&Docs,rows:&[Value])->Vec<Value>{
 let state=&s.discourse[FIELD];if state["schema"]!=SCHEMA||state[DIGEST]!=hash(&state[ASSESSMENTS]){return vec![];}
 state[ASSESSMENTS].as_array().into_iter().flatten().filter(|r|rows.iter().any(|q|q["identity"]==r["actualOriginalInquiryIdentity"]&&q["originalSource"]==r["actualOriginalInquirySource"]&&q["actualLiveInquiryLease"]==r["actualOriginalInquiryLease"]&&q["originalTextSha256"]==r["actualOriginalInquiryTextSha256"]&&r["actualOriginalInquiryQueryDigest"].as_str()==Some(scope(q).as_str()))&&strings(&r["actualOriginalSourceRoots"]).is_subset(&live.roots)&&r["actualOriginalSourceFactReferences"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|x|reference_valid(live,x,docs)))).cloned().collect()
}
pub(super) fn roots(s:&Interaction,live:&Live,docs:&Docs)->BTreeSet<String>{if s.discourse[FIELD][ASSESSMENTS].is_null(){return BTreeSet::new();}let rows=inquiries(s);retained(s,live,docs,&rows).iter().flat_map(|r|strings(&r["actualOriginalSourceRoots"])).collect()}
pub(super) fn attach(state:&mut Value,records:Vec<Value>){state[ASSESSMENTS]=json!(records);state[DIGEST]=json!(hash(&state[ASSESSMENTS]));}
#[derive(Clone,Copy,PartialEq,Eq)]enum Exclusion{Clear,Excluded,Unresolved}
fn exclusion(scene:&Value,names:&Names,q:&Value,b:&Binding,world:&str)->Exclusion{
 let omitted=&q["excludedBinding"];if omitted.is_null(){return Exclusion::Clear;}
 let excluded=if let Some(x)=omitted.as_str(){vec![x]}else{omitted.as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>()};
 let mut values=b.variables.values();let Some(value)=values.next()else{return Exclusion::Unresolved;};if values.next().is_some()||excluded.is_empty(){return Exclusion::Unresolved;}
 let Some(value)=value.as_str()else{return Exclusion::Unresolved;};
 if excluded.contains(&value){return Exclusion::Excluded;}
 if !scene["occurrences"][value].is_object(){return Exclusion::Clear;}
 // A missing label is not evidence that an observed source occurrence is
 // different from an excluded named entity. Keep the candidate unresolved.
 if excluded.iter().any(|x|names.matches(value,x,world).is_some()){Exclusion::Excluded}else{Exclusion::Unresolved}
}
fn source_value(s:&Interaction,scene:&Value,live:&Live,docs:&Docs,v:&Value,extra:&mut Vec<Value>)->String{
 let Some(id)=v.as_str()else{return v.to_string();};let o=&scene["occurrences"][id];if !o.is_object(){return id.to_owned();}
 let names=o["sourceCues"].as_array().into_iter().flatten().filter(|r|crate::cognition::workspace::visual_context_graph::source_identity_cue_can_name(o,r)&&r["sourceFacts"].as_array().is_some_and(|x|!x.is_empty()&&x.iter().all(|v|reference_valid(live,v,docs)))&&r["authority"].as_str().is_some_and(|a|!a.contains("hypothesis")&&!a.contains("candidate")&&!a.contains("conditional")&&!a.contains("model"))).collect::<Vec<_>>();
 let unique=names.iter().filter_map(|r|r["text"].as_str()).collect::<BTreeSet<_>>();
 let region=scene["occurrences"].as_object().and_then(|m|m.keys().position(|k|k==id)).map(|n|n+1).unwrap_or(0);
 let region_text=match s.language.as_str(){"fr"=>format!("région source {region}"),"de"=>format!("Quellregion {region}"),"ja"=>format!("資料領域 {region}"),_=>format!("source region {region}")};
 // Distinct source occurrences stay distinct even if their visible labels
 // are identical. These ordinals are source-local, not physical identity.
 if unique.len()==1{for r in &names{extra.extend(r["sourceFacts"].as_array().into_iter().flatten().cloned());}format!("{} ({region_text})",unique.first().unwrap())}else{region_text}
}
fn binding_text(s:&Interaction,scene:&Value,live:&Live,docs:&Docs,b:&Binding,extra:&mut Vec<Value>)->String{
 b.variables.iter().map(|(name,v)|{let value=source_value(s,scene,live,docs,v,extra);if b.variables.len()==1{value}else{format!("{name}: {value}")}}).collect::<Vec<_>>().join(", ")
}
fn ground_status(supported:bool,opposed:bool,unresolved:bool)->&'static str{match(supported,opposed,unresolved){(true,true,_)=>"conditional-source-conflict",(true,false,false)=>"conditionally-source-supported",(false,true,false)=>"conditionally-source-opposed",_=>"source-evidence-unresolved"}}
fn localized_status(lang:&str,status:&str)->&'static str{match(lang,status){
 ("fr","conditionally-source-supported")=>"la source étaye la proposition",("fr","conditionally-source-opposed")=>"la source étaye la proposition contraire",("fr","conditional-source-conflict")=>"les éléments de la source se contredisent",("fr",_)=>"la source ne permet pas de trancher",
 ("de","conditionally-source-supported")=>"die Quelle stützt die Aussage",("de","conditionally-source-opposed")=>"die Quelle stützt die Gegenaussage",("de","conditional-source-conflict")=>"die Quellenbelege widersprechen sich",("de",_)=>"die Quelle lässt keine Entscheidung zu",
 ("ja","conditionally-source-supported")=>"資料はその命題を支持する",("ja","conditionally-source-opposed")=>"資料は反対の命題を支持する",("ja","conditional-source-conflict")=>"資料内の根拠が対立する",("ja",_)=>"資料だけでは判定できない",
 (_,"conditionally-source-supported")=>"the source supports the proposition",(_,"conditionally-source-opposed")=>"the source supports the contrary proposition",(_,"conditional-source-conflict")=>"the source evidence conflicts",(_,_)=>"the source does not establish a conclusion"}}
fn body(s:&Interaction,q:&Value,worlds:&[Value],variables:&BTreeSet<String>)->Option<String>{
 let lang=s.language.as_str();let count=q["act"]=="count-query";let mut alternatives=BTreeSet::<String>::new();let mut any=false;
 for w in worlds{let status=w["actualConditionalSourceOutcome"].as_str()?;let labels=w["actualSupportedBindingSurfaces"].as_array()?.iter().filter_map(Value::as_str).collect::<Vec<_>>();
  let conflicts=w["actualContestedBindingSurfaces"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();let phrase=if variables.is_empty(){any|=status!="source-evidence-unresolved";localized_status(lang,status).to_owned()}else if count{let n=w["actualConditionallySupportedDistinctBindingCount"].as_u64()?;any|=n>0||!conflicts.is_empty();match lang{"fr"=>format!("{n} correspondance(s) étayée(s) dans cette interprétation"),"de"=>format!("{n} gestützte Zuordnung(en) in dieser Deutung"),"ja"=>format!("この資料解釈で根拠のある一致は{n}件"),_=>format!("{n} supported match(es) in this interpretation")}}else if !labels.is_empty(){any=true;labels.join("; ")}else{any|=!conflicts.is_empty();localized_status(lang,status).to_owned()};
  let phrase=if !conflicts.is_empty(){format!("{phrase}; {}: {}",match lang{"fr"=>"correspondances contestées","de"=>"strittige Zuordnungen","ja"=>"根拠が対立する対応",_=>"contested matches"},conflicts.join("; "))}else{phrase};
  let unresolved=w["actualUnresolvedOrContestedBindingCount"].as_u64().unwrap_or(0)>0;let phrase=if unresolved&&!variables.is_empty(){format!("{phrase} ({})",match lang{"fr"=>"d’autres possibilités restent ouvertes","de"=>"weitere Möglichkeiten bleiben offen","ja"=>"他の可能性は未確定",_=>"other possibilities remain unresolved"})}else{phrase};alternatives.insert(phrase);
 }
 if !any||alternatives.is_empty(){return None;}let all=alternatives.into_iter().collect::<Vec<_>>();let separator=match lang{"fr"=>" / ","de"=>" / ","ja"=>"／",_=>" / "};let values=all.join(separator);
 let mut result=match(lang,all.len()>1){("fr",true)=>format!("Les interprétations de la source donnent ces possibilités : {values}. Leur vérité indépendante reste non établie."),("fr",false)=>format!("D’après les sources examinées, {values}. Cela reste une conclusion conditionnelle à ces sources."),("de",true)=>format!("Die Quellendeutungen ergeben diese Möglichkeiten: {values}. Ihre unabhängige Wahrheit bleibt ungeklärt."),("de",false)=>format!("Nach den geprüften Quellen: {values}. Das ist eine quellenbedingte Schlussfolgerung."),("ja",true)=>format!("資料の解釈によって結果が異なります：{values}。独立した事実としては未確定です。"),("ja",false)=>format!("確認した資料では、{values}。これは資料に基づく条件付きの結論です。"),(_,true)=>format!("The reviewed interpretations give these alternatives: {values}. Their independent real-world truth is not established."),(_,false)=>format!("From the reviewed source: {values}. This remains conditional on that source.")};
 if count{result.push_str(match lang{"fr"=>" Ce décompte concerne les correspondances étayées dans la source, pas une population physique exhaustive.","de"=>" Gezählt werden gestützte Zuordnungen in der Quelle, nicht eine vollständige physische Population.","ja"=>" これは資料内の根拠のある対応数であり、現実の全数ではありません。",_=>" This counts supported source bindings, not an exhaustive physical population."});}
 Some(result)
}
/// Return actual source proof and complete represented world results, not
/// an isolated matching atom. No other goal or task engine consumes these
/// as prerequisites or actions.
pub(super) fn evaluate(s:&Interaction,live:&Live,docs:&Docs,scene:&Value,rows:Vec<Value>,mut prior:Vec<Value>,names:&Names,worlds:&[String],candidates:&BTreeMap<(String,usize),Vec<Candidate>>,proof_index:&BTreeMap<String,&Candidate>,inventory_complete:bool,displayed:&BTreeSet<String>,work:&mut u64,memory:u64,grant:&Value,c:&AtomicBool,answer:&str)->Result<(Vec<Need>,Vec<Value>,usize),String>{
 let mut needs=vec![];let mut deferred=0usize;let mut remaining=rows.len().max(1)as u64;
 for inquiry in rows{stop(c)?;let mut local=*work/remaining;remaining=remaining.saturating_sub(1).max(1);let before=local;if local==0{deferred+=1;continue;}
  let Some(id)=inquiry["identity"].as_str()else{continue;};let Some(source)=inquiry["originalSource"].as_str()else{continue;};let q=&inquiry["actualOriginalRetainedQuery"];let atoms=query_atoms(&inquiry);
  if !atoms.iter().any(|a|candidates.contains_key(&(a.predicate.clone(),a.arguments.len()))){continue;}
  let open=variables(&atoms);if q["act"]=="count-query"&&open.is_empty(){continue;}
  let conditions=atoms.iter().map(|a|Condition{atom:a.clone(),kind:"read-only-question-occurrence".into(),identity:hash(&json!([a,"read-only-question-occurrence"]))}).collect::<Vec<_>>();
  let mut complete=inventory_complete;let mut world_rows=vec![];let mut use_proofs=BTreeSet::<String>::new();let mut exact_refs=vec![];let mut roots=strings(&inquiry["sourceRoots"]);roots.insert(source.into());let mut world_left=worlds.len()as u64;
  let quantified=q["act"]=="scoped-quantified-query";
  if quantified{
   // Do not feed the flattened dependency atoms into a conjunctive
   // question. Each exact original normalized quantifier keeps its own
   // variable binding, restriction, signed conclusion and outer negation.
   let Some(projected)=quantified_scene::evaluate(s,live,docs,scene,q,names,worlds,candidates,proof_index,&mut local,memory,c)?else{deferred+=1;*work=work.saturating_sub(before.saturating_sub(local));continue;};
   complete&=projected.complete;world_rows=projected.worlds;use_proofs=projected.proof_ids;exact_refs=projected.refs;roots.extend(projected.roots);
  }else{
  for world in worlds{stop(c)?;let mut allowance=local/world_left.max(1);world_left=world_left.saturating_sub(1);let start=allowance;let (states,finished)=analyze_world(scene,names,&conditions,world,candidates,&mut allowance,memory/(worlds.len().max(1)as u64),c)?;local=local.saturating_sub(start.saturating_sub(allowance));complete&=finished;
   let mut supported=BTreeMap::<String,Value>::new();let mut opposed=BTreeMap::<String,Value>::new();let mut conflicted=BTreeMap::<String,Value>::new();let mut conflict_surfaces=BTreeSet::<String>::new();let mut surfaces=BTreeSet::<String>::new();let mut unresolved=0usize;let mut contested=false;let mut state_rows=vec![];
   for state in states{stop(c)?;if state.checks.len()!=conditions.len(){complete=false;continue;}let filter=exclusion(scene,names,q,&state.binding,world);if filter==Exclusion::Excluded{continue;}
    let coherent=state.checks.iter().all(|c|!c.support.is_empty()&&c.oppose.is_empty()&&!c.contested);let contrary=state.checks.iter().any(|c|!c.oppose.is_empty()||c.contested);let conflict=state.checks.iter().any(|c|!c.support.is_empty()&&(!c.oppose.is_empty()||c.contested));let bound=open.iter().all(|name|state.binding.variables.contains_key(name));let resolved=filter==Exclusion::Clear&&bound;
    let bindings=json!(state.binding.variables);let state_pin=hash(&json!([bindings,state.binding.references]));let status=if conflict&&resolved{contested=true;"conditional-source-conflict"}else if coherent&&resolved{"conditionally-source-supported"}else if contrary&&resolved{"conditionally-source-opposed"}else{"source-evidence-unresolved"};
    if coherent&&resolved{supported.insert(bindings.to_string(),bindings.clone());if !open.is_empty(){surfaces.insert(binding_text(s,scene,live,docs,&state.binding,&mut exact_refs));}}
    if contrary&&resolved{opposed.insert(bindings.to_string(),bindings.clone());}if conflict&&resolved{conflicted.insert(bindings.to_string(),bindings.clone());if !open.is_empty(){conflict_surfaces.insert(binding_text(s,scene,live,docs,&state.binding,&mut exact_refs));}}
    if !resolved||(!coherent&&!contrary)||conflict{unresolved+=1;}
    let mut checks=vec![];for (condition,check)in conditions.iter().zip(&state.checks){let mut ids=vec![];for key in check.support.iter().chain(&check.oppose){if let Some(p)=proof_index.get(key){use_proofs.insert(key.clone());roots.extend(p.roots.iter().cloned());exact_refs.extend(p.refs.iter().cloned());ids.push(key.clone());}}checks.push(json!({"actualOriginalQueryAtom":condition.atom,"actualSignedSourceConditionState":check.state(),"actualExactConditionalSourceProofIds":ids,"actualPositiveSourceProofs":check.support,"actualContrarySourceProofs":check.oppose}));}
    for key in &state.binding.role_witnesses{if let Some(refs)=names.proof_refs.get(key){exact_refs.extend(refs.iter().cloned());}}
    state_rows.push(json!({"actualSourceBindingIdentity":state_pin,"actualCommonNativeVariableBindings":bindings,"actualCommonSourceRoleBindings":state.binding.references,"actualSourceRoleWitnesses":state.binding.role_witnesses,"actualOriginalQueryConditionAssessments":checks,"actualSourceScopedBindingOutcome":status,"actualExplicitExclusionUnresolved":filter==Exclusion::Unresolved,"actualBindingNotPhysicalIdentity":true}));
   }
   let status=if contested||supported.keys().any(|key|opposed.contains_key(key)){"conditional-source-conflict"}else if !open.is_empty()&&!supported.is_empty(){"conditionally-source-supported"}else if !open.is_empty(){"source-evidence-unresolved"}else{ground_status(!supported.is_empty(),!opposed.is_empty(),unresolved>0)};world_rows.push(json!({"actualSourceWorldIdentity":world,"actualAllOriginalConjunctsEvaluated":finished,"actualConditionalSourceOutcome":status,"actualConditionallySupportedDistinctBindingCount":supported.len(),"actualSupportedBindings":supported.into_values().collect::<Vec<_>>(),"actualOpposedBindings":opposed.into_values().collect::<Vec<_>>(),"actualContestedBindings":conflicted.into_values().collect::<Vec<_>>(),"actualContestedBindingSurfaces":conflict_surfaces,"actualSupportedBindingSurfaces":surfaces,"actualUnresolvedOrContestedBindingCount":unresolved,"actualJointSourceBindingProofs":state_rows,"absenceIsFalse":false}));
  }
  }
  *work=work.saturating_sub(before.saturating_sub(local));
  exact_refs.sort_by_key(hash);exact_refs.dedup();for r in &exact_refs{if let Some(root)=r["sourceRoot"].as_str(){roots.insert(root.to_owned());}}
  if !complete||world_rows.len()!=worlds.len(){deferred+=1;continue;}if exact_refs.is_empty()||!roots.is_subset(&live.roots)||!exact_refs.iter().all(|r|reference_valid(live,r,docs)){continue;}
  let surface=if quantified{quantified_scene::body(s,&world_rows)}else{body(s,q,&world_rows,&open)};let Some(body)=surface else{continue;};let original=inquiry["originalText"].as_str().unwrap_or("");let text=match s.language.as_str(){"fr"=>format!("Pour votre question précédente (« {original} ») : {body}"),"de"=>format!("Zu deiner früheren Frage („{original}“): {body}"),"ja"=>format!("以前の質問「{original}」について：{body}"),_=>format!("For your earlier question, “{original}”: {body}")};
  let material=world_rows.iter().map(|r|if quantified{r["actualMaterialSourceQuantifierOutcome"].to_string()}else{json!([r["actualConditionalSourceOutcome"],r["actualSupportedBindingSurfaces"],r["actualContestedBindingSurfaces"],r["actualConditionallySupportedDistinctBindingCount"],r["actualUnresolvedOrContestedBindingCount"].as_u64().unwrap_or(0)>0]).to_string()}).collect::<BTreeSet<_>>();
  let semantic_signature=hash(&json!([q["act"],material]));
  let key=need_key("native-continuing-inquiry-source-evidence",id,&json!([semantic_signature]));
  let proof_rows=use_proofs.iter().filter_map(|key|proof_index.get(key).map(|p|json!({"actualConditionalSourceProofIdentity":key,"actualConditionalSourceAtom":p.atom,"actualConditionalSourceWorld":p.world,"actualExactSourceProofQualification":p.qualification,"actualOriginalSourceRoots":p.roots,"actualOriginalSourceFactReferences":p.refs,"actualOpposingSourceEvidenceRetained":p.contested}))).collect::<Vec<_>>();
  let record=json!({"actualOriginalInquiryIdentity":id,"actualOriginalInquirySource":source,"actualOriginalInquiryLease":inquiry["actualLiveInquiryLease"],"actualOriginalInquiryTextSha256":inquiry["originalTextSha256"],"actualOriginalInquiryQueryDigest":scope(&inquiry),"actualOriginalInquiryProjection":q,"actualOriginalInquiryNotDesiredGoal":true,"actualOriginalVariables":open,"actualAllRepresentedSourceWorldsEvaluated":true,"actualOriginalScopeNotFlattened":true,"actualOriginalQuantifiedReadingsPreserved":quantified,"actualConditionalSourceWorldAnswers":world_rows,"actualConditionalProofWitnesses":proof_rows,"actualOriginalSourceRoots":roots,"actualOriginalSourceFactReferences":exact_refs,"actualConditionalSourceAnswerNotWorldTruth":true,"actualSourceCountNotExhaustivePhysicalPopulation":true,"actualSourceInterpretationsNotExhaustive":true,"actualMaterialSourceAnswerSignature":semantic_signature,"actualInitiativeIdentity":key,"actualExactGroundedPresentationTextSha256":exact_hash(&text),"absenceIsFalse":false,"externalEffectsAuthorized":false});
  if crate::cognition::engineering::resident_bytes(&record)?.saturating_mul(2)>memory{deferred+=1;continue;}
  let previous=prior.iter().find(|r|r["actualOriginalInquiryIdentity"]==id);let changed=previous.is_none_or(|r|r["actualMaterialSourceAnswerSignature"]!=semantic_signature);
  if (changed||!displayed.contains(&key))&&!answer.contains(&text){let mut proposal_roots=roots.clone();proposal_roots.insert(s.source.clone());needs.push(Need{key,source:source.into(),text,kind:"native-continuing-inquiry-source-evidence".into(),roots:proposal_roots,refs:exact_refs.iter().filter(|r|live.valid_ref(r)).cloned().collect(),score:13});}
  prior.retain(|r|r["actualOriginalInquiryIdentity"]!=id);prior.push(record);
 }
 let reserve=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/32;
 while !prior.is_empty()&&crate::cognition::engineering::resident_bytes(&json!(prior))?.saturating_mul(2)>reserve{prior.remove(0);deferred+=1;}
 Ok((needs,prior,deferred))
}
