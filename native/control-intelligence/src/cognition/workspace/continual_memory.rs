//! Durable common source-backed experience index. Native semantic objects,
//! perception, executable competencies and actual Work qualifications are
//! distinct observations about the same typed relation/mechanism space.
//! This is an index over real stores, never a second fact or authority store.
use super::*;
#[path="document_concept_proof_reuse.rs"]mod document_concept_proof_reuse;
#[path="continual_retention.rs"]mod continual_retention;
#[path="source_transferred_mechanism_retention.rs"]mod transferred_retention;
#[path="ordinary_concept_experience.rs"]mod ordinary_concept_experience;
type R<T>=Result<T,String>;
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
 if depth>120||*remaining==0{*remaining=0;return json!({"kind":"unresolved"});}*remaining-=1;
 if variable(v).is_some()||!v.is_array()&&!v.is_object(){let id=if let Some(var)=variable(v){format!("var:{var}")}else{format!("constant:{}",hash(v))};let next=slots.len();let slot=*slots.entry(id).or_insert(next);return json!({"kind":if variable(v).is_some(){"variable"}else{match v{Value::String(_)=>"string",Value::Bool(_)=>"boolean",Value::Number(n)if n.is_i64()||n.is_u64()=>"integer",Value::Number(_)=>"number",_=>"null"}},"equalityRole":slot});}
 if let Some(a)=v.as_array(){return json!({"kind":"collection","children":a.iter().map(|x|shape(x,slots,depth+1,remaining)).collect::<Vec<_>>(),"extentComplete":*remaining>0});}
 let mut fields=v.as_object().into_iter().flatten().map(|(_,x)|shape(x,slots,depth+1,remaining)).collect::<Vec<_>>();fields.sort_by_key(Value::to_string);json!({"kind":"record","fields":fields,"extentComplete":*remaining>0})
}
fn atom(a:&Atom,slots:&mut BTreeMap<String,usize>)->Value{let mut remaining=a.arguments.iter().map(|v|v.to_string().len().saturating_add(1)).sum::<usize>().saturating_add(1);json!({"predicate":a.predicate,"argumentRoles":a.arguments.iter().map(|x|shape(x,slots,0,&mut remaining)).collect::<Vec<_>>(),"negative":a.negative,"extentComplete":remaining>0})}
/// The same anonymous relation representation used by durable experience
/// witnesses supplies current recall cues. Do not retain source literal
/// values, infer truth, or turn the search projection into an action plan.
pub(super) fn typed_retrieval_projection(original:&str,linguistic:&str,model_revision:&Value,parsed:&Value)->R<Value>{
 if parsed["modelRevision"]!=*model_revision||parsed["state"]!="understood"||parsed["completeSearch"]!=true||parsed["worldFactsAsserted"]!=false{return Ok(Value::Null);}
 let Some([reading])=parsed["interpretations"].as_array().map(Vec::as_slice)else{return Ok(Value::Null);};if reading["surfaceReplayed"]!=true{return Ok(Value::Null);}let meaning=&reading["meaning"];if meaning["act"].as_str().is_none_or(str::is_empty){return Ok(Value::Null);}
 let Some(rows)=meaning["atoms"].as_array().filter(|v|!v.is_empty())else{return Ok(Value::Null);};let mut slots=BTreeMap::new();let mut roles=Vec::new();for row in rows{let Ok(a)=serde_json::from_value::<Atom>(row.clone())else{return Ok(Value::Null);};roles.push(atom(&a,&mut slots));}
 Ok(json!({"schema":"asterion.control.exact-original-value-free-retrieval-roles/1","actualOriginalObjectiveSha256":asterion_store::persistence::hash(original.as_bytes()),"actualOriginalLinguisticSha256":asterion_store::persistence::hash(linguistic.as_bytes()),"actualNativeModelRevision":model_revision,"actualVerifiedNativeCurrentSourceInterpretation":true,"actualOriginalAnonymousRelationRoles":roles,"historicalValuesRetained":false,"externalEffectsAuthorized":false,"actualRetrievalCueNotMeaningOrTruthProof":true}))
}
fn positive_schema(mut a:Value)->Value{if a.is_object(){a["negative"]=json!(false);}a}
use crate::cognition::experience_kernel::source_experience_witness as witness;
fn insert(map:&mut BTreeMap<String,Value>,row:Option<Value>){if let Some(x)=row{if let Some(id)=x["experienceId"].as_str(){if map.get(id).is_some_and(|old|old["originalEvidenceReceipt"]["originalAdmission"]=="host-current-reviewed-original-work-assessment")&&x["originalEvidenceReceipt"]["originalAdmission"]!="host-current-reviewed-original-work-assessment"{return;}map.insert(id.into(),x);}}}
fn semantic_objects(s:&Interaction,out:&mut BTreeMap<String,Value>,extent:usize)->bool{
 let roles=s.discourse["sourceRelationalPrincipleCredibility"].as_array().into_iter().flatten().filter(|p|p["body"]["originalObjectiveDigest"]==asterion_store::persistence::hash(s.text.as_bytes())).flat_map(|p|p["body"]["actualMeaningRoleNodes"].as_array().into_iter().flatten()).filter_map(|r|r["logicalRole"].as_str()).collect::<BTreeSet<_>>();
 let mut facts=s.knowledge.bases.iter().collect::<Vec<_>>();facts.sort_by_key(|f|(!roles.contains(f.atom.predicate.as_str()),!f.sources.iter().any(|r|r==&s.source),!f.atom.negative,f.id.clone()));
 let mut rules=s.knowledge.rules.iter().collect::<Vec<_>>();rules.sort_by_key(|r|(!roles.contains(r.conclusion.predicate.as_str()),!r.sources.iter().any(|p|p==&s.source),r.id.clone()));
 let incomplete=facts.len().saturating_add(rules.len())>extent;
 let rule_extent=if facts.len()<extent/2{extent-facts.len()}else{extent/2};let fact_extent=extent.saturating_sub(rule_extent.min(rules.len()));
 // Every source-attributed fact is indexed by role topology without values.
 // A negative fact is NOT a counterexample to an anonymous role's existence.
 for f in facts.into_iter().take(fact_extent){let role=atom(&f.atom,&mut BTreeMap::new());let family=json!({"kind":"semantic-relation","role":positive_schema(role.clone())});let state=match f.epistemic{Epistemic::Observed=>"source-observed",Epistemic::Trusted=>"source-attributed-trusted",Epistemic::Acquired=>"native-acquired-claim",Epistemic::Hypothesis=>"hypothesis",Epistemic::Assumption=>"assumption",Epistemic::Inferred=>"inferred"};
  let roots=f.sources.iter().cloned().collect::<BTreeSet<_>>();insert(out,witness(&family,&f.id,&role,&roots,&BTreeSet::new(),&json!({"nativeFactId":f.id,"nativeValidity":f.valid}),state,false,"native-fact-reference"));}
 for r in rules.into_iter().take(rule_extent){let mut slots=BTreeMap::new();let premises=r.premises.iter().map(|a|atom(a,&mut slots)).collect::<Vec<_>>();let conclusion=atom(&r.conclusion,&mut slots);let family=json!({"kind":"native-relation-computation","premises":premises,"conclusion":conclusion});let roots=r.sources.iter().cloned().collect::<BTreeSet<_>>();insert(out,witness(&family,&r.id,&family,&roots,&BTreeSet::new(),&json!({"nativeRuleId":r.id}),if r.epistemic.conditional(){"conditional-native-rule"}else{"native-rule-with-exact-existing-source-scope"},false,"native-rule-reference"));}
 incomplete
}
fn acquisition_outcome(out:&mut BTreeMap<String,Value>,r:&Value,qualification:&str,work_lease:Option<&str>){
 for row in crate::cognition::experience_kernel::executable_experience::outcome_witnesses(r,qualification,work_lease){insert(out,Some(row));}
}
fn principle_profile(out:&mut BTreeMap<String,Value>,p:&Value){
 if !sealed(p){return;}let b=&p["body"];let cap=&b["portablePrincipleCapsule"];let cb=&cap["body"];
 if b["schema"]!="asterion.control.retained-original-principle-study-profile/1"||b["actualNativeStudyReplayed"]!=true||b["historicalValuesRetained"]!=false||b["externalEffectsAuthorized"]!=false||!sealed(cap)||cb["schema"]!="asterion.control.portable-observed-principle-capsule/1"||cb["historicalValuesRetained"]!=false||cb["externalEffectsAuthorized"]!=false||cb["activationAuthorized"]!=false{return;}
 let Some(id)=cap["digest"].as_str().filter(|x|hex(x))else{return;};let Some(rules)=cb["rules"].as_array().filter(|a|!a.is_empty())else{return;};if rules.iter().any(|r|!sealed(r)||r["body"]["qualifiedOnObservedSourceDisjointCases"]!=true){return;}
 let roots=strings(&b["sourceDependencies"]);let mut content=BTreeSet::new();for row in b["originalSourcePins"].as_array().into_iter().flatten(){if let Some(pin)=row["sourceSha256"].as_str().filter(|x|hex(x)){content.insert(pin.into());}content.extend(pins(&row["originalIndependentWitnessSha256s"]));}
 if content.len()<3{return;}let family=json!({"kind":"native-qualified-abstract-source-principles","qualifiedRelations":rules.iter().map(|r|json!({"family":r["body"]["family"],"relation":r["body"]["relation"],"roles":r["body"]["roles"]})).collect::<Vec<_>>()});let evidence=json!({"actualOriginalPrincipleStudyDigest":b["actualSourceStudyDigest"],"actualPortablePrincipleCapsuleDigest":cap["digest"],"qualifiedPrincipleStudyProfile":p,"originalSourceDependencies":b["originalStudyTransitiveSourceDependencies"],"historicalOutcomeValuesReusable":false});
 insert(out,witness(&family,id,&family,&roots,&content,&evidence,"independently-qualified-observed-relational-principles",true,"native-qualified-observed-principle"));
}
fn existing_experience(s:&Interaction,out:&mut BTreeMap<String,Value>){
 for current in s.answers["actualOrdinarySourceOutcomeWitnesses"].as_array().into_iter().flatten().chain(std::iter::once(&s.answers["actualOrdinarySourceOutcomeWitness"])){if current["kind"]=="native-ordinary-source-procedure-observation"&&current["historicalValuesRetained"]==false&&current["externalEffectsAuthorized"]==false&&current["independentQualificationEstablished"]==false{let mut body=current.clone();let pin=body.as_object_mut().and_then(|o|o.remove("witnessDigest"));if pin.as_ref().is_some_and(|p|p==&json!(hash(&body))){insert(out,Some(current.clone()));}}}
 for p in s.discourse["sourceRelationalPrincipleProfiles"].as_array().into_iter().flatten(){principle_profile(out,p);}
 for p in s.discourse["sourceRelationalPrincipleCredibility"].as_array().into_iter().flatten(){if !sealed(p){continue;}let b=&p["body"];if b["externalEffectsAuthorized"]!=false||b["historicalValuesRetained"]!=false{continue;}let roots=strings(&b["sourceDependencies"]);match b["schema"].as_str(){
  Some("asterion.control.unified-native-experience-outcome/1")=>acquisition_outcome(out,p,"retained-native-source-assessment",None),
  Some("asterion.control.actual-current-principle-credibility-witness/1")=>{let Some(id)=b["ruleDigest"].as_str()else{continue;};let family=json!({"kind":"native-acquired-concept","ruleDigest":id});let content=pins(&b["currentIndependentWitnessPins"]);let state=b["state"].as_str().unwrap_or("");if !matches!(state,"supported-on-current-observations"|"contradicted-on-current-observations"){continue;}insert(out,witness(&family,id,&family,&roots,&content,&json!({"actualOriginalConceptWitnessDigest":p["digest"],"actualSourceScopeDigest":b["currentSourceScopeDigest"]}),state,false,"native-concept-observation"));},
  Some("asterion.control.accepted-native-meaning-experience-projection/1")=>{let mut content=BTreeSet::new();for row in b["actualOriginalSourcePins"].as_array().into_iter().flatten(){if let Some(v)=row["sourceSha256"].as_str().filter(|s|hex(s)){content.insert(v.into());}}for role in b["actualMeaningRoleNodes"].as_array().into_iter().flatten(){
   // An acquired lexical alternative that was merely retained for
   // context, and an independently answered original query, are not new
   // competence deficiencies. Actual unresolved role obligations alone
   // enter this acquisition index; positive proof retains its own receipt.
   if role["actualCurrentAnswerEstablished"]==true||!matches!(role["acquisitionNeed"].as_str(),Some("resolve-original-role-binding"|"acquire-or-check-original-knowledge"|"answer-original-native-query"|"establish-required-relation-or-producer")){continue;}
   let family=json!({"kind":"semantic-role-requirement","logicalRole":role["logicalRole"],"typedArguments":role["anonymousTypedArgumentRoles"],"requiredOutcomeShape":role["requiredOutcomeShape"]});let Some(id)=p["digest"].as_str()else{continue;};insert(out,witness(&family,id,&family,&roots,&content,&json!({"originalMeaningProjectionDigest":p["digest"],"meaningExpressionId":role["meaningExpressionId"],"logicalRole":role["logicalRole"]}),"unresolved-or-desired-role",false,"native-meaning-obligation"));}},
  Some("asterion.control.native-representation-evolution-state/1")=>{
   for row in super::autonomous_goal_dialogue::adaptive_concept_repair::retained_representation_case_witnesses(p){insert(out,Some(row));}
   for profile in super::autonomous_goal_dialogue::adaptive_concept_repair::retained_representation_profiles(p){let qualified=profile["actualQualifiedRepresentation"].is_object();let q=if qualified{&profile["actualQualifiedRepresentation"]}else{&profile};let Some(id)=q["candidateDigest"].as_str().filter(|p|hex(p))else{continue;};
    let family=json!({"kind":"native-context-representation","predecessorRuleDigest":q["recoverablePredecessorRuleDigest"],"actualIndependentCoordinateRepresentation":q["actualInventedRepresentation"]});
    let source_roots=strings(&q["sourceDependencies"]);let content=pins(&q["actualAllQualificationContentPins"]);
    if qualified{insert(out,witness(&family,id,&family,&source_roots,&content,&json!({"actualRetainedRepresentationStateDigest":profile["actualRetainedRepresentationStateDigest"],"actualOriginalRepresentationQualification":q,"actualRetentionRole":profile["actualRetentionRole"],"actualWorldOutcomeEstablished":false}),"independently-qualified-conditional-context-representation",true,"native-context-representation-evolution"));}
    else{insert(out,witness(&family,id,&family,&source_roots,&content,&json!({"actualRetainedRepresentationStateDigest":profile["actualRetainedRepresentationStateDigest"],"actualIndependentRepresentationCounterexample":profile["actualContraryRepresentationComparison"],"actualWorldOutcomeEstablished":false}),"independently-observed-context-representation-counterexample",true,"native-context-representation-evolution"));}
   }
  },
  Some("asterion.control.actual-native-unfulfilled-competence-observation/1")=>{let content=pins(&b["originalIndependentSourcePins"]);for r in b["actualUnfulfilledTypedRoles"].as_array().into_iter().flatten(){let Some(id)=p["digest"].as_str()else{continue;};let family=json!({"kind":"semantic-role-requirement","logicalRole":r["unfulfilledObjectiveRole"]["actualPredicateSymbol"],"typedArguments":r["unfulfilledObjectiveRole"]["typedArgumentRoles"],"requiredOutcomeShape":r["requiredObservationOrCompetenceOutcomeShape"]});insert(out,witness(&family,id,&family,&roots,&content,&json!({"actualPlanningGapWitnessDigest":p["digest"],"actualSearchGapDigest":b["actualNativeSearchGapDigest"],"role":r["unfulfilledObjectiveRole"]}),"hypothetical-search-gap-not-world-counterexample",false,"native-causal-obligation"));}},_=>{}
 }}
 for r in s.project_competence_catalog["descriptors"].as_array().into_iter().flatten(){let Some(id)=r["sourceWorkIdentity"]["artifactDigest"].as_str().filter(|s|hex(s))else{continue;};if !["capsulePins","methodPins"].into_iter().any(|key|s.project_competence_catalog[key].as_array().into_iter().flatten().any(|p|p["artifactDigest"]==id&&p["originResultPin"].as_str().is_some_and(hex))){continue;}acquisition_outcome(out,&r["unifiedExperienceOutcome"],"host-current-reviewed-project-competence",None);let roots=strings(&r["sourceWorkIdentity"]["sourceDependencies"]);let family=json!({"kind":"host-reviewed-reusable-interface","externalInputShapeDigest":hash(&r["externalInputShape"]),"outputShapeDigest":hash(&r["outputShape"]),"actualPortablePureExecution":r["portablePureExecution"]==true});let content=pins(&r["sourceWorkIdentity"]["originalSourceContentPins"]);insert(out,witness(&family,id,&family,&roots,&content,&json!({"actualOriginTaskId":r["sourceWorkIdentity"]["originTaskId"],"actualOriginalResultPin":r["sourceWorkIdentity"]["originResultPin"],"hostRecoverablePredecessorRecord":r["sourceWorkIdentity"]["recoverablePredecessorRecord"]}),"host-reviewed-interface-not-current-outcome",false,"host-current-reviewed-interface"));}
 // This is a bounded measured comparison, not broad aesthetics or proof.
 for r in s.discourse["sourceVisualMechanismCompetence"].as_array().into_iter().flatten(){if !sealed(r)||r["body"]["sourceFactsOrHistoricalContentRetained"]!=false||r["body"]["externalEffectsAuthorized"]!=false{continue;}let b=&r["body"];let family=json!({"kind":"source-perception-measured-procedure","nativeFamily":b["family"],"typedScope":b["scope"]});for key in ["incumbent","challenger","recoverablePredecessor"]{for a in b[key]["comparisons"].as_array().into_iter().flatten(){if a["fullDistinctMatchedRasterScope"]!=true||a["independentSourceCoverageAndRasterObligationsPreserved"]!=true||a["measuredResourceComparisonOnly"]!=true{continue;}let roots=strings(&a["sourceDependencies"]);let mut content=pins(&a["independentComparisonProjectionDigests"]);if let Some(v)=a["sourceCopyPin"].as_str().filter(|s|hex(s)){content.insert(v.into());}let id=hash(&json!([family,a["candidateColumnCount"]]));insert(out,witness(&family,&id,&family,&roots,&content,&json!({"actualComparisonDigest":hash(a),"retainedProfileDigest":r["digest"],"actualComparisonReceiptState":key,"exactScopedMeasuredComparison":{"comparedArtifact":hash(&json!([family,a["comparedColumnCount"]])),"actualOriginalComparisonDigest":hash(a),"actualOriginalSourceCopyPin":a["sourceCopyPin"],"actualOriginalObjectivePin":a["sourceObjectivePin"],"actualProjectionDigestPair":a["independentComparisonProjectionDigests"],"actualSourceCoverageAndRasterObligationsPreserved":a["independentSourceCoverageAndRasterObligationsPreserved"],"actualCompleteDistinctMatchedRasterScope":a["fullDistinctMatchedRasterScope"],"actualMeasuredResourceComparisonOnly":a["measuredResourceComparisonOnly"],"actualBetterSourceBearingPageCount":a["actualBetterSourceBearingPageCount"],"actualOtherSourceBearingPageCount":a["actualOtherSourceBearingPageCount"]}}),"independent-measured-resource-comparison",false,"native-perception-comparison"));}}}
}
fn pair_pins(v:&Value)->Option<BTreeSet<(String,String)>>{let a=v.as_array()?;let mut out=BTreeSet::new();for row in a{let row=row.as_array().filter(|x|x.len()==2)?;let root=row[0].as_str().filter(|x|!x.is_empty())?;let pin=row[1].as_str().filter(|x|hex(x))?;if !out.insert((root.into(),pin.into())){return None;}}Some(out)}
fn compact_rule_comparisons(report:&Value,id:&str)->Vec<Value>{report["independentAssessment"].as_array().into_iter().flatten().filter(|r|r["ruleDigest"]==id).flat_map(|r|r["actualIndependentOutcomeComparisons"].as_array().into_iter().flatten()).map(|r|json!({"sourceSha256":r["sourceSha256"],"exactOriginalInputRelationDigest":r["exactOriginalInputRelationDigest"],"actualExactIndependentRelationalCase":r["actualExactIndependentRelationalCase"],"actualObservedOutcomePolarity":r["actualObservedOutcomePolarity"],"actualFrozenCandidatePrediction":r["actualFrozenCandidatePrediction"],"actualPredictionMatched":r["actualPredictionMatched"]})).collect()}
fn relational_comparison_witnesses(out:&mut BTreeMap<String,Value>,family:&Value,id:&str,report:&Value,roots:&BTreeSet<String>,content:&BTreeSet<String>,fit:&BTreeSet<String>,held:&BTreeSet<String>){
 let mut shard=Vec::new();let mut bytes=0usize;
 let mut flush=|rows:&mut Vec<Value>|{if rows.is_empty(){return;}let observations=std::mem::take(rows);let evidence=json!({"actualComparisonDigest":hash(&json!([id,observations])),"actualIndependentRelationalAssessmentDigest":hash(report),"frozenCandidateSetSha256":report["frozenCandidateSetSha256"],"actualCompactIndependentOutcomeComparisons":observations,"originalSourceDependencies":report["actualSourceRoots"],"constructionContentPins":fit,"independentHeldContentPins":held,"conditionalMechanismNotSemanticTruth":true});insert(out,witness(family,id,family,roots,content,&evidence,"independently-observed-conditional-mechanism-comparison",true,"native-inductive-rule-outcome"));};
 for r in compact_rule_comparisons(report,id){let n=r.to_string().len();if bytes+n>6000&&!shard.is_empty(){flush(&mut shard);bytes=0;}shard.push(r);bytes+=n;}flush(&mut shard);
}
fn relational_assessment(out:&mut BTreeMap<String,Value>,study:&Value,lease:&str)->R<()>{
 let report=&study["nativeIndependentRelationalAssessment"];if study["hostExactOriginalRecordPointersAndPartitionsRevalidated"]!=true||study["externalEffectsAuthorized"]!=false||report["schema"]!="asterion.control.independently-qualified-relational-mechanism/1"||!report["generalizedRuleQualified"].is_boolean()||report["exactFitHeldSourceAndInputDisjoint"]!=true||report["semanticTruthEstablished"]!=false||report["worldStateModified"]!=false||report["activationAuthorized"]!=false||report["externalEffectsAuthorized"]!=false{return Ok(());}
 let fit=pair_pins(&report["originalFitSourcePins"]).ok_or("E_EVIDENCE: exact relational construction source pins")?;let held=pair_pins(&report["originalIndependentHeldSourcePins"]).ok_or("E_EVIDENCE: exact relational held source pins")?;let all=pair_pins(&report["originalSourcePins"]).ok_or("E_EVIDENCE: exact relational source union")?;
 let fit_roots=fit.iter().map(|(r,_)|r.clone()).collect::<BTreeSet<_>>();let held_roots=held.iter().map(|(r,_)|r.clone()).collect::<BTreeSet<_>>();let fp=fit.iter().map(|(_,p)|p.clone()).collect::<BTreeSet<_>>();let hp=held.iter().map(|(_,p)|p.clone()).collect::<BTreeSet<_>>();
 if fit.len()<2||held.is_empty()||!fit_roots.is_disjoint(&held_roots)||!fp.is_disjoint(&hp)||all!=fit.union(&held).cloned().collect::<BTreeSet<_>>(){return Err("E_EVIDENCE: independent relational study source groups changed".into());}
 let mut original=BTreeSet::new();let mut fit_lineage=fp.clone();let mut held_lineage=hp.clone();
 for x in study["originalSourceIdentities"].as_array().into_iter().flatten(){let root=x["sourceRoot"].as_str().ok_or("E_EVIDENCE: original relational source identity")?;let pin=x["sourceSha256"].as_str().filter(|x|hex(x)).ok_or("E_EVIDENCE: original relational source content")?;let key=(root.to_owned(),pin.to_owned());let is_fit=x["partition"]=="fit";if !(is_fit&&fit.contains(&key)||x["partition"]=="held"&&held.contains(&key))||x["recordPointers"].as_array().is_none_or(Vec::is_empty)||!original.insert(key){return Err("E_EVIDENCE: original relational study partition changed".into());}
  let lineage=if is_fit{&mut fit_lineage}else{&mut held_lineage};lineage.extend(pins(&x["originalIndependentWitnessSha256s"]));}
 if original!=all||!fit_lineage.is_disjoint(&held_lineage){return Err("E_EVIDENCE: original relational upstream source groups overlap".into());}
 let source_roots=fit_roots.union(&held_roots).cloned().collect::<BTreeSet<_>>();if strings(&report["actualSourceRoots"])!=source_roots{return Err("E_EVIDENCE: original relational rule sources changed".into());}
 let content=fit_lineage.union(&held_lineage).cloned().collect::<BTreeSet<_>>();let roots=BTreeSet::from([lease.to_owned()]);
 for raw in report["candidateRules"].as_array().into_iter().flatten(){let rule=serde_json::from_value::<Rule>(raw.clone()).map_err(|_|"E_EVIDENCE: exact native independently qualified conditional rule")?;let Some(id)=rule.id.strip_prefix("source-induced:").filter(|x|hex(x))else{return Err("E_EVIDENCE: native conditional candidate identity".into());};if rule.epistemic!=Epistemic::Hypothesis||rule.sources.iter().cloned().collect::<BTreeSet<_>>()!=source_roots||!report["independentAssessment"].as_array().into_iter().flatten().any(|a|a["ruleDigest"]==id&&a["allIndependentlyObservedHeldOutcomesMatched"]==true){return Err("E_EVIDENCE: conditional rule qualification changed".into());}
  let mut slots=BTreeMap::new();let family=json!({"kind":"native-relation-computation","premises":rule.premises.iter().map(|a|atom(a,&mut slots)).collect::<Vec<_>>(),"conclusion":atom(&rule.conclusion,&mut slots)});let mut evidence=json!({"actualIndependentRelationalAssessmentDigest":hash(report),"frozenCandidateSetSha256":report["frozenCandidateSetSha256"],"actualOriginalRelationalSourceBasisDigest":study["originalRelationalSourceBasisDigest"],"actualOriginalSourceIdentities":study["originalSourceIdentities"].as_array().into_iter().flatten().map(|x|json!({"sourceRoot":x["sourceRoot"],"sourceSha256":x["sourceSha256"],"partition":x["partition"],"sourceScopeDigest":x["sourceScopeDigest"],"originalIndependentWitnessSha256s":x["originalIndependentWitnessSha256s"],"actualOriginalRecordPointerDigest":hash(&x["recordPointers"])})).collect::<Vec<_>>(),"conditionalCandidateRule":raw,"constructionContentPins":fit_lineage,"independentHeldContentPins":held_lineage,"originalFitInputRelationPins":report["originalFitInputRelationPins"],"originalIndependentHeldInputRelationPins":report["originalIndependentHeldInputRelationPins"],"originalSourceDependencies":source_roots,"conditionalMechanismNotSemanticTruth":true});
  // Retain a compact executable certificate, not concrete held answer
  // values or duplicate program AST. Reconstruct the owned program from
  // the exact selected rule only when its live source lease is admitted.
  if let Some(a)=report["independentAssessment"].as_array().into_iter().flatten().find(|a|a["ruleDigest"]==id&&a["actualOwnedProgramIndependentlyQualified"]==true){
   let original_program=&a["actualIndependentlyQualifiedOwnedProgram"];let digest=asterion_store::operative::digest("control.inductive.relational.mechanism",original_program).map_err(|e|e.to_string())?;
   if let Ok(p)=crate::cognition::semantic::rule_program::reopen_qualified_rule(&rule,&digest){
    if original_program==&p{
     let rows=a["actualIndependentOutcomeComparisons"].as_array().filter(|r|!r.is_empty()&&r.iter().all(|x|x["actualOwnedNativeExecution"]["actualOwnedProgramDigest"]==digest&&x["actualOwnedNativeExecution"]["actualNativeAgreesWithInterpreter"]==true&&x["actualOwnedNativeExecution"]["actualNativeMatchesOriginalOutcome"]==true));
     if let Some(rows)=rows{evidence["actualIndependentlyQualifiedOwnedProgramDigest"]=json!(digest);evidence["actualOwnedProgramIndependentComparisonDigests"]=json!(rows.iter().map(|r|r["actualOriginalNativeComparisonDigest"].as_str().map(str::to_owned).unwrap_or_else(||hash(r))).collect::<Vec<_>>());evidence["actualOwnedProgramIndependentComparisonCount"]=json!(rows.len());}
    }
   }
  }
  insert(out,witness(&family,id,&family,&roots,&content,&evidence,"independently-qualified-conditional-relation-mechanism",true,"native-inductive-rule-outcome"));relational_comparison_witnesses(out,&family,id,report,&roots,&content,&fit_lineage,&held_lineage);
 }
 // A failed frozen explanation is actual counterevidence for the
 // mechanism in those source contexts, not a global negative concept or a
 // reason to silently deploy another candidate.
 for assessed in report["independentAssessment"].as_array().into_iter().flatten(){
  if assessed["allIndependentlyObservedHeldOutcomesMatched"]!=false{continue;}let Some(actual)=assessed["actualIndependentOutcomeComparisons"].as_array().filter(|a|!a.is_empty()&&a.iter().any(|r|r["actualPredictionMatched"]==false))else{continue;};
  let Some(id)=assessed["ruleDigest"].as_str().filter(|x|hex(x))else{continue;};let raw=&assessed["actualFrozenCandidateRule"];let Ok(rule)=serde_json::from_value::<Rule>(raw.clone())else{continue;};if rule.id!=format!("source-induced:{id}")||rule.epistemic!=Epistemic::Hypothesis||rule.sources.iter().cloned().collect::<BTreeSet<_>>()!=source_roots{continue;}
  let mut slots=BTreeMap::new();let family=json!({"kind":"native-relation-computation","premises":rule.premises.iter().map(|a|atom(a,&mut slots)).collect::<Vec<_>>(),"conclusion":atom(&rule.conclusion,&mut slots)});
  let counter=actual.iter().filter(|r|r["actualPredictionMatched"]==false).map(hash).collect::<Vec<_>>();let evidence=json!({"actualIndependentRelationalAssessmentDigest":hash(report),"frozenCandidateSetSha256":report["frozenCandidateSetSha256"],"actualOriginalRelationalSourceBasisDigest":study["originalRelationalSourceBasisDigest"],"actualIndependentCounterexampleReceiptDigests":counter,"actualIndependentCounterexampleCount":counter.len(),"conditionalCandidateRule":raw,"constructionContentPins":fit_lineage,"independentHeldContentPins":held_lineage,"originalFitInputRelationPins":report["originalFitInputRelationPins"],"originalIndependentHeldInputRelationPins":report["originalIndependentHeldInputRelationPins"],"originalSourceDependencies":source_roots,"conditionalMechanismNotSemanticTruth":true,"failedCandidateNotActive":true});
  insert(out,witness(&family,id,&family,&roots,&content,&evidence,"independently-observed-conditional-mechanism-counterexample",true,"native-inductive-rule-outcome"));relational_comparison_witnesses(out,&family,id,report,&roots,&content,&fit_lineage,&held_lineage);
 }
 Ok(())
}
/// Reopen an independently attributed document mechanism as a possible
/// computational source only when its original fit/held source identities
/// can be reproduced exactly from the already authenticated Work study.
/// This does not claim that its owned native program has been qualified.
fn attributed_source_identities(body:&Value,report:&Value,original:&BTreeSet<String>,fit:&BTreeSet<String>,held:&BTreeSet<String>)->Option<Vec<Value>>{
 let mut rows=Vec::new();
 for root in original{
  let source=body["actualIndependentOriginalSourceScopePins"].as_array()?.iter().find(|r|r["sourceRoot"]==root.as_str())?;
  let pin=source["sourceSha256"].as_str().filter(|p|hex(p))?;let scope=source["receiptSha256"].as_str().filter(|p|hex(p))?;
  let is_held=body["originalHeldOutcomeSourceRoots"].as_array()?.iter().any(|id|id==root.as_str());let partition=if is_held{"held"}else{"fit"};let content=if is_held{held}else{fit};
  if !content.contains(pin)||!content.contains(scope){return None;}
  let mut upstream=pins(&source["originalIndependentWitnessSha256s"]);
  for (r,observed_held) in report["actualInputOnlyRoleCorrespondenceSourceRecords"].as_array().into_iter().flatten().map(|r|(r,false)).chain(report["actualIndependentDestinationAssessmentSourceRecords"].as_array().into_iter().flatten().map(|r|(r,true))){
   if r["sourceId"]!=root.as_str(){continue;}
   if observed_held!=is_held||r["sourceSha256"]!=pin||r["sourceScopeDigest"]!=scope{return None;}
   upstream.extend(pins(&r["originalIndependentWitnessSha256s"]));
  }
  if !upstream.is_subset(content){return None;}
  rows.push(json!({"sourceRoot":root,"sourceSha256":pin,"sourceScopeDigest":scope,"originalIndependentWitnessSha256s":upstream,"partition":partition}));
 }
 (!rows.is_empty()).then_some(rows)
}
fn heterogeneous_kernel_receipts(witnesses:&Value)->Vec<Value>{
 witnesses.as_array().into_iter().flatten().filter_map(|w|{
  let k=&w["actualHeterogeneousKernelProjection"];
  if k["schema"]!="asterion.control.heterogeneous-relational-kernel-projection/1"||k["actualOriginalFullAuthorImplicationRemainsUnchanged"]!=true||k["actualOmittedConditionsProvenDispensable"]!=false||k["actualIndependentDestinationSufficiencyRequired"]!=true{return None;}
  Some(json!({"originalSourceFullAuthorRuleDigest":k["originalFullAuthorRuleDigest"],"actualKernelProjectionReceiptDigest":hash(k),"actualRetainedOriginalPremiseCount":k["actualRetainedOriginalPremiseOrdinals"].as_array().map_or(0,Vec::len),"actualOmittedOriginalContextPremisesDigest":k["actualOmittedOriginalContextPremisesDigest"],"actualOriginalFullAuthorImplicationRemainsUnchanged":true,"actualOmittedConditionsProvenDispensable":false}))
 }).collect()
}
fn induced_document_mechanism_witnesses(out:&mut BTreeMap<String,Value>,study:&Value,lease:&str)->R<()>{
 let roots=BTreeSet::from([lease.to_owned()]);let b=&study["body"];for item in b["actualInducedDestinationExplanationMechanisms"].as_array().into_iter().flatten(){let kernel=heterogeneous_kernel_receipts(&item["actualFitStructuralWitnesses"]);let Some(graph_id)=item["abstractExplanationGraphIdentity"].as_str().filter(|x|hex(x))else{continue;};
 for report in item["actualNewDestinationRoleMapAssessments"].as_array().into_iter().flatten(){if report["sourceAttributedConditionalOnly"]!=true||report["actualSearchFrontierTerminal"]!=true||report["sourceAndInputDisjointFromPriorAndDestinationConstruction"]!=true||report["outcomeUsedToConstructRoleMapping"]!=false||report["externalEffectsAuthorized"]!=false{continue;}
 let mut original=BTreeSet::new();let mut fit_pins=BTreeSet::new();let mut held_pins=BTreeSet::new();let mut fit_inputs=pins(&item["actualPriorFitInputRelationPins"]);let mut held_inputs=BTreeSet::new();
 for r in item["actualFitStructuralWitnesses"].as_array().into_iter().flatten(){if let Some(root)=r["sourceRoot"].as_str(){original.insert(root.to_owned());}for p in [r["sourceSha256"].as_str(),r["receiptSha256"].as_str()].into_iter().flatten().filter(|p|hex(p)){fit_pins.insert(p.into());}}
 for(r,held)in report["actualInputOnlyRoleCorrespondenceSourceRecords"].as_array().into_iter().flatten().map(|r|(r,false)).chain(report["actualIndependentDestinationAssessmentSourceRecords"].as_array().into_iter().flatten().map(|r|(r,true))){if let Some(root)=r["sourceId"].as_str(){original.insert(root.into());}let(target,inputs)=if held{(&mut held_pins,&mut held_inputs)}else{(&mut fit_pins,&mut fit_inputs)};target.extend(pins(&r["originalIndependentWitnessSha256s"]));if let Some(p)=r["sourceSha256"].as_str().filter(|p|hex(p)){target.insert(p.into());}if let Some(p)=r["actualInputDigest"].as_str().filter(|p|hex(p)){inputs.insert(p.into());}}
 for source in b["actualIndependentOriginalSourceScopePins"].as_array().into_iter().flatten(){if source["sourceRoot"].as_str().is_some_and(|r|original.contains(r)&&!b["originalHeldOutcomeSourceRoots"].as_array().into_iter().flatten().any(|id|id==r)){fit_pins.extend(pins(&source["originalIndependentWitnessSha256s"]));}}
 if original.len()<4||fit_pins.is_empty()||held_pins.is_empty()||!fit_pins.is_disjoint(&held_pins)||fit_inputs.is_empty()||held_inputs.is_empty()||!fit_inputs.is_disjoint(&held_inputs){continue;}let content=fit_pins.union(&held_pins).cloned().collect::<BTreeSet<_>>();let source_identities=attributed_source_identities(b,report,&original,&fit_pins,&held_pins);
 for assessed in report["actualIndependentMappingAssessments"].as_array().into_iter().flatten(){let yes=assessed["actualSupportedConditionalConsequenceCount"].as_u64().unwrap_or(0);let no=assessed["actualExplicitCounterexampleCount"].as_u64().unwrap_or(0);if yes+no==0{continue;}
 // The common source subset only supplies a candidate, not an author's
 // sufficient rule. Positively retain its destination mapping only where
 // actual independent outcomes contrast; retain contradictions even when
 // no supportive/contrasting observation is available.
 if !kernel.is_empty()&&no==0&&report["actualContrastingIndependentOriginalOutcomesAvailable"]!=true{continue;}
 let raw=&assessed["conditionalCandidateRule"];let Ok(rule)=serde_json::from_value::<Rule>(raw.clone())else{continue;};if rule.epistemic!=Epistemic::Hypothesis{continue;}let id=hash(&json!([graph_id,rule.premises,rule.conclusion]));let mut slots=BTreeMap::new();let family=json!({"kind":"source-attributed-conditional-mechanism","premises":rule.premises.iter().map(|r|atom(r,&mut slots)).collect::<Vec<_>>(),"conclusion":atom(&rule.conclusion,&mut slots),"abstractExplanationGraphIdentity":graph_id});
 let mut e=json!({"actualComparisonDigest":hash(assessed),"originalDocumentExplanationStudyDigest":study["digest"],"actualInducedMappingDigest":assessed["mappingDigest"],"actualInducedMappingReportDigest":hash(report),"actualFreshContextualRoleBindingDigest":assessed["actualFreshContextualRoleBindingDigest"],"actualFreshFieldRoleBindingDigest":assessed["actualFreshFieldRoleBindingDigest"],"actualAbstractExplanationGraphIdentity":graph_id,"abstractExplanationGraph":item["actualAbstractExplanationGraph"],"conditionalCandidateRule":raw,"actualSupportingConditionalCount":yes,"actualContraryConditionalCount":no,"constructionContentPins":fit_pins,"independentHeldContentPins":held_pins,"originalFitInputRelationPins":fit_inputs,"originalIndependentHeldInputRelationPins":held_inputs,"originalSourceDependencies":original,"actualCompactIndependentOutcomeComparisons":assessed["actualIndependentOutcomeComparisons"].as_array().into_iter().flatten().filter(|r|r["actualFrozenPrediction"]==true).map(|r|json!({"sourceSha256":r["source"]["sourceSha256"],"exactOriginalInputRelationDigest":r["source"]["actualInputDigest"],"actualExactIndependentRelationalCase":r["actualExactIndependentRelationalCase"],"actualObservedOutcomePolarity":r["actualOriginalObservedOutcomePolarity"],"actualFrozenCandidatePrediction":!rule.conclusion.negative,"actualPredictionMatched":r["actualPredictionMatched"],"actualContextualRoleBindingDigest":assessed["actualFreshContextualRoleBindingDigest"],"actualFieldRoleBindingDigest":assessed["actualFreshFieldRoleBindingDigest"]})).collect::<Vec<_>>(),"sourceAttributedConditionalOnly":true});
 if !kernel.is_empty(){e["actualHeterogeneousKernelConstructionReceipts"]=json!(kernel);e["actualIndependentDestinationContrastPresent"]=report["actualContrastingIndependentOriginalOutcomesAvailable"].clone();e["actualSourceAuthorsAssertedReducedImplication"]=json!(false);}
 if let Some(sources)=&source_identities{e["actualOriginalSourceIdentities"]=json!(sources);e["actualOriginalSourceIdentitiesDigest"]=json!(hash(&json!(sources)));e["actualAttributedSourceConceptCanBeNativeCandidate"]=json!(true);e["priorOwnedProgramIndependentlyQualified"]=json!(false);}
 let state=if yes>0&&no==0{"independently-supported-source-attributed-explanation-mechanism"}else{"source-attributed-explanation-mechanism-counterexample"};
 // Keep compact evidence in the primary record when within transport
 // admission. Otherwise retain comparison shards under the same mechanism
 // identity instead of dropping the entire executable candidate.
 if e.to_string().len()>9000{let comparisons=e.as_object_mut().and_then(|o|o.remove("actualCompactIndependentOutcomeComparisons")).and_then(|v|v.as_array().cloned()).unwrap_or_default();insert(out,witness(&family,&id,&family,&roots,&content,&e,state,true,"native-attributed-explanation-mechanism"));let mut chunk=Vec::new();let mut size=0usize;let mut flush=|rows:&mut Vec<Value>|{if rows.is_empty(){return;}let observations=std::mem::take(rows);let mut shard=e.clone();shard["actualOriginalAssessmentDigest"]=e["actualComparisonDigest"].clone();shard["actualComparisonDigest"]=json!(hash(&json!([id,observations])));shard["actualCompactIndependentOutcomeComparisons"]=json!(observations);insert(out,witness(&family,&id,&family,&roots,&content,&shard,"independently-observed-source-attributed-mechanism-comparison",true,"native-attributed-explanation-mechanism"));};for r in comparisons{let n=r.to_string().len();if size+n>4000&&!chunk.is_empty(){flush(&mut chunk);size=0;}chunk.push(r);size+=n;}flush(&mut chunk);
 }else{insert(out,witness(&family,&id,&family,&roots,&content,&e,state,true,"native-attributed-explanation-mechanism"));}
 }
 }}
 Ok(())
}
fn document_explanation_witnesses(out:&mut BTreeMap<String,Value>,study:&Value,lease:&str)->R<()>{induced_document_mechanism_witnesses(out,study,lease)?;let roots=BTreeSet::from([lease.to_owned()]);let b=&study["body"];
 for a in b["actualIndependentConditionalAssessments"].as_array().into_iter().flatten(){let kernel=heterogeneous_kernel_receipts(&a["actualIndependentFitRuleWitnesses"]);let yes=a["actualSupportedConditionalConsequenceCount"].as_u64().unwrap_or(0);let no=a["actualExplicitCounterexampleCount"].as_u64().unwrap_or(0);if yes+no==0||!kernel.is_empty()&&no==0&&a["actualContrastingIndependentOriginalOutcomesAvailable"]!=true{continue;}let Some(id)=a["abstractExplanationGraphIdentity"].as_str().or_else(||a["abstractExplanationGraphDigest"].as_str()).filter(|x|hex(x))else{continue;};let mut content=BTreeSet::new();let mut original=BTreeSet::new();for row in a["actualIndependentFitRuleWitnesses"].as_array().into_iter().flatten().chain(std::iter::once(&a["actualOriginalDestinationRoleDefinitionWitness"])).chain(a["actualIndependentHeldConditionalComparisons"].as_array().into_iter().flatten().map(|r|&r["actualOriginalOutcomeWitness"])).chain(a["actualIndependentDestinationContrastWitnesses"].as_array().into_iter().flatten().filter(|_|!kernel.is_empty())){if let Some(pin)=row["sourceSha256"].as_str(){content.insert(pin.to_owned());}if let Some(pin)=row["receiptSha256"].as_str(){content.insert(pin.to_owned());}if let Some(root)=row["sourceRoot"].as_str(){original.insert(root.to_owned());}}
 if original.len()<4{continue;}for source in b["actualIndependentOriginalSourceScopePins"].as_array().into_iter().flatten(){if source["sourceRoot"].as_str().is_some_and(|r|original.contains(r)){content.extend(pins(&source["originalIndependentWitnessSha256s"]));}}let family=json!({"kind":"conditional-document-explanation-structure","abstractGraphDigest":a["abstractExplanationGraphDigest"],"exactAbstractGraphIdentity":id});let mut e=json!({"actualComparisonDigest":hash(a),"originalDocumentExplanationStudyDigest":study["digest"],"abstractExplanationGraph":a["abstractExplanationGraph"],"actualIndependentFitWitnesses":a["actualIndependentFitRuleWitnesses"],"actualDestinationRoleWitness":a["actualOriginalDestinationRoleDefinitionWitness"],"actualHeldOutcomeWitnessDigests":a["actualIndependentHeldConditionalComparisons"].as_array().into_iter().flatten().map(hash).collect::<Vec<_>>(),"actualSupportingConditionalCount":yes,"actualContraryConditionalCount":no,"originalSourceDependencies":original,"conditionalExplanationNotWorldTruth":true});
 if !kernel.is_empty(){e["actualHeterogeneousKernelConstructionReceipts"]=json!(kernel);e["actualIndependentDestinationContrastPresent"]=a["actualContrastingIndependentOriginalOutcomesAvailable"].clone();e["actualIndependentDestinationContrastWitnessDigests"]=json!(a["actualIndependentDestinationContrastWitnesses"].as_array().into_iter().flatten().map(hash).collect::<Vec<_>>());e["actualSourceAuthorsAssertedReducedImplication"]=json!(false);e["actualFullDestinationAuthorRuleNotWeakened"]=json!(true);}
 insert(out,witness(&family,id,&family,&roots,&content,&e,if yes>0&&no==0{"independently-supported-document-explanation-structure"}else{"source-conditional-explanation-counterexample"},true,"native-qualified-document-explanation"));
 }
 Ok(())
}
fn reuse_exact_document_study_witnesses(s:&Interaction,out:&mut BTreeMap<String,Value>,study:&Value,lease:&str)->bool{
 if !valid_memory(&s.discourse[KEY])||s.discourse[KEY]["body"]["boundedExtentIncomplete"]==true||study["digest"].is_null(){return false;}let mut found=false;for row in s.discourse[KEY]["body"]["witnesses"].as_array().into_iter().flatten(){if matches!(row["kind"].as_str(),Some("native-qualified-document-explanation"|"native-attributed-explanation-mechanism"))&&row["originalEvidenceReceipt"]["originalDocumentExplanationStudyDigest"]==study["digest"]&&strings(&row["sourceDependencies"])==BTreeSet::from([lease.to_owned()])&&durable_witness(row){insert(out,Some(row.clone()));if row["kind"]!="native-attributed-explanation-mechanism"||row["epistemicState"]!="independently-supported-source-attributed-explanation-mechanism"||row["originalEvidenceReceipt"]["actualOriginalSourceIdentities"].is_array(){found=true;}else{return false;}}}found
}
fn selected_document_explanations(s:&Interaction,out:&mut BTreeMap<String,Value>)->R<()>{
 for selected in s.evidence.reviewed_work_research_studies()?{let result=&selected["researchResult"];let study=&result["actualGeneralizedDocumentExplanationStudy"];if study.is_null(){continue;}let lease=selected["currentReviewedWorkSourceRoot"].as_str().ok_or("E_SCOPE: original document concept Work lease")?;if reuse_exact_document_study_witnesses(s,out,study,lease){continue;}let receipts=selected["originalObservations"].as_array().ok_or("E_EVIDENCE: original document research receipts")?;crate::cognition::hybrid_workflow::hybrid_research::validate_result(result,receipts)?;document_explanation_witnesses(out,study,lease)?;}
 Ok(())
}
fn acquired_relational_bridge(out:&mut BTreeMap<String,Value>,receipt:&Value,lease:&str)->R<()>{
 if !sealed(receipt){return Err("E_INTEGRITY: source-acquired relation concept seal".into());}let e=&receipt["body"];
 if e["schema"]!="asterion.control.independently-acquired-relational-concept-bridge/1"||e["actualIndependentWrapperBehaviorPassed"]!=true||e["actualPriorCanonicalRuleProgramIndependentlyQualified"]!=false||e["actualCurrentContextRequiresFreshBindingAndProof"]!=true||e["conditionalMechanismNotSemanticTruth"]!=true||e["historicalValuesRetained"]!=false||e["activationAuthorized"]!=false||e["externalEffectsAuthorized"]!=false||e["actualSupportingConditionalCount"].as_u64().unwrap_or(0)==0||e["actualContraryConditionalCount"]!=0{return Err("E_EVIDENCE: independently source-acquired relationship qualification".into());}
 let rule:Rule=serde_json::from_value(e["conditionalCandidateRule"].clone()).map_err(|x|x.to_string())?;
 if rule.epistemic!=Epistemic::Hypothesis||rule.sources.iter().cloned().collect::<BTreeSet<_>>()!=strings(&e["originalSourceDependencies"]){return Err("E_SCOPE: source-acquired abstract relation scope".into());}
 let fit=pins(&e["constructionContentPins"]);let held=pins(&e["independentHeldContentPins"]);let fi=pins(&e["originalFitInputRelationPins"]);let hi=pins(&e["originalIndependentHeldInputRelationPins"]);
 if fit.is_empty()||held.is_empty()||!fit.is_disjoint(&held)||fi.is_empty()||hi.is_empty()||!fi.is_disjoint(&hi){return Err("E_EVIDENCE: source-acquired relation partition".into());}
 let mut slots=BTreeMap::new();let family=json!({"kind":"native-relation-computation","premises":rule.premises.iter().map(|a|atom(a,&mut slots)).collect::<Vec<_>>(),"conclusion":atom(&rule.conclusion,&mut slots)});let id=hash(&json!([rule.premises,rule.conclusion]));let mut evidence=e.clone();evidence["actualOriginalAcquiredConceptBridgeDigest"]=receipt["digest"].clone();evidence["actualComparisonDigest"]=e["actualIndependentAssessmentDigest"].clone();
 insert(out,witness(&family,&id,&family,&BTreeSet::from([lease.to_owned()]),&fit.union(&held).cloned().collect(),&evidence,"independently-supported-source-acquired-relational-concept",true,"native-acquired-relational-concept-bridge"));Ok(())
}
fn selected_work(s:&Interaction,out:&mut BTreeMap<String,Value>)->R<()>{
 selected_document_explanations(s,out)?;
 for attachment in s.evidence.reviewed_work_continual_attachments()?{let lease=attachment["sourceRoot"].as_str().ok_or("E_EVIDENCE: selected Work lease")?;for a in attachment["actualNativeIndependentOutcomes"].as_array().into_iter().flatten(){
  if let Some(selected)=attachment["actualRetainedNativeOutcomeArtifactSelection"].as_array(){
   let artifacts=selected.iter().filter(|r|r["outcomeDigest"]==a["digest"]).filter_map(|r|r["artifactIdentity"].as_str()).collect::<BTreeSet<_>>();
   for row in crate::cognition::experience_kernel::executable_experience::outcome_witnesses(a,"host-current-reviewed-original-work-assessment",Some(lease)){if row["artifactIdentity"].as_str().is_some_and(|id|artifacts.contains(id)){insert(out,Some(row));}}
  }else{acquisition_outcome(out,a,"host-current-reviewed-original-work-assessment",Some(lease));}
 }for study in attachment["actualIndependentRelationalMechanismStudies"].as_array().into_iter().flatten(){relational_assessment(out,study,lease)?;}
 for bridge in attachment["actualAcquiredRelationalConceptBridges"].as_array().into_iter().flatten(){acquired_relational_bridge(out,bridge,lease)?;}
 for a in attachment["actualIndependentDocumentExplanationStudies"].as_array().into_iter().flatten(){if a["hostSelectedOriginalSourcesRevalidated"]!=true||a["externalEffectsAuthorized"]!=false{return Err("E_SCOPE: exact selected original document explanation Work required".into());}let study=&a["documentExplanationStudy"];if reuse_exact_document_study_witnesses(s,out,study,lease){continue;}crate::cognition::hybrid_workflow::hybrid_research::validate_selected_document_concept(a,study,&AtomicBool::new(false))?;document_explanation_witnesses(out,study,lease)?;}

 for row in attachment["actualRetainedQualifiedExperienceWitnesses"].as_array().into_iter().flatten(){if !durable_witness(row)||strings(&row["sourceDependencies"])!=BTreeSet::from([lease.to_owned()]){return Err("E_INTEGRITY: durable qualified experience witness changed".into());}insert(out,Some(row.clone()));}}
 // This independent ordinary archive does not gain Work authority.
 // Reopen the original successful Work case and current capsule from
 // exactly the separately admitted historical receipt before retaining it.
 for w in s.evidence.reopened_ordinary_native_comparisons()?{
  let Some(index)=crate::cognition::experience_kernel::relational_application_contract::verified_archive_index(&w)else{continue;};let archive=&index["body"];let e=&w["originalEvidenceReceipt"];
  let roots=BTreeSet::from([archive["actualHistoricalWorkSourceRoot"].as_str().unwrap_or("").to_owned()]);
  let Some(primary)=out.values().find(|r|r["witnessDigest"]==e["actualRetainedPrimaryQualificationWitnessDigest"]&&r["experienceId"]==archive["actualRetainedPrimaryQualificationExperienceId"]&&r["artifactIdentity"]==w["artifactIdentity"]&&r["epistemicState"]=="independent-native-success"&&strings(&r["sourceDependencies"])==roots)else{continue;};
  let Some(case)=out.values().find(|r|r["witnessDigest"]==e["actualRetainedOriginalCaseWitnessDigest"]&&r["artifactIdentity"]==w["artifactIdentity"]&&strings(&r["sourceDependencies"])==roots)else{continue;};
  let pe=&primary["originalEvidenceReceipt"];let ce=&case["originalEvidenceReceipt"];
  if pe["nativeOutcomeDigest"]!=archive["actualRetainedNativeOutcomeDigest"]||ce["nativeOutcomeDigest"]!=archive["actualRetainedNativeOutcomeDigest"]||ce["actualOriginalExecutableCaseStudyDigest"]!=archive["actualRetainedOriginalIndependentCaseStudyDigest"]{continue;}
  let fit=pins(&ce["constructionContentPins"]);let held=pins(&ce["independentHeldContentPins"]);
  if !ce["actualCompactIndependentExecutableCaseComparisons"].as_array().into_iter().flatten().any(|r|r["actualEvaluatedProgramDigest"]==archive["actualExactNativeProgramDigest"]&&r["actualRelationalApplicationProfile"]==e["actualRelationalApplicationProfile"]&&r["actualExactIndependentExecutableCase"]["digest"]==archive["actualRetainedOriginalExecutableCasePin"]&&crate::cognition::experience_kernel::executable_case_identity::verified_pin(r,&fit,&held).is_some_and(|(_,_,pass)|pass)){continue;}
  if !super::project_competence_dialogue::skills(s).as_object().into_iter().flatten().any(|(_,cap)|cap["digest"]==w["artifactIdentity"]&&crate::cognition::native_skill::validate_capsule(cap).is_ok()){continue;}
  insert(out,Some(w));
 }
 Ok(())
}
/// Explicit reviewed Work may settle before ordinary native answer
/// generation uses its whole resource grant. Preserve compact original
/// witnesses during the existing evidence admission phase.
pub(super) fn retain_selected_work(s:&mut Interaction,c:&AtomicBool)->R<()>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: selected original experience retention".into());}
 let mut rows=BTreeMap::new();selected_work(s,&mut rows)?;
 let live=s.evidence.roots().map(str::to_owned).collect::<BTreeSet<_>>();
 let old_rows=s.discourse[KEY]["body"]["witnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let ordinary_concepts=ordinary_concept_experience::retained_ids(s,old_rows);
 let ordinary_old=old_rows.iter().any(|r|r["originalEvidenceReceipt"]["actualFreshRelationalApplicationComparison"].is_object()&&!ordinary_scope_available(r,&live,&rows)||
    matches!(r["kind"].as_str(),Some(ordinary_concept_experience::KIND|ordinary_concept_experience::PAIRED))&&!r["experienceId"].as_str().is_some_and(|id|ordinary_concepts.contains(id)));
 if rows.is_empty()&&!ordinary_old{return Ok(());}
 let mut profiles=s.discourse["sourceRelationalPrincipleProfiles"].as_array().cloned().unwrap_or_default();
 for w in rows.values(){if w["kind"]=="native-qualified-observed-principle"{let p=&w["originalEvidenceReceipt"]["qualifiedPrincipleStudyProfile"];if !sealed(p)||p["body"]["sourceDependencies"]!=w["sourceDependencies"]{return Err("E_INTEGRITY: restored observed principle source scope changed".into());}if !profiles.iter().any(|x|x["digest"]==p["digest"]){profiles.push(p.clone());}}}
 if !profiles.is_empty(){
    // Profile selection is a physical live-context reservation, not the
    // old permanent eight-profile competence ceiling. Freshly reopened
    // original sources enter before retained alternatives; each source
    // scope still requires its separate native transfer evidence.
    let profile_bytes=if s.meaning_memory_grant==0{64*1024}else{(s.meaning_memory_grant/64).min(usize::MAX as u64)as usize};let total=profiles.len();let mut used=0usize;let mut selected=Vec::new();
    let current_pins=rows.values().filter(|w|w["kind"]=="native-qualified-observed-principle").filter_map(|w|w["originalEvidenceReceipt"]["qualifiedPrincipleStudyProfile"]["digest"].as_str()).collect::<BTreeSet<_>>();
    profiles.sort_by_key(|r|(!r["digest"].as_str().is_some_and(|p|current_pins.contains(p)),std::cmp::Reverse(strings(&r["body"]["sourceDependencies"]).intersection(&live).count())));
    for p in profiles{if !sealed(&p){continue;}let bytes=p.to_string().len();if bytes>profile_bytes.saturating_sub(used){continue;}used=used.saturating_add(bytes);selected.push(p);}
    if !s.discourse.is_object(){s.discourse=json!({});}s.discourse["sourceRelationalPrincipleProfileRetention"]=json!({"considered":total,"retained":selected.len(),"actualContextResourceBytes":used,"actualPhysicalExtentIncomplete":selected.len()<total,"durableSourceEvidenceNotDeleted":true});s.discourse["sourceRelationalPrincipleProfiles"]=json!(selected);
 }

 if valid_memory(&s.discourse[KEY]){for r in s.discourse[KEY]["body"]["witnesses"].as_array().into_iter().flatten(){if admissible_row(r)&&ordinary_scope_available(r,&live,&rows)&&(!matches!(r["kind"].as_str(),Some(ordinary_concept_experience::KIND|ordinary_concept_experience::PAIRED))||r["experienceId"].as_str().is_some_and(|id|ordinary_concepts.contains(id))){rows.entry(r["experienceId"].as_str().unwrap_or("").into()).or_insert_with(||migrated_row(r));}}}
 let incomplete=s.discourse[KEY]["body"]["boundedExtentIncomplete"]==true;let value=bounded_build(rows.into_values().collect(),&live_set(s),incomplete,s.meaning_memory_grant,&s.discourse[KEY]["body"],s.discourse[KEY].is_null()||valid_memory(&s.discourse[KEY]));if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[KEY]=value;Ok(())
}
fn current_ordinary_reopenings(s:&Interaction)->BTreeSet<String>{
 let archives=s.evidence.reopened_ordinary_native_comparisons().unwrap_or_default();if archives.is_empty(){return BTreeSet::new();}
 // Source packet contents are immutable; cache only the verified original
 // Work case digests, not model/capability values or execution authority.
 let work_proofs=s.evidence.cached_ordinary_comparison_work_proofs(||{
  let work=s.evidence.reviewed_work_continual_attachments().unwrap_or_default();
  archives.iter().filter_map(|w|{
   let archive=&crate::cognition::experience_kernel::relational_application_contract::verified_archive_index(w)?["body"];let receipt=&w["originalEvidenceReceipt"];
   let exact=work.iter().filter(|a|a["sourceRoot"]==archive["actualHistoricalWorkSourceRoot"]).flat_map(|a|a["actualNativeIndependentOutcomes"].as_array().into_iter().flatten()).any(|a|{
    let b=&a["body"];let study=&b["actualIndependentExecutableCaseStudy"];let fit=pins(&b["originalConstructionSourcePins"]);let held=pins(&b["originalIndependentSourcePins"]);
    sealed(a)&&sealed(study)&&a["digest"]==archive["actualRetainedNativeOutcomeDigest"]&&b["mechanismArtifactDigest"]==w["artifactIdentity"]&&b["nativeProgramDigest"]==archive["actualExactNativeProgramDigest"]&&b["independentActualBehaviorPassed"]==true&&study["digest"]==archive["actualRetainedOriginalIndependentCaseStudyDigest"]&&study["body"]["actualIndependentExecutableCaseComparisons"].as_array().into_iter().flatten().any(|r|r["actualEvaluatedProgramDigest"]==archive["actualExactNativeProgramDigest"]&&r["actualRelationalApplicationProfile"]==receipt["actualRelationalApplicationProfile"]&&r["actualExactIndependentExecutableCase"]["digest"]==archive["actualRetainedOriginalExecutableCasePin"]&&crate::cognition::experience_kernel::executable_case_identity::verified_pin(r,&fit,&held).is_some_and(|(_,_,pass)|pass))
   });if !exact{return None;}w["witnessDigest"].as_str().map(str::to_owned)
  }).collect()
 });
 let caps=super::project_competence_dialogue::skills(s);archives.iter().filter_map(|w|{
  let digest=w["witnessDigest"].as_str()?;if work_proofs.contains(digest)&&caps.as_object().into_iter().flatten().any(|(_,cap)|cap["digest"]==w["artifactIdentity"]&&crate::cognition::native_skill::validate_capsule(cap).is_ok()){Some(digest.to_owned())}else{None}
 }).collect()
}
fn ordinary_view_current(w:&Value,live:&BTreeSet<String>,reopened:&BTreeSet<String>,artifacts:&BTreeSet<String>)->bool{
 if !w["originalEvidenceReceipt"]["actualFreshRelationalApplicationComparison"].is_object(){return true;}
 w["artifactIdentity"].as_str().is_some_and(|p|artifacts.contains(p))&&crate::cognition::experience_kernel::relational_application_contract::verified_scope_comparison(w).is_some()&&
  (strings(&w["sourceDependencies"]).is_subset(live)||w["witnessDigest"].as_str().is_some_and(|p|reopened.contains(p)))
}
fn ordinary_scope_available(w:&Value,live:&BTreeSet<String>,admitted:&BTreeMap<String,Value>)->bool{
 if !w["originalEvidenceReceipt"]["actualFreshRelationalApplicationComparison"].is_object(){return true;}
 if crate::cognition::experience_kernel::relational_application_contract::verified_scope_comparison(w).is_none(){return false;}
 if admitted.values().any(|r|r["witnessDigest"]==w["witnessDigest"]){return true;}
 let e=&w["originalEvidenceReceipt"];strings(&w["sourceDependencies"]).is_subset(live)&&admitted.values().any(|r|r["witnessDigest"]==e["actualRetainedPrimaryQualificationWitnessDigest"])&&admitted.values().any(|r|r["witnessDigest"]==e["actualRetainedOriginalCaseWitnessDigest"])
}
fn valid_memory(v:&Value)->bool{sealed(v)&&v["body"]["schema"]==SCHEMA&&v["body"]["historicalValuesRetained"]==false&&v["body"]["externalEffectsAuthorized"]==false}
fn durable_witness(r:&Value)->bool{let mut body=r.clone();let Some(seal)=body.as_object_mut().and_then(|o|o.remove("witnessDigest"))else{return false;};seal==hash(&body)&&admissible_row(r)&&r["independentQualificationEstablished"]==true&&matches!(r["kind"].as_str(),Some("native-executable-outcome"|"native-abstract-production-carrier-outcome"|"native-inductive-rule-outcome"|"native-qualified-observed-principle"|"native-qualified-document-explanation"|"native-attributed-explanation-mechanism"|"native-acquired-relational-concept-bridge"))}
fn migrated_row(r:&Value)->Value{let mut v=r.clone();if v["witnessDigest"].is_null(){let d=hash(&v);v["witnessDigest"]=json!(d);}v}
fn admissible_row(r:&Value)->bool{r["historicalValuesRetained"]==false&&r["externalEffectsAuthorized"]==false&&r["experienceId"].as_str().is_some_and(hex)&&r["familyDigest"].as_str()==Some(hash(&r["typedFamily"]).as_str())&&!strings(&r["sourceDependencies"]).is_empty()}
fn historical_row(r:&Value)->bool{matches!(r["kind"].as_str(),Some("native-executable-outcome"|"native-abstract-production-carrier-outcome"|"native-executable-historical-retention"|"native-concept-observation"|"native-perception-comparison"|"native-inductive-rule-outcome"|"native-qualified-observed-principle"|"native-qualified-document-explanation"|"native-attributed-explanation-mechanism"|"native-acquired-relational-concept-bridge"|"native-ordinary-source-procedure-observation"|"native-ordinary-source-conditional-concept"|"native-ordinary-source-conditional-comparison"))&&r["originalEvidenceReceipt"]["originalAdmission"]!="host-current-reviewed-project-competence"}
fn live_set(s:&Interaction)->BTreeSet<String>{let mut out=s.project_competence_catalog["capsulePins"].as_array().into_iter().flatten().filter_map(|a|a["artifactDigest"].as_str()).chain(s.discourse["nativeComputationSkillCatalog"].as_object().into_iter().flatten().filter_map(|(_,a)|a["digest"].as_str())).map(str::to_owned).collect::<BTreeSet<_>>();for catalog in [&s.project_competence_catalog["capsules"],&s.discourse["nativeComputationSkillCatalog"]]{out.extend(crate::cognition::experience_kernel::executable_experience::abstraction_source_neighbourhood(catalog).0);}out}
fn build(rows:Vec<Value>,live:&BTreeSet<String>,truncated:bool,coverage_complete:bool)->Value{
 let mut families=BTreeMap::<String,Vec<&Value>>::new();for row in &rows{if let Some(id)=row["familyDigest"].as_str(){families.entry(id.into()).or_default().push(row);}}
 let mut profiles=Vec::new();for(id,rs)in families{
  let mut candidates=BTreeMap::<String,Vec<&Value>>::new();for r in &rs{if let Some(a)=r["artifactIdentity"].as_str(){candidates.entry(a.into()).or_default().push(r);}}
  let mut summaries=Vec::new();for(artifact,ws)in candidates{let mut roots=BTreeSet::new();let mut held=BTreeSet::new();let mut positive=0usize;let mut negative=0usize;let mut independent=Vec::new();let mut predecessor=Value::Null;
   for w in &ws{if w["kind"]!="native-executable-outcome"||w["independentQualificationEstablished"]!=true{continue;}let e=&w["originalEvidenceReceipt"];let fit=pins(&e["constructionContentPins"]);let fresh=pins(&e["independentHeldContentPins"]);
    if fit.is_empty()||fresh.is_empty()||!fit.is_disjoint(&fresh)||!held.is_disjoint(&fresh)||!roots.is_disjoint(&fresh)||!held.is_disjoint(&fit){continue;}roots.extend(fit);held.extend(fresh);independent.push(w["experienceId"].clone());if w["epistemicState"]=="independent-native-success"{positive+=1;
      let e=&w["originalEvidenceReceipt"];if e["actualIndependentIncumbentCompetitionDigest"].as_str().is_some_and(hex)&&e["recoverablePredecessorArtifactDigest"].as_str().is_some_and(hex)&&e["exactNativeIncumbentComparison"]["actualOriginalCompetitionDigest"]==e["actualIndependentIncumbentCompetitionDigest"]&&e["exactNativeIncumbentComparison"]["newIndependentBehavioralOrMeasuredExecutionBenefitEstablished"]==true{predecessor=json!({"artifactDigest":e["recoverablePredecessorArtifactDigest"],"actualComparisonDigest":e["actualIndependentIncumbentCompetitionDigest"],"currentHostActivationRequired":true});}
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
 let roots=rows.iter().flat_map(|r|strings(&r["sourceDependencies"])).collect::<BTreeSet<_>>();let mut competition=crate::cognition::experience_kernel::selective_competence::build(&rows);
 if !coverage_complete{
  let b=&mut competition["body"];b["actualCoverageTransportIncomplete"]=json!(true);let cross=&mut b["actualCumulativeExactSourceMechanismCompetition"];
  cross["actualRecoverablePredecessorProposals"]=json!([]);cross["actualPreviouslyValidatedCoverageTransportComplete"]=json!(false);
  if let Some(rows)=cross["actualPairedCrossContextComparisons"].as_array_mut(){for r in rows{r["actualObservedCrossContextBehavioralDominance"]=json!(false);r["actualFullPreviouslyValidatedSuccessCoveragePreserved"]=json!(false);r["actualCoverageTransportIncompleteRequiresSourceReopening"]=json!(true);}}
  if let Some(rows)=cross["actualMechanismCandidates"].as_array_mut(){for r in rows{r["actualDirectlyDominatedOnRecordedCrossContextScope"]=json!(false);}}
  competition["digest"]=json!(hash(&competition["body"]));
 }
 seal(json!({"schema":SCHEMA,"actualSelectiveMechanismCompetition":competition,"witnesses":rows,"families":profiles,"sourceDependencies":roots,"boundedExtentIncomplete":truncated,"historicalValuesRetained":false,"actualCurrentWorldTruthEstablished":false,"activationAuthorized":false,"externalEffectsAuthorized":false}))
}
/// A fresh ordinary query may supply an independent original outcome
/// distinct from the premises used to construct/execute a conditional
/// mechanism. Retain the actual compact comparison, never a new universal
/// rule or a copy of the owner's answer. The current source lease remains
/// necessary; only existing reviewed Work can produce a durable activation.
fn remember_current_relational_comparisons(s:&Interaction,rows:&mut BTreeMap<String,Value>){
 let receipt=&s.answers["actualDocumentConceptProofPlanReuse"];if !sealed(receipt)||receipt["body"]["actualCurrentConclusionTruthEstablished"]!=false{return;}
 for plan in receipt["body"]["actualSourceConditionalProofPlanAlternatives"].as_array().into_iter().flatten(){
  let c=&plan["actualCurrentIndependentOutcomeComparison"];if c["actualIndependentSourceAndInputSeparation"]!=true||c["actualCurrentConditionalComparisonOnly"]!=true||c["actualWorldTruthEstablished"]!=false||!c["actualFrozenCandidatePrediction"].is_boolean()||!c["actualPredictionMatched"].is_boolean(){continue;}
  let composed=plan["actualOriginIsNewCompositionalHypothesis"]==true;
  let member_ids=if composed{strings(&plan["actualOriginalMemberWitnessDigests"])}else{plan["actualRetainedExperienceWitnessDigest"].as_str().map(|x|BTreeSet::from([x.to_owned()])).unwrap_or_default()};
  if member_ids.is_empty(){continue;}
  let members=rows.values().filter(|r|r["witnessDigest"].as_str().is_some_and(|x|member_ids.contains(x))&&r["independentQualificationEstablished"]==true&&r["externalEffectsAuthorized"]==false&&r["historicalValuesRetained"]==false).cloned().collect::<Vec<_>>();
  if members.len()!=member_ids.len(){continue;}
  if composed{let basis=&plan["actualSourceCompositionBasis"];if members.len()<2||!sealed(basis)||strings(&basis["body"]["witnesses"])!=member_ids{continue;}}
  let mut previous_content=BTreeSet::new();let mut prior_roots=BTreeSet::new();let mut disjoint=true;
  for member in &members{let content=pins(&member["originalEvidenceContentPins"]);let source=strings(&member["sourceDependencies"]);if content.is_empty()||source.is_empty()||!content.is_disjoint(&previous_content)||!source.is_disjoint(&prior_roots){disjoint=false;break;}previous_content.extend(content);prior_roots.extend(source);}
  if !disjoint{continue;}let prior=&members[0];
  let Some(program)=c["actualFrozenCurrentProgramDigest"].as_str().filter(|x|hex(x))else{continue;};let Some(previous)=plan["actualRetainedExplanationArtifactDigest"].as_str()else{continue;};
  let Ok(rule)=serde_json::from_value::<Rule>(plan["actualCurrentConditionalCandidateRule"].clone())else{continue;};
  let input=strings(&c["actualCurrentInputContentPins"]);let held=strings(&c["actualCurrentIndependentOutcomeContentPins"]);let input_roots=strings(&c["actualCurrentInputSourceRoots"]);let outcome_roots=strings(&c["actualIndependentCurrentOutcomeSourceRoots"]);
  if input.is_empty()||held.is_empty()||input_roots.is_empty()||outcome_roots.is_empty()||!input.is_disjoint(&held)||!input.is_disjoint(&previous_content)||!held.is_disjoint(&previous_content)||!input_roots.is_disjoint(&outcome_roots)||!c["actualObservedOutcomePolarity"].is_boolean()||c["actualPredictionMatched"]!=json!(c["actualFrozenCandidatePrediction"]==c["actualObservedOutcomePolarity"]){continue;}
  let original_mechanism=prior["artifactIdentity"].as_str().unwrap_or(previous);
  // A genuinely fresh vocabulary/context binding is evidence about the
  // same conditional source abstraction only when no premise/conclusion
  // projection or change of recursive computation was introduced. A
  // newly composed/projected algorithm keeps its own executable identity.
  let same_recurrence=(prior["originalEvidenceReceipt"]["actualIndependentRecurrentBehaviorQualified"]==true)==(plan["actualOriginIsPreviouslyQualifiedRecurrentMechanism"]==true);
  let preserved=!composed&&same_recurrence&&plan["actualCurrentArgumentRoleMapPreservesTemplate"]==true&&plan["actualCurrentInputOnlyDerivedMapping"]["actualSourceConclusionRoleProjection"].is_null();
  let original_id=if preserved||!composed&&plan["actualCurrentOwnedRelationalProofExecution"]["actualCurrentProgramIsExactQualifiedIncumbent"]==true{original_mechanism}else{program};
  let family=if original_id==original_mechanism{prior["typedFamily"].clone()}else{let mut slots=BTreeMap::new();json!({"kind":"native-relation-computation","premises":rule.premises.iter().map(|a|atom(a,&mut slots)).collect::<Vec<_>>(),"conclusion":atom(&rule.conclusion,&mut slots)})};
  let mut roots=prior_roots;roots.extend(input_roots.iter().cloned());roots.extend(outcome_roots.iter().cloned());let mut original_roots=roots.clone();for member in &members{original_roots.extend(strings(&member["originalEvidenceReceipt"]["originalSourceDependencies"]));}let historical_content=previous_content.clone();let mut construction=previous_content;construction.extend(input.iter().cloned());let content=construction.union(&held).cloned().collect::<BTreeSet<_>>();
  let comparison=json!({"sourceSha256":held.first(),"exactOriginalInputRelationDigest":c["actualExactCurrentOriginalInputRelationDigest"],"actualObservedOutcomePolarity":c["actualObservedOutcomePolarity"],"actualFrozenCandidatePrediction":c["actualFrozenCandidatePrediction"],"actualPredictionMatched":c["actualPredictionMatched"],"actualExactIndependentRelationalCase":c["actualExactIndependentRelationalCase"],"actualContextualRoleBindingDigest":plan["actualCurrentInputOnlyDerivedMapping"]["actualCurrentContextualRoleBindingDigest"],"actualFieldRoleBindingDigest":plan["actualCurrentInputOnlyDerivedMapping"]["actualCurrentFieldRoleBindingDigest"]});
  let e=json!({"actualComparisonDigest":hash(c),"actualCurrentProofPlanDigest":receipt["digest"],"actualRetainedOriginArtifactIdentity":original_mechanism,"actualSameOriginalSourceMechanismHypothesisTransferred":preserved,"actualCurrentDestinationRuleContract":json!({"conclusion":atom(&rule.conclusion,&mut BTreeMap::new())}),"actualRetainedOriginWitnessDigest":if composed{Value::Null}else{prior["witnessDigest"].clone()},"actualOriginalMemberWitnessDigests":member_ids,"actualCurrentCompositionalHypothesis":composed,"actualSourceCompositionBasisDigest":plan["actualSourceCompositionBasis"]["digest"],"actualFreshCurrentProgramDigest":program,"actualFrozenDestinationValueFreeRule":if transferred_retention::portable_candidate(&rule,program){json!(rule)}else{Value::Null},"actualHistoricalOriginContentPins":historical_content,"actualCurrentDestinationInputContentPins":input,"actualIndependentDestinationOutcomeContentPins":held,"actualCurrentSourceProofComparisonOnly":true,"actualCompactIndependentOutcomeComparisons":[comparison],"constructionContentPins":construction,"independentHeldContentPins":held,"originalSourceDependencies":original_roots,"actualCurrentOriginalInputSourceRoots":input_roots,"actualIndependentCurrentOutcomeSourceRoots":outcome_roots,"actualCurrentSourceEvidenceFactWitnessDigests":c["actualIndependentOutcomeFactWitnessDigests"],"conditionalMechanismNotSemanticTruth":true});
  let state=if c["actualPredictionMatched"]==true{"independently-observed-conditional-mechanism-comparison"}else{"contradicted-on-current-observations"};
  insert(rows,witness(&family,original_id,&family,&roots,&content,&e,state,true,"native-inductive-rule-outcome"));
 }
}
fn remember_document_proof_obligations(s:&Interaction,rows:&mut BTreeMap<String,Value>){
 let receipt=&s.answers["actualDocumentConceptProofPlanReuse"];if !sealed(receipt)||receipt["body"]["actualCurrentConclusionTruthEstablished"]!=false{return;}
 for p in receipt["body"]["actualSourceConditionalProofPlanAlternatives"].as_array().into_iter().flatten(){let mut roots=strings(&p["actualRetainedSourceDependencies"]);roots.extend(strings(&p["actualCurrentNativeRuleSources"]));roots.insert(s.source.clone());let Some(id)=p["actualRetainedExplanationArtifactDigest"].as_str()else{continue;};
 for raw in p["actualUnestablishedCurrentGroundPremises"].as_array().into_iter().flatten().chain(p["actualUnboundPrerequisiteRoles"].as_array().into_iter().flatten()).chain(std::iter::once(&p["actualCurrentQuery"]).filter(|_|p["actualIndependentDestinationOutcomeStillRequired"]==true)){let Ok(a)=serde_json::from_value::<Atom>(raw.clone())else{continue;};let typed=atom(&a,&mut BTreeMap::new());let family=json!({"kind":"semantic-role-requirement","logicalRole":a.predicate,"typedArguments":typed["argumentRoles"],"requiredOutcomeShape":{"kind":"source-qualified-conditional-premise"}});let e=json!({"actualCurrentConceptProofPlanDigest":receipt["digest"],"originalObjectiveDigest":asterion_store::persistence::hash(s.text.as_bytes()),"actualCurrentNativeRuleId":p["actualCurrentNativeRuleId"],"actualRetainedExplanationArtifactDigest":id,"actualTypedMissingRole":typed,"actualCurrentSourceProofNotEstablished":true,"actualIndependentDestinationOutcomeStillRequired":p["actualIndependentDestinationOutcomeStillRequired"],"historicalValuesRetained":false});insert(rows,witness(&family,id,&family,&roots,&BTreeSet::new(),&e,"conditional-proof-prerequisite-unestablished",false,"native-causal-obligation"));}
 }
}
/// Consolidate only on a terminal native observation, reusing actual
/// retained evidence. Knowledge and rule references are rebuilt from the
/// live canonical ReasonState so a source revision cannot retain stale
/// semantic facts. Prior assessed outcomes are independent evidence only.
/// A scoped replay comparison is retained only when the production evaluator
/// actually completed a program, the independently compared prior witness
/// remains present, and the fresh outcome came from a separate admitted
/// source cohort. This is not qualification of a new mechanism.
fn remember_current_executable_relational_comparisons(s:&Interaction,rows:&mut BTreeMap<String,Value>){
 let receipt=&s.answers["actualOrdinaryNativeAcquiredRelationalPrograms"];
 if !sealed(receipt)||receipt["body"]["actualCurrentOriginalOwnerSource"]!=s.source||receipt["body"]["actualWorldTruthEstablished"]!=false||receipt["body"]["externalEffectsAuthorized"]!=false{return;}
 for r in receipt["body"]["actualCurrentPredictions"].as_array().into_iter().flatten(){
  let comparison=&r["actualCurrentIndependentComparison"];
  let Some(passed)=comparison["actualMatched"].as_bool()else{continue;};
  let Some(program)=r["actualIndependentSourceProgramDigest"].as_str().filter(|x|hex(x))else{continue;};
  let Some(artifact)=r["actualRetainedCapsuleDigest"].as_str().filter(|x|hex(x))else{continue;};
  let profile=&r["actualHistoricalInterfaceProfile"];
  if r["actualWorldTruthEstablished"]!=false||!crate::cognition::experience_kernel::relational_application_contract::valid(profile)||profile["digest"]!=r["actualHistoricalInterfaceProfileDigest"]||r["actualCurrentExecutionReceipt"].is_null(){continue;}
  let Some(primary)=rows.values().find(|w|w["witnessDigest"]==r["actualPrimaryHistoricalWitnessDigest"]&&w["artifactIdentity"]==artifact&&w["epistemicState"]=="independent-native-success"&&w["independentQualificationEstablished"]==true&&w["originalEvidenceReceipt"]["actualExactExecutableCaseCoverageEstablished"]==true).cloned()else{continue;};
  let Some(case)=rows.values().find(|w|w["witnessDigest"]==r["actualHistoricalExperienceWitnessDigest"]&&w["artifactIdentity"]==artifact&&w["independentQualificationEstablished"]==true).cloned()else{continue;};
  let e=&case["originalEvidenceReceipt"];let old_fit=pins(&e["constructionContentPins"]);let old_held=pins(&e["independentHeldContentPins"]);
  let Some(original_case)=e["actualCompactIndependentExecutableCaseComparisons"].as_array().into_iter().flatten().find(|row|row["actualEvaluatedProgramDigest"]==program&&row["actualRelationalApplicationProfile"]==*profile&&crate::cognition::experience_kernel::executable_case_identity::verified_pin(row,&old_fit,&old_held).is_some_and(|(_,_,ok)|ok))else{continue;};
  let prior=pins(&r["actualHistoricalOriginContentPins"]);let expected=pins(&primary["originalEvidenceContentPins"]).union(&pins(&case["originalEvidenceContentPins"])).cloned().collect::<BTreeSet<_>>();
  let input=pins(&r["actualCurrentInputContentPins"]);let held=pins(&comparison["actualCurrentIndependentOutcomeContentPins"]);
  let input_roots=strings(&r["actualSourceRootCohort"]);let held_roots=strings(&comparison["actualCurrentIndependentOutcomeSourceRoots"]);
  if prior.is_empty()||prior!=expected||input.is_empty()||held.is_empty()||input_roots.is_empty()||held_roots.is_empty()||!input.is_disjoint(&prior)||!held.is_disjoint(&prior)||!input.is_disjoint(&held)||!input_roots.is_disjoint(&held_roots){continue;}
  // Durable ordinary comparison is distinct from an independently
  // qualified Work outcome. Archive only the exact independently reopened
  // native primary/case and separately re-openable original document
  // identities; retain no bytes, values, or historical answer text.
  let primary_roots=strings(&primary["sourceDependencies"]);let case_roots=strings(&case["sourceDependencies"]);
  let archive=if primary_roots==case_roots&&primary_roots.len()==1&&primary_roots.first().is_some_and(|p|p.starts_with("reviewed-work:"))&&primary["originalEvidenceReceipt"]["nativeOutcomeDigest"]==e["nativeOutcomeDigest"]&&primary["originalEvidenceReceipt"]["actualIndependentExecutableCaseStudyDigest"]==e["actualOriginalExecutableCaseStudyDigest"]{
   match(s.evidence.ordinary_comparison_document_pins(&input_roots),s.evidence.ordinary_comparison_document_pins(&held_roots)){
    (Ok(Some(input_sources)),Ok(Some(outcome_sources)))if input_sources.iter().filter_map(|r|r["sourceSha256"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>()==input&&outcome_sources.iter().filter_map(|r|r["sourceSha256"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>()==held=>{
     seal(json!({"schema":"asterion.control.ordinary-comparison-reopening-index/1","actualOriginalPremiseSources":input_sources,"actualIndependentOutcomeSources":outcome_sources,"actualHistoricalWorkSourceRoot":primary_roots.first(),"actualRetainedPrimaryQualificationExperienceId":primary["experienceId"],"actualRetainedNativeOutcomeDigest":e["nativeOutcomeDigest"],"actualRetainedOriginalIndependentCaseStudyDigest":e["actualOriginalExecutableCaseStudyDigest"],"actualRetainedOriginalExecutableCasePin":original_case["actualExactIndependentExecutableCase"]["digest"],"actualOriginalCapsuleArtifactDigest":artifact,"actualExactNativeProgramDigest":program,"historicalValuesRetained":false,"externalEffectsAuthorized":false}))
    },_=>Value::Null
   }
  }else{Value::Null};
  let mut roots=primary_roots;roots.extend(case_roots);roots.extend(input_roots.iter().cloned());roots.extend(held_roots.iter().cloned());
  let mut construction=prior;construction.extend(input.iter().cloned());let content=construction.union(&held).cloned().collect::<BTreeSet<_>>();
  let Ok(predicted)=serde_json::from_value::<Atom>(r["actualCurrentGroundedConclusion"].clone())else{continue;};
  let observed=if passed{predicted.clone()}else{predicted.opposite()};let mut target=predicted;target.negative=false;
  let source_case=seal(json!({"schema":"asterion.control.exact-independent-fresh-native-relational-application/1","actualOriginalPremiseContentPins":input,"actualOriginalOutcomeContentPins":held,"actualOriginalPremiseScopeDigest":r["actualCurrentPremiseFactSnapshotDigest"],"actualOriginalCommonValidityDigest":hash(&r["actualCurrentCommonValidity"]),"actualOriginalGroundedQueryIdentity":hash(&json!(target)),"actualObservedCompleteOutcomeDigest":hash(&json!(observed)),"actualIndependentOutcomeWitnessDigests":comparison["actualIndependentOutcomeWitnessDigests"],"historicalValuesRetained":false,"externalEffectsAuthorized":false}));
  let actual=json!({"actualExactIndependentFreshSourceCase":source_case,"actualMatched":passed,"actualCurrentInputDigest":r["actualCurrentInputDigest"],"actualCurrentPremiseFactSnapshotDigest":r["actualCurrentPremiseFactSnapshotDigest"],"actualCurrentCommonValidityDigest":hash(&r["actualCurrentCommonValidity"]),"actualCurrentExecutionReceiptDigest":hash(&r["actualCurrentExecutionReceipt"]),"actualCurrentIndependentOutcomeWitnessDigests":comparison["actualIndependentOutcomeWitnessDigests"],"actualCurrentTypedPredicateCorrespondenceDigest":hash(&r["actualCurrentTypedPredicateCorrespondence"]),"actualCurrentInputSourceRoots":input_roots,"actualIndependentOutcomeSourceRoots":held_roots,"actualCurrentInputContentPins":input,"actualIndependentOutcomeContentPins":held,"actualOnlyScopedTransferComparisonEstablished":true,"historicalValuesRetained":false,"externalEffectsAuthorized":false});
  let evidence=json!({"actualComparisonDigest":hash(&actual),"actualFreshRelationalApplicationComparison":actual,"actualRelationalApplicationProfile":profile,"actualEvaluatedProgramDigest":program,"actualRetainedPrimaryQualificationWitnessDigest":primary["witnessDigest"],"actualRetainedOriginalCaseWitnessDigest":case["witnessDigest"],"actualOrdinaryArchiveReopeningIndex":archive,"constructionContentPins":construction,"independentHeldContentPins":held,"actualCaseComparisonOnlyNotWholeProgramQualification":true});
  insert(rows,witness(&primary["typedFamily"],artifact,&primary["typedRole"],&roots,&content,&evidence,if passed{"independently-observed-native-relational-application-comparison"}else{"independently-observed-native-relational-application-counterexample"},true,"native-executable-outcome"));
 }
}
pub(super) fn observe(s:&mut Interaction,budget:u64,c:&AtomicBool){
 if budget<128||c.load(Ordering::Acquire){return;}let extent=(budget.min(usize::MAX as u64) as usize/4).max(1);
 let mut rows=BTreeMap::new();if valid_memory(&s.discourse[KEY]){
  let live=s.evidence.roots().map(str::to_owned).collect::<BTreeSet<_>>();let reopened=current_ordinary_reopenings(s);let artifacts=live_set(s);
  let old_rows=s.discourse[KEY]["body"]["witnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  let ordinary_concepts=ordinary_concept_experience::retained_ids(s,old_rows);
  for r in old_rows{if admissible_row(r)&&historical_row(r)&&ordinary_view_current(r,&live,&reopened,&artifacts)&&
    (!matches!(r["kind"].as_str(),Some(ordinary_concept_experience::KIND|ordinary_concept_experience::PAIRED))||r["experienceId"].as_str().is_some_and(|id|ordinary_concepts.contains(id))){rows.insert(r["experienceId"].as_str().unwrap_or("").into(),migrated_row(r));}}
 }
 let semantic_incomplete=semantic_objects(s,&mut rows,extent);if c.load(Ordering::Acquire){return;}existing_experience(s,&mut rows);if selected_work(s,&mut rows).is_err(){return;}
 // Independently replay original ordinary learned source relation once;
 // subsequent interaction reuses its exact revalidated source identity.
 let mut concept_pending=s.discourse["sourceOrdinaryConceptBridgeContinuations"].as_object().cloned().unwrap_or_default();
 match ordinary_concept_experience::collect(s,&rows,&mut concept_pending,budget/4,c){Ok(new)=>{for row in new{insert(&mut rows,Some(row));}},Err(e)=>{if s.answers.is_object(){s.answers["ordinaryConceptExperienceSourceRevalidationDeferred"]=json!(e);}}}
 if !concept_pending.is_empty(){let memory=if s.meaning_memory_grant==0{1024*1024}else{s.meaning_memory_grant/64};
  let mut kept=serde_json::Map::new();let mut used=0u64;for(key,row)in concept_pending{let cost=crate::cognition::workspace::serialized_extent(&row).unwrap_or(u64::MAX).saturating_mul(2);if used.saturating_add(cost)<=memory{used+=cost;kept.insert(key,row);}}
  s.discourse["sourceOrdinaryConceptBridgeContinuations"]=json!(kept);
 }else if let Some(body)=s.discourse.as_object_mut(){body.remove("sourceOrdinaryConceptBridgeContinuations");}

 let provisional=seal(json!({"witnesses":rows.values().collect::<Vec<_>>()}));if let Err(detail)=document_concept_proof_reuse::observe(s,&provisional,budget/4,c){if s.answers.is_object(){s.answers["documentConceptProofReuseUnresolved"]=json!(detail);}}remember_current_relational_comparisons(s,&mut rows);remember_current_executable_relational_comparisons(s,&mut rows);transferred_retention::consolidate(&mut rows);remember_document_proof_obligations(s,&mut rows);let too_many=semantic_incomplete;let value=bounded_build(rows.into_values().collect(),&live_set(s),too_many,s.meaning_memory_grant,&s.discourse[KEY]["body"],s.discourse[KEY].is_null()||valid_memory(&s.discourse[KEY]));if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[KEY]=value;
}
type CoverageComponents=BTreeMap<String,BTreeSet<BTreeSet<String>>>;
/// The exact value-free coverage manifest keeps known deferred source
/// obligations recoverable instead of permanently poisoning every future
/// competition with a sticky incomplete-transport boolean.
fn restore_coverage_manifest(previous:&Value)->(CoverageComponents,bool,Option<String>){
 let receipt=&previous["actualSourceEvidenceRetentionCoverage"]["actualRecoverableCoverageManifest"];
 if receipt["schema"]!="asterion.control.original-qualified-coverage-manifest/1"{
    return (BTreeMap::new(),previous["actualSelectiveMechanismCompetition"]["body"]["actualCoverageTransportIncomplete"]!=true,None);
 }
 let cohorts=receipt["sourceDependencyCohorts"].as_object();let mut entries=CoverageComponents::new();let mut valid=true;
 for(key,groups)in receipt["caseCoverageComponents"].as_object().into_iter().flatten(){if !hex(key){valid=false;continue;}
    for group in groups.as_array().into_iter().flatten().filter_map(Value::as_str){let roots=cohorts.and_then(|m|m.get(group)).map(strings).unwrap_or_default();if roots.is_empty()||hash(&json!(roots))!=group{valid=false;continue;}entries.entry(key.clone()).or_default().insert(roots);}
 }
 let complete=valid&&receipt["actualCompleteExpectedCaseManifestRetained"]==true&&receipt["actualExpectedCaseManifestDigest"]==hash(&json!(entries.keys().collect::<Vec<_>>()));
 let expected=receipt["actualExpectedCaseManifestDigest"].as_str().filter(|p|hex(p)).map(str::to_owned);(entries,complete,expected)
}
fn coverage_key_digest(components:&CoverageComponents)->String{hash(&json!(components.keys().collect::<Vec<_>>()))}
fn retain_coverage_manifest(components:&CoverageComponents,complete:bool,budget:usize,prior:&CoverageComponents,expected_unknown:Option<&str>)->Value{
 let mut cohorts=BTreeMap::<String,BTreeSet<String>>::new();let mut entries=BTreeMap::<String,BTreeSet<String>>::new();let mut used=256usize;let mut all=complete;
 // Prior acquired scopes compete first. Nothing about the current query's
 // vocabulary can erase an earlier independently validated case identity.
 for key in prior.keys().chain(components.keys().filter(|k|!prior.contains_key(*k))){let Some(alternatives)=components.get(key)else{continue;};
    let mut ids=BTreeSet::new();for roots in alternatives{let id=hash(&json!(roots));let added=if cohorts.contains_key(&id){0}else{serde_json::to_string(roots).map(|v|v.len()).unwrap_or(usize::MAX).saturating_add(id.len()+16)};
       let required=added.saturating_add(id.len()+8).saturating_add(if ids.is_empty(){key.len()+16}else{0});if used.saturating_add(required)>budget{all=false;continue;}used=used.saturating_add(required);cohorts.entry(id.clone()).or_insert_with(||roots.clone());ids.insert(id);
    }if !ids.is_empty(){entries.insert(key.clone(),ids);}else{all=false;}
 }
 json!({"schema":"asterion.control.original-qualified-coverage-manifest/1","caseCoverageComponents":entries,"sourceDependencyCohorts":cohorts,"actualExpectedCaseManifestDigest":if complete{json!(coverage_key_digest(components))}else{json!(expected_unknown)},"actualCompleteExpectedCaseManifestRetained":all,"actualExpectedKnownComponentCount":components.len(),"actualRetainedComponentCount":entries.len(),"historicalValuesRetained":false,"activationAuthorized":false,"externalEffectsAuthorized":false})
}
fn bounded_build(values:Vec<Value>,live:&BTreeSet<String>,mut incomplete:bool,memory_grant:u64,previous:&Value,previous_valid:bool)->Value{
 let physical=if memory_grant==0{1024*1024}else{(memory_grant/16).min(usize::MAX as u64)as usize};let row_budget=physical/4;
 let input_digest=hash(&json!(values.iter().map(|r|hash(r)).collect::<Vec<_>>()));let live_digest=hash(&json!(live));let input_incomplete=incomplete;
 let prior_retention=&previous["actualSourceEvidenceRetentionCoverage"];
 // All source rows have already been re-opened/revalidated by the caller.
 // Exact unchanged rows, live executable set and resource extent are the
 // same native competition, so do not repeat graph construction and all
 // historical candidate comparisons on ordinary unrelated turns.
 if previous_valid&&prior_retention["actualInputWitnessInventoryDigest"]==input_digest&&prior_retention["actualLiveExecutableArtifactSetDigest"]==live_digest&&prior_retention["actualTransportBudgetBytes"]==json!(physical)&&prior_retention["actualInputExtentIncomplete"]==json!(input_incomplete){return seal(previous.clone());}
 let current=crate::cognition::experience_kernel::selective_competence::cumulative_case_coverage_components(&values);
 let (prior,prior_complete,unknown)=if previous_valid{restore_coverage_manifest(previous)}else{(BTreeMap::new(),false,None)};
 // New observations can extend a known inventory. If older transport lost
 // even its exact manifest, only reopening its original full key digest
 // recovers coverage; the current producer cannot simply declare it reset.
 let recovered_unknown=!prior_complete&&unknown.as_ref().is_some_and(|pin|*pin==coverage_key_digest(&current));
 let expected_complete=prior_complete||recovered_unknown;let prior_reopened=prior.keys().all(|key|current.contains_key(key));
 let mut expected=prior.clone();for(key,cohorts)in &current{expected.entry(key.clone()).or_default().extend(cohorts.iter().cloned());}
 let manifest=retain_coverage_manifest(&expected,expected_complete,physical/4,&prior,unknown.as_deref());
 let manifest_roots=manifest["sourceDependencyCohorts"].as_object().into_iter().flatten().flat_map(|(_,v)|strings(v)).collect::<BTreeSet<_>>();
 let selection=continual_retention::select(values,live);let mut accepted=Vec::<Vec<Value>>::new();let mut bytes=0usize;
 for unit in selection.units{let n=unit.iter().map(|r|r.to_string().len()).sum::<usize>();if bytes+n<=row_budget{bytes+=n;accepted.push(unit);}else{incomplete=true;let counter=unit.into_iter().filter(continual_retention::negative).collect::<Vec<_>>();let n=counter.iter().map(|r|r.to_string().len()).sum::<usize>();if !counter.is_empty()&&bytes+n<=row_budget{bytes+=n;accepted.push(counter);}}}
 let mut value;loop{let rows=accepted.iter().flatten().cloned().collect::<Vec<_>>();let retained=rows.len();let omitted=selection.total_rows.saturating_sub(retained);let actual_incomplete=incomplete||omitted>selection.redundant_rows;
   let retained_components=crate::cognition::experience_kernel::selective_competence::cumulative_case_coverage_components(&rows);
   let coverage_complete=expected_complete&&prior_reopened&&current.keys().eq(retained_components.keys());
   value=build(rows,live,actual_incomplete,coverage_complete);let mut body=value["body"].clone();let mut deps=strings(&body["sourceDependencies"]);deps.extend(manifest_roots.iter().cloned());body["sourceDependencies"]=json!(deps);
   body["actualSourceEvidenceRetentionCoverage"]=json!({"actualOriginalWitnessCountConsidered":selection.total_rows,"actualCumulativeQualifiedCaseCoverageTransportComplete":coverage_complete,"actualRetainedWitnessCount":retained,"actualOmittedOrRedundantWitnessCount":omitted,"actualRedundantWitnessCount":selection.redundant_rows,"actualNonredundantOmittedWitnessCount":omitted.saturating_sub(selection.redundant_rows),"actualQualifiedArtifactCountConsidered":selection.qualified_artifacts,"actualConflictingArtifactCountConsidered":selection.actual_conflicting_artifacts,"actualTransportBudgetBytes":physical,"actualInputWitnessInventoryDigest":input_digest,"actualLiveExecutableArtifactSetDigest":live_digest,"actualInputExtentIncomplete":input_incomplete,"actualPreviouslyKnownCoverageReopened":prior_reopened&&expected_complete,"actualPreviouslyUnrecordedFullCoverageRecovered":recovered_unknown,"actualRecoverableCoverageManifest":manifest,"pairedSupportAndCounterevidencePreservedWhenAdmitted":true,"historicalSourceScopesRemainDistinct":true,"globalReplacementAuthorized":false});value=seal(body);let actual_bytes=value.to_string().len();if actual_bytes<=physical||accepted.is_empty(){break;}
   // Shrink the retained fair evidence prefix according to actual encoded
   // size, not one row at a time with repeated full competition rebuilding.
   let target=accepted.len().saturating_mul(physical).checked_div(actual_bytes.max(1)).unwrap_or(0).min(accepted.len().saturating_sub(1));accepted.truncate(target);incomplete=true;
 }
 value
}

pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{s.discourse[KEY]["body"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str)}
pub(super) fn retract(s:&mut Interaction,removed:&BTreeSet<String>){
 if !removed.is_empty(){if let Some(row)=s.discourse.as_object_mut(){row.remove("sourceOrdinaryConceptBridgeContinuations");}}
 if !valid_memory(&s.discourse[KEY]){return;}let old=&s.discourse[KEY]["body"];let surviving=old["witnesses"].as_array().into_iter().flatten().filter(|r|admissible_row(r)&&strings(&r["sourceDependencies"]).is_disjoint(removed)).cloned().collect::<Vec<_>>();
 let(mut expected,complete,unknown)=restore_coverage_manifest(old);for cohorts in expected.values_mut(){cohorts.retain(|roots|roots.is_disjoint(removed));}expected.retain(|_,cohorts|!cohorts.is_empty());
 let mut previous=old.clone();let physical=if s.meaning_memory_grant==0{1024*1024}else{(s.meaning_memory_grant/16).min(usize::MAX as u64)as usize};
 // The old digest can no longer certify an unknown omitted scope following
 // deletion. Preserve known surviving dependencies, and do not resurrect
 // any retired source merely by seeing a previously stored digest again.
 previous["actualSourceEvidenceRetentionCoverage"]["actualInputWitnessInventoryDigest"]=Value::Null;
 previous["actualSourceEvidenceRetentionCoverage"]["actualRecoverableCoverageManifest"]=retain_coverage_manifest(&expected,complete,physical/4,&expected,if removed.is_empty(){unknown.as_deref()}else{None});
 s.discourse[KEY]=bounded_build(surviving,&live_set(s),old["boundedExtentIncomplete"]==true,s.meaning_memory_grant,&previous,true);
}
pub(super) fn snapshot(s:&Interaction)->Value{
 let v=&s.discourse[KEY];if !valid_memory(v){return Value::Null;}
 let rows=v["body"]["witnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 if !rows.iter().any(|w|matches!(w["kind"].as_str(),Some(ordinary_concept_experience::KIND|ordinary_concept_experience::PAIRED))||w["originalEvidenceReceipt"]["actualFreshRelationalApplicationComparison"].is_object()){return v.clone();}
 let live=s.evidence.roots().map(str::to_owned).collect::<BTreeSet<_>>();let reopened=current_ordinary_reopenings(s);let artifacts=live_set(s);
 let (active,competitive)=ordinary_concept_experience::active_and_competitive(s,rows);
 let current=rows.iter().filter(|w|ordinary_view_current(w,&live,&reopened,&artifacts)&&
  (!matches!(w["kind"].as_str(),Some(ordinary_concept_experience::KIND|ordinary_concept_experience::PAIRED))||w["experienceId"].as_str().is_some_and(|id|competitive.contains(id)))).cloned().collect::<Vec<_>>();
 let inactive=competitive.difference(&active).cloned().collect::<BTreeSet<_>>();
 // Preserve exact historical success scopes for competitive retention;
 // a refuted rule is not thereby admitted as a current proposal.
 let mut body=if current.len()==rows.len(){v["body"].clone()}else{bounded_build(current,&live_set(s),true,s.meaning_memory_grant,&v["body"],true)["body"].clone()};
 if inactive.is_empty(){if let Some(row)=body.as_object_mut(){row.remove("actualInactiveOrdinarySourceMechanismWitnessIds");}}else{body["actualInactiveOrdinarySourceMechanismWitnessIds"]=json!(inactive);}
 seal(body)
}
