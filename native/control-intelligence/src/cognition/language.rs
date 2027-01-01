//! Evidence-grounded language acquisition and bidirectional semantic composition.
//!
//! The grammar, lexical forms and morphology remain WP09 objects. Control adds
//! an inverse chart and learned semantic correspondences, not another file
//! format or a hand-written intent router. Acquired annotations are evidence,
//! not permission to execute a command or establish a world fact.
use asterion_store::operative::{Budget, Limits};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{collections::BTreeMap, sync::atomic::{AtomicBool, Ordering}};

#[path="language/acquisition.rs"] mod acquisition;
#[path="language/diagnostics.rs"] mod diagnostics;
#[path="language/abstraction.rs"] mod abstraction;
#[path="language/grounding.rs"] mod grounding;
#[path="language/goal_search.rs"] mod goal_search;
#[path="language/factorization.rs"] mod factorization;
#[path="language/forms.rs"] mod forms;
#[path="language/ordering.rs"] mod ordering;
#[path="language/investigation.rs"] mod investigation;
#[path="language/bootstrap.rs"] mod bootstrap;
#[path="language/corpus.rs"] mod corpus;
#[path="language/generation.rs"] mod generation;
#[path="language/parser.rs"] mod parser;
#[path="language/compound.rs"] mod compound;
#[path="language/paraphrase.rs"] mod paraphrase;
#[path="language/translation.rs"] mod translation;
#[path="language/learning.rs"] mod learning;
#[path="language/integration.rs"] mod integration;
#[path="language/document.rs"] mod document;
pub fn acquire_reviewed_document(q:&Value,retained:&[Value],cancel:&AtomicBool)->Result<Value,String>{document::acquire_retained(q,retained,cancel)}
pub fn focused_original_document_excerpts(source:&str,question:&str,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{document::focused_excerpts(source,question,memory,cancel)}

#[path="language/scoped_question.rs"] pub mod scoped_question;

/// Retain the actually witnessed correspondence between a lexical meaning and
/// a compatible semantic recipe. A newly acquired lexical meaning without a
/// joint source witness keeps all interpretations rather than being guessed.
/// Shared source works, polysemy and multiple equally witnessed recipes remain
/// ambiguous. A unique recipe needs no lexical restriction.
fn lexical_recipe_allows(model:&LanguageModel,rule:&str,recipe:usize,features:&Features,lexeme:Option<&str>,meaning:Option<&Value>)->bool{
    let (Some(lexeme),Some(meaning))=(lexeme,meaning)else{return true};
    let Some(rows)=model.rule_meanings.get(rule)else{return false};
    let works=model.lexical_meanings.get(lexeme).into_iter().flatten().filter(|row|&row.value==meaning)
        .flat_map(|row|row.sources.iter()).filter(|source|model.source_works.contains(source)).collect::<std::collections::BTreeSet<_>>();
    if works.is_empty(){return true;}
    let compatible=|row:&Correspondence|row.features.iter().all(|(key,value)|features.get(key)==Some(value));
    let witnessed=|row:&Correspondence|row.sources.iter().any(|source|works.contains(source));
    !rows.iter().any(|row|compatible(row)&&witnessed(row))||rows.get(recipe).is_some_and(witnessed)
}
pub type Features = BTreeMap<String, String>;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Correspondence {
    pub value: Value,
    pub sources: Vec<String>,
    /// Witnessed feature conditions retain distinctions such as polarity and
    /// speech act when WP09 generalizes agreement variables.
    #[serde(default)]
    pub features: Features,
}

#[derive(Clone,Debug,Serialize,Deserialize)]
#[serde(rename_all="camelCase")]
pub struct AttachmentOrder {
    category:String,language:Option<String>,path:String,before:String,after:String,sources:Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageModel {
    pub schema: String,
    pub revision: String,
    pub grammar: Value,
    pub lexical_meanings: BTreeMap<String, Vec<Correspondence>>,
    pub rule_meanings: BTreeMap<String, Vec<Correspondence>>,
    pub root_categories: Vec<String>,
    pub evidence: Vec<String>,
    pub source_works: Vec<String>,
    #[serde(default,skip_serializing_if="Vec::is_empty")]
    pub attachment_order:Vec<AttachmentOrder>,
}

fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str, String> {
    v[key].as_str().filter(|v| !v.is_empty()).ok_or_else(|| format!("E_LANGUAGE_INPUT: nonempty {key}"))
}

fn array<'a>(v: &'a Value, key: &str) -> Result<&'a Vec<Value>, String> {
    v[key].as_array().ok_or_else(|| format!("E_LANGUAGE_INPUT: array {key}"))
}

fn digest(domain: &str, value: &Value) -> Result<String, String> {
    asterion_store::operative::digest(domain, value).map_err(|e| e.to_string())
}

fn cancelled(cancel: &AtomicBool) -> Result<(), String> {
    if cancel.load(Ordering::Acquire) { Err("E_CANCELLED: native language computation".into()) } else { Ok(()) }
}

// Only the already-authorized dispatch boundary hands over an owned request.
pub fn execute_learning_owned(request:Value,cancel:&AtomicBool)->Result<Value,String>{
    cancelled(cancel)?;
    learning::learn_owned(request,cancel)
}

