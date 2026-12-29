//! All current original-source reasoning candidates participate in one
//! objective agenda, not pre-language phrase interception. Applicability is
//! based on the actual source representation or retained source context;
//! source-specific interpreters still prove their original request roles.
use super::*;
type Produce=fn(&mut Interaction,&Value,&AtomicBool)->Result<bool,String>;
#[derive(Clone,Copy)]
enum EvidenceNeed{Visual,Document,Any,VisualOrRetained,Observed,AnyOrObserved,ReadObjective,RetainedReadObjective,ForeignReadObjective,SkillReadObjective}
struct Mechanism{identity:&'static str,need:EvidenceNeed,priority:u8,produce:Produce}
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
        m!("original-visual-objective-proof",VisualOrRetained,0,visual_render_review::answer_prioritized_original_read),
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
        m!("source-live-audiovisual",Visual,1,source_elysium_av_context::answer),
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
struct Current{visual:bool,document:bool,source:bool,retained:bool,observed:bool,read:bool,meaning_context:bool,foreign:bool,skills:bool}
impl Current{
    fn from(s:&Interaction)->Self{
        let visual=s.evidence.original_visual_facts().next().is_some();
        let document=s.evidence.has_original_document_scope();
        // These are exact retained native representation fields, not owner
        // text classification. Each candidate revalidates its own roots.
        let retained=s.discourse.as_object().into_iter().flatten().any(|(key,value)|{
            matches!(key.as_str(),"nativeVisualArtifactContext"|"screenFocus"|"sourceSemanticVisualDiscourse"|"sourceVisualJointBindingContext"|"nativeVisualSourceQuestionContinuity"|"sourceArtisticVisualContext"|"actualExplicitlyReviewedPreviewContinuity"|"sourceUnifiedVisualScene"|"nativeUnifiedVisualScene"|"sourceRecordingVisualContext"|"sourceElysiumVisualContext")&&
            (value.as_object().is_some_and(|r|!r.is_empty())||value.as_array().is_some_and(|r|!r.is_empty()))
        });
        let observed=(s.discourse["lastIntegrationObservation"]["receipt"]["schema"]=="asterion.control.integration-observation/1"||s.discourse["lastIntegrationSkillRun"]["run"]["observations"].as_array().is_some_and(|v|!v.is_empty())||s.discourse["projectSourceAcquisitionObservations"].as_array().is_some_and(|v|!v.is_empty()));
        let read=objective_executive::actual_read_objective(s);
        let meaning_context=s.discourse["sourceNativeSemanticMeaningContext"]["schema"]=="asterion.control.retained-native-meaning/1"||s.discourse["focus"].is_array()||s.discourse["sourceConversationIntentGraph"].is_array();
        let candidate=&s.discourse["actualNativeCurrentRequestLanguageSelection"];let foreign=matches!(s.language.split(['-','_']).next(),Some("fr"|"de"|"ja"))||
            candidate["actualOriginalRequestSource"]==s.source&&candidate["actualOriginalRequestSha256"]==asterion_store::persistence::hash(s.text.as_bytes())&&matches!(candidate["actualCandidateSourceLanguage"].as_str(),Some("fr"|"de"|"ja"));
        let skills=s.discourse["nativeComputationSkillCatalog"].as_object().is_some_and(|v|!v.is_empty())||s.project_competence_catalog["capsules"].as_object().is_some_and(|v|!v.is_empty());
        Self{visual,document,source:!s.evidence.is_empty(),retained,observed,read,meaning_context,foreign,skills}
    }
    fn admits(&self,need:EvidenceNeed)->bool{match need{EvidenceNeed::Visual=>self.visual,EvidenceNeed::Document=>self.document,EvidenceNeed::Any=>self.source,EvidenceNeed::VisualOrRetained=>self.visual||self.retained,EvidenceNeed::Observed=>self.observed,EvidenceNeed::AnyOrObserved=>self.source||self.observed,EvidenceNeed::ReadObjective=>self.read,EvidenceNeed::RetainedReadObjective=>self.read&&self.meaning_context,EvidenceNeed::ForeignReadObjective=>self.read&&self.foreign,EvidenceNeed::SkillReadObjective=>self.read&&self.skills}}
}
/// Online mechanism selection learns from structural objective contexts,
/// not a manually assigned catalogue of task words. Profiles contain only
/// semantic type/role topology and source-family signatures; the source
/// dependency ledger controls the retention of derived observations.
#[derive(Clone,Debug,Serialize,Deserialize,Default)]
pub(super) struct ProfileStats{attempts:u64,candidates:u64,fulfilled:u64,unfulfilled:u64,elapsed_micros:u64}
fn shape_features(s:&Interaction,current:&Current)->BTreeSet<String>{
    let mut features=BTreeSet::from(["global".to_owned(),format!("source-family:{}:{}:{}:{}",current.visual,current.document,current.observed,current.retained)]);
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
    if let Some(act)=s.meaning["act"].as_str(){add(&mut features,"control.source-agenda.native-act",json!(act));}
    if let Ok(atoms)=super::atoms(&s.meaning){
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
pub(super) fn record_goal_outcome(s:&mut Interaction,id:&str,features:&Value,complete:bool){
    let Some(e)=s.experiences.get_mut(id)else{return;};
    for key in features.as_array().into_iter().flatten().filter_map(Value::as_str){if let Some(stats)=e.source_agenda_profiles.get_mut(key){if complete{stats.fulfilled=stats.fulfilled.saturating_add(1);}else{stats.unfulfilled=stats.unfulfilled.saturating_add(1);}}}
}
fn preference(s:&Interaction,id:&str,features:&BTreeSet<String>)->f64{
    let Some(p)=s.experiences.get(id)else{return 0.5;};
    let success=(p.objective_fulfilled as f64+1.)/(p.objective_fulfilled.saturating_add(p.objective_not_fulfilled)as f64+2.);
    let mut score=success;let mut weight=1.;
    for key in features{if let Some(r)=p.source_agenda_profiles.get(key){
        let outcomes=r.fulfilled.saturating_add(r.unfulfilled);
        let proof=(r.fulfilled as f64+1.)/(outcomes as f64+2.);
        let yield_rate=(r.candidates as f64+1.)/(r.attempts as f64+2.);
        let mean_ms=r.elapsed_micros as f64/r.attempts.max(1)as f64/1000.;
        let confidence=(r.attempts as f64/(r.attempts as f64+4.)).max(outcomes as f64/(outcomes as f64+4.));
        let utility=(0.8*proof+0.2*yield_rate)/(1.+mean_ms.ln_1p()/12.);
        score+=confidence*utility;weight+=confidence;
    }}
    score/weight
}
pub(super) fn remaining(s:&Interaction)->bool{
    let current=Current::from(s);mechanisms().iter().any(|m|current.admits(m.need)&&!objective_executive::source_tried(s,m.identity))
}
/// One agenda survives renewable physical grants and current source scope.
/// Every tried mechanism is recorded exactly once. No unrelated source is
/// acquired, and a successful local producer supplies a contribution to
/// the existing objective fulfillment process, not final authorization.
pub(super) fn run(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
    if s.pending.is_some(){return Ok(false);}
    let current=Current::from(s);let features=shape_features(s,&current);let mut candidates=mechanisms().into_iter().filter(|m|current.admits(m.need)&&!objective_executive::source_tried(s,m.identity)).collect::<Vec<_>>();
    let tier=|m:&Mechanism|m.priority+if current.document&&!current.visual&&matches!(m.need,EvidenceNeed::VisualOrRetained){2}else{0};
    candidates.sort_by(|a,b|tier(a).cmp(&tier(b)).then_with(||preference(s,b.identity,&features).total_cmp(&preference(s,a.identity,&features))));
    if candidates.is_empty(){return Ok(false);}
    let deps=super::dependencies(s);let start=s.total_work;let available=grant["work"].as_u64().unwrap_or(0);
    for m in candidates{
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source objective agenda".into());}
        let left=available.saturating_sub(s.total_work-start);if left==0{s.blocker=json!({"kind":"renewable-work-grant","actualSourceAgendaRetained":true});return Ok(true);}
        let mut local=grant.clone();local["work"]=json!(left.saturating_sub(1));if left==1{s.blocker=json!({"kind":"renewable-work-grant","minimumWork":2,"actualSourceAgendaRetained":true});return Ok(true);}
        let invoked=std::time::Instant::now();let phase_before=s.phase.clone();let old_blocker=s.blocker.clone();let result=(m.produce)(s,&local,c)?;let result=result||s.phase!=phase_before;
        s.total_work=s.total_work.saturating_add(1);
        // Resource-suspended applicability is not a failed mechanism or a
        // completed search. The same source candidate may resume on the
        // renewed physical grant without exhausting its original role.
        if s.phase==phase_before&&(result||s.blocker!=old_blocker)&&matches!(s.blocker["kind"].as_str(),Some("memory"|"resource"|"renewable-work-grant")){
            objective_executive::selected(s,m.identity);return Ok(true);
        }
        let elapsed=invoked.elapsed().as_secs_f64()*1000.;record_observation(s,m.identity,&features,&deps,result,elapsed);
        objective_executive::record_source_attempt(s,m.identity,result,elapsed,&features);
        if result{objective_executive::selected(s,m.identity);return Ok(true);}
    }
    Ok(false)
}
