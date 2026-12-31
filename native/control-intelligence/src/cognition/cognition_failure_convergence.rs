//! Independently reproduced failure boundaries can converge on a shared
//! source mechanism. This does not equate static relevance with causation:
//! retain the common declaration and actual differing original contexts, and
//! hand that bounded candidate to the existing isolated source evolution Work.
use super::*;
fn original_pins(b:&Value)->BTreeSet<String>{let mut out=["originalObjectiveSha256","actualDeliveredTextSha256","correctionSha256","actualWorkResultPin"].iter().filter_map(|k|b[*k].as_str()).filter(|p|p.len()==64&&*p!=sha("").as_str()).map(str::to_owned).collect::<BTreeSet<_>>();for row in b["selectedReplayPrefix"].as_array().into_iter().flatten(){for k in ["textSha256","originalReplySha256"]{if let Some(p)=row[k].as_str(){out.insert(p.into());}}}out}
fn independent_input_pins(b:&Value)->BTreeSet<String>{let mut out=["originalObjectiveSha256","correctionSha256","actualWorkResultPin"].iter().filter_map(|k|b[*k].as_str()).filter(|p|p.len()==64&&*p!=sha("").as_str()).map(str::to_owned).collect::<BTreeSet<_>>();for row in b["selectedReplayPrefix"].as_array().into_iter().flatten(){if let Some(p)=row["textSha256"].as_str(){out.insert(p.into());}}out}
fn shape(contract:&Value)->String{let mut kinds=Vec::new();for row in contract["candidateObligations"].as_array().into_iter().flatten(){let roles=row["originalArgumentRoles"].as_array().into_iter().flatten().map(|r|json!([r["role"],r["relation"],r["syntacticRole"]]).to_string()).collect::<BTreeSet<_>>();kinds.push(json!([row["directiveMorphology"],row["negativeDirectiveSignal"],roles]).to_string());}kinds.sort();sha(&json!(kinds).to_string())}
struct Witness<'a>{failure:&'a Value,contract:Value,replay_digest:Value,gates:BTreeSet<String>,shape:String,route:String,pins:BTreeSet<String>,nodes:BTreeMap<String,Value>}
pub(super) fn converge(q:&Value,primary:&Value,nodes:&[Node],edges:&[(usize,usize,String)],c:&AtomicBool)->R<(Vec<Value>,Value)>{
 let Some(add)=q["additionalOriginalFailureObservations"].as_array()else{return Ok((vec![],Value::Null));};if add.is_empty(){return Ok((vec![],Value::Null));}if q["hostAllSelectedOriginalFailureScopesRevalidated"]!=true{return Err("E_SCOPE: exact additional independently selected original failure scopes".into());}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let input_extent=super::super::engineering::resident_bytes(&q["additionalOriginalFailureObservations"])?.saturating_mul(4);
 if input_extent>memory/3{return Err(format!("E_RESOURCE: exact selected independent failure scopes require {} bytes",input_extent.saturating_mul(3)));}
 let all=std::iter::once((primary,&q["actualReplayBoundaryEvidence"])).chain(add.iter().map(|r|(&r["failureObservation"],&r["actualReplayBoundaryEvidence"])));
 let mut distinct=BTreeSet::new();let mut conversations=BTreeSet::new();let mut used=BTreeSet::new();let mut out=Vec::new();let mut extent=Vec::new();let per_case_memory=memory/(add.len()as u64).saturating_add(2).max(1);
 for (failure,replay)in all{stop(c)?;let b=&failure["body"];let checked=capture(&json!({"failureBody":b,"grant":{"memoryBytes":memory}}),c)?;if checked["digest"]!=failure["digest"]||b["project"]!=primary["body"]["project"]{return Err("E_SCOPE: exact same-owner original failure identity changed".into());}
 let pin=original_pins(b);let input_pins=independent_input_pins(b);let conversation=st(b,"conversation")?;let id=st(&failure,"digest")?;if !distinct.insert(id.to_owned())||!conversations.insert(conversation.to_owned())||!used.is_disjoint(&input_pins){return Err("E_SCOPE: repeated or source-overlapping original failure scope".into());}used.extend(input_pins);
 let mut replay_q=json!({"actualReplayBoundaryEvidence":replay,"actualReplayKernelSourcePin":q["actualReplayKernelSourcePin"],"hostOriginalReplayScopeRevalidated":q["hostOriginalReplayScopeRevalidated"]});if replay.is_null(){replay_q["actualReplayBoundaryEvidence"]=Value::Null;}let Some(revalidated)=reviewed_replay(&replay_q,&failure)?else{continue;};let(gates,reproduced)=replay_gates(Some(revalidated));if gates.is_empty()||!reproduced{continue;}
 let original=st(b,"originalObjective")?;let correction=b["selectedOriginalCorrection"].as_str().unwrap_or("");let sem=objective(original,memory,c)?;let contract=sem["sourceObligationContract"].clone();let (selected,source_extent)=source_diagnosis(nodes,edges,b,original,correction,Some(revalidated),per_case_memory,q["grant"]["steps"].as_u64().unwrap_or(100000),c)?;extent.push(json!({"actualOriginalFailureDigest":failure["digest"],"actualSourceDiagnosisExtent":source_extent}));
 let mut supported=BTreeMap::new();for row in selected{let witnessed=row["relevanceWitnesses"].as_array().into_iter().flatten().any(|w|w["selectedOriginalRepliesReproducedInIsolatedReplay"]==true&&w["actualReplayBoundaryLiteralMatches"].as_array().is_some_and(|v|!v.is_empty()));if witnessed{if let Some(key)=row["component"]["declarationDigest"].as_str(){supported.insert(key.to_owned(),row);}}}
 let sh=shape(&contract);let route=b["actualWorkOperation"].as_str().unwrap_or("").to_owned();out.push(Witness{failure,contract,replay_digest:revalidated["digest"].clone(),gates,shape:sh,route,pins:pin,nodes:supported});
 }
 if out.len()<2||out[0].failure["digest"]!=primary["digest"]{return Ok((vec![],json!({"actualOriginalPerFailureSourceSearch":extent,"actualIndependentReproducedFailureCohorts":out.len(),"actualConvergenceEstablished":false})));}let mut common=BTreeMap::<String,Vec<usize>>::new();for(i,w)in out.iter().enumerate(){for k in w.nodes.keys(){common.entry(k.clone()).or_default().push(i);}}
 // Rank lightweight original declaration paths before materializing
 // repeated full failure evidence. Many independently observed domains
 // may converge on thousands of shared declarations.
 let mut ranked=Vec::<(String,Vec<usize>,u64,BTreeSet<String>,usize)>::new();
 for(key,indices)in common{stop(c)?;if indices.len()<2||!indices.contains(&0){continue;}let cohort=indices.iter().map(|i|&out[*i]).collect::<Vec<_>>();if cohort.iter().map(|w|(&w.shape,&w.route)).collect::<BTreeSet<_>>().len()<2{continue;}
  let gate_intersection=cohort.iter().skip(1).fold(cohort[0].gates.clone(),|p,w|p.intersection(&w.gates).cloned().collect());let mut seed_ids=BTreeSet::new();
  for w in &cohort{for r in w.nodes[&key]["relevanceWitnesses"].as_array().into_iter().flatten(){if r["actualReplayBoundaryLiteralMatches"].as_array().is_some_and(|a|!a.is_empty()){if let Some(id)=r["seed"]["declarationDigest"].as_str(){seed_ids.insert(id.to_owned());}}}}
  if gate_intersection.is_empty()&&seed_ids.len()<2{continue;}
  let min_rank=cohort.iter().filter_map(|w|w.nodes[&key]["rank"].as_u64()).min().unwrap_or(0);
  ranked.push((key,indices,min_rank,gate_intersection,seed_ids.len()));
 }
 ranked.sort_by(|a,b|b.1.len().cmp(&a.1.len()).then(b.2.cmp(&a.2)).then(a.0.cmp(&b.0)));let candidate_count=ranked.len();let mut retained=0u64;let mut admitted=Vec::new();
 for(key,indices,min_rank,gate_intersection,seed_count)in ranked{
  stop(c)?;let cohort=indices.iter().map(|i|&out[*i]).collect::<Vec<_>>();
  // Reserve the repeated actual contract and source-path evidence before
  // cloning it into the deliverable. A candidate too large for this grant
  // does not prevent other supported declarations from being investigated.
  let mut estimated=4096u64;
  for w in &cohort{
   estimated=estimated.saturating_add(super::super::engineering::resident_bytes(&w.contract)?).saturating_add(super::super::engineering::resident_bytes(&w.nodes[&key])?)
    .saturating_add(w.failure["body"]["originalObjective"].as_str().map_or(0,|t|t.len()as u64)).saturating_add(w.failure["body"]["selectedOriginalCorrection"].as_str().map_or(0,|t|t.len()as u64))
    .saturating_add((w.pins.len()as u64).saturating_mul(128)).saturating_add((w.gates.len()as u64).saturating_mul(256)).saturating_add(4096);
  }
  if retained.saturating_add(estimated.saturating_mul(2))>memory/10{continue;}
  let component=cohort[0].nodes[&key]["component"].clone();
  let original=cohort.iter().map(|w|json!({"failureDigest":w.failure["digest"],"originalObjective":w.failure["body"]["originalObjective"],"selectedOriginalCorrection":w.failure["body"]["selectedOriginalCorrection"],"originalSourceObligationContract":w.contract,"originalIndependentContentPins":w.pins,"actualReplayBoundaryEvidenceDigest":w.replay_digest,"actualReproducedGateLiterals":w.gates,"actualOriginalWorkOperation":w.route,"abstractSourceObligationShape":w.shape,"exactSourceConvergenceWitness":w.nodes[&key]})).collect::<Vec<_>>();
  let body=json!({"schema":"asterion.control.cross-domain-observed-native-failure-convergence/1","sharedOriginalSourceDeclaration":component,"actualIndependentFailureWitnesses":original,"sharedActualReplayBoundaryLiterals":gate_intersection,"distinctExactGateBearingSourceSeedCount":seed_count,"minimumSourceRelevanceRank":min_rank,"actualCrossDomainFailureCount":cohort.len(),"actualRuntimeCausalDefectEstablished":false,"requiresIsolatedCandidateSourceAndIndependentBehaviorReplay":true,"externalEffectsAuthorized":false,"productionKernelActivationAuthorized":false});
  let row=json!({"body":body,"digest":json_sha(&body)?});let bytes=super::super::engineering::resident_bytes(&row)?.saturating_mul(2);if retained.saturating_add(bytes)>memory/10{continue;}retained+=bytes;admitted.push(row);
 }
 let report=json!({"actualOriginalPerFailureSourceSearch":extent,"actualIndependentReproducedFailureCohorts":out.len(),"actualStaticConvergenceCandidateCount":candidate_count,"actualRetainedConvergenceCandidateCount":admitted.len(),"actualResourceDeferredConvergenceCandidateCount":candidate_count.saturating_sub(admitted.len()),"actualNoRuntimeCauseClaim":true});
 Ok((admitted,report))
}