pub fn execute_cancelable(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    cancelled(cancel)?;
    match text(request, "operation")? {
        "cognition.language.causal_sequence.corpus"=>control_language_structure::sequence_corpus::construct(request,cancel),
        "cognition.language.causal_sequence.register_dialogue_candidate"|"cognition.language.causal_sequence.retire_dialogue_candidate"|"cognition.language.causal_sequence.dialogue_candidate_status"|"cognition.language.causal_sequence.prepare_context_expert"|"cognition.language.causal_sequence.discard_context_expert"|"cognition.language.causal_sequence.assess_reference"|"cognition.language.causal_sequence.assess_structural_roles"|"cognition.language.causal_sequence.infer_structural_roles"|"cognition.language.causal_sequence.prepare_structural_role_upgrade"|"cognition.language.causal_sequence.prepare_optimizer_upgrade"|"cognition.language.causal_sequence.prepare_mixed_precision"|"cognition.language.causal_sequence.qualify_mixed_precision"|"cognition.language.causal_sequence.generate_candidates"|"cognition.language.causal_sequence.pack"|"cognition.language.causal_sequence.capacity"|"cognition.language.causal_sequence.inspect"|"cognition.language.causal_sequence.fit"|"cognition.language.causal_sequence.fit_cached"|"cognition.language.causal_sequence.expand_pending_original_acquisition"|"cognition.language.causal_sequence.reprioritize_pending_original_acquisition"|"cognition.language.causal_sequence.grow_pending_original_architecture"|"cognition.language.causal_sequence.fit_original_response_preference"|"cognition.language.causal_sequence.assess_original_response_preference"|"cognition.language.causal_sequence.assess_frozen_language_components"|"cognition.language.causal_sequence.diagnose_pending_language_components"|"cognition.language.causal_sequence.consolidate_original"|"cognition.language.causal_sequence.generate"|"cognition.language.causal_sequence.assess"|"cognition.language.causal_sequence.prepare_memory_upgrade"=>control_language_structure::causal_sequence::execute(request,cancel),
        "cognition.language.acquire" => acquire(request, cancel),
        "cognition.language.diagnose" => diagnostics::diagnose(request,cancel),
        "cognition.language.generalize" => abstraction::generalize(request,cancel),
        "cognition.language.ground" => grounding::ground(request,cancel),
        "cognition.language.ground_repository" => super::engineering::repository_grounding::run(request,cancel),
        "cognition.language.acquire_repository" => super::engineering::repository_learning::run(request,cancel),
        "cognition.language.investigate" => investigation::investigate(request,cancel),
        "cognition.language.apply_grounded" => grounding::apply(request,cancel),
        "cognition.language.compose_grounded" => grounding::compose(request,cancel),
        "cognition.language.solve_grounded_goal" => goal_search::solve(request,cancel),
        "cognition.language.reuse_grounded_goal" => goal_search::reuse(request,cancel),
        "cognition.language.learn" => learning::learn(request,cancel),
        "cognition.language.general_structure_status"=>Ok(json!({"nativeMultilingualPacks":control_language_structure::multilingual_pack::status()?,"schema":"asterion.control.general-structure-status/1","modelRevision":control_language_structure::embedded::MODEL_REVISION,"residentBytes":control_language_structure::embedded::RESIDENT_BYTES,"minimumLoadMemoryBytes":control_language_structure::embedded::required_memory(),"loaded":control_language_structure::embedded::loaded(),"contextualSemanticRevision":control_language_structure::embedded_semantic::MODEL_REVISION,"contextualSemanticResidentBytes":control_language_structure::embedded_semantic::RESIDENT_BYTES,"contextualSemanticMinimumLoadMemoryBytes":control_language_structure::embedded_semantic::required_memory(),"contextualSemanticLoaded":control_language_structure::embedded_semantic::loaded(),"discourseBoundaryRevision":control_language_structure::embedded_boundary::MODEL_REVISION,"discourseBoundaryResidentBytes":control_language_structure::embedded_boundary::RESIDENT_BYTES,"externalModelUsed":false,"generalIntelligenceQualified":false})),
        "cognition.language.fit_structural_meaning"=>{
            let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
            let structure=control_language_structure::embedded::model(memory)?;
            let model=read_model(request)?;
            let bank=control_language_structure::meaning::learn(structure,&json!(model),array(request,"observations")?,memory,cancel)?;
            Ok(json!({"bank":bank,"canonicalWrite":false,"activationAuthorized":false,"externalEffectsAuthorized":false}))
        },
        "cognition.language.general_meaning_hypotheses"=>{
            let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
            let structure=control_language_structure::embedded::model(memory)?;
            let model=if request.get("model").is_some(){json!(read_model(request)?)}else{bootstrap::model(cancel)?};
            if let Some(value)=request.get("bank"){
                let bank:control_language_structure::meaning::Bank=serde_json::from_value(value.clone()).map_err(|e|e.to_string())?;
                control_language_structure::meaning::interpret(structure,&bank,&model,text(request,"text")?,memory,cancel)
            }else{
                let bank=control_language_structure::embedded_meaning::bank(structure)?;
                control_language_structure::meaning::interpret(structure,bank,&model,text(request,"text")?,memory,cancel)
            }
        },
        "cognition.language.rank_source_vocabulary"=>{
            let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
            let structure=control_language_structure::embedded::model(memory)?;
            control_language_structure::source_retrieval::rank(structure,text(request,"text")?,array(request,"vocabulary")?,memory,cancel)
        },
        "cognition.language.joint_structure"=>{
            let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
            let language=request["language"].as_str().unwrap_or("en").split(['-','_']).next().unwrap_or("en");
            if language!="en"{
                let was_loaded=control_language_structure::multilingual_pack::loaded(language);let pack=control_language_structure::multilingual_pack::get(language,memory)?.ok_or("E_LANGUAGE: no acquired native structure pack for requested language")?;
                let available=if was_loaded{memory}else{memory.saturating_sub(control_language_structure::resident_bytes(&pack.model))};
                let width=request["grant"]["beamWidth"].as_u64().unwrap_or(8)as usize;let graphs=request["grant"]["maximumGraphs"].as_u64().unwrap_or(16)as usize;
                return control_language_structure::joint_structure::analyze_hypotheses_with_concepts(&pack.model,text(request,"text")?,width,graphs,available,cancel);
            }
            let newly_loaded=if control_language_structure::embedded::loaded(){0}else{control_language_structure::embedded::RESIDENT_BYTES};
            let model=control_language_structure::embedded::model(memory)?;
            let width=request["grant"]["beamWidth"].as_u64().unwrap_or(8) as usize;
            let graphs=request["grant"]["maximumGraphs"].as_u64().unwrap_or(16) as usize;
            control_language_structure::joint_structure::analyze_hypotheses_with_concepts(model,text(request,"text")?,width,graphs,memory.saturating_sub(newly_loaded),cancel)
        },
        "cognition.language.general_structure"|"cognition.language.formulate_objective"=>{
            let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
            let language=request["language"].as_str().unwrap_or("en").split(['-','_']).next().unwrap_or("en");
            if language!="en"&&request["operation"]=="cognition.language.general_structure"&&request["catalog"].is_null(){
                let was_loaded=control_language_structure::multilingual_pack::loaded(language);let pack=control_language_structure::multilingual_pack::get(language,memory)?.ok_or("E_LANGUAGE: no acquired native structure pack for requested language")?;
                let available=if was_loaded{memory}else{memory.saturating_sub(control_language_structure::resident_bytes(&pack.model))};
                let mut graph=control_language_structure::analyze(&pack.model,text(request,"text")?,available,cancel)?;
                graph["nativeMultilingualSource"]=json!({"sourceStructureRevision":pack.manifest["revision"],"runtimeStructureRevision":pack.model.revision,"sourceFitSha256":pack.manifest["fitSha256"],"sourceSegmentationReceipt":pack.model.training["sourceSegmentationReceipt"],"originalTokenSpans":true,"externalModel":false,"generalLanguageQualified":false});return Ok(graph);
            }
            use control_language_structure::{embedded,embedded_semantic,embedded_boundary,discourse};
            let newly_loaded=if embedded::loaded(){0}else{embedded::RESIDENT_BYTES};
            let model=embedded::model(memory)?;let original=text(request,"text")?;
            let semantic=embedded_semantic::optional_model(model,memory.saturating_sub(newly_loaded))?;let boundary=embedded_boundary::model(memory.saturating_sub(newly_loaded))?;
            if let Some(catalog)=request["catalog"].as_array(){
                control_language_structure::objective::formulate_document(model,semantic,Some(boundary),original,catalog,memory,cancel)
            }else{
                let mut graph=discourse::analyze_document(model,boundary,original,memory,cancel)?;
                if let Some(semantic)=semantic{graph["semanticGraph"]=discourse::annotate_document(semantic,model,original,&graph,memory,cancel)?;}
                else{graph["semanticGraphAdmission"]=json!({"state":"deferred","minimumAdditionalMemoryBytes":embedded_semantic::required_memory(),"reason":"physical-memory-grant"});}
                match control_language_structure::phrase_boundary::annotate_graph(&graph,original,memory/4,cancel){
                    Ok(phrases)=>graph["originalPhraseBoundaries"]=phrases,
                    Err(error)if error.starts_with("E_RESOURCE")=>graph["originalPhraseBoundaries"]=json!({"state":"deferred","reason":"physical-memory-grant","detail":error,"meaningEstablished":false}),
                    Err(error)=>return Err(error),
                }
                Ok(graph)
            }
        },
        "cognition.language.integrate" if request.get("paraphrasePairs").is_some() => paraphrase::integrate_pairs(request,cancel),
        "cognition.language.integrate" => integration::integrate(request,cancel),
        "cognition.language.derive_paraphrase_observations" => paraphrase::derive(request,cancel),
        "cognition.language.bootstrap" => bootstrap::bootstrap(request, cancel),
        "cognition.language.parse" => parse(request, cancel),
        "cognition.language.document.acquire" => document::acquire(request,cancel),
        "cognition.language.document.question" => document::question::execute(request,cancel),
        "cognition.language.realize" => realize(request, cancel),
        "cognition.language.translate" => translate(request, cancel),
        "cognition.language.extend_lexicon" => acquisition::extend_lexicon(request, cancel),
        "cognition.language.acquire_parallel_lexicon"=>{
            let left=text(request,"sourceConllu")?;let right=text(request,"targetConllu")?;let source=text(request,"sourceLanguage")?;let target=text(request,"targetLanguage")?;
            let extent=left.len().saturating_add(right.len())as u64;let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
            let method=request["method"].as_str().unwrap_or("structural-role");let reserve=if matches!(method,"distributional"|"argument-relations"){96<<20}else{16<<20};
            if extent>16<<20||extent.saturating_mul(16).saturating_add(reserve)>memory{return Err("E_RESOURCE: native parallel acquisition original corpus/workspace extent".into());}
            if request["provenance"].as_object().is_none(){return Err("E_PROVENANCE: original parallel source provenance required".into());}
            match method{"structural-role"=>control_language_structure::parallel_role_acquisition::acquire(left,right,source,target,request["provenance"].clone(),cancel),"distributional"=>control_language_structure::parallel_distributional::acquire(left,right,source,target,request["provenance"].clone(),cancel),"argument-relations" if target=="en"=>control_language_structure::parallel_argument_acquisition::acquire(source,left,right,&request["provenance"],memory,cancel),_=>Err("E_LANGUAGE: unknown source-native parallel acquisition method".into())}
        },
        "cognition.language.native_japanese_case_role_status"=>control_language_structure::case_role_runtime::status(),
        "cognition.language.native_source_language_id_status"=>control_language_structure::language_id_runtime::status(),
        "cognition.language.identify_source_language"=>control_language_structure::language_id_runtime::identify(text(request,"text")?,request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20)),
        "cognition.language.interlingual_source_status"=>control_language_structure::interlingual_bank::status(),
        "cognition.language.interlingual_lexical_lookup"=>control_language_structure::interlingual_bank::lookup(text(request,"sourceLanguage")?,text(request,"targetLanguage")?,text(request,"lemma")?,request["partOfSpeech"].as_str(),request["context"].as_str().unwrap_or(""),request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20),cancel),
        "cognition.language.interlingual_noun_entailment"=>control_language_structure::interlingual_bank::noun_entailment(text(request,"sourceLanguage")?,text(request,"sourceLemma")?,text(request,"targetLanguage")?,text(request,"targetLemma")?,request["maxDepth"].as_u64().unwrap_or(18)as usize,request["maxNodes"].as_u64().unwrap_or(4096)as usize,request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20),cancel),
        "cognition.language.acquire_interlingual_lexicon"=>{let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);if memory<768<<20{return Err("E_RESOURCE: full original source lexical acquisition requires 768 MiB; ordinary bounded lookup needs much less".into());}let source=text(request,"sourceText")?;let cili=request["ciliMappingText"].as_str().unwrap_or("");let language=text(request,"sourceLanguage")?;let en=control_language_structure::lexical_knowledge::original_ili_inventory(memory/2,cancel)?;control_language_structure::interlingual_source_acquisition::acquire(language,source,cili,&en,request["provenance"].clone(),cancel)},
        "cognition.language.original_parallel_argument_evidence"=>{
            let lang=text(request,"sourceLanguage")?;let from=text(request,"sourcePredicate")?;let to=text(request,"targetPredicate")?;let memory=request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
            Ok(control_language_structure::parallel_argument_runtime::lookup(lang,from,to,memory)?.unwrap_or_else(||json!({"state":"no-original-aligned-passage-for-this-predicate-pair","sourceLanguage":lang,"sourcePredicate":from,"targetPredicate":to,"absenceIsDisproof":false,"roleMappingQualified":false,"externalEffectsAuthorized":false})))
        },
        "cognition.language.parallel_lexical_lookup"=>control_language_structure::parallel_lexical_bank::lookup(request["sourceLanguage"].as_str().unwrap_or("auto"),text(request,"targetLanguage")?,text(request,"lemma")?,request["partOfSpeech"].as_str()),
        "cognition.language.lexical_knowledge" => control_language_structure::lexical_knowledge::lookup(
            text(request,"word")?,request["partOfSpeech"].as_str(),request["context"].as_str().unwrap_or(""),
            request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20),cancel),
        "cognition.language.phrase_boundaries" => {
            let tokens=array(request,"contextTokens")?.iter().map(|row|row.as_str().map(str::to_owned).ok_or("E_LEXICAL_INPUT: original phrase token".to_owned())).collect::<Result<Vec<_>,String>>()?;
            control_language_structure::phrase_boundary::rank(&tokens,request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20),cancel)
        },
        "cognition.language.contextual_sense" => {
            let words=array(request,"contextTokens")?.iter().map(|row|row.as_str().map(str::to_owned).ok_or("E_LEXICAL_INPUT: original context token".to_owned())).collect::<Result<Vec<_>,String>>()?;
            let target=request["targetIndex"].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("E_LEXICAL_INPUT: original target index")?;
            control_language_structure::contextual_sense::rank(text(request,"lemma")?,text(request,"partOfSpeech")?,&words,target,request["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20),cancel)
        },
        "cognition.language.acquire_morphology" => acquisition::acquire_morphology(request, cancel),
        "cognition.language.import_conllu" => corpus::import(request, cancel),
        "cognition.language.import_corpus_lexical" => corpus::import_lexical(request, cancel),
        "cognition.language.acquire_corpus_readings" => corpus::acquire_readings(request,cancel),
        "cognition.language.evaluate_corpus_readings" => corpus::evaluate_readings(request,cancel),
        "cognition.language.project_readings" => {
            let text=text(request,"text")?;
            let candidate=request.get("readingModel").ok_or("E_PRONUNCIATION_EVIDENCE: original reading candidate required")?;
            let projection=crate::voice::pronunciation::project_reading_candidate(text,candidate)?;
            Ok(json!({"state":"projected_unaccepted","readingCandidate":projection,
                "selectionUsedToFit":false,"canonicalWrite":false,"activationAuthorized":false,"generalLanguageQualified":false}))
        },
        "cognition.language.acquire_conllu" => corpus::acquire(request, cancel),
        "cognition.language.acquire_corpus_morphology" => corpus::morphology(request, cancel),
        "cognition.language.verify_tree" => {
            let model=read_model(request)?;
            let meaning=verify_tree(&model,request.get("tree").ok_or("E_LANGUAGE_INPUT: tree")?)?;
            Ok(json!({"state":"verified-semantic-derivation","meaning":meaning,"modelRevision":model.revision,"worldFactVerified":false}))
        },
        "cognition.language.retract" => retract(request),
        "cognition.language.inspect" => Ok(json!({
            "schema":"asterion.control.language.capabilities/1",
            "mechanisms":["WP09-aligned-syntax-induction","compositional-semantic-correspondence-induction",
                "incremental-inverse-feature-chart","explicit-lexical-and-structural-ambiguity",
                "semantic-to-tree-construction","WP09-grounded-surface-realization",
                "cross-language-semantic-transfer","source-bound-lexical-extension","WP09-productive-morphology","renewable-original-source-and-selection-acquisition"],
            "scope":"acquired annotated linguistic constructions; unknown words and unsupported structures remain unresolved",
            "pretrainedModel":false,"generalLanguageQualified":false,"worldFactsAsserted":false,
            "externalEffectsAuthorized":false,"continuationSchema":"asterion.control.language.parse/2","acceptedPredecessorContinuationSchema":"asterion.control.language.parse/1",
            "translationContinuationSchema":"asterion.control.language.translate/1","acquisitionContinuationSchema":"asterion.control.language.learn/1",
            "inductionBoundary":"renewable source, aligned-node grammar induction, semantic correspondence and independent selection cursors"
        })),
        _ => Err("E_OPERATION: unknown native language operation".into()),
    }
}

