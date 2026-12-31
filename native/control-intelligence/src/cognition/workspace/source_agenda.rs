//! All current original-source reasoning candidates participate in one
//! objective agenda, not pre-language phrase interception. Applicability is
//! based on the actual source representation or retained source context;
//! source-specific interpreters still prove their original request roles.
use super::*;
type Produce=fn(&mut Interaction,&Value,&AtomicBool)->Result<bool,String>;
#[derive(Clone,Copy)]
enum EvidenceNeed{LivePerception,Visual,Document,Any,VisualOrRetained,VisualOrRetainedReadLive,Observed,AnyOrObserved,ReadObjective,RetainedReadObjective,ForeignReadObjective,SkillReadObjective,RetainedActivityProof,StructuredNativeComputation}
struct Mechanism{identity:&'static str,need:EvidenceNeed,priority:u8,produce:Produce}
impl EvidenceNeed{
 fn prerequisite(self)->&'static str{use EvidenceNeed::*;match self{
  LivePerception=>"live-authorized-perception",Visual=>"actual-visual-source",Document=>"actual-original-document",
  Any=>"actual-reviewed-source",VisualOrRetained=>"current-or-retained-visual-source",VisualOrRetainedReadLive=>"current-or-retained-visual-or-live-structured-read",
  Observed=>"actual-retained-observation",AnyOrObserved=>"actual-source-or-retained-observation",
  ReadObjective=>"actual-shared-read-objective",RetainedReadObjective=>"actual-read-with-retained-meaning",ForeignReadObjective=>"actual-foreign-language-read",
  SkillReadObjective=>"actual-read-with-acquired-computation-candidates",RetainedActivityProof=>"current-source-backed-activity-lifecycle-proof",StructuredNativeComputation=>"exact-retained-native-computation-with-structured-input",
 }}
}
fn run_visual_transfer(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
    let _=source_visual_proof_transfer::acquire(s,grant,c)?;source_visual_proof_transfer::answer(s,grant,c)
}
fn document(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{document_question_dialogue::answer(s,grant,c,true)}
// Existing production algorithms remain available. Common native source
// proof has first admission; focused representations are alternative
// mechanisms over the same original goal and evidence.
fn mechanisms()->Vec<Mechanism>{
    use EvidenceNeed::*;
    macro_rules! m{($id:literal,$need:expr,$priority:expr,$f:path)=>{Mechanism{identity:$id,need:$need,priority:$priority,produce:$f}};}
    vec![
        m!("shared-source-activity-lifecycle-proof",RetainedActivityProof,0,source_activity_lifecycle_context::answer),
        m!("shared-structured-native-computation",StructuredNativeComputation,0,native_skill_dialogue::structured_native_computation),
        m!("original-visual-objective-proof",VisualOrRetainedReadLive,0,visual_render_review::answer_prioritized_original_read),
        m!("shared-context-proposition-proof",RetainedReadObjective,0,dialogue::proposition_context_first),
        m!("shared-context-meaning-template",RetainedReadObjective,0,dialogue::contextual_template_first),
        m!("shared-foreign-factorized-semantic-proof",ForeignReadObjective,0,dialogue::foreign_factorized_first),
        m!("shared-open-scoped-query",ReadObjective,1,open_dialogue::scoped_query_first),
        m!("shared-foreign-native-role-query",ForeignReadObjective,1,dialogue::foreign_first),
        m!("shared-original-event-reasoning",ReadObjective,2,dialogue::source_event_first),
        m!("shared-retained-topic-proof",RetainedReadObjective,1,dialogue::topic_first),
        m!("shared-retained-concept-context",RetainedReadObjective,2,dialogue::concept_context_first),
        m!("shared-structural-analogy",ReadObjective,2,dialogue::structural_analogy_first),
        m!("shared-original-hypothesis",ReadObjective,2,dialogue::general_hypothesis_first),
        m!("shared-acquired-native-skill-objective",SkillReadObjective,1,project_competence_dialogue::read_objective),
        m!("original-document-role-proof",Document,0,document),
        m!("source-observed-relational-proof",AnyOrObserved,0,observed_relational_dialogue::answer),
        m!("source-observed-field-proof",Observed,0,integration_dialogue::recall),
        m!("source-claim-comparison",Observed,1,research_compare::begin),
        m!("source-structured-method",AnyOrObserved,1,project_source_method_dialogue::answer),
        m!("source-explanatory-research",Any,1,research_explanatory_dialogue::begin),
        m!("source-research-interpretation",AnyOrObserved,1,research_source_dialogue::answer),
        m!("original-vector-proof",Document,0,visual_render_review::answer_selected_vector),
        m!("unified-visual-source-proof",VisualOrRetained,0,visual_render_review::answer),
        m!("source-relation-graph",VisualOrRetained,1,visual_context_graph::answer),
        m!("source-multimodal-relations",Visual,1,visual_context_graph::cross_modal_entity_role_answer),
        m!("source-document-spatial",Any,1,visual_context_graph::document_spatial_answer),
        m!("source-live-screen",VisualOrRetained,1,screen_scene::answer),
        m!("source-live-screen-tracking",VisualOrRetained,1,source_screen_tracking_dialogue::answer),
        m!("source-live-audiovisual",LivePerception,1,source_elysium_av_context::answer),
        m!("source-recording-text",Visual,1,visual_context_graph::recording_visual_text_answer),
        m!("source-recording-speech",Visual,1,source_recording_speech_dialogue::answer),
        m!("source-learned-visual-concept",VisualOrRetained,1,visual_context_graph::perceptual_concept_answer),
        m!("source-learned-proof-transfer",Visual,1,run_visual_transfer),
        m!("source-conditional-event-principle",VisualOrRetained,1,source_relational_event_principles::answer),
        m!("source-perceptual-argument",Visual,1,visual_context_graph::compositional_perceptual_question_answer),
        m!("source-perceptual-proposition",Visual,1,visual_context_graph::perceptual_semantic_proposition_answer),
        m!("source-projected-dynamics",Visual,2,visual_context_graph::projected_dynamics_answer),
        m!("source-relational-motif",Visual,2,visual_context_graph::relational_motif_answer),
        m!("source-local-counterfactual",Visual,2,visual_context_graph::local_counterfactual_answer),
        m!("source-temporal-causal",Visual,2,visual_context_graph::temporal_causal_scene_answer),
        m!("source-joint-role-binding",VisualOrRetained,1,visual_context_graph::joint_source_answer),
        m!("source-region-count",Visual,2,visual_context_graph::source_region_count_answer),
        m!("source-preview-continuity",VisualOrRetained,1,source_preview_continuity_dialogue::answer),
        m!("source-current-preview",VisualOrRetained,1,source_preview_current_dialogue::answer),
        m!("source-tracking-semantic-association",VisualOrRetained,1,source_tracking_semantic_association::answer),
        m!("source-visual-page-translation",VisualOrRetained,1,visual_page_translation::begin),
        m!("source-visual-interface-feedback",VisualOrRetained,2,visual_interface_feedback::answer),
        m!("source-visual-artifact",VisualOrRetained,2,visual_artifact_dialogue::answer),
        m!("source-visual-relations",VisualOrRetained,2,visual_relation_reasoning::answer),
        m!("source-visual-practical-context",VisualOrRetained,2,visual_practical_context::answer),
        m!("source-visual-artistic-understanding",VisualOrRetained,2,visual_artistic_understanding::answer),
        m!("source-visual-long-context",VisualOrRetained,2,visual_long_context_synthesis::answer),
        m!("source-visual-semantic-discourse",VisualOrRetained,2,visual_semantic_discourse::answer),
        m!("source-stereo-depth",Visual,2,stereo_depth_dialogue::answer),
        m!("source-layering",Visual,2,source_layering_dialogue::answer),
        m!("source-preview-text",VisualOrRetained,2,source_preview_text_dialogue::answer),
        m!("source-semantic-scene",VisualOrRetained,2,semantic_visual_scene_dialogue::answer),
        m!("source-scene-motion",Visual,2,visual_scene_motion_dialogue::answer),
        m!("source-document-plot",Any,2,document_plot_reasoning::answer),
        m!("source-table",VisualOrRetained,2,visual_table_dialogue::answer),
        m!("source-line-series",Visual,2,visual_line_series::answer),
        m!("source-chart",Visual,2,visual_chart::answer),
        m!("source-topology",Visual,2,visual_topology::answer),
        m!("source-scene",Visual,2,visual_scene_dialogue::answer),
    ]
}
struct Current{visual:bool,live_perception:bool,document:bool,structured_document:bool,source:bool,retained:bool,observed:bool,read:bool,meaning_context:bool,foreign:bool,skills:bool,activity_proof:bool,structured_native_computation:bool,revalidated_quantity_revision_scope:bool}
impl Current{
    fn from(s:&Interaction)->Self{
        let visual=s.evidence.original_visual_facts().next().is_some();
        let document=s.evidence.has_original_document_scope();let live_perception=s.evidence.original_voice_facts().next().is_some()||s.evidence.foreground_conversation_without_screen(s.time).is_some();
        // These are exact retained native representation fields, not owner
        // text classification. Each candidate revalidates its own roots.
        let retained=s.discourse.as_object().into_iter().flatten().any(|(key,value)|{
            matches!(key.as_str(),"nativeOriginalSourceQuantityContext"|"nativeVisualArtifactContext"|"screenFocus"|"sourceSemanticVisualDiscourse"|"sourceVisualJointBindingContext"|"nativeVisualSourceQuestionContinuity"|"sourceArtisticVisualContext"|"actualExplicitlyReviewedPreviewContinuity"|"sourceUnifiedVisualScene"|"nativeUnifiedVisualScene"|"sourceRecordingVisualContext"|"sourceElysiumVisualContext")&&
            (value.as_object().is_some_and(|r|!r.is_empty())||value.as_array().is_some_and(|r|!r.is_empty()))
        });
        let observed=(s.discourse["lastIntegrationObservation"]["receipt"]["schema"]=="asterion.control.integration-observation/1"||s.discourse["lastIntegrationSkillRun"]["run"]["observations"].as_array().is_some_and(|v|!v.is_empty())||s.discourse["projectSourceAcquisitionObservations"].as_array().is_some_and(|v|!v.is_empty()));
        let read=objective_executive::actual_read_objective(s);
        let meaning_context=s.discourse["sourceNativeSemanticMeaningContext"]["schema"]=="asterion.control.retained-native-meaning/1"||s.discourse["focus"].is_array()||s.discourse["sourceConversationIntentGraph"].is_array();
        let candidate=&s.discourse["actualNativeCurrentRequestLanguageSelection"];let foreign=matches!(s.language.split(['-','_']).next(),Some("fr"|"de"|"ja"))||
            candidate["actualOriginalRequestSource"]==s.source&&candidate["actualOriginalRequestSha256"]==asterion_store::persistence::hash(s.text.as_bytes())&&matches!(candidate["actualCandidateSourceLanguage"].as_str(),Some("fr"|"de"|"ja"));
        let skills=s.discourse["nativeComputationSkillCatalog"].as_object().is_some_and(|v|!v.is_empty())||s.project_competence_catalog["capsules"].as_object().is_some_and(|v|!v.is_empty());
        let structured_document=document&&read&&document_question_dialogue::verified_structured_document_form_candidate(s).unwrap_or(false);
        // A retained exact source quantity model changes applicability.
        // On a current question with actual original numeric scopes, reuse
        // this model before unrelated source specialists. This is a strategy
        // prior only; the candidate still has to rebind the correction and
        // establish its own exact current proof.
        let revalidated_quantity_revision_scope=visual_render_review::has_live_quantity_context(s)&&super::source_requested_operation::cached_current_contract(s).is_some_and(|contract|{
            let q=&contract["actualOriginalScopedQuantityCandidates"];
            (q["actualOriginalQuantityRoleCandidates"].as_array().is_some_and(|v|!v.is_empty())||
             q["actualUnresolvedOriginalQuantityScopes"].as_array().is_some_and(|v|!v.is_empty()))&&
            contract["actualOriginalRequestSentenceSegments"].as_array().is_some_and(|v|v.iter().any(|r|r["questionPunctuation"]==true))
        });

        Self{visual,live_perception,document,structured_document,source:!s.evidence.is_empty(),retained,observed,read,meaning_context,foreign,skills,activity_proof:source_activity_lifecycle_context::available(s),structured_native_computation:native_skill_dialogue::has_structured_native_computation(s),revalidated_quantity_revision_scope}
    }
    fn admits(&self,need:EvidenceNeed)->bool{match need{EvidenceNeed::LivePerception=>self.live_perception,EvidenceNeed::Visual=>self.visual,EvidenceNeed::Document=>self.document,EvidenceNeed::Any=>self.source,EvidenceNeed::VisualOrRetained=>self.visual||self.retained,EvidenceNeed::VisualOrRetainedReadLive=>self.visual||self.retained||(self.live_perception||self.structured_document)&&self.read,EvidenceNeed::Observed=>self.observed,EvidenceNeed::AnyOrObserved=>self.source||self.observed,EvidenceNeed::ReadObjective=>self.read,EvidenceNeed::RetainedReadObjective=>self.read&&self.meaning_context,EvidenceNeed::ForeignReadObjective=>self.read&&self.foreign,EvidenceNeed::SkillReadObjective=>self.read&&self.skills,EvidenceNeed::RetainedActivityProof=>self.activity_proof,EvidenceNeed::StructuredNativeComputation=>self.structured_native_computation}}
}
/// Online mechanism selection learns from structural objective contexts,
/// not a manually assigned catalogue of task words. Profiles contain only
/// semantic type/role topology and source-family signatures; the source
/// dependency ledger controls the retention of derived observations.
fn no_scope_factors(n:&u64)->bool{*n==0}
#[derive(Clone,Debug,Serialize,Deserialize,Default)]
pub(super) struct ProfileStats{
 attempts:u64,candidates:u64,fulfilled:u64,unfulfilled:u64,elapsed_micros:u64,#[serde(default)] attributed_useful:u64,
 // A local proof is not the final answer or the entire owner objective.
 #[serde(default)] local_surface_delivered:u64,#[serde(default)] local_surface_incomplete:u64,
 #[serde(default)] whole_fulfilled:u64,#[serde(default)] whole_partial:u64,#[serde(default)] whole_unresolved:u64,
 // Exact distinct original scope outcomes, not simulated capabilities.
 #[serde(default,skip_serializing_if="BTreeMap::is_empty")] scope_observations:BTreeMap<String,u8>,
 #[serde(default,skip_serializing_if="BTreeMap::is_empty")] scope_material_observations:BTreeMap<String,u8>,
 // The exact observation remains stored once. Factor indices identify
 // abstract source profiles rather than copying all original experiences.
 #[serde(default,skip_serializing_if="BTreeSet::is_empty")] scope_profile_members:BTreeSet<String>,
 #[serde(default,skip_serializing_if="no_scope_factors")] scope_factor_count:u64,
}
fn shape_features(s:&Interaction,current:&Current)->BTreeSet<String>{
    let mut features=BTreeSet::from(["global".to_owned(),format!("source-family:{}:{}:{}:{}",current.visual,current.document,current.observed,current.retained)]);
    if current.structured_document{features.insert("source-form:verified-structured-record-candidate".into());}
    if current.live_perception{features.insert("actual-live-perceptual-source".into());}
    let add=|features:&mut BTreeSet<String>,domain:&str,v:Value|{if let Ok(id)=digest(domain,&v){features.insert(id);}};
    if let Some(contract)=super::source_requested_operation::cached_current_contract(s){
        let rows=contract["candidateObligations"].as_array().map(Vec::as_slice).unwrap_or(&[]);
        let mut topology=vec![];
        for row in rows{
            let mut roles=row["originalArgumentRoles"].as_array().into_iter().flatten().filter_map(|r|r["role"].as_str()).collect::<Vec<_>>();roles.sort_unstable();
            let shape=json!([row["parentRelation"],roles,row["negativeDirectiveSignal"],row["directiveMorphology"]]);
            add(&mut features,"control.source-agenda.clause-shape",shape.clone());topology.push(shape);
        }
        add(&mut features,"control.source-agenda.objective-topology",json!(topology));
    }
    let native=super::objective_executive::common_source_parse_meaning(s).unwrap_or(&s.meaning);
    if let Some(act)=native["act"].as_str(){add(&mut features,"control.source-agenda.native-act",json!(act));}
    if let Ok(atoms)=super::atoms(native){
        for atom in atoms{
            let types=atom.arguments.iter().map(|arg|if !semantic::variables(arg).is_empty(){"variable"}else{match arg{Value::String(_)=>"entity",Value::Number(_)=>"number",Value::Bool(_)=>"boolean",Value::Array(_)=>"sequence",Value::Object(_)=>"structure",_=>"null"}}).collect::<Vec<_>>();
            add(&mut features,"control.source-agenda.native-shape",json!([atom.negative,types]));
            // An acquired concept predicate is open-ended, but exact lexical
            // values do not become a new task-specific interception rule.
            add(&mut features,"control.source-agenda.native-relation",json!([atom.predicate,atom.negative,types]));
        }
    }
    features
}
pub(super) fn record_observation(s:&mut Interaction,id:&str,features:&BTreeSet<String>,deps:&BTreeSet<String>,produced:bool,elapsed_ms:f64){
    let e=s.experiences.entry(id.into()).or_default();e.dependencies.extend(deps.iter().cloned());
    let elapsed=(elapsed_ms.max(0.)*1000.).min(u64::MAX as f64)as u64;
    for key in features{let stats=e.source_agenda_profiles.entry(key.clone()).or_default();stats.attempts=stats.attempts.saturating_add(1);stats.elapsed_micros=stats.elapsed_micros.saturating_add(elapsed);if produced{stats.candidates=stats.candidates.saturating_add(1);}}
}
pub(super) fn record_goal_outcome(s:&mut Interaction,id:&str,features:&Value,complete:bool,attributed:bool,delivered:bool){
    let Some(e)=s.experiences.get_mut(id)else{return;};
    for key in features.as_array().into_iter().flatten().filter_map(Value::as_str){if let Some(stats)=e.source_agenda_profiles.get_mut(key){
      if complete{
        stats.fulfilled=stats.fulfilled.saturating_add(1);
        if delivered{stats.local_surface_delivered=stats.local_surface_delivered.saturating_add(1);}else{stats.local_surface_incomplete=stats.local_surface_incomplete.saturating_add(1);}
      }else if attributed{stats.attributed_useful=stats.attributed_useful.saturating_add(1);}else{stats.unfulfilled=stats.unfulfilled.saturating_add(1);}
    }}
}
/// Derive transferable content/structure factors from the actual original
/// requirement representation, not a feature list authored per domain.
/// An entire field and each distinct multi-role member give complementary
/// levels of abstraction; neutral/missing fields do not become evidence.
fn original_meaning_factors(profile:&Value)->BTreeSet<String>{
 let mut out=BTreeSet::new();
 let Some(fields)=profile["abstractOriginalRequiredMeaning"].as_object()else{return out;};
 for (key,value) in fields{
    if value.is_null()||value==false||value.as_array().is_some_and(Vec::is_empty)||value.as_object().is_some_and(|v|v.is_empty())||value.as_str().is_some_and(str::is_empty){continue;}
    if let Ok(pin)=digest("control.source-scope-factor",&json!([key,value])){out.insert(pin);}
    if let Some(items)=value.as_array().filter(|v|v.len()>1){for item in items{
       if item.is_null()||item.as_array().is_some_and(Vec::is_empty){continue;}
       if let Ok(pin)=digest("control.source-scope-factor-member",&json!([key,item])){out.insert(pin);}
    }}
 }
 out
}
/// Acquire source-grounded knowledge of what this computation was able to
/// establish in an original context. Conflicting repeated observations are
/// not separate success and failure votes.
pub(super) fn record_scope_knowledge(s:&mut Interaction,id:&str,rows:&[Value]){
 let Some(e)=s.experiences.get_mut(id)else{return;};
 for row in rows{
  let (Some(profile),Some(observation))=(row["actualOriginalScopeProfile"].as_str(),row["actualOriginalScopeObservationContext"].as_str())else{continue;};
  let outcome=match row["actualObservedMechanismScopeOutcome"].as_str(){Some("original-scope-proof-established")=>1,Some("attempt-did-not-establish-original-scope")=>2,_=>continue};
  let factors=original_meaning_factors(row);
  let profile_key=format!("scope:{profile}");
  let record=e.source_agenda_profiles.entry(profile_key).or_default();
  record.scope_factor_count=factors.len() as u64;
  if let Some(material)=row["actualOriginalScopeMaterialIdentity"].as_str(){
    record.scope_material_observations.entry(material.into()).and_modify(|previous|if *previous!=outcome{*previous=3;}).or_insert(outcome);
  }else{
    record.scope_observations.entry(observation.into()).and_modify(|previous|if *previous!=outcome{*previous=3;}).or_insert(outcome);
  }
  for factor in factors{e.source_agenda_profiles.entry(format!("scope-factor:{factor}")).or_default().scope_profile_members.insert(profile.into());}
 }
}
fn mechanism_scope_knowledge(s:&Interaction,id:&str,profiles:&[Value])->(f64,Value){
 let mut rows=Vec::new();let mut offset=0.;let mut weight=0.;
 for profile in profiles{
  let Some(signature)=profile["actualOriginalScopeProfile"].as_str()else{continue;};
  let current=profile["actualOriginalScopeMaterialIdentity"].as_str();
  let facts=s.experiences.get(id).map(|e|&e.source_agenda_profiles);
  let history=facts.and_then(|rows|rows.get(&format!("scope:{signature}")));
  // Each source-distinct experience is one observation even if its
  // original scope shares many semantic factors or had several readings.
  // Conflicting records neutralize rather than accumulate votes.
  let mut observed=BTreeMap::<String,(u8,f64,bool)>::new();
  let mut add=|context:&str,state:u8,strength:f64,exact:bool|{
    if Some(context)==current{return;}
    observed.entry(context.to_owned()).and_modify(|old|{
      if old.0!=state{old.0=3;}
      old.1=old.1.max(strength);old.2|=exact;
    }).or_insert((state,strength,exact));
  };
  if let Some(h)=history.filter(|_|current.is_some()){for (material,state) in &h.scope_material_observations{add(material,*state,1.,true);}}
  // Saved pre-material observations remain a contextual prior, but cannot
  // be promoted into independent transfer evidence by a schema change.
  let(mut legacy_success,mut legacy_failure)=(0u64,0u64);
  if let Some(h)=history.filter(|r|r.scope_material_observations.is_empty()){for state in h.scope_observations.values(){match state{1=>legacy_success+=1,2=>legacy_failure+=1,_=>{}}}}
  let factors=original_meaning_factors(profile);
  if let Some(history)=facts.filter(|_|current.is_some()){
    let mut matching=BTreeMap::<&str,u64>::new();
    for factor in &factors{
       if let Some(index)=history.get(&format!("scope-factor:{factor}")){
         for signature in &index.scope_profile_members{*matching.entry(signature.as_str()).or_default()+=1;}
       }
    }
    for (prior,shared) in matching{
       if prior==signature||shared<2{continue;}
       let Some(p)=history.get(&format!("scope:{prior}"))else{continue;};
       let union=(factors.len() as u64).saturating_add(p.scope_factor_count).saturating_sub(shared);
       if union==0||p.scope_factor_count<shared{continue;}
       let similarity=shared as f64/union as f64;
       // Structural analogies make useful acquisition/selection proposals;
       // they are never equivalent to exact previous established competence.
       let strength=0.5*similarity*similarity;
       for (material,state) in &p.scope_material_observations{add(material,*state,strength,false);}
    }
  }
  drop(add);
  let mut established=0u64;let mut unresolved=0u64;let mut competing=0u64;
  let(mut transfer_success,mut transfer_failure,mut transfer_cases)=(0.,0.,0u64);
  for (state,strength,exact) in observed.values(){match (*state,*exact){
     (1,true)=>established+=1,(2,true)=>unresolved+=1,(1,false)=>{transfer_success+=*strength;transfer_cases+=1;},
     (2,false)=>{transfer_failure+=*strength;transfer_cases+=1;},_=>competing+=1,
  }}
  let evidence=established as f64+unresolved as f64+transfer_success+transfer_failure;
  let legacy_weight=if legacy_success+legacy_failure>0{1.}else{0.};
  let legacy_prior=(legacy_success as f64+1.)/(legacy_success as f64+legacy_failure as f64+2.);
  let certainty=(evidence+legacy_weight)/(evidence+legacy_weight+4.);
  let expected=(established as f64+transfer_success+1.+legacy_weight*legacy_prior)/(evidence+legacy_weight+2.);
  offset+=certainty*(expected-0.5);weight+=certainty;
  rows.push(json!({"originalObligationId":profile["obligationId"],"actualExactOriginalScope":profile["originalScope"],"actualOriginalScopeProfile":signature,
    "actualPreviouslyEstablishedDistinctScopeObservations":established,"actualPreviouslyUnestablishedDistinctScopeObservations":unresolved,
    "actualCompetingSameContextObservations":competing,"actualExpectedScopeEstablishmentHypothesis":expected,
    "actualSourceDistinctAnalogicalScopeObservations":transfer_cases,"actualWeightedAnalogicalSourceSupport":transfer_success,
    "actualWeightedAnalogicalSourceNonestablishment":transfer_failure,"actualTransferHypothesisNotDemonstratedGeneralizedCompetence":true,"actualLegacyContextOnlyPriorWeight":legacy_weight,
    "actualObservationStrength":certainty,"actualCurrentScopeFulfillmentNotEstablished":true}));
 }
 // Unknown scope ability is neutral; borrowed or exact observations
 // adjust marginal preference, never remove an exploration option.
 let adjustment=if weight>0.{1.+(offset/weight)*weight/(weight+1.)}else{1.};
 (adjustment,json!(rows))
}
/// Only an isolated original-root result can teach the expected whole
/// objective yield of one mechanism. A cooperative multi-source answer
/// does not assign all success or another specialist's failure to it.
pub(super) fn record_whole_outcome(s:&mut Interaction,id:&str,features:&Value,complete:bool,useful:bool){
    let Some(e)=s.experiences.get_mut(id)else{return;};
    for key in features.as_array().into_iter().flatten().filter_map(Value::as_str){if let Some(stats)=e.source_agenda_profiles.get_mut(key){
       if complete{stats.whole_fulfilled=stats.whole_fulfilled.saturating_add(1);}
       else if useful{stats.whole_partial=stats.whole_partial.saturating_add(1);}
       else{stats.whole_unresolved=stats.whole_unresolved.saturating_add(1);}
    }}
}
pub(super) fn record_execution_cost(s:&mut Interaction,id:&str,features:&Value,elapsed_micros:u64){
    let Some(e)=s.experiences.get_mut(id)else{return;};
    for key in features.as_array().into_iter().flatten().filter_map(Value::as_str){if let Some(stats)=e.source_agenda_profiles.get_mut(key){stats.elapsed_micros=stats.elapsed_micros.saturating_add(elapsed_micros);}}
}
/// A mechanism competes on expected *verified local obligation* yield
/// per useful computation. Producing a surface or declaring itself done is
/// not evidence of competency. Fixed catalogue priority is only a cold
/// prior; independently observed performance can promote a formerly weak
/// route above a formerly preferred route on the same kind of objective.
fn preference(s:&Interaction,m:&Mechanism,features:&BTreeSet<String>,cold_tier:u8)->f64{
    let prior=(0.62-0.09*f64::from(cold_tier)).max(0.20);
    let Some(p)=s.experiences.get(m.identity)else{return prior;};
    let estimate=|r:&ProfileStats|{
        let outcomes=r.fulfilled.saturating_add(r.unfulfilled).saturating_add(r.attributed_useful);
        // Missing observations are uncertainty, not a proof of failure.
        // A producer returning a candidate impacts invocation usefulness;
        // it does not increment the qualified-result numerator.
        let applicability=(r.candidates as f64+2.*prior)/(r.attempts as f64+2.);
        let proof=(r.fulfilled as f64+0.45*r.attributed_useful as f64+4.*prior)/(outcomes as f64+4.);
        let surfaces=r.local_surface_delivered.saturating_add(r.local_surface_incomplete);
        let surface=(r.local_surface_delivered as f64+2.)/(surfaces as f64+2.);
        let local=proof*surface;
        let whole=r.whole_fulfilled.saturating_add(r.whole_partial).saturating_add(r.whole_unresolved);
        let terminal=(r.whole_fulfilled as f64+0.35*r.whole_partial as f64+4.*local)/(whole as f64+4.);
        // Whole-objective evidence adjusts local utility only where actual
        // isolated outcomes have been observed. The incumbent's legacy
        // useful source proofs remain available during this acquisition.
        let terminal_weight=whole as f64/(whole as f64+4.);
        let achieved=(1.-terminal_weight)*local+terminal_weight*terminal;
        let mean_ms=r.elapsed_micros as f64/r.attempts.max(1)as f64/1000.;
        let gain=applicability.sqrt()*achieved/(1.+(mean_ms/1000.).ln_1p());
        let confidence=(outcomes as f64/(outcomes as f64+4.)).max(r.attempts as f64/(r.attempts as f64+16.));
        (gain,confidence)
    };
    // Overlapping feature observations are correlated, not independent
    // trials. Blend global and context-specific estimates instead of
    // counting one experience repeatedly as many new successes.
    let (global,global_weight)=p.source_agenda_profiles.get("global").map(estimate).unwrap_or((prior,0.));
    let mut matched=0.;let mut weight=0.;let mut strongest=0f64;
    for key in features.iter().filter(|v|v.as_str()!="global"){
        if let Some(stats)=p.source_agenda_profiles.get(key){let(utility,confidence)=estimate(stats);matched+=confidence*utility;weight+=confidence;strongest=strongest.max(confidence);}
    }
    let base=(1.-global_weight)*prior+global_weight*global;
    if weight>0.{(1.-strongest)*base+strongest*(matched/weight)}else{base}
}
/// Reconstruct what the *current* ordinary intelligence can attempt from
/// its actual admitted representations, why it is applicable, and what it
/// has really established in earlier matching source scopes. This is the
/// same computational capability knowledge used by the selector, not a
/// separate advertised capability inventory or introspection persona.
pub(super) fn current_scope_capability_report(s:&Interaction)->Value{
 let current=Current::from(s);let features=shape_features(s,&current);
 let profiles=objective_executive::unresolved_meaning_profiles(s);
 let context=super::meaning_context::current_native_context_association(s);
 let marginal=context["actualMarginalRetainedContextStrategyPreference"].as_f64().unwrap_or(1.);
 let learned=dialogue::native_mechanism_associations(s);
 let mut available=Vec::new();let mut unavailable=BTreeMap::<String,Vec<&str>>::new();
 for m in mechanisms(){
    if !current.admits(m.need){unavailable.entry(m.need.prerequisite().to_owned()).or_default().push(m.identity);continue;}
    let base=preference(s,&m,&features,m.priority);let(adjustment,scope)=mechanism_scope_knowledge(s,m.identity,&profiles);
    let association=learned["actualMechanismAssociations"][m.identity]["actualLearnedStrategyMarginalPreference"].as_f64().unwrap_or(1.);
    let contextual=(if matches!(m.need,EvidenceNeed::RetainedReadObjective){marginal}else{1.})*association;
    let observed=s.experiences.get(m.identity).and_then(|e|e.source_agenda_profiles.get("global"));
    available.push(json!({"actualNativeMechanism":m.identity,"actualInputPrerequisiteSatisfied":m.need.prerequisite(),
        "actualOriginalMeaningScopeKnowledge":scope,"actualExpectedCurrentUsefulComputation":base*adjustment*contextual,"actualLearnedContextMarginalPreference":contextual,"actualLearnedSpecificMechanismAssociation":learned["actualMechanismAssociations"][m.identity],
        "actualPriorInvocations":observed.map_or(0,|p|p.attempts),"actualPriorSourceProofs":observed.map_or(0,|p|p.fulfilled),
        "actualPriorWholeObjectiveProofs":observed.map_or(0,|p|p.whole_fulfilled),"actualPriorWholeObjectiveUnestablished":observed.map_or(0,|p|p.whole_unresolved),
        "actualPriorMeasurementsNotIndependentFrontierQualification":true,"actualPriorMeanInvocationMs":observed.filter(|p|p.attempts>0).map(|p|p.elapsed_micros as f64/p.attempts as f64/1000.),
        "actualCurrentMechanismAlreadyConsidered":objective_executive::source_tried(s,m.identity),
        "actualPhysicalGrantDeferred":objective_executive::source_deferral(s,m.identity).is_some(),
        "actualCurrentObjectiveCompletionNotEstablishedByAvailability":true}));
 }
 available.sort_by(|a,b|b["actualExpectedCurrentUsefulComputation"].as_f64().unwrap_or(0.).total_cmp(&a["actualExpectedCurrentUsefulComputation"].as_f64().unwrap_or(0.)));
 json!({"schema":"asterion.control.current-native-understood-mechanism-capabilities/1","originalSource":s.source,
   "originalObjectiveSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalUnfulfilledMeaningScopes":profiles,
   "actualCurrentObjectiveRepresentations":{"visual":current.visual,"document":current.document,
      "livePerception":current.live_perception,"retained":current.retained,"observed":current.observed,"read":current.read,
      "meaningContext":current.meaning_context,"foreign":current.foreign,"skills":current.skills,"actualRevalidatedSourceQuantityRevisionScope":current.revalidated_quantity_revision_scope},
   "actualCurrentApplicableNativeMechanisms":available,"actualMechanismsWithMissingOriginalPrerequisites":unavailable,
   "actualRevalidatedNumericalContextAssociation":context,"actualLearnedStrategyAssociations":learned,"actualCurrentCapabilitiesAreConditionalOnOriginalScopeAndEvidence":true,"actualMechanismDispatched":false,"actualExternalEffectsAuthorized":false})
}
pub(super) fn is_mechanism(id:&str)->bool{mechanisms().iter().any(|m|m.identity==id)}
pub(super) fn remaining(s:&Interaction)->bool{
    let current=Current::from(s);mechanisms().iter().any(|m|current.admits(m.need)&&!objective_executive::source_tried(s,m.identity))
}
fn cursor_pin(s:&Interaction,id:&str)->Result<Option<String>,String>{
    let producer=objective_executive::source_work(s,id).map(|p|digest("control.source-agenda-renewable-cursor",p)).transpose()?;
    let lexical=super::source_requested_operation::grounding_cursor_identity(s,id)?;
    if producer.is_none()&&lexical.is_none(){Ok(None)}else{Ok(Some(digest("control.original-mechanism-and-role-acquisition-cursor",&json!([producer,lexical]))?))}
}
fn deferral_pin(s:&Interaction,id:&str)->Result<String,String>{
    // Exact current owner scope, source inventory and interpretation. Source
    // additions/retractions also clear the executive's retained proof frontier.
    // A changed retained cursor reopens the mechanism, never a stale refusal.
    let roots=s.evidence.roots().collect::<BTreeSet<_>>();
    digest("control.source-agenda-deferred-input",&json!([id,s.source,s.source_text_origin_offset,
        asterion_store::persistence::hash(s.text.as_bytes()),s.knowledge.revision,roots,s.meaning,cursor_pin(s,id)?]))
}
pub(super) fn physical_blocker(v:&Value)->bool{
    // One interpretation of actual computation refusal across producer,
    // local proof and whole-objective feedback. A resource/interrupt
    // envelope is not a negative competence observation.
    matches!(v["kind"].as_str(),Some("memory"|"memory-grant"|"resource"|"renewable-work-grant"|"primitive-grant"|
        "formal-primitive-admission"|"native-realization-resource"|"native-verification-resource"|
        "native-lexical-preparation-resource"|"cancelled"|"interrupted"))||
        v["actualSourceMechanismPhysicalRefusal"]==true
}
fn blocked_for_grant(record:&Value,current:&str,work:u64,memory:u64)->bool{
    if record["schema"]!="asterion.control.source-agenda-physical-deferral/1"||record["exactDeferredInput"]!=current{return false;}
    if record["minimumWork"].as_u64().is_some_and(|v|work<v)||record["minimumMemoryBytes"].as_u64().is_some_and(|v|memory<v){return true;}
    record["requiresExpandedGrant"]==true&&work<=record["attemptWorkGrant"].as_u64().unwrap_or(0)&&memory<=record["attemptMemoryGrant"].as_u64().unwrap_or(0)
}
fn retain_deferral(s:&mut Interaction,id:&str,grant:&Value,before_cursor:Option<String>,before_work:u64)->Result<Value,String>{
    let after=cursor_pin(s,id)?;
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let work=grant["work"].as_u64().unwrap_or(0);
    let diagnostic=s.blocker.clone();
    let minimum_work=diagnostic["minimumWork"].as_u64();
    let minimum_memory=diagnostic["minimumMemoryBytes"].as_u64();
    // An actual renewable checkpoint may consume a new equal-sized slice.
    // A mechanism that has no changed continuation cannot justify repeating
    // its same resource refusal on the same input and grant.
    let resumable=after.is_some()&&after!=before_cursor&&s.total_work>before_work;
    let record=json!({"schema":"asterion.control.source-agenda-physical-deferral/1","exactDeferredInput":deferral_pin(s,id)?,
        "mechanism":id,"attemptWorkGrant":work,"attemptMemoryGrant":memory,
        "minimumWork":minimum_work,"minimumMemoryBytes":minimum_memory,"requiresExpandedGrant":!resumable,
        "actualRenewableCursorAdvanced":resumable,"actualResourceRefusalNotCompetenceFailure":true,
        "diagnostic":diagnostic});
    objective_executive::retain_source_deferral(s,id,Some(record.clone()));Ok(record)
}
/// One agenda survives renewable physical grants and current source scope.
/// A resource-limited mechanism retains its exact cursor and may yield to
/// a different admitted computation. No repeated identical resource refusal
/// receives a failure score or monopolizes the whole objective.
pub(super) fn run(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
    if s.pending.is_some(){return Ok(false);}
    let start=s.total_work;super::objective_executive::prepare_common_source_parse(s,grant,c)?;
    let current=Current::from(s);let features=shape_features(s,&current);let mut candidates=mechanisms().into_iter().filter(|m|current.admits(m.need)&&!objective_executive::source_tried(s,m.identity)).collect::<Vec<_>>();
    let tier=|m:&Mechanism|m.priority+if current.document&&!current.visual&&!(current.structured_document&&m.identity=="original-visual-objective-proof")&&matches!(m.need,EvidenceNeed::VisualOrRetained|EvidenceNeed::VisualOrRetainedReadLive){2}else{0};
    let profiles=objective_executive::unresolved_meaning_profiles(s);
    let context=super::meaning_context::current_native_context_association(s);
    let context_pin=if context.is_object(){digest("control.exact-current-native-context-association",&context).ok()}else{None};
    let marginal=context["actualMarginalRetainedContextStrategyPreference"].as_f64().unwrap_or(1.);
    let learned=dialogue::native_mechanism_associations(s);
    let ranks=candidates.iter().map(|m|{
        let base=preference(s,m,&features,tier(m));let (adjustment,scope)=mechanism_scope_knowledge(s,m.identity,&profiles);
        let association=learned["actualMechanismAssociations"][m.identity]["actualLearnedStrategyMarginalPreference"].as_f64().unwrap_or(1.);
        let contextual=(if matches!(m.need,EvidenceNeed::RetainedReadObjective){marginal}else{1.})*association;
        (m.identity,(base*adjustment*contextual,json!({"actualMechanismIdentity":m.identity,"actualCurrentRequiredSourceRepresentationAdmitted":true,
            "actualMechanismInputPrerequisite":m.need.prerequisite(),"actualCurrentObjectiveRepresentations":{"visual":current.visual,"document":current.document,
              "livePerception":current.live_perception,"retained":current.retained,"observed":current.observed,"read":current.read,"meaningContext":current.meaning_context,"foreign":current.foreign,"skills":current.skills},
            "actualOriginalUnfulfilledMeaningScopeCapabilityKnowledge":scope,"actualBaseObservedYieldPerCost":base,
            "actualScopeKnowledgeMarginalPreference":adjustment,"actualLearnedContextMarginalPreference":contextual,"actualLearnedSpecificMechanismAssociation":learned["actualMechanismAssociations"][m.identity],"actualLearnedStrategyAssociationEvidenceDigest":learned["actualOriginalOutcomeEvidenceDigest"],"actualRevalidatedNumericalContextAssociationDigest":if matches!(m.need,EvidenceNeed::RetainedReadObjective){json!(context_pin)}else{Value::Null},"actualExpectedCurrentMechanismUsefulness":base*adjustment*contextual,
            "actualPriorCompetenceNotCurrentObjectiveProof":true,"externalEffectsAuthorized":false})))
    }).collect::<BTreeMap<_,_>>();
    let continuation_priority=|m:&Mechanism|current.revalidated_quantity_revision_scope&&m.identity=="original-visual-objective-proof";
    candidates.sort_by(|a,b|continuation_priority(b).cmp(&continuation_priority(a)).then_with(||ranks[b.identity].0.total_cmp(&ranks[a.identity].0)).then_with(||tier(a).cmp(&tier(b))));
    if candidates.is_empty(){return Ok(s.total_work>start);}
    let deps=super::dependencies(s);let available=grant["work"].as_u64().unwrap_or(0);
    let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
    let mut deferred=Vec::<Value>::new();
    for m in candidates{
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source objective agenda".into());}
        let left=available.saturating_sub(s.total_work.saturating_sub(start));
        if left<=1{
            if deferred.is_empty(){s.blocker=json!({"kind":"renewable-work-grant","minimumWork":2,"actualSourceAgendaRetained":true});return Ok(true);}
            break;
        }
        let mut local=grant.clone();local["work"]=json!(left-1);
        let previous=objective_executive::source_deferral(s,m.identity).cloned();
        if let Some(record)=&previous{
            let pin=deferral_pin(s,m.identity)?;
            if blocked_for_grant(record,&pin,left-1,memory){deferred.push(record.clone());continue;}
            if record["exactDeferredInput"]!=pin{objective_executive::retain_source_deferral(s,m.identity,None);}
        }
        let before_cursor=cursor_pin(s,m.identity)?;
        let before_work=s.total_work;
        let invoked=std::time::Instant::now();let phase_before=s.phase.clone();let old_blocker=s.blocker.clone();
        // A previous producer's physical refusal cannot be mistaken for
        // this producer's own diagnosis.
        if physical_blocker(&s.blocker){s.blocker=Value::Null;}
        let invocation_blocker=s.blocker.clone();
        let invocation={let _owner=super::source_requested_operation::operation_owner_scope(m.identity);(m.produce)(s,&local,c)};
        let result=match invocation{
            Ok(v)=>v,
            Err(error) if error.starts_with("E_RESOURCE")&&s.phase==phase_before&&s.pending.is_none()&&s.plan.is_null()&&s.capability_plans.is_null()=>{
                s.blocker=json!({"kind":"resource","detail":error,"actualSourceMechanismPhysicalRefusal":true});false
            }
            Err(error)=>return Err(error),
        };
        let result=result||s.phase!=phase_before;
        s.total_work=s.total_work.saturating_add(1);
        if s.phase==phase_before&&(result||s.blocker!=invocation_blocker)&&physical_blocker(&s.blocker){
            let record=retain_deferral(s,m.identity,&local,before_cursor,before_work)?;
            // A mechanism-owned active continuation is not interchangeable
            // with another producer's internal checkpoint.
            if s.pending.is_some()||s.plan.is_object()||s.capability_plans.is_object(){objective_executive::selected(s,m.identity);return Ok(true);}
            deferred.push(record);
            s.blocker=if physical_blocker(&old_blocker){Value::Null}else{old_blocker};
            continue;
        }
        objective_executive::retain_source_deferral(s,m.identity,None);
        let elapsed=invoked.elapsed().as_secs_f64()*1000.;record_observation(s,m.identity,&features,&deps,result,elapsed);
        objective_executive::record_source_attempt(s,m.identity,result,elapsed,&features,&ranks[m.identity].1);
        if result{objective_executive::selected(s,m.identity);return Ok(true);}
    }
    if !deferred.is_empty(){
        // Report actual outstanding requirements from the ranked frontier.
        // No empty mechanism result can be promoted to fulfillment.
        let first=&deferred[0];
        let mut blocker=first["diagnostic"].clone();
        if !blocker.is_object(){blocker=json!({"kind":"resource"});}
        blocker["actualSourceAgendaRetained"]=json!(true);
        blocker["actualResourceDeferredSourceMechanisms"]=json!(deferred.iter().map(|r|json!({
            "mechanism":r["mechanism"],"minimumWork":r["minimumWork"],"minimumMemoryBytes":r["minimumMemoryBytes"],
            "actualRenewableCursorAdvanced":r["actualRenewableCursorAdvanced"],"actualResourceRefusalNotCompetenceFailure":true
        })).collect::<Vec<_>>());
        s.blocker=blocker;
        return Ok(true);
    }
    Ok(s.total_work>start)
}
