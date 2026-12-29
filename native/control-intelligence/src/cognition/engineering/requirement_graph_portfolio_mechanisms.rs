//! Reuse native executable mechanisms already invented by an earlier
//! original-objective route. The common requirement graph can compose
//! previously separate discoveries into new source architectures rather
//! than repeatedly trying to rediscover each callable. Only exact original
//! positive clause scope and typed pure code are admitted; neither source
//! package availability nor held assessment outcomes establish meaning.
use super::*;

#[derive(Clone)]
pub(super) struct Candidate{scope:BTreeSet<u64>,mechanism:Mechanism}
#[derive(Default)]
pub(in super::super) struct Portfolio{candidates:Vec<Candidate>,pub(super) report:Value}
fn source_scope(route:&Value)->BTreeSet<u64>{route["actualOriginalRequirementSourceScope"]["actualOriginalScopedMechanismRequirements"].as_array().into_iter().flatten().filter(|row|row["actualExactSourceMechanismScope"]==true).filter_map(|row|row["actualOriginalRequirement"].as_u64()).collect()}
fn expected_core(candidate:&Value,objective:&str,graph:&Value,p:&Value,input:&Value,output:&Value,scope:&BTreeSet<u64>)->Result<Option<Value>,String>{
 let native=digest("control.target-source-program",p)?;
 let explicit_pin=candidate["frozenProgramDigest"]==native||candidate["nativeProgramDigest"]==native||candidate["programDigest"]==native;
 let contract=&candidate["actualOriginalExecutableRequirementContract"];
 let exact_contract=contract.is_object()&&contract["actualSourceDerivedPublicInputContract"]==*input&&contract["actualSourceDerivedPublicOutputContract"]==*output;
 let source_span=candidate.get("actualOriginalUnchangedComputationClauseSpan").or_else(||contract.get("exactOriginalConditionSpan")).and_then(|v|span(v,objective));
 let clauses=graph["body"]["originalRequirementNodes"].as_array().ok_or("E_INTEGRITY: original portfolio requirement nodes")?;
 if !explicit_pin&&!exact_contract{return Ok(None);}
 // A typed source contract must be attached either to its exact original
 // computation span or the exact original requirement graph. A general
 // route scope report alone is not a callable contract.
 if !candidate["originalRequirementGraphDigest"].is_string()&&source_span.is_none(){return Ok(None);}
 if candidate["originalRequirementGraphDigest"].is_string()&&candidate["originalRequirementGraphDigest"]!=graph["digest"]{return Ok(None);}
 if exact_contract&&source_span.is_some_and(|(a,z)|scope.iter().any(|id|clauses.iter().find(|r|r["sourceClauseId"]==*id).and_then(|r|span(&r["predicateSpan"],objective)).is_none_or(|(l,r)|l<a||r>z))){return Ok(None);}
 Ok(Some(json!({"actualNativePublicProgramContentDigest":native,"actualOriginalFrozenPublicProgramPinMatched":explicit_pin,"actualTypedOriginalSourceContractMatched":exact_contract,"actualOriginalComputationSourceSpan":source_span,"actualOriginalRequirementGraphDigest":graph["digest"]})))
}
pub(in super::super) fn acquire(q:&Value,objective:&str,root:&str,graph:&Value,application:&Value,routes:&[Value],b:&mut Budget,c:&AtomicBool)->Result<Portfolio,String>{
 if graph["body"]["originalObjectiveSha256"]!=hash(objective)||graph["digest"]!=hash(&graph["body"].to_string()){return Err("E_INTEGRITY: original portfolio mechanism requirement scope changed".into());}
 let source_nodes=graph["body"]["originalRequirementNodes"].as_array().ok_or("E_INTEGRITY: original portfolio requirement nodes")?;
 let ids=source_nodes.iter().filter(|r|r["negativeDirectiveSignal"]!=true).filter_map(|r|r["sourceClauseId"].as_u64()).collect::<BTreeSet<_>>();
 // A pure mechanism is not the persistence, UI, effect, worker,
 // platform or authorization implementation of a whole source package.
 let boundary_ids=application["body"]["originalRequirementRoles"].as_array().into_iter().flatten().filter(|r|r["candidateArchitecturalBoundaryRoles"].as_array().is_some_and(|a|!a.is_empty())).filter_map(|r|r["originalRequirement"].as_u64()).collect::<BTreeSet<_>>();
 let mut candidates=vec![];let mut admitted=vec![];let mut deferred=vec![];let mut seen=BTreeSet::new();let mut bytes=0u64;let mut exhausted=false;
 let retained=&q["nativeApplicationRoleAssignmentContinuation"];if !retained.is_null()&&(retained["digest"]!=digest("control.application.role-assignment-continuation",&retained["body"])?||retained["body"]["externalEffectsAuthorized"]!=false){return Err("E_INTEGRITY: original portfolio role assignment source continuation changed".into());}let required_pins=if !retained.is_null(){Some(retained["body"]["actualPortfolioMechanismPins"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>())}else{None};
 // A resumed exact role-assignment frontier must see its same source
 // mechanism identities, not silently add newly discovered alternatives.
 if required_pins.as_ref().is_some_and(|p|p.is_empty()){return Ok(Portfolio{candidates,report:json!({"actualOriginalRoleAssignmentPortfolioPinnedEmpty":true,"actualHeldAssessmentsUsed":false})});}
 for row in routes{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original portfolio native mechanism acquisition".into());}
  if row["route"]=="original-requirement-graph-mechanism-construction"||row["route"]=="exact-complementary-native-application-source-construction"{continue;}
  let Some(candidate)=row.get("result")else{continue;};
  if candidate["originalObjective"]!=objective||candidate["sourceRoot"].as_str().is_some_and(|r|r!=root)||candidate["externalEffectsAuthorized"]==true||candidate["productionActivationAuthorized"]==true||candidate["publicationAuthorized"]==true{continue;}
  let scope=source_scope(row);if scope.is_empty()||!scope.is_subset(&ids)||!scope.is_disjoint(&boundary_ids){continue;}
  let p=candidate.get("program").or_else(||candidate.get("nativeFeatureProgram")).unwrap_or(&Value::Null);
  let input=candidate.get("derivedPublicInputInterface").or_else(||candidate.get("publicInput")).unwrap_or(&Value::Null);let output=candidate.get("derivedPublicOutputInterface").or_else(||candidate.get("publicOutput")).unwrap_or(&Value::Null);
  if p["schema"]!="asterion.program/1"||p["numericPolicy"]!="strict-reference-v1"||root_input(input).is_none()||!shape_valid(input)||!shape_valid(output)||analysis::pure_closed(p).is_err(){continue;}
  if input["fields"].as_object().is_some_and(|m|m.keys().any(|k|source_projection::record_field_optional(input,k))){continue;}
  let Some(binding)=expected_core(candidate,objective,graph,p,input,output,&scope)?else{continue;};
  let Some(files)=candidate["generatedFiles"].as_array().filter(|v|!v.is_empty())else{continue;};
  let mut manifest=BTreeMap::<String,String>::new();let mut valid=true;let mut source_bytes=0u64;
  for file in files{let(Some(path),Some(text),Some(pin))=(file["path"].as_str(),file["source"].as_str(),file["sha256"].as_str())else{valid=false;break;};
   if !super::super::super::repository::path_ok(path)||hash(text)!=pin||manifest.insert(path.to_owned(),pin.to_owned()).is_some(){valid=false;break;}source_bytes=source_bytes.saturating_add(text.len()as u64);
  }
  if !valid{continue;}let work=1+(source_bytes/4096);
  if b.remaining_steps()<1||b.remaining_primitive()<work{exhausted=true;break;}b.spend(1,work)?;
  let source_manifest=manifest.iter().map(|(path,pin)|json!({"path":path,"sha256":pin})).collect::<Vec<_>>();
  let source_pin=digest("control.application-integrated-source-content",&json!(source_manifest))?;
  if row["sourceCoverage"]["actualCandidateSourceContentDigest"]!=source_pin{continue;}
  let scope_evidence=source_nodes.iter().filter(|r|r["sourceClauseId"].as_u64().is_some_and(|id|scope.contains(&id))).map(|r|{
   let(a,z)=span(&r["predicateSpan"],objective).ok_or("E_SCOPE: original portfolio predicate span")?;
   Ok(json!({"actualOriginalRequirement":r["sourceClauseId"],"exactOriginalPredicateSpan":r["predicateSpan"],"exactOriginalPredicateSource":&objective[a..z]}))
  }).collect::<Result<Vec<_>,String>>()?;
  let identity=digest("control.original-portfolio-native-mechanism",&json!({"originalObjectiveSha256":hash(objective),"originalRequirementGraph":graph["digest"],"actualOriginalPositiveScope":scope,"sourceManifest":source_manifest,"program":p,"publicInput":input,"publicOutput":output}))?;
  if required_pins.as_ref().is_some_and(|pins|!pins.contains(identity.as_str()))||!seen.insert(identity.clone()){continue;}
  let source=json!({"actualNativePublicEntry":{"symbol":format!("portfolio_native_{}",&identity[..16]),"language":"native-derived"},"actualEarlierSourceRoute":row["route"],"actualEarlierOriginalSourceContentDigest":source_pin,"actualEarlierExecutableSourceManifest":source_manifest,"actualNativeSourceContractBinding":binding,"actualOriginalPositiveRequirementScopeEvidence":scope_evidence,"actualPortfolioOriginalRequirementIds":scope,"actualRetainedEarlierNativeMechanism":{"actualEarlierNativeProgramIdentity":identity,"actualRetainedPureNativeProgram":true,"actualOriginalSourceArchitectureLoweringStillRequired":true},"sourceRoot":root,"nativeProgramDigest":identity,"actualIndependentOriginalMeaningEstablished":false,"actualHeldEvaluationInputsOrOutputsImported":false});
  let value_bytes=(source.to_string().len()as u64).saturating_add(p.to_string().len()as u64).saturating_add(input.to_string().len()as u64).saturating_add(output.to_string().len()as u64).saturating_mul(4);
  if bytes.saturating_add(value_bytes)>b.memory_limit()/8{exhausted=true;deferred.push(json!({"actualOriginalRequirementScope":scope,"actualEarlierNativeProgramIdentity":identity,"actualOriginalPortfolioMechanismMemoryRenewalRequired":true}));break;}bytes=bytes.saturating_add(value_bytes);
  let mechanism=Mechanism{identity:identity.clone(),root:format!("{root}:portfolio-native:{identity}"),program:p.clone(),input:input.clone(),output:output.clone(),source,score:220};
  admitted.push(json!({"actualEarlierSourceRoute":row["route"],"actualOriginalRequirementScope":scope,"actualOriginalSourceManifestDigest":source_pin,"actualNativeMechanismIdentity":identity,"actualSourceCandidateNotIndependentQualification":true}));
  candidates.push(Candidate{scope,mechanism});
 }
 candidates.sort_by_key(|r|(r.scope.len(),r.scope.clone(),r.mechanism.identity.clone()));
 let missing=required_pins.as_ref().map(|pins|pins.iter().filter(|p|!candidates.iter().any(|r|r.mechanism.identity==**p)).map(|p|(*p).to_owned()).collect::<Vec<_>>()).unwrap_or_default();
 let report=json!({"actualAdmittedPortfolioSourceMechanisms":admitted,"actualOriginalPortfolioMechanismAcquisitionDeferred":deferred,"actualOriginalPortfolioMechanismResourceRenewalRequired":exhausted,"actualMissingRetainedPortfolioMechanismPins":missing,"actualHeldAssessmentsUsed":false,"actualPureOperationScopeDisjointFromOriginalBoundaryRequirements":true});
 Ok(Portfolio{candidates,report})
}
pub(super) fn single(portfolio:&Portfolio,id:u64)->Vec<Mechanism>{portfolio.candidates.iter().filter(|r|r.scope.len()==1&&r.scope.contains(&id)).map(|r|r.mechanism.clone()).collect()}
/// Aggregate only a completely uncovered set of exact original clauses.
/// Distinct original source options must not be erased, and overlapping
/// multi-clause packages are competing semantic decompositions rather than
/// permission to execute one arbitrarily or execute its shared clause twice.
pub(super) fn aggregate(portfolio:&Portfolio,groups:&mut [(Value,Vec<Node>)])->(Vec<Node>,Value){
 let mut available=BTreeMap::<u64,Vec<(usize,usize)>>::new();
 for(g,(_,nodes))in groups.iter().enumerate(){for(i,n)in nodes.iter().enumerate(){available.entry(n.id).or_default().push((g,i));}}
 let mut choices=BTreeMap::<BTreeSet<u64>,Vec<Mechanism>>::new();let mut rejected=vec![];
 for row in portfolio.candidates.iter().filter(|r|r.scope.len()>1){
  let admissible=row.scope.iter().all(|id|available.get(id).is_some_and(|loc|loc.len()==1&&groups[loc[0].0].1[loc[0].1].options.is_empty()));
  if admissible{choices.entry(row.scope.clone()).or_default().push(row.mechanism.clone());}
  else{rejected.push(json!({"actualOriginalRequirementScope":row.scope,"actualPortfolioMechanism":row.mechanism.identity,"actualOriginalExistingCompetenceOrScopeAmbiguityPreserved":true}));}
 }
 let mut aggregate=vec![];let mut consumed=BTreeSet::new();let mut report=vec![];
 for(scope,options)in &choices{
  if choices.keys().any(|other|other!=scope&&!other.is_disjoint(scope)){rejected.push(json!({"actualOriginalRequirementScope":scope,"actualOverlappingOriginalPortfolioScopeHypothesesPreserved":true}));continue;}
  let members=scope.iter().map(|id|{let(g,i)=available[id][0];&groups[g].1[i]}).collect::<Vec<_>>();
  let first=members.iter().min_by_key(|n|(n.span.0,n.id)).unwrap();let roles=members.iter().flat_map(|n|n.roles.iter().cloned()).collect();let source_span=(members.iter().map(|n|n.span.0).min().unwrap(),members.iter().map(|n|n.span.1).max().unwrap());
  let group=format!("source-portfolio-{}",first.id);aggregate.push(Node{id:first.id,scope:scope.clone(),group:group.clone(),roles,options:options.clone(),span:source_span});
  consumed.extend(scope.iter().copied());report.push(json!({"actualAggregateOriginalNodeIdentity":first.id,"actualExactNativePortfolioRequirementScope":scope,"actualCompetingSourceMechanisms":options.iter().map(|m|m.identity.clone()).collect::<Vec<_>>(),"actualOriginalClauseGraphScopePreserved":true}));
 }
 for(_,nodes)in groups{nodes.retain(|n|!consumed.contains(&n.id));}
 (aggregate,json!({"actualPortfolioAggregateSourceRoleHypotheses":report,"actualAdditionalPortfolioCandidateHypothesesNotUsedToErasePriorSource":rejected}))
}