pub fn acquire(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    acquisition::acquire(request, cancel)
}

pub fn bootstrap_model(cancel: &AtomicBool) -> Result<Value, String> {
    bootstrap::model(cancel)
}

/// A grammar rule can share forms and feature domains across source works.
/// Their original acquisition does not retain an independent justification DAG
/// for every byte. Invalidate the affected derived model as a whole; never keep
/// conversation-derived lexical data behind a merely removed evidence label.
/// Independent original files remain available for separate reacquisition.
pub fn retract(request:&Value)->Result<Value,String>{
    let model=read_model(request)?;
    let removed=array(request,"removeSources")?.iter().map(|v|v.as_str().map(str::to_owned).ok_or("E_LANGUAGE_INPUT: source identity".into()))
        .collect::<Result<std::collections::BTreeSet<String>,String>>()?;
    let mut dependent=model.evidence.iter().chain(&model.source_works).filter(|s|removed.contains(*s)).cloned().collect::<Vec<_>>();
    for source in array(&model.grammar,"evidence")?{if let Some(source)=source.as_str(){if removed.contains(source){dependent.push(source.into());}}}
    dependent.sort();dependent.dedup();
    if dependent.is_empty(){return Ok(json!({"state":"unchanged","model":model,"invalidated":false}));}
    Ok(json!({"state":"needs-reacquisition","model":null,"invalidated":true,"previousRevision":model.revision,
        "removedSources":dependent,"survivingOriginalSourceIdentities":model.evidence.iter().filter(|s|!removed.contains(*s)).collect::<Vec<_>>(),
        "derivedGrammarRetained":false,"derivedLexiconRetained":false,"derivedSemanticsRetained":false,
        "reason":"shared learned structures lack independently separable source justification; rebuild only from surviving authorized originals"}))
}

