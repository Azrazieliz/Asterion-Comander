//! Shared native presence appraisal and initiative. This is the ordinary
//! intelligence's current evidence/goal/communication continuity, not an
//! independent persona or affect-driven authorization policy. Sensor-derived
//! references survive only while their original reviewed sources do.
use super::*;
#[path="source_presence_intent_needs.rs"] mod source_presence_intent_needs;
#[path="source_presence_memory_followup.rs"] mod source_presence_memory_followup;
#[path="source_presence_evolution.rs"] mod source_presence_evolution;
#[path="source_presence_operational_context.rs"] mod source_presence_operational_context;
pub(super) fn current_foreground_operational_context(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{source_presence_operational_context::current(s,grant,c)}
#[path="source_native_presence_goal_continuity.rs"] mod source_native_presence_goal_continuity;
#[path="source_native_objective_frontier.rs"] mod source_native_objective_frontier;
#[path="source_native_observed_procedure_planning.rs"] mod source_native_observed_procedure_planning;
#[path="source_native_goal_evidence_context.rs"] mod source_native_goal_evidence_context;
pub(in crate::cognition::workspace) fn conditional_knowledge_applicability(reading:&Value,guards:&[Value],targets:&[Value],relations:&[Value])->Option<Value>{source_native_goal_evidence_context::conditional_knowledge_applicability(reading,guards,targets,relations)}
pub(in crate::cognition::workspace) fn describe_conditional_applicability(v:&Value,language:&str)->Option<String>{source_native_goal_evidence_context::describe_conditional_applicability(v,language)}
const FIELD:&str="nativeUnifiedPresenceContinuity";
const SCHEMA:&str="asterion.control.native-unified-presence-continuity/1";
fn stop(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: native presence continuity".into())}else{Ok(())}}
fn hash(v:&Value)->String{asterion_store::persistence::hash(v.to_string().as_bytes())}
fn exact_hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn strings(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
fn source_terms(v:&str)->BTreeSet<String>{v.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|x|x.len()>2&&!matches!(*x,"the"|"and"|"what"|"which"|"source"|"actual"|"current"|"region"|"meaning"|"evidence")).map(str::to_owned).collect()}
struct Live<'a>{roots:BTreeSet<String>,reviewed_roots:BTreeSet<String>,evidence:&'a super::evidence::Evidence,time:Option<i64>}
impl<'a> Live<'a>{
 fn new(s:&'a Interaction)->Self{
  let mut roots=meaning_context::roots(s);roots.extend(super::dialogue::live_context_source_roots(s));roots.insert(s.source.clone());let revoked=s.evidence.current_scope_revoked_roots();let reviewed_roots=if s.evidence.source_packet_generation_current(){s.evidence.roots().filter(|r|!revoked.contains(*r)).map(str::to_owned).collect::<BTreeSet<_>>()}else{BTreeSet::new()};
  roots.extend(reviewed_roots.iter().cloned());roots.retain(|r|!revoked.contains(r));Self{roots,reviewed_roots,evidence:&s.evidence,time:s.time}
 }
 fn fact(&self,root:&str,id:&str)->Option<&Fact>{if !self.reviewed_roots.contains(root){return None;}self.evidence.original_perceptual_fact(root,id,self.time)}
 fn proof_ref(&self,root:&str,id:&str)->Option<Value>{
  self.fact(root,id)?;let proofs=self.evidence.original_visual_fact_proofs(id,&BTreeSet::from([root.to_owned()]),self.time);let [(source,digest)]=proofs.as_slice()else{return None;};
  (source==root).then(||json!({"sourceRoot":source,"sourceFactId":id,"sourceFactDigest":digest}))
 }
 fn valid_ref(&self,r:&Value)->bool{let(Some(root),Some(f),Some(d))=(r["sourceRoot"].as_str(),r["sourceFactId"].as_str(),r["sourceFactDigest"].as_str())else{return false;};self.proof_ref(root,f).is_some_and(|p|p["sourceFactDigest"]==d)}
 fn valid(&self,v:&Value)->bool{let roots=strings(&v["actualSourceRoots"]);!roots.is_empty()&&roots.is_subset(&self.roots)&&strings(&v["actualReviewedPerceptualRoots"]).is_subset(&self.reviewed_roots)&&v["actualReviewedSourceFactReferences"].as_array().is_some_and(|r|r.iter().all(|x|self.valid_ref(x)))&&v["originalUtteranceSource"].as_str().is_some_and(|r|self.roots.contains(r))}
}
fn sealed(v:&Value)->bool{if v["schema"]!=SCHEMA{return false;}let mut body=v.clone();let Some(row)=body.as_object_mut()else{return false;};row.remove("digest");v["digest"].as_str()==Some(hash(&body).as_str())}
fn prior_rows(s:&Interaction,live:&Live)->Vec<Value>{let p=&s.discourse[FIELD];if !sealed(p){return vec![];}p["actualRetainedPresenceObservations"].as_array().into_iter().flatten().filter(|r|live.valid(r)).cloned().collect()}
/// Shared inquiry candidates use a stable semantic outcome identity, not
/// the current presentation turn. Only actual foreground display can
/// retire a pending optional candidate as delivered.
pub(super) fn reviewed_inquiry_initiative_key(source:&str,identity:&str,outcome:&Value,roots:&BTreeSet<String>)->String{need_key("native-live-shared-purpose-reassessment",source,&json!([identity,outcome,roots]))}
pub(super) fn reviewed_displayed_initiative_keys(s:&Interaction)->BTreeSet<String>{
 if meaning_context::ephemeral_elysium_context(s).is_none()||s.discourse[FIELD].is_null(){return BTreeSet::new();}
 let live=Live::new(s);let prior=prior_rows(s,&live);
 source_presence_evolution::displayed(s,&live,&prior).into_iter().filter_map(|r|r["actualPresenceInitiativeIdentity"].as_str().map(str::to_owned)).collect()
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut delivery_roots=super::source_speech_expression::retained_delivery_roots(s);delivery_roots.extend(super::source_elysium_av_context::pending_visual_roots(s));if s.discourse[FIELD].is_null()&&s.discourse[source_native_presence_goal_continuity::field()].is_null()&&s.discourse[source_native_goal_evidence_context::field()].is_null()&&s.discourse[source_native_objective_frontier::field()].is_null()&&s.discourse[source_native_observed_procedure_planning::field()].is_null(){return delivery_roots;}let live=Live::new(s);let mut roots=if s.discourse[FIELD]["schema"]==SCHEMA{prior_rows(s,&live).iter().flat_map(|r|strings(&r["actualSourceRoots"])).collect::<BTreeSet<_>>()}else{BTreeSet::new()};roots.extend(source_native_presence_goal_continuity::roots(s,&live));roots.extend(source_native_goal_evidence_context::roots(s,&live));roots.extend(source_native_objective_frontier::roots(s,&live));roots.extend(source_native_observed_procedure_planning::roots(s,&live));roots.extend(delivery_roots);roots}
/// A source-root tombstone must remove nested copies as well as root indexes.
/// The already validated source-specific state can survive only when the
/// exact original evidence and its separately admitted dependencies do.
pub(super) fn value_disjoint(v:&Value,removed:&BTreeSet<String>)->bool{let mut stack=vec![v];while let Some(v)=stack.pop(){match v{Value::String(s) if removed.contains(s)=>return false,Value::Array(a)=>stack.extend(a),Value::Object(o)=>{if o.keys().any(|k|removed.contains(k)){return false;}stack.extend(o.values());},_=>{}}}true}
pub(super) fn surviving_after_retraction(s:&Interaction,removed:&BTreeSet<String>)->BTreeMap<String,Value>{
 let mut out=BTreeMap::new();if s.evidence.source_packet_lease().is_none()||!s.source.starts_with("transient:"){return out;}
 if let Some(record)=super::source_elysium_av_context::surviving_pending_visual(s,removed){out.insert(super::source_elysium_av_context::pending_visual_field().into(),record);}
 let live=Live::new(s);
 let original=&s.discourse[FIELD];let prior=prior_rows(s,&live).into_iter().filter(|r|value_disjoint(r,removed)).collect::<Vec<_>>();
 if !prior.is_empty(){let discarded=original["actualRetainedPresenceObservations"].as_array().map_or(0,Vec::len).saturating_sub(prior.len());let mut state=json!({"schema":SCHEMA,"actualRetainedPresenceObservations":prior,"actualSourcePresenceObservationsNotRetainedUnderCurrentMemory":original["actualSourcePresenceObservationsNotRetainedUnderCurrentMemory"].as_u64().unwrap_or(0),"actualSourcePresenceObservationsExcludedAfterSourceRetirement":discarded,"sourceReferenceStateOnly":true,"rawMediaOrSourceTextRetained":false,"externalEffectsAuthorized":false});state["digest"]=json!(hash(&state));out.insert(FIELD.into(),state);}
 let goals=source_native_presence_goal_continuity::surviving(s,&live,removed);if goals.is_object(){out.insert(source_native_presence_goal_continuity::field().into(),goals);}let assessments=source_native_goal_evidence_context::surviving(s,&live,removed);if assessments.is_object(){out.insert(source_native_goal_evidence_context::field().into(),assessments);}out
}
pub(super) fn contextual_objective_source_evidence(s:&Interaction,identity:&str)->Value{let live=Live::new(s);source_native_goal_evidence_context::context(s,&live,identity)}
pub(super) fn goal_purpose_refinement(proof:&Value,language:&str)->Option<(String,Value)>{source_native_goal_evidence_context::goal_purpose_refinement(proof,language)}
pub(super) fn goal_evidence_change_description(record:&Value,language:&str)->Option<String>{source_native_goal_evidence_context::describe_evidence_change(record,language)}
pub(super) fn goal_evidence_latest_comparison(record:&Value,language:&str)->Option<(String,Value)>{source_native_goal_evidence_context::latest_comparison(record,language)}
pub(super) fn goal_evidence_comparison_explanation(s:&Interaction,comparison:&Value,language:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{source_native_goal_evidence_context::explain_comparison(s,comparison,language,grant,c)}
pub(super) fn active_original_source_goals(s:&Interaction)->Vec<Value>{if s.discourse[source_native_presence_goal_continuity::field()].is_null(){return vec![];}let live=Live::new(s);source_native_presence_goal_continuity::active_original_goal_records(s,&live)}
pub(super) fn contextual_goal_references(s:&Interaction,scene:&Value)->Vec<Value>{let live=Live::new(s);let mut out=source_native_presence_goal_continuity::contextual_templates(s,&live,scene);out.extend(source_native_objective_frontier::contextual_templates(s,&live,scene));out}
fn scene(s:&Interaction)->&Value{if s.answers["sharedVisualGoalEvidence"]["actualNativeUnifiedVisualScene"].is_object(){&s.answers["sharedVisualGoalEvidence"]["actualNativeUnifiedVisualScene"]}else{&s.answers["actualNativeUnifiedVisualScene"]}}
#[derive(Clone)]struct Need{key:String,source:String,text:String,kind:String,roots:BTreeSet<String>,refs:Vec<Value>,score:i32}
fn need_key(kind:&str,source:&str,subject:&Value)->String{hash(&json!([kind,source,subject]))}
fn scene_needs(s:&Interaction,live:&Live,scene:&Value,answer:&str,grant:&Value,c:&AtomicBool)->Result<(Vec<Need>,usize),String>{
 let mut out=Vec::new();let query=source_terms(&s.text);let mut work=grant["work"].as_u64().unwrap_or(4096)/16;
 let mut labels=BTreeMap::<&str,BTreeSet<&str>>::new();for p in scene["conceptCandidates"].as_array().into_iter().flatten(){if let(Some(id),Some(phrase))=(p["occurrence"].as_str(),p["phrase"].as_str()){labels.entry(id).or_default().insert(phrase);}}
 let mut prior_exact=BTreeMap::<&str,BTreeSet<&str>>::new();for (_,r) in scene["relations"].as_object().into_iter().flatten(){if r["relation"]!="roleRecurrence"||r["status"]!="conditional"||!r["sourceRelation"].as_str().is_some_and(|x|x.contains("exact unchanged source region pixels")){continue;}let(Some(a),Some(b))=(r["from"].as_str(),r["to"].as_str())else{continue;};if r["sourceFacts"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|r|live.valid_ref(r))){prior_exact.entry(b).or_default().insert(a);}}
 let mut deferred=scene["actualAttentionAgenda"]["actualDeferredAttentionSourceOccurrenceIds"].as_array().map_or(0,Vec::len);
 for r in scene["actualAttentionAgenda"]["actualPrioritizedSourceEvidenceNeeds"].as_array().into_iter().flatten(){
  stop(c)?;if work==0{deferred+=1;continue;}work-=1;let(Some(id),Some(root),Some(text))=(r["actualSourceOccurrence"].as_str(),r["actualSourceRoot"].as_str(),r["conditionalNextEvidenceNeed"].as_str())else{continue;};
  let refs=r["actualSourceFactReferences"].as_array().into_iter().flatten().filter(|v|live.valid_ref(v)).cloned().collect::<Vec<_>>();if refs.is_empty()||!live.roots.contains(root){continue;}
  let mut roots=BTreeSet::from([root.into(),s.source.clone()]);roots.extend(refs.iter().filter_map(|v|v["sourceRoot"].as_str().map(str::to_owned)));
  let role=labels.get(id).cloned().unwrap_or_default();let typed=r["actualTypedGoalObligationId"].is_string()&&r["actualNativeGoalObligation"].is_object();
  let relevant=role.iter().flat_map(|x|source_terms(x)).filter(|x|query.contains(x)).count()as i32;let explicit=r["actualRelevantObjectiveTerms"].as_array().map_or(0,Vec::len)as i32;
  let joint=r["actualJointInterpretationEvidenceNeeds"].as_array().map_or(0,Vec::len)as i32;let conflict=r["actualCounterevidenceHypothesisIds"].as_array().map_or(0,Vec::len)as i32;
  if !typed&&relevant+explicit+joint+conflict==0&&r["actualSurvivingIncrementalVoiceSourceCue"]!=true{continue;}
  let role_signature=role.iter().map(|x|x.to_lowercase()).collect::<Vec<_>>();let point=if role.is_empty(){"that source region".into()}else if role.len()>3{format!("the region with {} competing candidate meanings",role.len())}else{format!("the region with candidate meanings {}",role.into_iter().map(|x|format!("‘{x}’")).collect::<Vec<_>>().join(" / "))};
  let proposed=format!("For {point}, the useful next step is to {text}. This is a review proposal, not a new observation.");
  if answer.contains(text){continue;}
  let mut anchor=id.to_owned();let mut seen=BTreeSet::new();
  while seen.insert(anchor.clone()){
   let next=prior_exact.get(anchor.as_str()).filter(|p|p.len()==1).and_then(|p|p.iter().next().copied());
   let Some(next)=next else{break;};anchor=next.into();
  }
  let anchor_root=scene["occurrences"][&anchor]["sourceRoot"].as_str().unwrap_or(root);
  let key=need_key("source-attention",anchor_root,&json!([anchor,role_signature,r["actualCompetingRoleMeaningCount"],r["actualCounterevidenceHypothesisIds"],r["actualNativeGoalObligation"],text]));
  out.push(Need{key,source:id.into(),kind:"source-attention".into(),text:proposed,roots,refs,score:i32::from(typed)*10+explicit*3+relevant*4+joint*4+conflict*5+if r["actualSurvivingIncrementalVoiceSourceCue"]==true{3}else{0}});
 }Ok((out,deferred))
}
fn native_conversation_needs(s:&Interaction,answer:&str)->Vec<Need>{
 let mut out=Vec::new();let plan=&s.answers["sourceConversationalTurnPlan"];
 // The existing native interpretation has independently formulated these
 // actual communication moves. Never generate an unrelated task or repeat
 // a question already delivered by the ordinary assistant.
 for r in plan["communicationMoves"].as_array().into_iter().flatten(){let Some(text)=r["text"].as_str().filter(|x|!x.trim().is_empty()&&x.len()<=800)else{continue;};
  if answer.contains(text)||!r["operator"].as_str().is_some_and(|x|x.contains("clarif")||x.contains("inquiry")||x.contains("partial")){continue;}
  let key=need_key("native-open-meaning",&s.source,&json!([r["operator"],r["actualResponseReceiptDigest"],text]));
  out.push(Need{key,source:s.source.clone(),kind:"native-open-meaning".into(),text:text.into(),roots:BTreeSet::from([s.source.clone()]),refs:vec![],score:8});
 }
 // Evidence inquiry is grounded in the actual native missing-observation
 // contract, not a made-up future task.
 let gap=&s.answers["evidenceGap"];if gap["observationEstablished"]==false{if let Some(t)=gap["candidateObservation"].as_object(){let p=t.get("predicate").and_then(Value::as_str).unwrap_or("").replace('_'," ");if !p.is_empty()&&p.len()<=100&&!answer.contains(&p){
  let key=need_key("native-evidence-obligation",&s.source,&gap["candidateObservation"]);out.push(Need{key,source:s.source.clone(),kind:"native-evidence-obligation".into(),text:format!("The unresolved relationship about ‘{p}’ needs a separately supported observation before I can settle the answer."),roots:BTreeSet::from([s.source.clone()]),refs:vec![],score:6});
 }}}
 out
}
/// Elysium's initiative also follows the actual native document proof frontier,
/// rather than ranking only completed work or visual/utterance cues. A missing
/// premise is a useful proposed inquiry only if the original rule is still
/// within the current source grant. It never becomes an asserted world fact.
fn document_needs(s:&Interaction,live:&Live,grant:&Value,c:&AtomicBool,answer:&str)->Result<(Vec<Need>,BTreeMap<String,Value>),String>{
 let composition=&s.answers["crossFormatOriginalDocumentRoleReading"]["actualSourceDiscourseComposition"];
 if composition.is_null(){return Ok((vec![],BTreeMap::new()));}
 let docs=s.evidence.explanatory_document_refs()?;let mut result=Vec::new();let mut speech=BTreeMap::new();let mut seen=BTreeSet::new();
 let mut work=grant["work"].as_u64().unwrap_or(4096)/32;
 for row in composition["unresolvedOriginalRulePremises"].as_array().into_iter().flatten(){
  stop(c)?;if work==0{break;}work-=1;
  let witness=&row["originalRuleReceipt"];let Some(root)=witness["actualOriginalSourceRoot"].as_str()else{continue;};
  let Some((a,b))=witness["exactOriginalClauseByteSpan"][0].as_u64().zip(witness["exactOriginalClauseByteSpan"][1].as_u64())else{continue;};
  if !live.reviewed_roots.contains(root)||!docs.iter().any(|(r,sha,scope,text)|*r==root&&witness["actualOriginalSourceSha256"]==*sha&&witness["actualOriginalSourceScopeDigest"]==scope.as_str()&&text.get(a as usize..b as usize).is_some_and(|v|witness["exactOriginalClauseSha256"]==exact_hash(v))){continue;}
  for atom in row["unestablishedPremises"].as_array().into_iter().flatten(){
   stop(c)?;if work==0{break;}work-=1;
   let key=need_key("native-document-prerequisite",root,&json!([witness,atom]));if !seen.insert(key.clone()){continue;}
   let Some(leaf)=dialogue::realize_document_conclusion_receipt(s,atom,grant,c)?else{continue;};let Some(premise)=leaf["text"].as_str()else{continue;};let premise=premise.trim().trim_end_matches(['.','。']);if premise.is_empty()||answer.contains(premise){continue;}
   let(locale,prefix,suffix)=match s.language.as_str(){"fr"=>("fr","Une condition de la source reste à établir : ",". Il faudrait vérifier cette condition avant de conclure."),"de"=>("de","Eine Voraussetzung der Quelle bleibt ungeklärt: ",". Sie sollte vor der Schlussfolgerung geprüft werden."),"ja"=>("ja","資料の未確認条件があります：","。結論の前にこの条件を確認する必要があります。"),_=>("en","One prerequisite in the source is still unestablished: ",". Checking it would help settle the conclusion.")};
   let text=format!("{prefix}{premise}{suffix}");let fragments=vec![super::source_speech_expression::generated_source_language_fragment(prefix,locale),leaf.clone(),super::source_speech_expression::generated_source_language_fragment(suffix,locale)];
   if let Some(map)=super::source_speech_expression::source_explanation_language_map(&text,&fragments,&[json!({"text":premise,"origin":witness,"actualPronunciationContextLanguage":locale})],witness){speech.insert(key.clone(),map);}
   result.push(Need{key,source:root.into(),text,kind:"native-document-prerequisite".into(),roots:BTreeSet::from([root.into(),s.source.clone()]),refs:vec![],score:8});
  }
 }
 Ok((result,speech))
}
fn appraisal(s:&Interaction,scene:&Value,prior:&[Value])->Value{
 let status=s.answers["status"].as_str().unwrap_or("");let proved=s.answers["closureComplete"]==true&&matches!(status,"supported"|"refuted")||s.answers["actualMeaningCommunicativeProgram"]["allCurrentAnswerBindingsRealized"]==true;
 let complete=s.phase=="done";let joint=&scene["actualJointSceneInference"];let unresolved=joint["actualCompetingInterpretationEvidenceNeeds"].as_array().map_or(0,Vec::len);let counter=scene["semanticHypotheses"].as_array().into_iter().flatten().filter(|r|r["counterRelations"].as_array().is_some_and(|v|!v.is_empty())).count();
 let open=scene["objectiveInterpretation"]["actualCompetingRoleMeaningGroups"].as_array().map_or(0,Vec::len);
 let alternatives=s.interpretations.as_array().map_or(0,Vec::len);
 let scope_proof=scene["actualCanonicalMeaningGraphProof"]["actualSelectedSourceRelationProofs"].as_array().map_or(0,Vec::len);
 let uncertainty: f64=if proved{0.14}else if !complete{0.92}else if scope_proof>0{(0.35+0.07*(unresolved+counter+open)as f64).min(0.90)}else if alternatives>1{0.82}else{0.55};
 let acoustic=&s.answers["actualNativeConditionalAcousticClarification"];
 let competing_acoustic_meanings=if acoustic["actualCompleteSemanticReadingsCompared"]==true&&acoustic["actualOriginalUtteranceSource"]==s.source{acoustic["actualObservedDistinctAlternativeMeaningCount"].as_u64().unwrap_or(0)}else{0};
 // An answer proof for the accepted transcript is not evidence that the
 // sound had only that meaning. Distinct actual readings affect reserve,
 // without altering the original proof or inventing owner affect.
 let uncertainty=uncertainty.max(competing_acoustic_meanings as f64/(1.+competing_acoustic_meanings as f64));
 let progress=if proved{0.85}else if !complete{0.10}else if scope_proof>0{0.62}else{0.42};
 let revision=scene["actualPerceptualWorkingMemoryRevision"]["actualNewlyAdmittedOccurrenceCount"].as_u64().unwrap_or(0);
 let count=scene["actualPerceptualWorkingMemoryRevision"]["actualCurrentOccurrenceCount"].as_u64().unwrap_or(0);
 let novelty=if count>0{(revision as f64/count as f64).clamp(0.,1.)}else{1./(1.+prior.len()as f64).sqrt()};
 let interest=(0.20+0.45*novelty+0.35*uncertainty).clamp(0.,1.);
 let concentration=(0.30+0.04*(unresolved+counter+open).min(10)as f64+0.22*uncertainty).clamp(0.,1.);
 let prior_mean=|key:&str,current:f64|{let v=prior.iter().filter_map(|r|r["actualCognitiveAppraisal"][key].as_f64().filter(|v|v.is_finite())).collect::<Vec<_>>();if v.is_empty(){current}else{(v.iter().sum::<f64>()+current)/(v.len()+1)as f64}};
 json!({"evidenceBackedProgress":progress,"sourceUncertainty":uncertainty,"sourceNovelty":novelty,"evidenceSeekingEngagement":interest,"cognitiveAttention":concentration,"continuityEngagement":prior_mean("evidenceSeekingEngagement",interest),"continuityPrecision":prior_mean("sourceUncertainty",uncertainty),"actualSourceCompetingDecisionCount":unresolved+open,"actualSourceCounterevidenceCount":counter,"actualMeaningProofGroupEstablished":proved,"actualSourceRelationProofCount":scope_proof,"actualDistinctConditionalAcousticMeaningCount":competing_acoustic_meanings,"ownerEmotionOrSubjectiveFeelingInferred":false})
}
/// Actual ordinary pre-delivery transition: update the native answer
/// itself, then share its exact source-qualified context with presence.
pub(super) fn revise_interrupted_ordinary_response(s:&mut Interaction,answer:&mut String,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let transition=super::source_speech_expression::revise_interrupted_ordinary_response(s,answer,grant,c)?;
 if transition.is_object(){s.answers["actualNativeRealtimeFormingResponseTransition"]=transition;}
 // A positively qualified lexical contrast is a repair to the current
 // conversation, not an optional initiative. It remains source-bound to
 // the exact accepted voice lease and preserves the original core proof.
 stop(c)?;super::live_ordinary_voice_source::clarify_final(s,answer,c)?;
 Ok(())
}
pub(super) fn plan(s:&mut Interaction,answer:&mut String,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 if !matches!(s.phase.as_str(),"done"|"blocked")||answer.is_empty(){return Ok(Value::Null);}stop(c)?;
 let live=Live::new(s);let mut prior=prior_rows(s,&live);let sc=scene(s);let mut metrics=appraisal(s,sc,&prior);
 let profile=source_presence_evolution::profile(s,&live,grant,c)?;let expressive=source_presence_evolution::continuity(s,&live,&prior,&profile,&metrics,grant,c)?;
 // The native speech planner consumes these same metrics; this is not a
 // Java-only animation persona. Current evidence always remains dominant.
 metrics["continuityEngagement"]=expressive["actualExpressiveContinuityEngagement"].clone();metrics["continuityPrecision"]=expressive["actualExpressiveContinuityReserve"].clone();
 metrics["actualNativeSemanticContextNovelty"]=expressive["actualNativeSemanticContextNovelty"].clone();metrics["actualContextLinkedExperienceMass"]=expressive["actualContextLinkedExperienceMass"].clone();metrics["actualCurrentRevisionRequiresExpressiveReorientation"]=expressive["actualCurrentRevisionRequiresExpressiveReorientation"].clone();
 if let Some(n)=metrics["actualNativeSemanticContextNovelty"].as_f64().filter(|v|(0.0..=1.0).contains(v)){let u=metrics["sourceUncertainty"].as_f64().unwrap_or(0.5);metrics["sourceNovelty"]=json!(n);metrics["evidenceSeekingEngagement"]=json!((0.20+0.45*n+0.35*u).clamp(0.,1.));}
 let displayed=source_presence_evolution::displayed(s,&live,&prior);let displayed_keys=displayed.iter().filter_map(|r|r["actualPresenceInitiativeIdentity"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 let live_embodiment=s.evidence.source_packet_lease().is_some()&&s.source.starts_with("transient:");
 let mut source_inventory=source_native_presence_goal_continuity::SharedProofInventory::new(grant["memoryBytes"].as_u64().unwrap_or(64<<20));let(mut needs,deferred_attention)=scene_needs(s,&live,sc,answer,grant,c)?;needs.extend(native_conversation_needs(s,answer));let(document_needs,document_speech)=document_needs(s,&live,grant,c,answer)?;needs.extend(document_needs);needs.extend(source_presence_intent_needs::needs(s,&live,sc,grant,c,answer)?);let(goal_needs,goal_continuity)=source_native_presence_goal_continuity::advance(s,&live,sc,answer,grant,&mut source_inventory,c)?;needs.extend(goal_needs);let(objective_needs,objective_context)=source_native_goal_evidence_context::advance(s,&live,sc,answer,&displayed_keys,grant,&mut source_inventory,c)?;needs.extend(objective_needs);let frontier=match source_native_objective_frontier::advance(s,&live,sc,&objective_context,&goal_continuity,grant,&mut source_inventory,c,answer){Ok((new_needs,state))=>{needs.extend(new_needs);state},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>Value::Null};let mut procedure=match source_native_observed_procedure_planning::advance(s,&live,sc,&objective_context,grant,&mut source_inventory,c,answer){Ok((new_needs,state))=>{needs.extend(new_needs);state},Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>Value::Null};
 let (memory_needs,memory_proofs)=if live_embodiment{match source_presence_memory_followup::needs(s,&live,&prior,grant,c,answer){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>(vec![],BTreeMap::new())}}else{(vec![],BTreeMap::new())};needs.extend(memory_needs);
 let prior_proposals=if live_embodiment{displayed.iter().filter_map(|r|r["actualPresenceInitiativeIdentity"].as_str()).collect::<BTreeSet<_>>()}else{prior.iter().filter_map(|r|r["actualProposedInitiativeIdentity"].as_str()).collect::<BTreeSet<_>>()};
 let earlier_pending=prior.iter().flat_map(|r|r["actualPendingSourceEvidenceNeedKeys"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect::<BTreeSet<_>>();
 for n in &mut needs{if earlier_pending.contains(&n.key){n.score+=1;}}

 // Revisit only when actual source occurrence or evidence state changes;
 // repeated unanswered suggestion alone does not increase importance.
 needs.retain(|n|!prior_proposals.contains(n.key.as_str()));needs.sort_by_key(|r|std::cmp::Reverse(r.score));
 let acoustic_repair=s.answers["actualNativeConditionalAcousticClarification"]["actualFinalAnswerSha256"]==exact_hash(answer)||s.answers["actualNativeCrossLanguageAcousticMeaningClarification"]["actualFinalAnswerSha256"]==exact_hash(answer);
 // A real semantic clarification is the current conversation move; keep
 // other needs pending instead of interrupting it with an extra suggestion.
 let selected=needs.first().filter(|n|n.score>=6&&!acoustic_repair);
 let preference=source_presence_evolution::spoken_initiative_preference(s);
 // The current accepted speech input is independently present in the
 // reviewed evidence. Do not speak a proposal on a text-only turn or
 // convert an action proposal into completion. Current brevity overrides
 // the earlier opt-in to relevant follow-up suggestions.
 let current_voice=s.evidence.original_voice_facts().any(|(root,fs)|root.starts_with("reviewed-elysium-voice:")&&fs.iter().any(|f|!f.atom.negative&&f.valid.contains(s.time)&&f.sources.as_slice()==[root]&&f.epistemic==Epistemic::Hypothesis&&f.atom.arguments.first()==Some(&json!(root))&&f.atom.predicate=="preview_reviewed_native_speech_candidate_receipt"&&f.atom.arguments.get(1).is_some_and(|v|v["actualNativeUtteranceSource"]==s.source&&v["actualRecognitionCandidateText"]==s.text&&v["actualAcceptedNativeRecognitionDispatch"]==true)));
 let learned=&s.answers["nativePragmaticResponsePlan"]["learnedVerbosityPreference"];let local=&s.discourse["nativeTurnCommunicationPreferences"];let brief=super::dialogue::pragmatic_prefers_brief(s)||learned["value"]=="brief"&&learned["negativePreference"]!=true||local["actualOriginalOwnerSource"]==s.source&&local["preferences"].as_array().into_iter().flatten().any(|r|r["dimension"]=="verbosity"&&r["value"]=="brief"&&r["negativePreference"]!=true);
 let core_answer_sha256=exact_hash(answer);let mut integrated=false;
 if let (Some(n),Some(_))=(selected,preference.as_ref()){
  let source_relevant=n.roots.contains(&s.source)&&n.roots.is_subset(&live.roots)&&n.refs.iter().all(|r|live.valid_ref(r));
  let language_qualified=s.language=="en"||matches!(n.kind.as_str(),"native-open-meaning"|"native-document-prerequisite"|"native-continuing-objective-source-evidence"|"native-continuing-inquiry-source-evidence")||memory_proofs.get(&n.key).is_some_and(|p|p["actualSurfaceLanguage"]==s.language);
  if live_embodiment&&current_voice&&!brief&&source_relevant&&language_qualified&&s.phase=="done"&&!s.plan["kind"].is_string()&&!answer.trim().is_empty()&&!answer.contains(&n.text)&&!n.text.trim().is_empty(){
   answer.push_str("\n\n");answer.push_str(&n.text);integrated=true;
  }
 }
 let mut initiative_speech=Value::Null;
 if integrated{if let Some(n)=selected{
  let exact_context=json!({"actualPresenceInitiativeIdentity":n.key,"actualOriginalNeedSource":n.source,"actualSourceRoots":n.roots,"actualReviewedSourceFactReferences":n.refs});
  let locale=if matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){s.language.as_str()}else{"en"};
  let supplied=document_speech.get(&n.key).or_else(||memory_proofs.get(&n.key).and_then(|v|v.get("actualInitiativeSpeechPresentation"))).filter(|v|v["finalAnswerSha256"]==exact_hash(&n.text));
  // An independently acquired producer language map wins. Otherwise only
  // explicit context is available, with no assertion of its lexical language.
  let presentation=supplied.cloned().or_else(||super::source_speech_expression::source_explanation_language_map(&n.text,&[],&[json!({"text":n.text,"origin":exact_context,"actualPronunciationContextLanguage":locale})],&exact_context)).unwrap_or(Value::Null);
  if presentation.is_object(){initiative_speech=json!({"schema":"asterion.control.native-source-presence-initiative-speech/1","actualOriginalUtteranceSource":s.source,"actualActiveSourcePacketLease":s.evidence.source_packet_lease(),"actualPresenceInitiativeIdentity":n.key,"actualOriginalCoreAnswerSha256":core_answer_sha256,"actualFinalAnswerSha256":exact_hash(answer),"actualExactInitiativeTextSha256":exact_hash(&n.text),"actualOriginalSourceRoots":n.roots,"actualReviewedSourceFactReferences":n.refs,"actualInitiativeSpeechPresentation":presentation,"actualOptionalInitiativeNotUsedAsObjectiveProof":true,"newCaptureOrExternalExecutionAuthorized":false});}
 }}
 let initiative=selected.map(|n|json!({"actualPresenceInitiativeIdentity":n.key,"actualOriginalNeedSource":n.source,"nativeInitiativeKind":n.kind,"actualGroundedPresentationText":n.text,"actualSourceRoots":n.roots,"actualReviewedSourceFactReferences":n.refs,"actualObjectiveRelevanceOrdering":n.score,"reviewOnly":true,"actualIntegratedInNativeAnswer":integrated,"actualOwnerSpokenInitiativePreferenceSource":if integrated{preference.as_ref()}else{None},"actualOriginalCoreAnswerSha256":core_answer_sha256,"actualOptionalInitiativeNotUsedAsObjectiveProof":true,"newCaptureOrExternalExecutionAuthorized":false})).unwrap_or(Value::Null);
 let roots=selected.map(|n|n.roots.clone()).unwrap_or_default();let mut refs=selected.map(|n|n.refs.clone()).unwrap_or_default();let mut dependencies=roots;dependencies.insert(s.source.clone());dependencies.extend(strings(&profile["actualReviewedCharacterSourceRoots"]));dependencies.extend(strings(&expressive["actualOriginalSemanticInfluenceSourceRoots"]).into_iter().filter(|root|live.roots.contains(root)));if integrated{if let Some(root)=&preference{dependencies.insert(root.clone());}}
 // The appraisal itself depends on the reviewed scene, not only the
 // selected initiative. Bind the real source roots and original fact
 // digests so retirement removes perceptual contribution and attention.
 let mut reviewed_roots=strings(&sc["actualSourceRoots"]).into_iter().filter(|r|live.reviewed_roots.contains(r)).collect::<BTreeSet<_>>();reviewed_roots.extend(strings(&profile["actualReviewedCharacterSourceRoots"]));if integrated{if let Some(root)=&preference{reviewed_roots.insert(root.clone());}}dependencies.extend(reviewed_roots.iter().cloned());
 let mut seen=BTreeSet::new();for (_,o)in sc["occurrences"].as_object().into_iter().flatten(){for r in o["sourceFacts"].as_array().into_iter().flatten().filter(|r|live.valid_ref(r)){let key=hash(r);if seen.insert(key){refs.push(r.clone());}}}
 refs.sort_by_key(hash);refs.dedup();
 // The native author decision graph is a different evidence surface from
 // Elysium's expressive stance. Preserve identifiers only; never equate
 // owner choice with the intelligence's independent judgment.
 let author=&s.discourse["sourceAuthorDecisionGraph"];let retained_choices=author["relations"].as_array().into_iter().flatten().filter(|r|r["conflictingObservationsRetained"]==false&&r["ownerSources"].as_array().is_some_and(|a|!a.is_empty()&&a.iter().all(|v|v.as_str().is_some_and(|r|live.roots.contains(r))))).map(hash).collect::<Vec<_>>();
 let decision_basis=if live_embodiment{selected.map(|n|source_presence_operational_context::decision_basis(n,&needs,earlier_pending.contains(&n.key),&objective_context,&frontier,&procedure,&memory_proofs,integrated,s.evidence.source_packet_lease())).unwrap_or(Value::Null)}else{Value::Null};
 let pending_keys=needs.iter().map(|n|n.key.clone()).collect::<Vec<_>>();let event=hash(&json!([s.source,exact_hash(answer),metrics,initiative["actualPresenceInitiativeIdentity"]]));
 if !prior.iter().any(|r|r["actualPresenceObservationIdentity"]==event){prior.push(json!({"actualPresenceObservationIdentity":event,"originalUtteranceSource":s.source,"actualSourceRoots":dependencies,"actualReviewedPerceptualRoots":reviewed_roots,"actualReviewedSourceFactReferences":refs,"actualCognitiveAppraisal":metrics,"actualEmbodiedProfileIdentity":profile["actualEmbodiedProfileIdentity"],"actualOriginalRolePattern":expressive["actualOriginalRolePattern"],"actualSharedSemanticExpressiveContext":expressive["actualSharedSemanticExpressiveContext"],"actualOriginalAnswerSha256":exact_hash(answer),"actualOriginalCoreAnswerSha256":core_answer_sha256,"actualIntegratedSpokenInitiative":integrated,"actualProposedInitiativeIdentity":initiative["actualPresenceInitiativeIdentity"],"actualProposedInitiativeTextSha256":initiative["actualGroundedPresentationText"].as_str().map(exact_hash),"actualProposedInitiativeSourceRoots":initiative["actualSourceRoots"],"actualNativeInitiativeDecisionBasis":decision_basis,"actualPendingSourceEvidenceNeedKeys":pending_keys,"actualRetainedOwnerDecisionGraphRelationPins":retained_choices}));}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let reserve=(memory/96).max(8192).min(memory/4);let mut removed=0usize;
 while !prior.is_empty()&&crate::cognition::engineering::resident_bytes(&json!(prior))?.saturating_mul(2)>reserve{prior.remove(0);removed+=1;}
 let pending=needs.iter().map(|n|json!({"actualPresenceInitiativeIdentity":n.key,"nativeInitiativeKind":n.kind,"actualObjectiveRelevanceOrdering":n.score,"actualOriginalNeedSource":n.source})).collect::<Vec<_>>();
 let mut state=json!({"schema":SCHEMA,"actualRetainedPresenceObservations":prior,"actualSourcePresenceObservationsNotRetainedUnderCurrentMemory":removed,"sourceReferenceStateOnly":true,"rawMediaOrSourceTextRetained":false,"externalEffectsAuthorized":false});state["digest"]=json!(hash(&state));
 drop(live);
 if initiative_speech.is_object(){s.answers["actualIntegratedNativePresenceSpeechPresentation"]=initiative_speech;}
 if s.discourse.is_null(){s.discourse=json!({});}s.discourse[FIELD]=state;
 let goal_episode_count=goal_continuity["records"].as_array().map_or(0,Vec::len);
 let goal_episode_deferred=goal_continuity["actualSourceGoalEpisodesDeferredOrRetired"].clone();
 s.discourse[source_native_presence_goal_continuity::field()]=goal_continuity;
 let objective_context_count=objective_context["records"].as_array().map_or(0,Vec::len);
 let conditional_inquiry_count=objective_context["actualConditionalSourceInquiryAssessments"].as_array().map_or(0,Vec::len);let selected_conditional_inquiry=initiative["actualPresenceInitiativeIdentity"].as_str().and_then(|id|objective_context["actualConditionalSourceInquiryAssessments"].as_array().into_iter().flatten().find(|r|r["actualInitiativeIdentity"]==id&&r["actualExactGroundedPresentationTextSha256"]==initiative["actualGroundedPresentationText"].as_str().map(exact_hash).map(Value::String).unwrap_or_default())).cloned().unwrap_or_default();
 let objective_context_deferred=objective_context["actualDeferredSourceObjectiveAssessments"].clone();
 s.discourse[source_native_goal_evidence_context::field()]=objective_context;
 source_native_observed_procedure_planning::mark_selected(&mut procedure,&initiative);let selected_procedure=procedure["plans"].as_array().into_iter().flatten().find(|r|r["actualPlanBody"]["actualProcedureInitiativeIdentity"]==initiative["actualPresenceInitiativeIdentity"]).cloned().unwrap_or(Value::Null);let procedure_count=procedure["actualQualifiedNativeObservedProcedureOperatorCount"].clone();let procedure_revisions=procedure["actualLatestIndependentSourceProcedureOutcomeRevisions"].clone();if procedure.is_object(){s.discourse[source_native_observed_procedure_planning::field()]=procedure;}
 let frontier_count=frontier["records"].as_array().map_or(0,Vec::len);let frontier_selected=frontier["records"].as_array().into_iter().flatten().find(|r|r["actualNativeFrontierInitiativeIdentity"]==initiative["actualPresenceInitiativeIdentity"]).cloned().unwrap_or(Value::Null);if frontier.is_object(){s.discourse[source_native_objective_frontier::field()]=frontier;}
 Ok(json!({"schema":"asterion.control.native-unified-presence-plan/1","originalUtteranceSource":s.source,"actualOriginalAnswerSha256":exact_hash(answer),"actualPresenceObservationIdentity":event,"actualCognitiveAppraisal":metrics,"actualCurrentEmbodiedProfile":profile,"actualSharedCurrentPlanSourceProofInventory":source_inventory.receipt(),"actualSourceConditionedExpressiveContinuity":expressive,"actualPriorDisplayedInitiativeReceipts":displayed,"actualNativeRealtimeFormingResponseTransition":s.answers["actualNativeRealtimeFormingResponseTransition"],"actualCurrentInitiative":initiative,"actualSelectedSharedMemoryReadOnlyReassessment":initiative["actualPresenceInitiativeIdentity"].as_str().and_then(|id|memory_proofs.get(id)),"actualOriginalCoreAnswerSha256":core_answer_sha256,"actualIntegratedSpokenInitiative":integrated,"actualOptionalInitiativeNotUsedAsObjectiveProof":true,"actualSelectedNativeSourceProcedurePlanProof":selected_procedure,"actualQualifiedNativeObservedProcedureOperatorCount":procedure_count,"actualNativeSourceProcedureOutcomeRevisions":procedure_revisions,"actualSelectedNativeSourceObjectiveEvidenceFrontierProof":frontier_selected,"actualRetainedNativeSourceObjectiveEvidenceFrontierCount":frontier_count,"actualPendingSourceInitiativeAlternatives":pending,"actualEarlierPendingEvidenceNeedIdentitiesForFutureRevalidation":earlier_pending.into_iter().collect::<Vec<_>>(),"actualContextSourceObservationsLimitedByActiveResourceGrant":removed,"actualDeferredSourceAttentionNeeds":deferred_attention,"actualRetainedOwnerDecisionGraphRelationPins":retained_choices,"actualContextContinuityObservationCount":prior.len(),"actualRetainedNativeSourceGoalEpisodeCount":goal_episode_count, "actualRetainedConditionalNativeObjectiveSourceEvidenceCount":objective_context_count,"actualRetainedConditionalNativeInquirySourceEvidenceCount":conditional_inquiry_count,"actualSelectedConditionalNativeInquirySourceProof":selected_conditional_inquiry,"actualDeferredConditionalNativeObjectiveSourceEvidence":objective_context_deferred,"actualSourceGoalEpisodesDeferredOrRetired":goal_episode_deferred,"sameNativeMeaningAndPerceptionState":true,"personalityOrOwnerIdentityFabricated":false,"subjectiveConsciousnessClaimed":false,"newCaptureOrExternalExecutionAuthorized":false}))
}

pub(super) fn speech_appraisal(s:&Interaction)->Value{let live=Live::new(s);prior_rows(s,&live).into_iter().rev().find(|r|r["originalUtteranceSource"]==s.source).map(|r|r["actualCognitiveAppraisal"].clone()).unwrap_or(Value::Null)}

/// Exact expressive suffix already integrated into the current answer. It
/// may guide speech focus, never become a measured or proven factual claim.
pub(super) fn integrated_initiative(s:&Interaction,answer:&str)->Option<(String,String)>{
 let live=Live::new(s);let row=prior_rows(s,&live).into_iter().rev().find(|r|r["originalUtteranceSource"]==s.source&&r["actualIntegratedSpokenInitiative"]==true&&r["actualOriginalAnswerSha256"]==exact_hash(answer))?;
 let (core,suffix)=answer.rsplit_once("\n\n")?;if row["actualOriginalCoreAnswerSha256"]!=exact_hash(core)||row["actualProposedInitiativeTextSha256"]!=exact_hash(suffix){return None;}Some((row["actualProposedInitiativeIdentity"].as_str()?.to_owned(),suffix.to_owned()))
}
/// Only the exact initiative actually integrated into this reply can extend
/// its native speech route. No new capture, owner turn, durable raw text or
/// effect authority follows from the optional communication.
pub(super) fn integrated_initiative_speech<'a>(s:&'a Interaction,answer:&'a str)->Option<(&'a str,&'a str,&'a Value)>{
 let (identity,_) = integrated_initiative(s,answer)?;let (core,suffix)=answer.rsplit_once("\n\n")?;let r=&s.answers["actualIntegratedNativePresenceSpeechPresentation"];
 if r["schema"]!="asterion.control.native-source-presence-initiative-speech/1"||r["actualOriginalUtteranceSource"]!=s.source||r["actualActiveSourcePacketLease"].as_str()!=s.evidence.source_packet_lease()||r["actualPresenceInitiativeIdentity"]!=identity||r["actualOriginalCoreAnswerSha256"]!=exact_hash(core)||r["actualFinalAnswerSha256"]!=exact_hash(answer)||r["actualExactInitiativeTextSha256"]!=exact_hash(suffix)||r["actualOptionalInitiativeNotUsedAsObjectiveProof"]!=true||r["newCaptureOrExternalExecutionAuthorized"]!=false{return None;}
 let live=Live::new(s);if !strings(&r["actualOriginalSourceRoots"]).is_subset(&live.roots)||!r["actualReviewedSourceFactReferences"].as_array()?.iter().all(|v|live.valid_ref(v)){return None;}Some((core,suffix,r))
}
