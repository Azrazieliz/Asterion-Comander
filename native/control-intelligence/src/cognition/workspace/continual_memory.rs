//! Durable common source-backed experience index. Native semantic objects,
//! perception, executable competencies and actual Work qualifications are
//! distinct observations about the same typed relation/mechanism space.
//! This is an index over real stores, never a second fact or authority store.
use super::*;
const KEY:&str="sourceUnifiedContinualExperience";
const SCHEMA:&str="asterion.control.source-unified-continual-experience/1";
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn seal(b:Value)->Value{json!({"digest":hash(&b),"body":b})}
fn sealed(v:&Value)->bool{v["digest"].as_str()==Some(hash(&v["body"]).as_str())}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).filter(|s|!s.is_empty()).map(str::to_owned).collect()}
fn pins(v:&Value)->BTreeSet<String>{strings(v).into_iter().filter(|s|hex(s)).collect()}
fn variable(v:&Value)->Option<&str>{v.as_object().filter(|o|o.len()==1).and_then(|o|o.get("var")).and_then(Value::as_str)}
fn shape(v:&Value,slots:&mut BTreeMap<String,usize>,depth:usize,remaining:&mut usize)->Value{
 if depth>8||*remaining==0{return json!({"kind":"unresolved"});}*remaining-=1;
 if variable(v).is_some()||!v.is_array()&&!v.is_object(){let id=if let Some(var)=variable(v){format!("var:{var}")}else{format!("constant:{}",hash(v))};let next=slots.len();let slot=*slots.entry(id).or_insert(next);return json!({"kind":if variable(v).is_some(){"variable"}else{match v{Value::String(_)=>"string",Value::Bool(_)=>"boolean",Value::Number(n)if n.is_i64()||n.is_u64()=>"integer",Value::Number(_)=>"number",_=>"null"}},"equalityRole":slot});}
 if let Some(a)=v.as_array(){return json!({"kind":"collection","children":a.iter().take(24).map(|x|shape(x,slots,depth+1,remaining)).collect::<Vec<_>>(),"extentComplete":a.len()<=24});}
 let mut fields=v.as_object().into_iter().flatten().take(24).map(|(_,x)|shape(x,slots,depth+1,remaining)).collect::<Vec<_>>();fields.sort_by_key(Value::to_string);json!({"kind":"record","fields":fields,"extentComplete":v.as_object().is_some_and(|o|o.len()<=24)})
}
fn atom(a:&Atom,slots:&mut BTreeMap<String,usize>)->Value{let mut remaining=256;json!({"predicate":a.predicate,"argumentRoles":a.arguments.iter().take(64).map(|x|shape(x,slots,0,&mut remaining)).collect::<Vec<_>>(),"negative":a.negative,"extentComplete":remaining>0&&a.arguments.len()<=64})}
fn positive_schema(mut a:Value)->Value{if a.is_object(){a["negative"]=json!(false);}a}
fn witness(family:&Value,artifact:&str,role:&Value,source:&BTreeSet<String>,content:&BTreeSet<String>,evidence:&Value,state:&str,actual_qualification:bool,kind:&str)->Option<Value>{
 if source.is_empty()||artifact.is_empty(){return None;}let family_key=hash(family);let identity=hash(&json!([kind,artifact,evidence.get("actualComparisonDigest").or_else(||evidence.get("nativeOutcomeDigest")).unwrap_or(evidence)]));Some(json!({"experienceId":identity,"familyDigest":family_key,"typedFamily":family,"artifactIdentity":artifact,"typedRole":role,"sourceDependencies":source,"originalEvidenceContentPins":content,"originalEvidenceReceipt":evidence,"epistemicState":state,"independentQualificationEstablished":actual_qualification,"kind":kind,"historicalValuesRetained":false,"externalEffectsAuthorized":false}))
}
fn insert(map:&mut BTreeMap<String,Value>,row:Option<Value>){if let Some(x)=row{if x.to_string().len()<=16*1024{if let Some(id)=x["experienceId"].as_str(){map.insert(id.into(),x);}}}}
fn semantic_objects(s:&Interaction,out:&mut BTreeMap<String,Value>,extent:usize){
 // Every source-attributed fact is indexed by role topology without values.
 // A negative fact is NOT a counterexample to an anonymous role's existence.
 for f in s.knowledge.bases.iter().rev().take(extent){let role=atom(&f.atom,&mut BTreeMap::new());let family=json!({"kind":"semantic-relation","role":positive_schema(role.clone())});let state=match f.epistemic{Epistemic::Observed=>"source-observed",Epistemic::Trusted=>"source-attributed-trusted",Epistemic::Acquired=>"native-acquired-claim",Epistemic::Hypothesis=>"hypothesis",Epistemic::Assumption=>"assumption",Epistemic::Inferred=>"inferred"};
  let roots=f.sources.iter().cloned().collect::<BTreeSet<_>>();insert(out,witness(&family,&f.id,&role,&roots,&BTreeSet::new(),&json!({"nativeFactId":f.id,"nativeValidity":f.valid}),state,false,"native-fact-reference"));}
 for r in s.knowledge.rules.iter().rev().take(extent/2){let mut slots=BTreeMap::new();let premises=r.premises.iter().map(|a|atom(a,&mut slots)).collect::<Vec<_>>();let conclusion=atom(&r.conclusion,&mut slots);let family=json!({"kind":"native-relation-computation","premises":premises,"conclusion":conclusion});let roots=r.sources.iter().cloned().collect::<BTreeSet<_>>();insert(out,witness(&family,&r.id,&family,&roots,&BTreeSet::new(),&json!({"nativeRuleId":r.id}),if r.epistemic.conditional(){"conditional-native-rule"}else{"native-rule-with-exact-existing-source-scope"},false,"native-rule-reference"));}
}
fn acquisition_outcome(out:&mut BTreeMap<String,Value>,r:&Value,qualification:&str){
 if !sealed(r){return;}let b=&r["body"];if b["schema"]!="asterion.control.unified-native-experience-outcome/1"||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||b["actualEvaluationEstablished"]!=true{return;}
 let Some(id)=b["mechanismArtifactDigest"].as_str().filter(|s|hex(s))else{return;};let fit=pins(&b["originalConstructionSourcePins"]);let held=pins(&b["originalIndependentSourcePins"]);if fit.is_empty()||held.is_empty()||!fit.is_disjoint(&held){return;}
 let(actual_pass,actual_fail)=(b["independentActualBehaviorPassed"]==true,b["independentActualBehaviorFailed"]==true);if actual_pass==actual_fail{return;}
 let family=json!({"kind":"native-executable-competence","inputRoles":b["anonymousInputRoles"],"outputRole":b["anonymousOutputRole"]});let roots=strings(&b["sourceDependencies"]);let evidence=json!({"nativeOutcomeDigest":r["digest"],"actualAssessmentDigest":b["actualNativeAssessmentDigest"],"actualFrozenAssessmentEvidenceDigest":b["actualFrozenAssessmentEvidenceDigest"],"constructionContentPins":fit,"independentHeldContentPins":held,"actualIndependentIncumbentCompetitionDigest":b["actualIndependentIncumbentCompetitionDigest"],"recoverablePredecessorArtifactDigest":b["recoverablePredecessorArtifactDigest"],"originalAdmission":qualification});
 let all=fit.union(&held).cloned().collect();insert(out,witness(&family,id,&family,&roots,&all,&evidence,if actual_pass{"independent-native-success"}else{"independent-native-counterexample"},true,"native-executable-outcome"));
}
fn existing_experience(s:&Interaction,out:&mut BTreeMap<String,Value>){
 for p in s.discourse["sourceRelationalPrincipleCredibility"].as_array().into_iter().flatten(){if !sealed(p){continue;}let b=&p["body"];if b["externalEffectsAuthorized"]!=false||b["historicalValuesRetained"]!=false{continue;}let roots=strings(&b["sourceDependencies"]);match b["schema"].as_str(){
  Some("asterion.control.unified-native-experience-outcome/1")=>acquisition_outcome(out,p,"retained-native-source-assessment"),
  Some("asterion.control.actual-current-principle-credibility-witness/1")=>{let Some(id)=b["ruleDigest"].as_str()else{continue;};let family=json!({"kind":"native-acquired-concept","ruleDigest":id});let content=pins(&b["currentIndependentWitnessPins"]);let state=b["state"].as_str().unwrap_or("");if !matches!(state,"supported-on-current-observations"|"contradicted-on-current-observations"){continue;}insert(out,witness(&family,id,&family,&roots,&content,&json!({"actualOriginalConceptWitnessDigest":p["digest"],"actualSourceScopeDigest":b["currentSourceScopeDigest"]}),state,false,"native-concept-observation"));},
  Some("asterion.control.accepted-native-meaning-experience-projection/1")=>{let mut content=BTreeSet::new();for row in b["actualOriginalSourcePins"].as_array().into_iter().flatten(){if let Some(v)=row["sourceSha256"].as_str().filter(|s|hex(s)){content.insert(v.into());}}for role in b["actualMeaningRoleNodes"].as_array().into_iter().flatten(){let family=json!({"kind":"semantic-role-requirement","logicalRole":role["logicalRole"],"typedArguments":role["anonymousTypedArgumentRoles"],"requiredOutcomeShape":role["requiredOutcomeShape"]});let Some(id)=p["digest"].as_str()else{continue;};insert(out,witness(&family,id,&family,&roots,&content,&json!({"originalMeaningProjectionDigest":p["digest"],"meaningExpressionId":role["meaningExpressionId"],"logicalRole":role["logicalRole"]}),"unresolved-or-desired-role",false,"native-meaning-obligation"));}},
  Some("asterion.control.actual-native-unfulfilled-competence-observation/1")=>{let content=pins(&b["originalIndependentSourcePins"]);for r in b["actualUnfulfilledTypedRoles"].as_array().into_iter().flatten(){let Some(id)=p["digest"].as_str()else{continue;};let family=json!({"kind":"semantic-role-requirement","logicalRole":r["unfulfilledObjectiveRole"]["actualPredicateSymbol"],"typedArguments":r["unfulfilledObjectiveRole"]["typedArgumentRoles"],"requiredOutcomeShape":r["requiredObservationOrCompetenceOutcomeShape"]});insert(out,witness(&family,id,&family,&roots,&content,&json!({"actualPlanningGapWitnessDigest":p["digest"],"actualSearchGapDigest":b["actualNativeSearchGapDigest"],"role":r["unfulfilledObjectiveRole"]}),"hypothetical-search-gap-not-world-counterexample",false,"native-causal-obligation"));}},_=>{}
 }}
 for r in s.project_competence_catalog["descriptors"].as_array().into_iter().flatten(){let Some(id)=r["sourceWorkIdentity"]["artifactDigest"].as_str().filter(|s|hex(s))else{continue;};if !["capsulePins","methodPins"].into_iter().any(|key|s.project_competence_catalog[key].as_array().into_iter().flatten().any(|p|p["artifactDigest"]==id&&p["originResultPin"].as_str().is_some_and(hex))){continue;}acquisition_outcome(out,&r["unifiedExperienceOutcome"],"host-current-reviewed-project-competence");let roots=strings(&r["sourceWorkIdentity"]["sourceDependencies"]);let family=json!({"kind":"host-reviewed-reusable-interface","externalInputShapeDigest":hash(&r["externalInputShape"]),"outputShapeDigest":hash(&r["outputShape"]),"actualPortablePureExecution":r["portablePureExecution"]==true});let content=pins(&r["sourceWorkIdentity"]["originalSourceContentPins"]);insert(out,witness(&family,id,&family,&roots,&content,&json!({"actualOriginTaskId":r["sourceWorkIdentity"]["originTaskId"],"actualOriginalResultPin":r["sourceWorkIdentity"]["originResultPin"],"hostRecoverablePredecessorRecord":r["sourceWorkIdentity"]["recoverablePredecessorRecord"]}),"host-reviewed-interface-not-current-outcome",false,"host-current-reviewed-interface"));}
 // This is a bounded measured comparison, not broad aesthetics or proof.
 for r in s.discourse["sourceVisualMechanismCompetence"].as_array().into_iter().flatten(){if !sealed(r)||r["body"]["sourceFactsOrHistoricalContentRetained"]!=false||r["body"]["externalEffectsAuthorized"]!=false{continue;}let b=&r["body"];let family=json!({"kind":"source-perception-measured-procedure","nativeFamily":b["family"],"typedScope":b["scope"]});for key in ["incumbent","challenger","recoverablePredecessor"]{for a in b[key]["comparisons"].as_array().into_iter().flatten(){if a["fullDistinctMatchedRasterScope"]!=true||a["independentSourceCoverageAndRasterObligationsPreserved"]!=true||a["measuredResourceComparisonOnly"]!=true{continue;}let roots=strings(&a["sourceDependencies"]);let mut content=pins(&a["independentComparisonProjectionDigests"]);if let Some(v)=a["sourceCopyPin"].as_str().filter(|s|hex(s)){content.insert(v.into());}let id=hash(&json!([family,a["candidateColumnCount"]]));insert(out,witness(&family,&id,&family,&roots,&content,&json!({"actualComparisonDigest":hash(a),"retainedProfileDigest":r["digest"],"actualComparisonReceiptState":key}),"independent-measured-resource-comparison",false,"native-perception-comparison"));}}}
}
fn valid_memory(v:&Value)->bool{sealed(v)&&v["body"]["schema"]==SCHEMA&&v["body"]["historicalValuesRetained"]==false&&v["body"]["externalEffectsAuthorized"]==false}
fn admissible_row(r:&Value)->bool{r["historicalValuesRetained"]==false&&r["externalEffectsAuthorized"]==false&&r["experienceId"].as_str().is_some_and(hex)&&r["familyDigest"].as_str()==Some(hash(&r["typedFamily"]).as_str())&&!strings(&r["sourceDependencies"]).is_empty()}
fn historical_row(r:&Value)->bool{matches!(r["kind"].as_str(),Some("native-executable-outcome"|"native-concept-observation"|"native-perception-comparison"))}
fn live_set(s:&Interaction)->BTreeSet<String>{s.project_competence_catalog["capsulePins"].as_array().into_iter().flatten().filter_map(|a|a["artifactDigest"].as_str()).chain(s.discourse["nativeComputationSkillCatalog"].as_object().into_iter().flatten().filter_map(|(_,a)|a["digest"].as_str())).map(str::to_owned).collect()}
fn build(rows:Vec<Value>,live:&BTreeSet<String>,truncated:bool)->Value{
 let mut families=BTreeMap::<String,Vec<&Value>>::new();for row in &rows{if let Some(id)=row["familyDigest"].as_str(){families.entry(id.into()).or_default().push(row);}}
 let mut profiles=Vec::new();for(id,rs)in families{
  let mut candidates=BTreeMap::<String,Vec<&Value>>::new();for r in &rs{if let Some(a)=r["artifactIdentity"].as_str(){candidates.entry(a.into()).or_default().push(r);}}
  let mut summaries=Vec::new();for(artifact,ws)in candidates{let mut roots=BTreeSet::new();let mut held=BTreeSet::new();let mut positive=0usize;let mut negative=0usize;let mut independent=Vec::new();let mut predecessor=Value::Null;
   for w in &ws{if w["kind"]!="native-executable-outcome"||w["independentQualificationEstablished"]!=true{continue;}let e=&w["originalEvidenceReceipt"];let fit=pins(&e["constructionContentPins"]);let fresh=pins(&e["independentHeldContentPins"]);
    if fit.is_empty()||fresh.is_empty()||!fit.is_disjoint(&fresh)||!held.is_disjoint(&fresh)||!roots.is_disjoint(&fresh)||!held.is_disjoint(&fit){continue;}roots.extend(fit);held.extend(fresh);independent.push(w["experienceId"].clone());if w["epistemicState"]=="independent-native-success"{positive+=1;
      let e=&w["originalEvidenceReceipt"];if e["actualIndependentIncumbentCompetitionDigest"].as_str().is_some_and(hex)&&e["recoverablePredecessorArtifactDigest"].as_str().is_some_and(hex){predecessor=json!({"artifactDigest":e["recoverablePredecessorArtifactDigest"],"actualComparisonDigest":e["actualIndependentIncumbentCompetitionDigest"],"currentHostActivationRequired":true});}
    }else if w["epistemicState"]=="independent-native-counterexample"{negative+=1;}}
   summaries.push(json!({"artifactIdentity":artifact,"actualCurrentExecutableAvailable":live.contains(&artifact),"independentSourceQualificationSuccessCount":positive,"independentSourceQualificationCounterexampleCount":negative,"independentEvaluationWitnessIds":independent,"recoverablePredecessor":predecessor,"allSourceObservationWitnessIds":ws.iter().map(|w|&w["experienceId"]).collect::<Vec<_>>(),"currentContextOutcomeEstablished":false}));
  }
  // Exact differential comparison, not pooled scores on different
  // tasks, establishes replacement. Compatible but incomparable artifacts
  // remain alternatives for new source assessment.
  let challenger=summaries.iter().filter(|x|x["actualCurrentExecutableAvailable"]==true&&x["independentSourceQualificationSuccessCount"].as_u64().unwrap_or(0)>0&&x["independentSourceQualificationCounterexampleCount"]==0&&x["recoverablePredecessor"].is_object()).collect::<Vec<_>>();
  let replacement=if challenger.len()==1{json!({"actualRetainedCandidateArtifact":challenger[0]["artifactIdentity"],"recoverablePredecessor":challenger[0]["recoverablePredecessor"],"actualIndependentComparisonRequiredForNewContext":true})}else{Value::Null};
  profiles.push(json!({"familyDigest":id,"typedFamily":rs[0]["typedFamily"],"competingMechanismsAndSourceClaims":summaries,"sourceQualifiedReplacementBasis":replacement,"sourceClaimsWithSameAnonymousShapeAreNotIdenticalFacts":true,"independentCurrentKnowledgeTruthEstablished":false}));
 }
 let roots=rows.iter().flat_map(|r|strings(&r["sourceDependencies"])).collect::<BTreeSet<_>>();
 seal(json!({"schema":SCHEMA,"witnesses":rows,"families":profiles,"sourceDependencies":roots,"boundedExtentIncomplete":truncated,"historicalValuesRetained":false,"actualCurrentWorldTruthEstablished":false,"activationAuthorized":false,"externalEffectsAuthorized":false}))
}
/// Consolidate only on a terminal native observation, reusing actual
/// retained evidence. Knowledge and rule references are rebuilt from the
/// live canonical ReasonState so a source revision cannot retain stale
/// semantic facts. Prior assessed outcomes are independent evidence only.
pub(super) fn observe(s:&mut Interaction,budget:u64,c:&AtomicBool){
 if budget<128||c.load(Ordering::Acquire){return;}let extent=(budget as usize/4).clamp(32,384);
 let mut rows=BTreeMap::new();if valid_memory(&s.discourse[KEY]){for r in s.discourse[KEY]["body"]["witnesses"].as_array().into_iter().flatten(){if admissible_row(r)&&historical_row(r){rows.insert(r["experienceId"].as_str().unwrap_or("").into(),r.clone());}}}
 semantic_objects(s,&mut rows,extent);if c.load(Ordering::Acquire){return;}existing_experience(s,&mut rows);
 let mut too_many=rows.len()>768||s.knowledge.bases.len()>extent||s.knowledge.rules.len()>extent/2;let mut values=rows.into_values().collect::<Vec<_>>();
 // Preserve qualified outcomes and still-open competence gaps before a
 // redundant structural observation index. No unsupported score promotes
 // a mechanism or rewrites canonical facts.
 values.sort_by_key(|r|(r["independentQualificationEstablished"]!=true,!matches!(r["kind"].as_str(),Some("native-causal-obligation"|"native-meaning-obligation")),!historical_row(r),r["experienceId"].to_string()));if values.len()>768{values.truncate(768);}
 let mut bytes=0usize;values.retain(|r|{let n=r.to_string().len();if bytes+n>256*1024{too_many=true;false}else{bytes+=n;true}});let live=live_set(s);let mut value=build(values.clone(),&live,too_many);while value.to_string().len()>1024*1024&&values.len()>1{values.truncate(values.len()/2);value=build(values.clone(),&live,true);}
if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[KEY]=value;
}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{s.discourse[KEY]["body"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str)}
pub(super) fn retract(s:&mut Interaction,removed:&BTreeSet<String>){
 if !valid_memory(&s.discourse[KEY]){return;}let old=&s.discourse[KEY]["body"];let surviving=old["witnesses"].as_array().into_iter().flatten().filter(|r|admissible_row(r)&&strings(&r["sourceDependencies"]).is_disjoint(removed)).cloned().collect::<Vec<_>>();let revised=build(surviving,&live_set(s),old["boundedExtentIncomplete"]==true);s.discourse[KEY]=revised;
}
pub(super) fn snapshot(s:&Interaction)->Value{let v=&s.discourse[KEY];if valid_memory(v){v.clone()}else{Value::Null}}