pub fn parse(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    parser::parse(request, cancel)
}

pub fn realize(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    generation::realize(request, cancel)
}

pub fn translate(request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    translation::translate(request,cancel)
}

fn read_model(request: &Value) -> Result<LanguageModel, String> {
    let model: LanguageModel = LanguageModel::deserialize(request.get("model").ok_or("E_LANGUAGE_INPUT: model")?)
        .map_err(|e| format!("E_LANGUAGE_MODEL: {e}"))?;
    if model.schema != "asterion.control.language/1" || model.grammar["schema"] != "asterion.synchronous-grammar/1" {
        return Err("E_LANGUAGE_MODEL: compatible Control/WP09 linguistic revision required".into());
    }
    let actual = model_digest(&model)?;
    if model.revision != actual { return Err("E_LANGUAGE_MODEL: semantic or grammar revision mismatch".into()); }
    Ok(model)
}

fn model_digest(model: &LanguageModel) -> Result<String, String> {
    let mut value = serde_json::to_value(model).map_err(|e| e.to_string())?;
    value.as_object_mut().unwrap().remove("revision");
    digest("control-language-model", &value)
}

fn seal_model(mut model: LanguageModel) -> Result<LanguageModel, String> {
    model.revision = model_digest(&model)?;
    Ok(model)
}

