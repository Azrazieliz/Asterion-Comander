//! All current original-source reasoning candidates participate in one
//! objective agenda, not pre-language phrase interception. Applicability is
//! based on the actual source representation or retained source context;
//! source-specific interpreters still prove their original request roles.
use super::*;
type Produce=fn(&mut Interaction,&Value,&AtomicBool)->Result<bool,String>;
#[derive(Clone,Copy)]
enum EvidenceNeed{Visual,Document,Any,VisualOrRetained,Observed,AnyOrObserved,ReadObjective,RetainedReadObjective,ForeignReadObjective}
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
struct Current{visual:bool,document:bool,source:bool,retained:bool,observed:bool,read:bool,meaning_context:bool,foreign:bool}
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
        Self{visual,document,source:!s.evidence.is_empty(),retained,observed,read,meaning_context,foreign}
    }
    fn admits(&self,need:EvidenceNeed)->bool{match need{EvidenceNeed::Visual=>self.visual,EvidenceNeed::Document=>self.document,EvidenceNeed::Any=>self.source,EvidenceNeed::VisualOrRetained=>self.visual||self.retained,EvidenceNeed::Observed=>self.observed,EvidenceNeed::AnyOrObserved=>self.source||self.observed,EvidenceNeed::ReadObjective=>self.read,EvidenceNeed::RetainedReadObjective=>self.read&&self.meaning_context,EvidenceNeed::ForeignReadObjective=>self.read&&self.foreign}}
}
fn preference(s:&Interaction,id:&str)->f64{
    s.experiences.get(id).map(|p|{
        // Only objective outcome evidence influences selection. A local
        // successful computation or large number of invocations is not a
        // reason to trust a mechanism on an unresolved original question.
        let success=(p.objective_fulfilled as f64+1.)/(p.objective_fulfilled.saturating_add(p.objective_not_fulfilled)as f64+2.);
        let cost=(p.work as f64/p.invocations.max(1)as f64).max(1.);
        success/(1.+cost.ln())
    }).unwrap_or(0.5)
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
    let current=Current::from(s);let mut candidates=mechanisms().into_iter().filter(|m|current.admits(m.need)&&!objective_executive::source_tried(s,m.identity)).collect::<Vec<_>>();
    let tier=|m:&Mechanism|m.priority+if current.document&&!current.visual&&matches!(m.need,EvidenceNeed::VisualOrRetained){2}else{0};
    candidates.sort_by(|a,b|tier(a).cmp(&tier(b)).then_with(||preference(s,b.identity).total_cmp(&preference(s,a.identity))));
    let start=s.total_work;let available=grant["work"].as_u64().unwrap_or(0);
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
        objective_executive::record_source_attempt(s,m.identity,result,invoked.elapsed().as_secs_f64()*1000.);
        if result{objective_executive::selected(s,m.identity);return Ok(true);}
    }
    Ok(false)
}