fn native(operation: &str, input: Value, request: &Value, cancel: &AtomicBool) -> Result<Value, String> {
    native_reserved(operation,input,request,cancel,0,None)
}

fn native_reserved(operation:&str,input:Value,request:&Value,cancel:&AtomicBool,retained:u64,memory_cap:Option<u64>)->Result<Value,String>{
    let mut limits = request.get("limits").map(|v| serde_json::from_value::<Limits>(v.clone()))
        .transpose().map_err(|e| e.to_string())?.unwrap_or_default();
    if let Some(grant)=request.get("grant"){
        if !grant.is_object(){return Err("E_LANGUAGE_INPUT: physical native grant record".into());}
        if let Some(work)=grant.get("primitiveWork"){
            let work=work.as_u64().ok_or("E_LANGUAGE_INPUT: exact native primitive work grant")?;
            if work==0{return Err("E_RESOURCE_EXHAUSTED: positive native primitive grant required".into());}
            limits.work=work;limits.branches=work;
        }
    }
    let renewed_memory=request["grant"].get("memoryBytes").map(|value|value.as_u64().ok_or("E_LANGUAGE_INPUT: exact native memory grant")).transpose()?;
    let cap=renewed_memory.unwrap_or(limits.memory_bytes);let cap=memory_cap.map_or(cap,|caller|caller.min(cap));
    let available=cap.checked_sub(retained).filter(|bytes|*bytes>0).ok_or("E_RESOURCE_EXHAUSTED: retained language state leaves no native workspace")?;
    limits.memory_bytes=available;
    if renewed_memory.is_some(){limits.read_bytes=available;limits.output_bytes=available;}
    else{limits.read_bytes=limits.read_bytes.min(available);limits.output_bytes=limits.output_bytes.min(available);}
    let mut body = json!({"op":operation});
    for key in input.as_object().ok_or("E_LANGUAGE_INPUT: native inputs")?.keys() {
        body[key] = json!({"op":"input","path":format!("/{key}")});
    }
    let program = json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","body":body});
    let mut budget = Budget::new(limits, cancel);
    let mut no_call = |_:u32, _: &Value, _:u64, _:u64| -> asterion_store::Result<(Value,u64)> {
        Err("E_PERMISSION: linguistic computation has no external capability".into())
    };
    let mut result=asterion_store::native_program::execute(&program,&input,&mut budget,&mut no_call).map_err(|e|e.to_string())?;
    if let Some(fields)=result.as_object_mut(){fields.insert("controlPhysicalAdmission".into(),json!({"work":budget.limits.work,"memoryBytes":budget.limits.memory_bytes,
        "readBytes":budget.limits.read_bytes,"outputBytes":budget.limits.output_bytes,"retainedEstimateBytes":retained,"observedWork":budget.work,
        "source":"explicit renewable host grant where supplied; retained state reserve precedes native admission"}));}
    Ok(result)
}

fn policy_boundary(error:Option<&str>)->Value{
    let Some(error)=error else{return Value::Null;};
    if ["complete synchronous grammar combination frontier","complete feature/length chart frontier","complete semantic tree node extent","synchronous rule yield arity","acquired grammar text profile"].iter().any(|needle|error.contains(needle)){
        json!({"kind":"acquired-grammar-profile","diagnostic":error,"renewableByPrimitiveGrant":false,"requiresCompatibleGrammarProfile":true})
    }else if ["admitted linguistic observation count","acquired grammar extent","acquired lexicon extent","acquired morphology pattern extent","complete aligned linguistic tree","actual linguistic source text"].iter().any(|needle|error.contains(needle)){
        json!({"kind":"acquisition-admission-profile","diagnostic":error,"renewableByPrimitiveGrant":false,"sourceAndAcceptanceCriteriaMustRemainPinned":true})
    }else{Value::Null}
}

const SEMANTIC_CORRESPONDENCE: &str = "controlSemanticCorrespondence";

/// Pin the acquired semantic correspondence with WP09's feature mechanism.
/// Different meanings can share one category; an otherwise cheaper surface
/// must not substitute a different polarity or speech act after composition.
fn native_realize(model: &LanguageModel, mut tree: Value, request: &Value, cancel: &AtomicBool,retained:u64,memory:u64) -> Result<Value, String> {
    let meaning=verify_tree(model,&tree)?;
    let mut grammar = model.grammar.clone();
    if request["text"].as_str().is_some_and(|text|grammar["limits"]["maximumTextBytes"].as_u64().is_some_and(|limit|text.len()as u64>limit)){
        return Err("E_RESOURCE_PROFILE: acquired grammar text profile is below this original source extent".into());
    }
    if grammar["featureDomains"].get(SEMANTIC_CORRESPONDENCE).is_some() {
        return Err("E_LANGUAGE_MODEL: reserved Control semantic-correspondence feature".into());
    }
    let full_view=request["referenceFullProofGrammar"]==true;
    let source_rules=array(&grammar,"rules")?.len();let source_lexemes=array(&grammar,"lexemes")?.len();
    if !full_view{
        // Every node already names an independently verified correspondence.
        // Other rules cannot satisfy that exact feature, and every lexical
        // node names one acquired paradigm. Their omission changes no proof.
        let used=array(&tree,"nodes")?.iter().map(|node|text(&node["features"],SEMANTIC_CORRESPONDENCE).map(str::to_owned))
            .collect::<Result<std::collections::BTreeSet<_>,_>>()?;
        grammar["rules"].as_array_mut().ok_or("E_LANGUAGE_MODEL: rules")?.retain(|rule|used.contains(rule["id"].as_str().unwrap_or("")));
    }
    let ids = array(&grammar,"rules")?.iter().map(|r| r["id"].clone()).collect::<Vec<_>>();
    grammar["featureDomains"][SEMANTIC_CORRESPONDENCE] = json!(ids);
    for rule in grammar["rules"].as_array_mut().ok_or("E_LANGUAGE_MODEL: rules")? {
        let id = rule["id"].clone();
        rule["requires"][SEMANTIC_CORRESPONDENCE] = id.clone();
        rule["exports"][SEMANTIC_CORRESPONDENCE] = id;
    }
    let lexical_forms=forms::anchor(&mut grammar,&mut tree,model,request,cancel,retained,memory)?;
    if !full_view{
        let used=array(&tree,"nodes")?.iter().filter_map(|node|node["lexeme"].as_str()).collect::<std::collections::BTreeSet<_>>();
        grammar["lexemes"].as_array_mut().ok_or("E_LANGUAGE_MODEL: lexemes")?.retain(|lexeme|used.contains(lexeme["id"].as_str().unwrap_or("")));
    }
    let proof_view=json!({"scope":if full_view{"full-acquired-grammar-reference"}else{"exact-verified-tree-dependencies"},
        "acquiredRules":source_rules,"acquiredLexemes":source_lexemes,"retainedRules":array(&grammar,"rules")?.len(),"retainedLexemes":array(&grammar,"lexemes")?.len()});
    grammar["revision"]=json!(digest("control-semantic-realization-view",&grammar)?);
    let mut result=native_reserved("text.realize-grammar",json!({"grammar":grammar,"tree":tree,"events":[]}),request,cancel,retained,Some(memory))?;
    result["acquiredGrammarRevision"]=model.grammar["revision"].clone();
    result["semanticCorrespondencesPinned"]=json!(true);
    result["lexicalFormReplay"]=json!(lexical_forms);
    result["proofGrammarView"]=proof_view;
    result["meaning"]=meaning;
    result["acquiredGrammarProfile"]=model.grammar["limits"].clone();
    Ok(result)
}

/// Independent replay of a finished tree. It does not trust a candidate's
/// declared meaning, score, success flag or stored chart node conclusion.
fn verify_tree(model:&LanguageModel,tree:&Value)->Result<Value,String>{
    let mut meanings=BTreeMap::<String,Value>::new();
    for node in array(tree,"nodes")?{
        let id=text(node,"id")?;
        if meanings.contains_key(id){return Err("E_LANGUAGE_PROOF: duplicate semantic tree identity".into());}
        let features=feature_values(&node["features"])?;
        let rule_id=features.get(SEMANTIC_CORRESPONDENCE).ok_or("E_LANGUAGE_PROOF: exact semantic correspondence required")?;
        let rule=array(&model.grammar,"rules")?.iter().find(|r|r["id"]==*rule_id).ok_or("E_LANGUAGE_PROOF: unknown grammar rule")?;
        if rule["category"]!=node["category"]{return Err("E_LANGUAGE_PROOF: category differs from semantic correspondence".into());}
        let recipe=node["controlRecipe"].as_u64().ok_or("E_LANGUAGE_PROOF: acquired recipe index")? as usize;
        let correspondence=model.rule_meanings.get(rule_id).and_then(|r|r.get(recipe)).ok_or("E_LANGUAGE_PROOF: unknown semantic recipe")?;
        if correspondence.features.iter().any(|(key,value)|features.get(key)!=Some(value)){return Err("E_LANGUAGE_PROOF: witnessed semantic conditions do not hold".into());}
        let mut children=BTreeMap::new();
        for edge in array(node,"children")?{
            let role=text(edge,"role")?;let child=text(edge,"id")?;
            if !array(rule,"children")?.iter().any(|r|r["role"]==role)||children.insert(role.into(),meanings.get(child).cloned().ok_or("E_LANGUAGE_PROOF: child must have an earlier verified meaning")?).is_some(){
                return Err("E_LANGUAGE_PROOF: incompatible or duplicate child role".into());
            }
        }
        if children.len()!=array(rule,"children")?.len(){return Err("E_LANGUAGE_PROOF: semantic premise omitted".into());}
        if !ordering::allows(model,text(rule,"category")?,&features,&correspondence.value,&children){
            return Err("E_LANGUAGE_PROOF: derivation contradicts fit-observed attachment precedence".into());
        }
        let lexical=if node["lexeme"].is_null(){None}else{
            let lexeme=text(node,"lexeme")?;let meaning=node.get("controlLexicalMeaning").ok_or("E_LANGUAGE_PROOF: grounded lexical meaning")?;
            if !model.lexical_meanings.get(lexeme).is_some_and(|rows|rows.iter().any(|r|&r.value==meaning)){return Err("E_LANGUAGE_PROOF: lexical meaning has no acquisition evidence".into());}
            Some(meaning)
        };
        if !lexical_recipe_allows(model,rule_id,recipe,&features,node["lexeme"].as_str(),lexical){return Err("E_LANGUAGE_PROOF: lexical meaning and semantic recipe lack their witnessed joint source".into());}
        meanings.insert(id.into(),instantiate(&correspondence.value,&children,lexical)?);
    }
    meanings.get(text(tree,"root")?).cloned().ok_or("E_LANGUAGE_PROOF: semantic root missing".into())
}

fn unify_features(pattern: &Value, actual: &Features, bindings: &mut Features) -> Result<bool, String> {
    for (name, value) in pattern.as_object().ok_or("E_LANGUAGE_MODEL: feature pattern")? {
        let Some(actual) = actual.get(name) else { return Ok(false); };
        let value = value.as_str().ok_or("E_LANGUAGE_MODEL: string feature")?;
        if let Some(var) = value.strip_prefix('$') {
            if let Some(bound) = bindings.get(var) { if bound != actual { return Ok(false); } }
            else { bindings.insert(var.into(), actual.clone()); }
        } else if value != actual { return Ok(false); }
    }
    Ok(true)
}

fn resolve_features(pattern: &Value, bindings: &Features) -> Result<Option<Features>, String> {
    let mut result = Features::new();
    for (name, value) in pattern.as_object().ok_or("E_LANGUAGE_MODEL: feature pattern")? {
        let value = value.as_str().ok_or("E_LANGUAGE_MODEL: string feature")?;
        let value = if let Some(var) = value.strip_prefix('$') {
            let Some(bound) = bindings.get(var) else { return Ok(None); }; bound
        } else { value };
        result.insert(name.clone(), value.into());
    }
    Ok(Some(result))
}

fn feature_values(v: &Value) -> Result<Features, String> {
    serde_json::from_value(v.clone()).map_err(|e| format!("E_LANGUAGE_MODEL: features: {e}"))
}

/// Recipes use reserved *singleton* objects. Ordinary semantic objects,
/// including {"var":"x"}, are retained without interpretation by language.
fn instantiate(recipe: &Value, children: &BTreeMap<String, Value>, lexical: Option<&Value>) -> Result<Value, String> {
    match recipe {
        Value::Object(object) if object.len() == 1 && object.contains_key("$child") => {
            children.get(object["$child"].as_str().ok_or("E_SEMANTIC_RECIPE: child role")?)
                .cloned().ok_or("E_SEMANTIC_RECIPE: absent grounded child".into())
        }
        Value::Object(object) if object.len() == 1 && object.get("$lexical") == Some(&Value::Bool(true)) => {
            lexical.cloned().ok_or("E_SEMANTIC_RECIPE: absent lexical meaning".into())
        }
        Value::Object(object) if object.len() == 1 && object.contains_key("$extend") => {
            let extension=&object["$extend"];let role=text(extension,"base")?;
            let mut base=children.get(role).cloned().ok_or("E_SEMANTIC_RECIPE: missing extension base")?;
            let path=extension["path"].as_str().ok_or("E_SEMANTIC_RECIPE: extension path")?;
            let key=text(extension,"key")?;let value=instantiate(&extension["value"],children,lexical)?;
            let target=base.pointer_mut(path).and_then(Value::as_object_mut).ok_or("E_SEMANTIC_RECIPE: extension requires observed object structure")?;
            if target.contains_key(key){return Err("E_SEMANTIC_RECIPE: relational extension cannot overwrite prior meaning".into());}
            target.insert(key.into(),value);Ok(base)
        },
        Value::Object(object) if object.len() == 1 && object.contains_key("$literal") => Ok(object["$literal"].clone()),
        Value::Object(object) => object.iter().map(|(k,v)| Ok((k.clone(), instantiate(v,children,lexical)?)))
            .collect::<Result<serde_json::Map<_,_>,String>>().map(Value::Object),
        Value::Array(values) => values.iter().map(|v|instantiate(v,children,lexical)).collect::<Result<Vec<_>,_>>().map(Value::Array),
        value => Ok(value.clone()),
    }
}
