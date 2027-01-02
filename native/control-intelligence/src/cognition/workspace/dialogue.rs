//! Compose relational discourse over the same Atom, query and proof model.
//! Expressions outside this grammar remain unresolved. No effects are granted.
use super::*;

#[path="dialogue/open_realization.rs"] mod open_realization;
#[path="dialogue/surface_graph.rs"] mod surface_graph;
#[path="dialogue/assertion_discourse.rs"] mod assertion_discourse;
#[path="dialogue/elliptical_context.rs"] mod elliptical_context;
pub(super) fn contextual_template_first(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{elliptical_context::begin(s,grant,c)}
pub(super) fn contextual_template_resume(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{if super::live_ordinary_voice_source::select_displayed_correction(s,grant,c)?{return Ok(true);}elliptical_context::resume(s,grant,c)}
pub(super) fn contextual_template_choose(s:&mut Interaction)->Result<bool,String>{elliptical_context::choose(s)}
pub(super) fn contextual_template_dependencies(s:&Interaction,g:&crate::cognition::semantic::meaning_graph::MeaningGraph)->Result<Option<(String,BTreeSet<String>)>,String>{elliptical_context::validated_selected(s,g)}

#[path="dialogue/source_revision_discourse.rs"] mod source_revision_discourse;
#[path="dialogue/condition_revalidation.rs"] mod condition_revalidation;
#[path="dialogue/conditional_goal.rs"] mod conditional_goal;
pub(super) fn verified_conditional_goal_record(s:&Interaction,r:&Value)->bool{conditional_goal::verified_record(s,r)}
pub(super) fn current_partial_conditional_goal_record(s:&Interaction)->Option<Value>{conditional_goal::current_partial_goal_record(s)}
pub(super) fn current_conditional_goal_records(s:&Interaction)->Vec<Value>{conditional_goal::current_goal_records(s)}
pub(super) fn conditional_goal_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{conditional_goal::begin(s,grant,cancel)}
pub(super) fn conditional_goal_observe(s:&mut Interaction,budget:u64,cancel:&AtomicBool){if let Err(e)=conditional_goal::observe(s,budget,cancel){if s.answers.is_object(){s.answers["sourceConditionalGoalError"]=json!(e);}}}
#[path="dialogue/historical_owner_recall.rs"] mod historical_owner_recall;
pub(super) fn historical_owner_recall_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{historical_owner_recall::begin(s,grant,cancel)}
pub(super) fn source_revision_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{source_revision_discourse::begin(s,grant,cancel,false)}
pub(super) fn replay_reviewed_historical_corrections(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<Vec<Value>,String>{let records=cross_context_correction::reviewed_historical_corrections(s,grant,cancel)?;source_revision_discourse::observe_reviewed(s,&records)?;Ok(records)}
pub(super) fn current_owner_correction_language_observation(s:&Interaction)->Result<Value,String>{source_revision_discourse::current_owner_language_observation(s)}
pub(super) fn source_revision_observe(s:&mut Interaction){if let Err(e)=source_revision_discourse::observe(s){if s.answers.is_object(){s.answers["sourceRevisionDiscourseError"]=json!(e);}}}
#[path="dialogue/structural_analogy.rs"] mod structural_analogy;
pub(super) fn structural_analogy_advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{structural_analogy::advance(s,grant,cancel)}
pub(super) fn structural_analogy_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{structural_analogy::begin(s,grant,cancel)}
pub(super) fn source_structural_analogy(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{structural_analogy::explain(s,grant,cancel)}
pub(super) fn structural_transfer_advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{structural_analogy::advance_inference(s,grant,cancel)}
#[path="dialogue/source_lexical_forms.rs"] mod source_lexical_forms;
#[path="dialogue/source_lexeme_context.rs"] mod source_lexeme_context;
#[path="dialogue/scoped_predication.rs"] mod scoped_predication;
pub(super) fn scoped_predication_answer(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{scoped_predication::answer(s,grant,cancel)}
pub(super) fn scoped_predication_bridge(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{scoped_predication::bridge_unknown_query(s,grant,cancel)}
pub(super) fn relative_source_meanings(s:&Interaction,model:&control_language_structure::StructureModel,baseline:&Value,lattice:&Value,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{let graphs=std::iter::once(baseline).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).collect::<Vec<_>>();scoped_predication::relative_query::meanings(s,model,None,&graphs,grant,c)}
pub(super) fn native_nominal_coordination_graph(graph:&Value)->bool{scoped_predication::has_original_nominal_coordination(graph)}
pub(super) fn native_multirole_passive_graph(graph:&Value)->bool{scoped_predication::has_original_multirole_passive(graph)}
pub(super) fn scoped_predication_from_native_graphs(s:&mut Interaction,model:&control_language_structure::StructureModel,baseline:&Value,lattice:&Value,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{scoped_predication::admit_existing(s,model,baseline,lattice,grant,cancel)}
pub(super) fn scoped_existing_event_projection(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,lemma:&str,lexical:&Value,event:&Value,memory:u64,cancel:&AtomicBool)->Result<Option<Atom>,String>{scoped_predication::project_positive_event(s,model,graph,lemma,lexical,event,memory,cancel)}
pub(super) fn owner_lexeme_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{source_lexeme_context::begin(s,grant,cancel)}
pub(super) fn owner_lexeme_observe(s:&mut Interaction){if let Err(e)=source_lexeme_context::observe(s){if s.answers.is_object(){s.answers["sourceOwnerLexemeError"]=json!(e);}}}
pub(super) fn owner_verb_candidates(s:&Interaction,model:&control_language_structure::StructureModel,surface:&str,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{source_lexeme_context::verb_candidates(s,model,surface,memory,cancel)}
pub(super) fn opaque_verb_candidate(s:&Interaction,model:&control_language_structure::StructureModel,surface:&str,root:&Value,arity:usize,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{source_lexeme_context::propose_opaque(s,model,surface,root,arity,memory,cancel)}
pub(super) fn owner_defined_lexeme_query(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{source_lexeme_context::query(s,grant,cancel)}
pub(super) fn retained_owner_definition_record(s:&Interaction,record:&Value)->bool{source_lexeme_context::retained_definition_record(s,record)}
pub(super) fn original_owner_definition_reference(s:&Interaction,reference:&Value)->Option<Value>{source_lexeme_context::original_definition_reference(s,reference)}
pub(super) fn validate_owner_definition_closure(s:&Interaction,receipt:&Value)->Result<Option<(Vec<Atom>,Vec<Value>,Vec<Value>)>,String>{source_lexeme_context::validate_definition_closure(s,receipt)}
pub(super) fn validated_owner_definition_result(s:&Interaction)->Option<Value>{source_lexeme_context::validated_owner_definition_result(s)}
pub(super) fn validated_owner_definition(s:&Interaction,record:&Value)->bool{source_lexeme_context::validated_definition(s,record)}
pub(super) fn owner_definition_expansion(s:&Interaction,record:&Value,atom:&Atom)->Result<Option<Vec<Atom>>,String>{source_lexeme_context::definition_expansion(s,record,atom)}
pub(super) fn advance_owner_definition(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{source_lexeme_context::advance(s,grant,cancel)}
pub(super) fn owner_lexeme_reply(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<String>,String>{source_lexeme_context::reply(s,grant,cancel)}

#[path="dialogue/binding_discourse.rs"] mod binding_discourse;
#[path="dialogue/existential_context.rs"] mod existential_context;
pub(super) fn existential_context_observe(s:&mut Interaction){if let Err(e)=existential_context::observe(s){if s.answers.is_object(){s.answers["sourceExistentialContextError"]=json!(e);}}}
pub(super) fn existential_context_query(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{existential_context::ordinary(s,grant,cancel)}
pub(super) fn existential_quantified_context(s:&Interaction,answer:&Value,grant:&Value,budget:&mut u64,cancel:&AtomicBool)->Result<Option<Value>,String>{existential_context::quantified(s,answer,grant,budget,cancel)}
#[path="dialogue/concept_context.rs"] mod concept_context;
pub(super) fn concept_context_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{concept_context::begin(s,grant,cancel)}
pub(super) fn concept_context_observe(s:&mut Interaction){if let Err(e)=concept_context::observe(s){if s.answers.is_object(){s.answers["sourceConceptContextError"]=json!(e);}}}
#[path="dialogue/modal_context.rs"] mod modal_context;
pub(super) fn modal_context_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{modal_context::begin(s,grant,cancel)}
pub(super) fn modal_context_observe(s:&mut Interaction,budget:u64,cancel:&AtomicBool){if let Err(e)=modal_context::observe(s,budget,cancel){if s.answers.is_object(){s.answers["sourceModalContextError"]=json!(e);}}}
#[path="dialogue/lexical_relation_reasoning.rs"] mod lexical_relation_reasoning;
pub(super) fn lexical_relation_explain(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{lexical_relation_reasoning::explain(s,grant,cancel)}
#[path="dialogue/discourse_history.rs"] mod discourse_history;
#[path="dialogue/variable_fact_memory.rs"] mod variable_fact_memory;
#[path="dialogue/role_discourse.rs"] mod role_discourse;
#[path="dialogue/referent_context.rs"] mod referent_context;
pub(super) fn resolve_original_pronoun(s:&Interaction,node:&Value,slot:usize)->Option<Result<Value,Value>>{role_discourse::resolve_original_occurrence(s,node,slot)}
pub(super) fn native_coordination_operator(language:&str,node:&Value)->Option<&'static str>{composed_scope::original_operator(language,node)}
pub(super) fn joint_reference_witness_live(s:&Interaction,row:&Value)->bool{referent_context::receipt_live(s,row)}
pub(super) fn retain_history(s:&Interaction,discourse:&mut Value){discourse_history::retain(s,discourse);role_discourse::retain(s,discourse);variable_fact_memory::retain(s,discourse);}
pub(super) fn surviving_history(s:&Interaction,removed:&BTreeSet<String>)->Value{discourse_history::surviving(s,removed)}
pub(super) fn annotate_history(s:&mut Interaction){let mut meaning=s.meaning.clone();discourse_history::annotate(s,&mut meaning);role_discourse::annotate(s,&mut meaning);intent_context::annotate_reference(s,&mut meaning);s.meaning=meaning;}
pub(super) fn grounded_reference_sources(s:&Interaction)->BTreeSet<String>{let mut roots=discourse_history::reference_sources(&s.meaning);roots.extend(role_discourse::roots(&s.meaning));roots.extend(source_lexeme_context::meaning_roots(&s.meaning));roots.extend(source_lexeme_context::answer_roots(s));roots.extend(multilingual_references::roots(&s.meaning));if s.text.split(|c:char|!c.is_alphabetic()).any(|v|matches!(v.to_ascii_lowercase().as_str(),"it"|"they"|"this"|"that"|"those"|"them"|"he"|"she"|"him"|"her"))&&focus(s).is_empty(){let candidates=intent_context::active_reference_candidates(s);for a in atoms(&s.meaning).unwrap_or_default(){for v in a.arguments.iter().filter_map(Value::as_str){if let Some(r)=candidates.get(v){if let Some(source)=r["utteranceSource"].as_str(){roots.insert(source.into());}roots.extend(r["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}}}}roots}

pub(super) fn relation(word:&str)->Option<&'static str>{
    match word{
        "is"|"am"|"are"|"be"|"isn't"|"aren't"=>Some("be"),
        "has"|"have"=>Some("have"),
        "use"|"uses"|"utilize"|"utilizes"|"utilise"|"utilises"=>Some("use"),
        "own"|"owns"=>Some("own"),
        "read"|"reads"=>Some("read"),
        "store"|"stores"=>Some("store"),
        "preserve"|"preserves"=>Some("preserve"),
        "like"|"likes"=>Some("like"),
        "prefer"|"prefers"=>Some("prefer"),
        "need"|"needs"|"require"|"requires"=>Some("need"),
        "want"|"wants"=>Some("want"),
        "support"|"supports"=>Some("support"),
        "contain"|"contains"|"include"|"includes"=>Some("contain"),
        "run"|"runs"=>Some("run"),
        "work"|"works"=>Some("work"),
        "live"|"lives"=>Some("live"),
        "cost"|"costs"=>Some("cost"),
        "keep"|"keeps"=>Some("keep"),
        _=>None,
    }
}
fn focus(s:&Interaction)->Vec<&Value>{
    let d=&s.discourse;
    let grounded=d["focus"].as_array().filter(|v|!v.is_empty());
    grounded.or_else(||d["meaning"]["atoms"].as_array()).into_iter().flatten().collect()
}
#[derive(Clone,Copy,Default)]
struct Mention { alternative:usize, clause:usize }
impl Mention {
    fn key(self,slot:usize)->String { format!("{}:{}:{slot}",self.alternative,self.clause) }
}
fn select_referent<'a>(s:&Interaction,slot:usize,site:Mention,role:&str,candidates:impl Iterator<Item=&'a str>)->Result<Value,Value>{
    let mut seen=BTreeSet::new();
    let options=candidates.filter(|value|seen.insert(*value)).collect::<Vec<_>>();
    let key=format!("{role}:{}",site.key(slot));
    let chosen=&s.discourse["namedReferences"][&key];
    if chosen["value"].as_str().is_some_and(|value|options.contains(&value)){
        return Ok(chosen["value"].clone());
    }
    if chosen.is_null(){
        if let [only]=options.as_slice(){return Ok(json!(only));}
    }
    Err(json!({"kind":"reference-resolution","mention":key,"slot":slot,"options":options}))
}
fn referent(s:&Interaction,slot:usize,site:Mention)->Result<Value,Value>{
    // Predicate ellipsis repeats a grammatical role; pronouns do not.
    select_referent(s,slot,site,"ellipsis",focus(s).into_iter().filter_map(|a|a["arguments"][slot].as_str()))
}
fn pronoun(s:&Interaction,slot:usize,site:Mention)->Result<Value,Value>{
    let mentions=focus(s);
    // Find antecedents by discourse mention, not by the current argument
    // slot. The speaker and listener are not third-person antecedents.
    // In the relational subset, a copular complement is a description.
    let entities=mentions.into_iter().flat_map(|atom|{
        atom["arguments"].as_array().into_iter().flatten().enumerate()
            .filter(move |(i,_)|match atom["predicate"].as_str(){Some("event_argument")=>*i==2,Some("event_relation"|"event_grammatical_tense"|"event_source_statement")=>false,_=>*i==0||atom["predicate"]!="be"})
            .filter_map(|(_,argument)|argument.as_str())
            .filter(|value|!matches!(*value,"i"|"me"|"we"|"us"|"you"))
    });
    let entities=entities.collect::<Vec<_>>();
    if !entities.is_empty(){return select_referent(s,slot,site,"pronoun",entities.into_iter());}
    let candidates=intent_context::active_reference_candidates(s);select_referent(s,slot,site,"pronoun",candidates.keys().map(String::as_str))
}
fn term(s:&Interaction,words:&[&str],slot:usize,site:Mention)->Result<Value,Value>{
    if let Some(resolved)=discourse_history::resolve(s,words,slot){return resolved.map(|row|row["entity"].clone());}
    match words{
        []=>Err(Value::Null),
        ["it"|"they"|"this"|"that"|"those"|"them"]=>pronoun(s,slot,site),
        ["the","former"|"latter"]=>{
            let items=focus(s);
            if items.len()!=2{return Err(json!({"kind":"reference-resolution"}));}
            let v=&items[usize::from(words[1]=="latter")]["arguments"][slot];
            if v.is_string(){Ok(v.clone())}else{Err(Value::Null)}
        },
        _=>{
            // Embedded relative markers in a would-be literal nominal
            // require structural clause interpretation; retaining the whole
            // descriptor as an entity label would erase its constraints.
            if words.iter().skip(1).any(|w|matches!(*w,"that"|"who"|"whom"|"which")){return Err(Value::Null);}
            if words.iter().any(|w|matches!(*w,"and"|"then"|"not"|"or"|"nor"|"except"|"unless"|"if"|"without"|"but"|"never"|"?"|"do"|"does"|"can"|"could"|"may"|"would"|"should"|"must"|"will"|"might"|"don't"|"doesn't"|"can't"|"it's"|"only"|"either")
                || w.contains([',',';','!','?','"'])||w.ends_with("n't")){return Err(Value::Null);}
            let label=words.join(" ");
            if !label.chars().any(char::is_alphanumeric){return Err(Value::Null);}
            Ok(json!(label))
        }
    }
}
/// Surface normalization is not entity identity. Resolve overt query names
/// against current evidence or labels from independently grounded discourse;
/// never silently choose one canonical ID from a colliding display name.
/// Assertions still introduce their own literal terms. Pronouns and ellipses
/// continue to bind by their own discourse rules, not by an alias lookup.
pub(super) fn open_frame_term(s:&Interaction,phrase:&str,slot:usize,ask:bool)->Result<Value,Value>{
    let lower=phrase.to_lowercase();let words=lower.split_whitespace().collect::<Vec<_>>();
    let site=Mention{alternative:0,clause:0};
    if let [word]=words.as_slice(){if let Some(row)=role_discourse::pronoun_resolution(s,word,slot,ask){return row.map(|r|r["entity"].clone());}}
    if let Some(result)=role_discourse::nominal_resolution(s,&lower,slot,ask){return result.map(|row|row["entity"].clone());}
    if matches!(words.as_slice(),["he"|"she"|"him"|"her"]){return pronoun(s,slot,site);}
    if ask{query_term(s,&words,slot,site)}else{term(s,&words,slot,site)}
}
fn query_term(s:&Interaction,words:&[&str],slot:usize,site:Mention)->Result<Value,Value>{
    if let Some(resolved)=discourse_history::resolve(s,words,slot){return resolved.map(|row|row["entity"].clone());}
    let literal=term(s,words,slot,site)?;
    if matches!(words,["it"|"they"|"this"|"that"|"those"|"them"]|["the","former"|"latter"]){return Ok(literal);}
    let mut names=named_query_candidates(s,words);
    let choices=&s.discourse["namedReferences"];
    // A name can denote different entities even at two places in the same
    // sentence. Bind the choice to this grammatical occurrence, not globally
    // to the spelling. Old spelling-only receipts cannot authorize a choice.
    let key=site.key(slot);
    let choice=&choices[&key];
    if choice["surface"]==literal {
        if let Some(value)=choice["value"].as_str().filter(|value|names.contains(*value)){
            return Ok(json!(value));
        }
        // A selected identity can disappear while another mention is being
        // clarified. A now-unique namesake is not a replacement authorization.
    }else if names.len()<2{
        return Ok(names.pop_first().map(Value::String).unwrap_or(literal));
    }
    Err(json!({"kind":"named-reference","surface":literal,"mention":key,"part":1+site.alternative.max(site.clause),"slot":slot,"options":names}))
}
fn binary(predicate:&str,left:Value,right:Value,negative:bool)->Atom{
    Atom{predicate:predicate.to_owned(),arguments:vec![left,right],negative}
}
fn replace(s:&Interaction,rows:&[Atom],old:Option<&Value>)->Result<String,Value>{
    if rows.len()!=1{return Err(json!({"kind":"correction-target"}));}
    let row=&rows[0];
    let chosen=&s.discourse["selectedReference"];
    let old=old.or_else(||(chosen["kind"]=="correction-target").then_some(&chosen["value"]));
    let mut candidates=s.knowledge.bases.iter().filter(|f|f.atom.predicate==row.predicate
        &&f.atom.arguments.len()==2&&f.atom.arguments[0]==row.arguments[0]
        &&f.sources.first().is_some_and(|primary|{
            ["utterance:","transient:"].iter().any(|prefix|s.source.starts_with(*prefix)&&primary.starts_with(*prefix))
                // Context may supply independently sourced observations.
                // Multi-root replacements are allowed only for a trusted
                // native statement whose identity binds this primary source.
                &&(f.sources.len()==1||f.epistemic==Epistemic::Trusted&&owner_statement_id(primary,&f.atom).is_ok_and(|id|id==f.id))
        })
        &&old.is_none_or(|o|f.atom.arguments[1]==*o)).collect::<Vec<_>>();
    if old.is_none(){
        // A polarity correction singles out its object even when the last
        // mentioned fact concerned a different object of the same subject.
        // Never reinterpret a denial as permission to erase that other fact.
        if row.negative||candidates.iter().any(|f|f.atom.arguments==row.arguments){
            candidates.retain(|f|f.atom.arguments==row.arguments);
            if candidates.iter().any(|f|f.atom.negative!=row.negative){
                candidates.retain(|f|f.atom.negative!=row.negative);
            }
        }else{
            candidates.retain(|f|!f.atom.negative);
        }
    }
    let previous=focus(s);
    let preferred=candidates.iter().filter(|f|previous.iter().any(|a|**a==json!(f.atom))).collect::<Vec<_>>();
    if preferred.len()==1{return Ok(preferred[0].id.clone());}
    if candidates.len()==1{return Ok(candidates[0].id.clone());}
    Err(json!({"kind":"correction-target","options":candidates.iter().map(|f|&f.atom.arguments[1]).collect::<Vec<_>>()}))
}
// Do-support questions leave exactly one argument open. The verb's
// position relative to the overt argument determines which role is open;
// auxiliary spelling only determines polarity, never the missing role.
fn do_question(s:&Interaction,words:&[&str],contracted_negative:bool,site:Mention)->Result<Atom,Value>{
    let has_known_verb=words.iter().any(|w|relation(w).is_some());
    let predicate=|form:&str|->Option<&str>{
        if let Some(known)=relation(form){return Some(known);}
        if has_known_verb||!form.chars().all(char::is_alphabetic)||matches!(form,"not"|"do"|"does"){return None;}
        s.learning.predict(form).map(|(label,_)|label)
    };
    let subject_form=words.strip_prefix(&["not"]).unwrap_or(words);
    let subject_negative=subject_form.len()!=words.len();
    let subject_gap=subject_form.split_first().and_then(|(verb,object)|{
        if object.is_empty()||object.iter().any(|w|relation(w).is_some())||(contracted_negative&&subject_negative){return None;}
        let verb=predicate(verb)?;
        let candidate=query_term(s,object,1,site).map(|object|binary(verb,json!({"var":"subject"}),object,contracted_negative||subject_negative));
        (!matches!(&candidate,Err(Value::Null))).then_some(candidate)
    });
    let object_gap=words.split_last().and_then(|(verb,before)|{
        let subject=before.strip_suffix(&["not"]).unwrap_or(before);
        let object_negative=subject.len()!=before.len();
        if subject.is_empty()||subject.iter().any(|w|relation(w).is_some())||(contracted_negative&&object_negative){return None;}
        let verb=predicate(verb)?;
        let candidate=query_term(s,subject,0,site).map(|subject|binary(verb,subject,json!({"var":"object"}),contracted_negative||object_negative));
        (!matches!(&candidate,Err(Value::Null))).then_some(candidate)
    });
    match (subject_gap,object_gap){
        (Some(answer),None)|(None,Some(answer))=>answer,
        (Some(_),Some(_))=>Err(json!({"kind":"argument-role-ambiguity"})),
        (None,None)=>Err(Value::Null),
    }
}
fn finite_auxiliary(word:&str)->bool{
    matches!(word,"do"|"does"|"don't"|"doesn't"|"is"|"am"|"are"|"isn't"|"aren't")
}
fn separate_finite_arm(words:&[&str])->bool{
    if words.first().is_some_and(|word|finite_auxiliary(word)){return true;}
    words.iter().enumerate().find_map(|(i,word)|relation(word).map(|lemma|(i,*word,lemma)))
        .is_some_and(|(i,verb,lemma)|i>0&&(
            finite_auxiliary(verb)||words[..i].iter().any(|word|finite_auxiliary(word))||
            (words[..i].iter().any(|word|!matches!(*word,"not"|"never"))&&verb!=lemma&&verb.ends_with('s'))))
}
fn clause(s:&Interaction,mut words:&[&str],prior:Option<&Atom>,question:bool,carried_subject:Option<Value>,site:Mention)->Result<(Atom,bool),Value>{
    let variable=json!({"var":"subject"});
    let fronted_auxiliary=words.first().is_some_and(|word|finite_auxiliary(word));
    let mut ask=question;
    let mut neg=false;
    let mut subject=carried_subject;
    let mut object=None;
    let mut predicate:Option<&str>=None;
    match words{
        ["who"|"what",aux @ ("do"|"does"|"don't"|"doesn't"),tail @ ..]=>{
            return do_question(s,tail,aux.ends_with("n't"),site).map(|atom|(atom,true));
        },
        ["what"|"who"|"where","is"|"are"|"am",tail @ ..]=>{
            ask=true;subject=Some(query_term(s,tail,0,site)?);object=Some(json!({"var":"object"}));
            predicate=Some("be");words=&[];
        },
        ["who"|"what",tail @ ..]=>{ask=true;subject=Some(variable);words=tail;},
        [aux @ ("is"|"are"|"am"|"isn't"|"aren't"),tail @ ..] if prior.is_none()||question=>{
            ask=true;predicate=Some("be");neg=aux.ends_with("n't");
            // Exact qualified names can occupy an overt multiword role.
            // Conflicting spans or same-surface identities are not guessed.
            let mut spans=BTreeSet::new();
            for label in known_query_terms(s).flat_map(|id|std::iter::once(id).chain(
                (s.discourse["independentFocus"]==true).then(||s.discourse["labels"][id].as_str()).flatten())){
                let parts=label.split_whitespace().map(str::to_lowercase).collect::<Vec<_>>();
                if !parts.is_empty()&&parts.len()<tail.len()&&parts.iter().zip(tail).all(|(a,b)|a.as_str()==*b){spans.insert(parts.len());}
            }
            if spans.len()>1{return Err(json!({"kind":"reference-resolution"}));}
            let n=spans.pop_first().unwrap_or_else(||tail.iter().position(|w|*w=="not").unwrap_or(1));
            if n==0||n>=tail.len(){return Err(Value::Null);}
            subject=Some(query_term(s,&tail[..n],0,site)?);
            words=&tail[n..];
        },
        ["do"|"does",tail @ ..] if prior.is_none()||question=>{ask=true;words=tail;},
        ["doesn't"|"don't",tail @ ..] if prior.is_none()||question=>{ask=true;neg=true;words=tail;},
        _=>{}
    }
    if predicate.is_none(){
        let mut position=words.iter().position(|w|relation(w).is_some());
        // A novel predicate may fill a grammatical verb slot. Do not let a
        // similarity score reinterpret a known verb, auxiliary or negation.
        if position.is_none(){
            for (i,w) in words.iter().enumerate(){
                if (i==0&&subject.is_none()&&prior.is_none())||
                    (i+1==words.len()&&object.is_none())||
                    matches!(*w,"not"|"do"|"does"|"don't"|"doesn't"|"it"|"they"|"this"|"that"|"the"|"my"|"a"|"an"|"no"|"or"){continue;}
                if let Some((label,_))=s.learning.predict(w){
                    if position.is_some(){return Err(json!({"kind":"reference-resolution"}));}
                    predicate=Some(label);position=Some(i);
                }
            }
        }
        if let Some(i)=position{
            let mut before=&words[..i];
            if let [head @ ..,"not"|"don't"|"doesn't"]=before{
                if neg{return Err(Value::Null);}
                neg=true;before=head;
            }
            if let [head @ ..,"does"|"do"]=before{before=head;}
            if matches!(words[i],"isn't"|"aren't"){
                if neg{return Err(Value::Null);}
                neg=true;
            }
            if !before.is_empty(){
                if subject.is_some(){return Err(Value::Null);}
                subject=Some(if ask{query_term(s,before,0,site)?}else{term(s,before,0,site)?});
            }
            if predicate.is_none(){predicate=relation(words[i]);}
            words=&words[i+1..];
        }else if let Some(previous)=prior{
            // An omitted predicate can be reused, but the polarity of a
            // previous arm must not become this arm's scope by default.
            if fronted_auxiliary{return Err(Value::Null);}
            if previous.negative{return Err(json!({"kind":"negation-scope"}));}
            predicate=Some(previous.predicate.as_str());
        }
    }
    let Some(pred)=predicate else{return Err(Value::Null);};
    if let ["not",tail @ ..]=words{
        if neg{return Err(Value::Null);}
        neg=true;words=tail;
    }
    let left=subject.or_else(||prior.map(|a|a.arguments[0].clone())).ok_or(Value::Null)?;
    if object.is_none()&&words.is_empty()&&ask{
        object=prior.and_then(|a|a.arguments.get(1)).filter(|v|v.is_object()).cloned();
    }
    let right=match object{
        Some(value) if words.is_empty()=>value,
        Some(_)=>return Err(Value::Null),
        None=>{
            if words.iter().any(|w|relation(w).is_some()){return Err(Value::Null);}
            if ask{query_term(s,words,1,site)?}else{term(s,words,1,site)?}
        }
    };
    Ok((binary(pred,left,right,neg),ask))
}

// Bind the subject of an explicit conditional once. Pronouns in its
// conclusion refer to this local binder, not a subject from an older turn.
fn conditional(s:&Interaction,words:&[&str])->Result<Value,Value>{
    let mut parts=words.split(|w|*w=="then");
    let left=parts.next().ok_or(Value::Null)?;
    let right=parts.next().ok_or(Value::Null)?;
    if parts.next().is_some()||left.is_empty()||right.is_empty(){return Err(Value::Null);}
    let mut left=left.to_vec();
    let end=left.last_mut().ok_or(Value::Null)?;
    *end=(*end).trim_end_matches(',');
    let mut premises:Vec<Atom>=vec![];
    for mut part in left.split(|w|*w=="and"){
        let prior=premises.last();
        if prior.is_some(){
            if let ["they"|"it",tail @ ..]=part{part=tail;}
        }
        if !part.iter().any(|w|relation(w).is_some()){return Err(Value::Null);}
        let (mut atom,question)=clause(s,part,prior,false,None,Mention::default())?;
        if question{return Err(Value::Null);}
        if let Some(first)=premises.first(){
            if atom.arguments[0]!=first.arguments[0]{return Err(Value::Null);}
        }else if matches!(atom.arguments[0].as_str(),Some("someone"|"somebody"|"something"|"anyone"|"anything")){
            atom.arguments[0]=json!({"var":"subject"});
        }
        atom.validate(false).map_err(|_|Value::Null)?;
        premises.push(atom);
    }
    let head=premises.first().ok_or(Value::Null)?;
    let tail=match right{
        ["they"|"it"|"that",rest @ ..]=>rest,
        _ if head.arguments[0].is_string()=>right,
        _=>return Err(Value::Null),
    };
    if !tail.iter().any(|w|relation(w).is_some())||tail.iter().any(|w|matches!(*w,"and"|"or"|"but")){return Err(Value::Null);}
    let (conclusion,question)=clause(s,tail,Some(head),false,None,Mention::default())?;
    if question||conclusion.arguments[0]!=head.arguments[0]{return Err(Value::Null);}
    conclusion.validate(false).map_err(|_|Value::Null)?;
    Ok(json!({"act":"rule","premises":premises,"conclusion":conclusion,"composition":"relational-discourse/1"}))
}

fn count_reference(words:&[&str])->bool{
    let words=words.strip_prefix(&["of"]).unwrap_or(words);
    let words=words.strip_prefix(&["the"]).unwrap_or(words);
    let words=words.strip_suffix(&["are","there"]).unwrap_or(words);
    words.is_empty()||matches!(words,["them"|"those"|"matches"|"results"])
}
fn count_english(s:&Interaction,source:&str)->Option<Result<Value,Value>>{
    let lower=source.trim().trim_end_matches(['?','.','!']).to_lowercase();
    let words=lower.split_whitespace().collect::<Vec<_>>();
    let (tail,reference_only)=match words.as_slice(){
        ["how","many",tail @ ..]=>(tail,false),
        ["count",tail @ ..] if !tail.is_empty()=>(tail,true),
        _=>return None,
    };
    let reading=if count_reference(tail){
        let prior=&s.discourse["meaning"];
        if s.discourse["independentFocus"]!=true||prior["act"]!="query"{
            return Some(Err(Value::Null));
        }
        prior.clone()
    }else{
        if reference_only{return None;}
        // An untyped quantifier opens the existing WH role. An explicit
        // substantive category is not dropped or treated as a synonym.
        let tail=match tail{
            ["things",clause @ ..] if !clause.is_empty()=>clause,
            clause=>clause,
        };
        let open=format!("what {}?",tail.join(" "));
        match compose(s,&open,0){Ok(meaning)=>meaning,Err(gap)=>return Some(Err(gap))}
    };
    if reading["act"]!="query"||reading.as_object().is_none_or(|object|object.keys().any(|key|
        !matches!(key.as_str(),"act"|"atoms"|"composition"|"excludedBinding"))){return Some(Err(Value::Null));}
    let rows=match atoms(&reading){Ok(rows)=>rows,Err(_)=>return Some(Err(Value::Null))};
    if !rows.iter().flat_map(|atom|atom.arguments.iter()).any(|term|!semantic::variables(term).is_empty()){
        return Some(Err(Value::Null));
    }
    let mut counted=reading;
    counted["act"]=json!("count-query");
    Some(Ok(counted))
}
fn alternative_english(s:&Interaction,source:&str)->Option<Result<Value,Value>>{
    let body=source.trim().strip_suffix('?')?.trim_end();
    let lower=body.to_lowercase().replace('’',"'");
    let words=lower.split_whitespace().collect::<Vec<_>>();
    if !words.contains(&"or"){return None;}
    if body.contains(['\n','\r','?','!',';','"'])||words.iter().any(|w|
        matches!(*w,"and"|"but"|"nor"|"either"|"neither")){return Some(Err(Value::Null));}
    let mut keys=BTreeSet::new();
    let mut atoms_out=Vec::new();
    for (alternative,words) in words.split(|word|*word=="or").enumerate(){
        // A whole finite clause declares its own role and polarity. An
        // omitted arm or mixed coordinator would require a separate grammar.
        if words.is_empty()||!separate_finite_arm(words){return Some(Err(Value::Null));}
        let isolated=format!("{}?",words.join(" "));
        let reading=match compose(s,&isolated,alternative){Ok(meaning)=>meaning,Err(gap)=>return Some(Err(gap))};
        if reading["act"]!="query"||reading.as_object().is_none_or(|object|object.keys().any(|key|
            !matches!(key.as_str(),"act"|"atoms"|"composition"))){return Some(Err(Value::Null));}
        let Some([atom])=atoms(&reading).ok().and_then(|rows|<[Atom;1]>::try_from(rows).ok())else{
            return Some(Err(Value::Null));
        };
        if atom.arguments.len()!=2||!atom.arguments.iter().all(Value::is_string)||
            atom.validate(true).is_err()||!keys.insert(atom.key()){return Some(Err(Value::Null));}
        atoms_out.push(atom);
    }
    Some(Ok(json!({"act":"alternative-query","atoms":atoms_out,"composition":"relational-discourse/1"})))
}
pub(super) fn verified_alternative_reply(s:&Interaction)->Option<String>{
    let status=s.answers["status"].as_str()?;
    let alternatives=s.answers["alternatives"].as_array()?;
    if s.answers["closureComplete"]!=true||s.answers["queryOperator"]!="or"||alternatives.len()<2{return None;}
    let (lead,witness_key)=match status{
        "supported"=>("Yes. The available evidence supports at least one alternative.","positive"),
        "refuted"=>("No. The available evidence refutes every alternative.","negative"),
        _=>return None,
    };
    let mut text=lead.to_owned();
    let mut shown=BTreeSet::new();
    for arm in alternatives.iter().filter(|arm|arm["status"].as_str()==Some(status)){
        // Render proof witnesses, not the unverified input alternatives.
        for witness in arm[witness_key].as_array().into_iter().flatten(){
            if let Some(clause)=sentence(s,&witness["atom"]){
                if shown.insert(clause.clone()){text.push('\n');text.push_str(&clause);}
                break;
            }
        }
    }
    Some(text)
}
// A contrast constrains the old object, even if the speaker restates
// the whole clause. Keep grammatical negation ("does not keep ...")
// intact. Reject ambiguous/missing complements before selecting a fact.
fn split_correction<'a>(words:&[&'a str])->Result<(Vec<&'a str>,Option<Vec<&'a str>>),Value>{
    // In "not A but B", only the object changes. Do not treat auxiliary
    // negation or a second finite clause as this kind of correction.
    if let Some(but)=words.iter().position(|w|*w=="but"){
        let invalid=||json!({"kind":"correction-target"});
        let not=words[..but].iter().position(|w|*w=="not").ok_or_else(invalid)?;
        if (not!=0&&relation(words[not-1]).is_none())||but<=not+1||but+1==words.len()
            ||words[not+1..].iter().any(|w|relation(w).is_some()||matches!(*w,"not"|"instead"|"rather"|"and"|"or"))
            ||words[but+1..].contains(&"but"){return Err(invalid());}
        let mut old=words[not+1..but].to_vec();
        let last=old.last_mut().ok_or_else(invalid)?;
        *last=last.trim_end_matches(',');
        if last.is_empty(){return Err(invalid());}
        let mut replacement=words[..not].to_vec();
        replacement.extend_from_slice(&words[but+1..]);
        return Ok((replacement,Some(old)));
    }
    let mut boundary=None;
    for (i,w) in words.iter().enumerate(){
        let width=if matches!(words.get(i..i+2),Some(["instead","of"]|["rather","than"])){2}
        else if *w=="not"&&i>0&&(!words[..i].iter().any(|v|relation(v).is_some())||
            words[i-1].ends_with(',')||words[..i-1].iter().any(|v|relation(v).is_some()))
            &&!matches!(words[i-1],"do"|"does"){1}
        else{continue};
        if i==0||i+width==words.len()||boundary.replace((i,width)).is_some(){
            return Err(json!({"kind":"correction-target"}));
        }
    }
    let Some((i,width))=boundary else{
        return Ok((words.strip_suffix(&["instead"]).unwrap_or(words).to_vec(),None));
    };
    let mut replacement=words[..i].to_vec();
    replacement[i-1]=replacement[i-1].trim_end_matches(',');
    if replacement[i-1].is_empty(){return Err(json!({"kind":"correction-target"}));}
    Ok((replacement,Some(words[i+width..].to_vec())))
}

pub(super) fn compose(s:&Interaction,source:&str,alternative:usize)->Result<Value,Value>{
    let raw=source.trim();
    let lower=raw.trim_end_matches(['.','?','!']).to_lowercase().replace('’',"'");
    if lower.contains(['?','!','\n','\r'])||lower.contains(". "){return Err(Value::Null);}
    let mut input=Vec::new();
    for token in lower.split_whitespace(){
        match token{
            "what's"=>input.extend(["what","is"]),
            "who's"=>input.extend(["who","is"]),
            "where's"=>input.extend(["where","is"]),
            "i'm"=>input.extend(["i","am"]),
            "it's"=>input.extend(["it","is"]),
            "they're"=>input.extend(["they","are"]),
            _=>input.push(token),
        }
    }
    if input.first()==Some(&"please"){input.remove(0);}
    let mut words=input.as_slice();
    // "And" may introduce a new full clause, not just an entity replacing
    // an argument of the preceding question. Route overt clauses through
    // the same grammar as standalone turns; never store the clause as a
    // single entity label. Keep noun-phrase follow-ups on the ellipsis path.
    let mut carried_subject=None;
    if let ["and",tail @ ..]=words{
        let introduced=matches!(tail.first().copied(),Some("who"|"what"|"where"|"why"|"is"|"am"|"are"|"isn't"|"aren't"|"do"|"does"|"don't"|"doesn't"))||matches!(tail,["how","do",..]|["can"|"could"|"would","you",..]|["tell"|"remind"|"show","me",..]);
        let explicit_predicate=tail.iter().enumerate().any(|(i,w)|i>0&&i+1<tail.len()
            &&(relation(w).is_some()||s.learning.predict(w).is_some()));
        let known_phrase=||s.knowledge.bases.iter().flat_map(|f|&f.atom.arguments)
            .filter_map(Value::as_str).any(|e|e.split_whitespace().eq(tail.iter().copied()));
        if !matches!(tail,["about",..]){
            if introduced{
                words=tail;
            }else if tail.len()>1&&
                tail.first().is_some_and(|w|relation(w).is_some()||s.learning.predict(w).is_some())&&!known_phrase(){
                // Inherit only a unique grounded subject, never a previous
                // object's binding or the polarity of the previous clause.
                carried_subject=Some(referent(s,0,Mention{alternative,clause:0})?);
                words=tail;
            }else if explicit_predicate&&!known_phrase(){
                words=tail;
            }
        }
    }
    let mut ask=raw.ends_with('?')||(carried_subject.is_some()&&s.discourse["meaning"]["act"]=="query");
    let marked=matches!(words,["actually"|"actually,"|"correction:"|"no,"|"rather,",..]);
    if marked{words=&words[1..];}
    let correction=if let [speaker,verb,tail @ ..]=words{
        if self_repair_lead(speaker,verb){
            // A bare present-tense complement can be an idiom ("I mean
            // well"), not permission to overwrite the previous assertion.
            // A pending reference choice is handled before composition.
            let contrasted=(tail.first()==Some(&"not")&&tail.contains(&"but"))||tail.ends_with(&["instead"])||tail.windows(2).any(|p|p==["instead","of"]||p==["rather","than"])||
                tail.iter().skip(1).any(|w|*w=="not");
            if !marked&&*verb=="mean"&&!contrasted&&!tail.iter().any(|w|relation(w).is_some()){
                return Err(json!({"kind":"correction-target"}));
            }
            words=tail;true
        }else{marked}
    }else{marked};
    // A bare contrast is neither a literal name nor an instruction to
    // retract a remembered statement. Require an explicit repair cue.
    if !correction&&words.windows(2).any(|p|p==["instead","of"]||p==["rather","than"]){
        return Err(json!({"kind":"correction-target"}));
    }
    if !ask&&!correction{
        if let ["if"|"whenever",tail @ ..]=words{return conditional(s,tail);}
    }
    if let ["can"|"could"|"would","you",tail @ ..]=words{
        ask=true;words=tail;
    }
    if let ["tell"|"remind"|"show","me",tail @ ..]=words{
        ask=true;words=tail;
    }
    if matches!(words,["why"]|["why","is","that"]|["how","do","you","know"]|
        ["how","do","you","know","that"]|["explain","that"]|["explain","your","answer"]){
        if let Some(prior)=s.discourse["lastConditionalQuery"].as_object(){
            // The previous source answer was conditional, not a new factual
            // discourse focus. Re-query exactly that meaning only while its
            // original reviewed source roots are actually re-admitted.
            let roots=s.evidence.roots().collect::<BTreeSet<_>>();
            let valid=prior.get("sourceRoots").and_then(Value::as_array).is_some_and(|ids|!ids.is_empty()&&
                ids.iter().all(|id|id.as_str().is_some_and(|root|roots.contains(root))));
            let Some(atoms)=prior.get("atoms").and_then(Value::as_array).filter(|a|!a.is_empty())else{
                return Err(json!({"kind":"reference-resolution"}));
            };
            if !valid||prior.get("schema").and_then(Value::as_str)!=Some("asterion.control.conditional-query-focus/1"){
                return Err(json!({"kind":"reference-resolution"}));
            }
            let mut query=json!({"act":"query","atoms":atoms,"explain":true,"composition":"relational-discourse/1"});
            if let Some(excluded)=prior.get("excludedBinding"){query["excludedBinding"]=excluded.clone();}
            return Ok(query);
        }
        let Some(focus)=s.discourse["focus"].as_array().filter(|v|!v.is_empty())else{
            return Err(json!({"kind":"reference-resolution"}));
        };
        return Ok(json!({"act":"query","atoms":focus,"explain":true,"composition":"relational-discourse/1"}));
    }
    let explain=match words{
        ["why",tail @ ..]|["explain","why",tail @ ..]=>{words=tail;ask=true;true},
        _=>false,
    };
    match words{
        ["whether"|"if",tail @ ..] if ask=>words=tail,
        ["do","you","remember",tail @ ..]=>{ask=true;words=tail;},
        ["remember"|"note","that",tail @ ..]|["remember"|"note",tail @ ..] if !ask=>words=tail,
        ["is","it","true","that",tail @ ..]=>{words=tail;ask=true;},
        _=>{}
    }
    // Exclusions constrain the open argument, never the truth of a fact.
    // Bind only a grounded name. A missing or ambiguous object cannot safely
    // be treated as an empty exclusion and broaden a request.
    let mut excluded=None;
    let mut restricted=Vec::new();
    if !correction&&matches!(words.first(),Some(&"what"|&"who")){
        let mut split=None;
        for (i,w) in words.iter().enumerate(){
            let width=if matches!(*w,"except"|"besides"){1}
                else if words.get(i..i+2)==Some(&["other","than"][..]){2}else{continue};
            if split.replace((i,width)).is_some(){return Err(json!({"kind":"argument-role-ambiguity"}));}
        }
        if let Some((i,width))=split{
            let target=&words[i+width..];
            // Coordinate explicit exclusions into a set over the *same*
            // open role. Each occurrence resolves separately to evidence;
            // dropping one unresolved member would broaden the request.
            let parts=target.split(|word|*word=="and").collect::<Vec<_>>();
            if parts.iter().any(|part|part.is_empty()){
                return Err(json!({"kind":"reference-resolution"}));
            }
            if parts.len()>1&&!named_query_candidates(s,target).is_empty(){
                // The whole phrase is also a known name: do not guess
                // whether "A and B" denotes one entity or a list.
                return Err(json!({"kind":"argument-role-ambiguity"}));
            }
            let mut ids=BTreeSet::new();
            for (position,part) in parts.iter().enumerate(){
                let named=query_term(s,part,1,Mention{alternative,clause:position+1})?;
                if !named.as_str().is_some_and(|id|named_query_candidates(s,part).contains(id)){
                    return Err(json!({"kind":"reference-resolution"}));
                }
                ids.insert(named.as_str().unwrap().to_owned());
            }
            // Preserve the existing single-value checkpoint protocol.
            excluded=Some(if ids.len()==1{json!(ids.into_iter().next().unwrap())}else{json!(ids)});
            restricted.push(words[0]);
            let stem=&words[1..i];
            restricted.extend_from_slice(stem.strip_prefix(&["else"]).unwrap_or(stem));
            words=&restricted;
        }
    }
    // Embedded object questions omit the auxiliary. Expand only if
    // there is a subject and an unambiguous final predicate slot.
    let mut expanded=Vec::new();
    if let [wh @ ("what"|"who"),middle @ ..,last]=words{
        if !middle.is_empty()&&(relation(last).is_some()||s.learning.predict(last).is_some())&&
            !middle.iter().any(|w|relation(w).is_some()||matches!(*w,"does"|"do"|"doesn't"|"don't"|"and"|"or")) {
            expanded.extend([*wh,"does"]);
            expanded.extend_from_slice(middle);
            expanded.push(*last);words=&expanded;
        }
    }
    let previous=&s.discourse["meaning"]["atoms"];
    let mut rows:Vec<Atom>=vec![];
    let mut old=None;
    let repaired;
    if correction{
        let (replacement,contrast)=split_correction(words)?;
        if let Some(target)=contrast{
            if target.iter().any(|w|relation(w).is_some()){return Err(json!({"kind":"correction-target"}));}
            old=Some(term(s,&target,1,Mention{alternative,clause:0})?);
        }
        repaired=replacement;words=&repaired;
    }
    match words{
        ["and"|"what"|"how","about",tail @ ..]|["and",tail @ ..] if !correction=>{
            let mut last:Vec<Atom>=serde_json::from_value(previous.clone()).map_err(|_|json!({"kind":"reference-resolution"}))?;
            let Some(first)=last.first()else{return Err(Value::Null);};
            if last.iter().any(|a|a.arguments.len()!=2||a.arguments[0]!=first.arguments[0]){return Err(json!({"kind":"reference-resolution"}));}
            let slot=if first.arguments[0].is_object(){1}else{0};
            let replacement=query_term(s,tail,slot,Mention{alternative,clause:0})?;
            for row in &mut last{row.arguments[slot]=replacement.clone();}
            // Ellipsis substitutes the named entity, preserving the filter
            // already applied to the open role of the original question.
            excluded=s.discourse["meaning"].get("excludedBinding").cloned();
            rows=last;ask=true;
        },
        _ if correction&&!words.iter().any(|w|relation(w).is_some())=>{
            let mut matching=focus(s).into_iter().filter(|a|
                old.as_ref().is_none_or(|o|a["arguments"][1]==*o));
            let Some(former)=matching.next()else{return Err(json!({"kind":"correction-target"}));};
            if matching.next().is_some(){return Err(json!({"kind":"correction-target"}));}
            let mut a:Atom=serde_json::from_value(former.clone()).map_err(|_|Value::Null)?;
            if a.arguments.len()!=2{return Err(Value::Null);}
            old=Some(a.arguments[1].clone());
            a.arguments[1]=term(s,words,1,Mention{alternative,clause:0})?;
            rows.push(a);
        },
        _=>{
            for (index,part) in words.split(|w|matches!(*w,"and"|"but")).enumerate(){
                if part.is_empty(){return Err(Value::Null);}
                if rows.last().is_some_and(|atom|atom.negative)&&!separate_finite_arm(part){
                    return Err(json!({"kind":"negation-scope"}));
                }
                let (a,q)=clause(s,part,rows.last(),ask,carried_subject.take(),Mention{alternative,clause:index})?;
                if !rows.is_empty()&&q!=ask{return Err(Value::Null);}
                ask=q;rows.push(a);
            }
        }
    }
    if rows.is_empty()||correction&&ask{return Err(Value::Null);}
    for a in &rows{a.validate(!ask).map_err(|_|Value::Null)?;}
    let mut meaning=json!({"act":if ask{"query"}else{"assert"},"atoms":rows,"composition":"relational-discourse/1"});
    if let Some(value)=excluded{
        if !ask||rows.len()!=1||rows[0].arguments.iter().filter(|arg|arg["var"].is_string()).count()!=1{
            return Err(json!({"kind":"argument-role-ambiguity"}));
        }
        meaning["excludedBinding"]=value;
    }
    let predictions=input.iter().filter(|w|relation(w).is_none()).filter_map(|word|{
        let (p,margin)=s.learning.predict(word)?;
        rows.iter().any(|a|a.predicate==p).then(||json!({"form":word,"predicate":p,"margin8192":margin}))
    }).collect::<Vec<_>>();
    if !predictions.is_empty(){meaning["neuralCandidates"]=json!(predictions);}
    if explain{meaning["explain"]=json!(true);}
    if correction{meaning["supersedesFact"]=json!(replace(s,&rows,old.as_ref())?);}
    Ok(meaning)
}

fn self_repair_lead(speaker:&str,verb:&str)->bool{
    speaker.eq_ignore_ascii_case("i")&&(verb.eq_ignore_ascii_case("mean")||verb.eq_ignore_ascii_case("meant"))
}

// An unresolved pronoun is a suspended interpretation, never a new fact.
// Keep its source in this discourse only; the next answer must select one
// of the offered referents. No authority or executable plan is retained.
// General exact/ordinal selection over a previously offered finite set.
// A duplicate label never silently selects one of its different meanings.
fn unique_exact(options:&[Value],name:&str)->Option<usize>{
    let mut matched=options.iter().enumerate().filter(|(_,v)|v.as_str()==Some(name));
    let (at,_)=matched.next()?;matched.next().is_none().then_some(at)
}
pub(super) fn select_option(text:&str,options:&[Value])->Option<usize>{
    let text=text.trim().trim_end_matches(['.','!']).trim();
    // Keep the original spelling for exact identity matching; only the
    // ordinal syntax is normalized. Reuse the same repair cue as compose.
    let name=text.split_once(char::is_whitespace).and_then(|(speaker,rest)|{
        let (verb,value)=rest.trim_start().split_once(char::is_whitespace)?;
        self_repair_lead(speaker,verb).then_some(value.trim_start())
    }).unwrap_or(text);
    let lower=name.to_lowercase();let ord=lower.as_str();
    let ordinal=ord.strip_prefix("the ").unwrap_or(ord);
    let ordinal=ordinal.strip_suffix(" one").unwrap_or(ordinal);
    // A numeric reply is an ordinal only here, when the caller supplied a
    // real pending list. This prevents a choice displayed as "1." from
    // escaping the pending conversation and becoming a fresh calculation.
    let number=ord.strip_prefix("option ").unwrap_or(ord);
    let numbered=(!number.is_empty()&&number.bytes().all(|b|b.is_ascii_digit())).then(||number.parse::<usize>().ok()?.checked_sub(1)).flatten();
    let at=match ordinal{
        "first"=>0,"second"=>1,"third"=>2,"last"=>options.len().checked_sub(1)?,
        "former" if options.len()==2=>0,"latter" if options.len()==2=>1,
        _=>{
            if let Some(at)=numbered{at}
            else if let Some(at)=unique_exact(options,name){at}else{
                let mut matches=options.iter().enumerate().filter(|(_,v)|v.as_str().is_some_and(|value|value.eq_ignore_ascii_case(name)));
                let (at,_)=matches.next()?;if matches.next().is_some(){return None;}at
            }
        },
    };
    options.get(at)?.as_str()?;Some(at)
}
fn clarification(s:&Interaction,selected:Option<(usize,Value)>)->Option<(String,Value)>{
    let pending=&s.discourse["clarification"];
    let options=pending["detail"]["options"].as_array()?;
    let restored=&pending["restoredNamedOption"];let prior=if pending["resumedFromDiscourseAgenda"]==true&&restored["selectorSource"]==s.source{restored["index"].as_u64().map(|i|(i as usize,restored.clone()))}else{None};
    let (at,evidence)=selected.or(prior).or_else(||select_option(&s.text,options).map(|a|(a,Value::Null)))?;
    let value=options.get(at)?.as_str()?;
    Some((pending["text"].as_str()?.to_owned(),json!({"value":value,"evidenceReferenceSelection":evidence,
        "slot":pending["detail"]["slot"],"kind":pending["detail"]["kind"],"surface":pending["detail"]["surface"],"mention":pending["detail"]["mention"],"source":pending.get("requestSource").unwrap_or(&pending["source"])})))
}

fn surface(s:&Interaction,name:&str)->String{
    let label=s.discourse["labels"][name].as_str().unwrap_or(name);
    let parts=s.text.split_whitespace().map(|w|w.trim_matches(['.',',','?','!'])).collect::<Vec<_>>();
    let n=name.split_whitespace().count();
    let mut value=label.to_string();
    if n>0&&n<=parts.len(){
        for slice in parts.windows(n){
            let found=slice.join(" ");
            if found.to_lowercase()==name&&(value==name||found!=name){value=found;break;}
        }
    }
    value
}
pub(super) fn labels(s:&Interaction)->Value{
    let mut labels=s.discourse["labels"].clone();
    if !labels.is_object(){labels=json!({});}
    fn collect(a:&Value,entities:&mut BTreeSet<String>,depth:usize){
        if depth>16{return;}
        for term in a["arguments"].as_array().into_iter().flatten(){
            if let Some(entity)=term.as_str(){entities.insert(entity.to_owned());}
            else if term["proposition"].is_object(){collect(&term["proposition"],entities,depth+1);}
        }
    }
    let mut entities=BTreeSet::new();
    for a in s.meaning["atoms"].as_array().into_iter().flatten(){collect(a,&mut entities,0);}
    for entity in entities{let spelling=surface(s,&entity);if spelling!=entity{labels[&entity]=json!(spelling);}}
    labels
}
fn addressed(s:&Interaction,name:&str)->String{
    let text=surface(s,name);
    let rest=text.split_once(' ').map(|(_,tail)|tail);
    match name.split_whitespace().next().unwrap_or(""){
        "i"|"me"=>"you".to_owned(),
        "you"=>"I".to_owned(),
        "my"=>rest.map(|r|format!("your {r}")).unwrap_or(text),
        "your"=>rest.map(|r|format!("my {r}")).unwrap_or(text),
        _=>text,
    }
}
// An inverted object question gives a definite predicate slot. Preserve
// its typed arguments only when no acquired or learned verb filled that slot.
fn missing_relation(s:&Interaction)->Option<Value>{
    let lower=s.text.trim().trim_end_matches(['?','.']).to_lowercase().replace('’',"'");
    let words=lower.split_whitespace().collect::<Vec<_>>();
    let ["what"|"who",aux @ ("do"|"does"|"don't"|"doesn't"),tail @ ..]=words.as_slice()else{return None;};
    let (form,before)=tail.split_last()?;
    if before.is_empty()||!form.chars().all(char::is_alphabetic)||relation(form).is_some()||
        matches!(*form,"and"|"or"|"not"|"about"|"that"|"mean"|"do")||
        before.iter().any(|w|relation(w).is_some()||matches!(*w,"and"|"or"|"but")){return None;}
    let subject=before.strip_suffix(&["not"]).unwrap_or(before);
    let contracted=aux.ends_with("n't");
    let explicit=subject.len()!=before.len();
    if contracted&&explicit{return None;}
    let entity=query_term(s,subject,0,Mention::default()).ok()?;
    Some(json!({"form":form,"arguments":[entity,{"var":"object"}],"negative":contracted||explicit,"source":s.source}))
}

fn exact_surface_in(raw:&str,surface:&str)->bool{
    let form=surface.to_lowercase();if form.is_empty(){return false;}
    raw.match_indices(&form).any(|(start,found)|{
        let end=start+found.len();
        !raw[..start].chars().next_back().is_some_and(char::is_alphanumeric)&&
            !raw[end..].chars().next().is_some_and(char::is_alphanumeric)
    })
}
/// Lexical acquisition does not replace the original discourse mechanism.
/// Admit it only when the exact original structural/lexical evidence remains
/// intact and the current text does not invoke an added lexical surface.
/// New learned syntax or competing readings are never overruled by fallback.
fn original_discourse_retained(current:&Value,base:&Value,text:&str)->bool{
    if current["revision"]==base["revision"]{return true;}
    if current["schema"]!=base["schema"]||current["rootCategories"]!=base["rootCategories"]||
        current["ruleMeanings"]!=base["ruleMeanings"]||current["attachmentOrder"]!=base["attachmentOrder"]{return false;}
    for field in ["evidence","sourceWorks"]{
        let(Some(old),Some(now))=(base[field].as_array(),current[field].as_array())else{return false;};
        let now=now.iter().filter_map(Value::as_str).collect::<BTreeSet<_>>();
        if old.iter().any(|v|v.as_str().is_none_or(|v|!now.contains(v))){return false;}
    }
    let(Some(old),Some(now))=(base["grammar"].as_object(),current["grammar"].as_object())else{return false;};
    if old.len()!=now.len()||old.iter().any(|(key,value)|!matches!(key.as_str(),"revision"|"lexemes"|"featureDomains")&&now.get(key)!=Some(value)){return false;}
    let(Some(old_domains),Some(now_domains))=(base["grammar"]["featureDomains"].as_object(),current["grammar"]["featureDomains"].as_object())else{return false;};
    if old_domains.len()!=now_domains.len()||old_domains.iter().any(|(key,value)|{
        let(Some(old),Some(now))=(value.as_array(),now_domains.get(key).and_then(Value::as_array))else{return true;};
        old.iter().any(|v|!now.contains(v))
    }){return false;}
    let(Some(old_meanings),Some(now_meanings))=(base["lexicalMeanings"].as_object(),current["lexicalMeanings"].as_object())else{return false;};
    if old_meanings.iter().any(|(key,value)|now_meanings.get(key)!=Some(value)){return false;}
    let(Some(old_lexemes),Some(now_lexemes))=(base["grammar"]["lexemes"].as_array(),current["grammar"]["lexemes"].as_array())else{return false;};
    let mut index=BTreeMap::new();for row in now_lexemes{
        let Some(id)=row["id"].as_str()else{return false;};
        if index.insert(id,row).is_some(){return false;}
    }
    let mut original=BTreeSet::new();
    for row in old_lexemes{
        let Some(id)=row["id"].as_str()else{return false;};
        if index.get(id).copied()!=Some(row){return false;}original.insert(id);
    }
    let raw=text.to_lowercase();
    for (id,row) in index{if !original.contains(id)&&row["forms"].as_array().into_iter().flatten().any(|form|
        form["text"].as_str().is_some_and(|surface|exact_surface_in(&raw,surface))){return false;}}
    true
}
/// Pure existing dialogue composition for source assertions only. The semantic
/// arguments must cover literal original argument spans in order: contextual
/// pronoun resolution, injected speaker identities, commands, coordination,
/// modality and unconsumed qualifiers do not pass this fallback.
pub(super) fn document_grounded_statement(s:&Interaction,text:&str,cancel:&AtomicBool)->Result<Option<Value>,String>{
    let original=text.trim();
    if original.is_empty()||original.ends_with('?')||!original_discourse_retained(&s.model,&language::bootstrap_model(cancel)?,original){return Ok(None);}
    let Ok(m)=compose(s,original,0)else{return Ok(None);};
    if m["act"]!="assert"||m["composition"]!="relational-discourse/1"||m.as_object().is_none_or(|o|o.keys().any(|k|!matches!(k.as_str(),"act"|"composition"|"atoms"))){return Ok(None);}
    let Some(atoms)=m["atoms"].as_array()else{return Ok(None);};let [v]=atoms.as_slice()else{return Ok(None);};let a:Atom=decode(v,"original dialogue proposition")?;a.validate(true)?;
    let [left,right]=a.arguments.as_slice()else{return Ok(None);};let (Some(left),Some(right))=(left.as_str(),right.as_str())else{return Ok(None);};
    let ground=original.trim_end_matches('.').trim().to_lowercase();let subject=left.split_whitespace().collect::<Vec<_>>();let object=right.split_whitespace().collect::<Vec<_>>();let words=ground.split_whitespace().collect::<Vec<_>>();
    if subject.is_empty()||object.is_empty()||words.len()<=subject.len()+object.len()||!words.starts_with(&subject)||!words.ends_with(&object){return Ok(None);}
    let middle=&words[subject.len()..words.len()-object.len()];let ok=if a.negative{match middle{[v] if v.ends_with("n't")=>relation(v)==Some(a.predicate.as_str()),[v,"not"]=>relation(v)==Some(a.predicate.as_str()),["do"|"does"|"did","not",v]=>relation(v)==Some(a.predicate.as_str()),_=>false}}else{matches!(middle,[v] if relation(v)==Some(a.predicate.as_str()))};
    if !ok{return Ok(None);}
    Ok(Some(json!({"meaning":{"act":"assert","atoms":atoms},"sourceRoleEvidence":{"basis":"pure-shared-dialogue-composition-and-exact-original-argument-and-predicate-coverage","originalText":original,"observedPredicateSurface":middle,"attributedSubject":left,"attributedObject":right},"sharedStructuralInterpreter":true,"externalEffectsAuthorized":false,"sourceTruthIndependentlyEstablished":false})))
}
/// Reuse the native multilingual source interpretation, not a translated
/// paraphrase or an English parse of foreign original evidence. The source
/// language is identified independently; an unqualified parse never becomes
/// an attributed source proposition. An identified foreign source may remain
/// unresolved and must not silently be interpreted as English instead.
pub(super) fn document_foreign_reading(s:&Interaction,text:&str,language:&str,identity:&Value,root:&str,want_query:bool,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let grant=json!({"memoryBytes":memory});
 let Some(row)=foreign_roles::read(s,text,language,&grant,cancel)?else{return Ok(None);};
 let meaning=&row["meaning"];let evidence=&row["sourceEvidence"];
 if !(if want_query{matches!(meaning["act"].as_str(),Some("query"|"count-query"))}else{meaning["act"]=="assert"}){return Ok(None);}
 if evidence["completeSourceCoverage"]!=true||row["actualIndependentTypedForeignReadings"].is_array()||meaning["sourceTypedAnswerConstraints"].is_array()||meaning["classConstraints"].as_array().is_some_and(|v|!v.is_empty())||meaning["queryClassConstraints"].as_array().is_some_and(|v|!v.is_empty())||meaning["multilingualDiscourseReferences"].as_array().is_some_and(|v|!v.is_empty())||evidence["sourceAdditiveFocusAmbiguous"]==true{return Ok(None);}
 let Some(atoms)=meaning["atoms"].as_array()else{return Ok(None);};
 if atoms.is_empty(){return Ok(None);}
 for a in atoms{let atom:Atom=decode(a,"native original multilingual document proposition")?;atom.validate(!want_query)?;}
 let mut projected=json!({"act":meaning["act"],"atoms":atoms});if want_query{if let Some(excluded)=meaning.get("excludedBinding"){projected["excludedBinding"]=excluded.clone();}}
 Ok(Some(json!({"meaning":projected,"actualCompleteOriginalSourceReading":true,"sourceRoleEvidence":{"basis":"native-source-multilingual-complete-original-role-coverage/1","actualOriginalMultilingualSourceEvidence":evidence,"actualOriginalSourceLanguageWitness":identity,"actualOriginalRoleParticipants":meaning["sourceRoleParticipants"]},"actualSource":root,"actualOriginalSourceLanguage":language,"sharedStructuralInterpreter":true,"externalEffectsAuthorized":false,"sourceTruthIndependentlyEstablished":false})))
}
/// Admit an attributed temporal/causal description through the same
/// native event grammar, with an isolated original document source identity.
/// This never promotes the described occurrences to user-world knowledge.
pub(super) fn document_event_statement(text:&str,root:&str,offset:u64,model:&Value,memory:u64,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let source=format!("utterance:{}",digest("control.source-document-event-scope",&json!([root]))?);
 let mut isolated=open(&json!({"text":text,"sourceId":source,"sourceTextOriginOffset":offset,"language":"en","model":model,"objectiveAnalysisAuthorized":false}),cancel)?;
 if !event_reasoning::begin(&mut isolated,&json!({"memoryBytes":memory}),cancel)?||isolated.phase!="interpret"||isolated.meaning["act"]!="assert"{return Ok(None);}
 let atoms=atoms(&isolated.meaning)?;if atoms.is_empty()||atoms.iter().any(|a|a.validate(true).is_err())||!atoms.iter().any(|a|matches!(a.predicate.as_str(),"event_before"|"event_overlap"|"event_temporal_association"|"event_reported_cause"|"event_reported_contrast")){return Ok(None);}
 Ok(Some(json!({"meaning":{"act":"assert","atoms":atoms},"sourceRoleEvidence":isolated.interpretations,"actualSource":root,"sharedStructuralInterpreter":true,"attributedEventDescriptionNotOccurrenceProof":true,"externalEffectsAuthorized":false,"sourceTruthIndependentlyEstablished":false})))
}
/// Independent compositional reading of a bounded ordinary question. It
/// cannot query source truth or authorize execution. Extra semantic flags
/// (negation scopes beyond the atom, restrictions, explanations, etc.) must
/// not silently disappear in agreement with a simpler source frame.
pub(super) fn plain_query_atoms(s:&Interaction)->Option<Value>{
 let reading=compose(s,&s.text,0).ok()?;let obj=reading.as_object()?;
 if reading["act"]!="query"||obj.keys().any(|k|!matches!(k.as_str(),"act"|"atoms"|"composition"|"neuralCandidates")){return None;}
 let a=reading["atoms"].as_array()?;if a.len()!=1||a[0]["arguments"].as_array()?.len()!=2{return None;}Some(reading["atoms"].clone())
}
/// Counterfactual grammatical agreement, not a decision about which person
/// was meant: bind *every* original option to its own occurrence, recompose,
/// erase just that slot, and require exactly the same remaining question.
pub(super) fn contrastive_source_question_template(s:&mut Interaction,detail:&Value)->Option<Value>{
 let options=detail["options"].as_array()?;if !(2..=12).contains(&options.len())||options.iter().any(|v|!v.is_string())||detail["kind"]!="reference-resolution"{return None;}
 let vals=options.clone();let slot=detail["slot"].as_u64().filter(|v|*v<=1)? as usize;let key=detail["mention"].as_str()?.to_owned();
 let prior=s.discourse.as_object_mut()?.remove("namedReferences");let result=(||{let mut template:Option<Value>=None;let mut evidence=vec![];
 for v in &vals{s.discourse["namedReferences"]=json!({});s.discourse["namedReferences"][&key]=json!({"value":v,"hypotheticalGrammarOnly":true});
  let mut atoms=plain_query_atoms(s)?;if &atoms[0]["arguments"][slot]!=v{return None;}atoms[0]["arguments"][slot]=json!({"var":format!("unresolved_reference_{slot}")});
  if template.as_ref().is_some_and(|t|t!=&atoms){return None;}template=Some(atoms);evidence.push(v.clone());
 }
 Some(json!({"schema":"asterion.control.independent-contrastive-question-reading/1","originalQuestionFingerprint":digest("control.open-reference-source",&json!(s.text)).ok()?,"occurrence":key,"slot":slot,"everyOriginalOptionRecomposed":evidence,"templateAtoms":template?,"worldKnowledgeQueriedForSelection":false,"actualReferenceSelected":false}))
 })();
 if let Some(d)=s.discourse.as_object_mut(){d.remove("namedReferences");if let Some(old)=prior{d.insert("namedReferences".into(),old);}}result
}
/// Enter the existing ordinary Chat reference-selection protocol from an open
/// lexical frame without forcing the closed relation grammar to recognize it.
pub(super) fn offer_open_reference(s:&mut Interaction,mut detail:Value,memory:u64,cancel:&AtomicBool)->Result<(),String>{
 let options=detail["options"].as_array().ok_or("E_REFERENCE: missing source options")?;
 let mut question=format!("Which one do you mean: {}?",options.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "));
 let mut roots=BTreeSet::from([s.source.clone()]);
 if let Some(prior)=s.discourse["source"].as_str(){roots.insert(prior.to_owned());}
 if let Some(offer)=contrastive_dialogue::offer(s,&detail,&json!({"memoryBytes":memory}),cancel)?{question=offer["question"].as_str().unwrap_or(&question).to_owned();contrastive_dialogue::put(&mut detail,&offer);roots.extend(contrastive_dialogue::roots(&detail).map(str::to_owned));}
 if !s.discourse.is_object(){s.discourse=json!({});}
 let original_agenda_context=discourse_question_agenda::capture(s)?;
 s.discourse["clarification"]=json!({"text":s.text,"source":s.source,"requestSource":s.source,"detail":detail,"namedReferences":{},"referenceSources":roots,"originalAgendaContext":original_agenda_context});
 if s.answers["status"]=="conditional-on-unresolved-reference"{
  if let Some(summary)=s.answers["conditionalSummary"].as_str(){question=format!("{summary}. {question}");}
 }
 s.responses.push(json!({"state":"clarification","text":question}));reject(s,"reference-resolution",detail);Ok(())
}
pub(super) fn interpret(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
    if !matches!(s.language.as_str(),"en"|"auto")||!original_discourse_retained(&s.model,&language::bootstrap_model(cancel)?,&s.text){return Ok(false);}
    if adaptation::instruction(s)?{return Ok(true);}
    if let Some(object)=s.discourse.as_object_mut(){object.remove("namedReferences");}
    let semantic=if contrastive_dialogue::pending(s){let answer=contrastive_dialogue::answer(s,grant,cancel)?;if s.phase=="blocked"||s.phase=="reason"&&s.meaning["act"]=="source-reference-under-inquiry"{return Ok(true);}if answer.is_none(){reject(s,"reference-resolution",json!({"detail":"The evidence behind that clarification changed. Please identify the one you mean by name."}));return Ok(true);}answer}else{None};
    let resolving=clarification(s,semantic);
    let mut text=s.text.clone();
    // Choices belong only to the suspended request. Recheck every choice
    // against the current candidate set when resolving a second collision.
    let mut named=serde_json::Map::new();
    if let Some((original,choice))=&resolving{
        text=original.clone();
        if let Some(prior)=s.discourse["clarification"]["namedReferences"].as_object(){named=prior.clone();}
        if choice["kind"]=="named-reference"{
            if let (Some(key),Some(surface))=(choice["mention"].as_str(),choice["surface"].as_str()){
                named.insert(key.to_owned(),json!({"surface":surface,"value":choice["value"],"choiceSource":s.source}));
            }
        }else if choice["kind"]=="reference-resolution"{
            if let Some(key)=choice["mention"].as_str(){
                named.insert(key.to_owned(),json!({"value":choice["value"],"choiceSource":s.source}));
            }
        }else{s.discourse["selectedReference"]=choice.clone();}
        s.discourse["namedReferences"]=Value::Object(named.clone());
    }
    // Keep only sources that establish the current reading: original text,
    // the prior host-supplied label context, and choices still in use.
    let origin=resolving.as_ref().and_then(|(_,choice)|choice["source"].as_str()).unwrap_or(&s.source).to_owned();
    let mut reference_sources=named.values().filter_map(|row|row["choiceSource"].as_str())
        .map(str::to_owned).collect::<BTreeSet<_>>();
    if resolving.is_some(){reference_sources.extend(super::reference_sources(&s.discourse["clarification"]).map(str::to_owned));}
    reference_sources.insert(origin.clone());
    reference_sources.insert(s.source.clone());
    if let Some(labels)=s.discourse["source"].as_str(){reference_sources.insert(labels.to_owned());}
    let source_pending=s.discourse["clarification"].clone();
    let composed=if let Some((_,choice))=resolving.as_ref().filter(|_|source_pending["detail"]["originalUnresolvedSourceFrame"].is_object()){
        // Re-run the source grammar with the owner's explicit selection on the
        // unchanged original question, not the new "yes"/name/ordinal text.
        let current=std::mem::replace(&mut s.text,text.clone());let prior_view=discourse_question_agenda::reading_view(s,&source_pending);
        let replay=super::open_dialogue::revalidate_source_reference(s,&source_pending,choice,grant["memoryBytes"].as_u64().unwrap_or(64<<20),cancel);
        s.text=current;discourse_question_agenda::restore_view(s,prior_view);
        replay?.ok_or_else(||json!({"kind":"reference-resolution","detail":"The original source reading could not be reproduced with that selection."}))
    }else{alternative_english(s,&text).or_else(||count_english(s,&text)).unwrap_or_else(||compose(s,&text,0))};
    if let Some(object)=s.discourse.as_object_mut(){
        object.remove("namedReferences");object.remove("selectedReference");object.remove("clarification");object.remove("unresolvedRelation");
    }
    match composed{
        Ok(mut meaning)=>{
            if let Some((_,mut choice))=resolving{choice["referenceSources"]=json!(reference_sources);meaning["clarifiedBy"]=choice;}
            s.interpretations=json!([{"meaning":meaning,"utteranceSource":s.source,"priorSource":s.discourse["source"]}]);
            s.meaning=meaning;s.language="en".into();s.phase="interpret".into();s.blocker=Value::Null;
            experience(s,"semantic.discourse",1,Some(true),Value::Null);
        },
        Err(mut detail) if !detail.is_null()=>{
            if text==s.text&&super::open_dialogue::preserve_symbolic_question_readings(s,&detail,grant,cancel)?{return Ok(true);}
            if detail["options"].as_array().is_some_and(|xs|!xs.is_empty()){
                if !s.discourse.is_object(){s.discourse=json!({});}
                if let Some(record)=contrastive_dialogue::offer(s,&detail,grant,cancel)?{s.responses.push(json!({"state":"clarification","text":record["question"]}));contrastive_dialogue::put(&mut detail,&record);reference_sources.extend(contrastive_dialogue::roots(&detail).map(str::to_owned));}
                s.discourse["clarification"]=json!({"text":text,"source":s.source,"requestSource":origin,
                    "detail":detail,"namedReferences":named,"referenceSources":reference_sources});
            }
            let kind=if matches!(detail["kind"].as_str(),Some("argument-role-ambiguity"|"negation-scope")){
                "linguistic-ambiguity"
            }else{"reference-resolution"};
            reject(s,kind,detail);
        },
        Err(_)=>{
            let Some(gap)=missing_relation(s)else{return Ok(false);};
            if !s.discourse.is_object(){s.discourse=json!({});}
            s.discourse["unresolvedRelation"]=gap.clone();
            reject(s,"missing-predicate",gap);
        },
    }
    Ok(true)
}

// Retract exactly the selected base. Recompute the closure so no inference
// retains its proof via the replaced premise or loses a sibling premise.
pub(super) fn revise(s:&mut Interaction,mut add:Vec<Fact>)->Result<(),String>{
    if s.meaning["actualOwnerConfirmedScopedCorrectionChoice"].is_object(){let choice=&s.meaning["actualOwnerConfirmedScopedCorrectionChoice"];if !scoped_predication::confirmed_scoped_choice_live(s)?||!matches!(add.as_slice(),[f] if json!(f.atom)==choice["actualSelectedCurrentReplacement"]&&f.sources.contains(&s.source)&&choice["originalCorrectionSource"].as_str().is_some_and(|root|f.sources.iter().any(|v|v==root))){return Err("E_REVISION: current owner scoped correction selection source changed".into());}}
    if let Some(receipt)=scoped_predication::historical_scoped_revision_receipt(s,&add)?{
        // The current owner independently supplied the replacement. The
        // earlier exact reviewed source remains history, not present truth
        // or current action authority; no historical base is removed.
        s.knowledge.revise(&BTreeSet::new(),&BTreeSet::new(),add,vec![])?;s.revision_receipt=receipt;
    }else if let Some(targets)=s.meaning["historicalOwnerCorrection"]["historicalCorrectionTargets"].as_array(){
        let passages=s.evidence.historical_owner_passages()?;
        if targets.is_empty()||targets.len()!=add.len(){return Err("E_REVISION: historical correction scope differs".into());}
        let mut priors=vec![];
        for target in targets{
            let replacement=decode::<Atom>(&target["replacementAtom"],"historical current owner replacement")?;
            let prior=decode::<Atom>(&target["priorAtom"],"historical prior owner proposition")?;
            if replacement!=prior.opposite()||!add.iter().any(|f|f.atom==replacement){return Err("E_REVISION: historical current owner assertion differs".into());}
            let mut ids=vec![];let mut roots=BTreeSet::new();
            for candidate in target["historicalCandidateWitnesses"].as_array().into_iter().flatten(){
                let witness=&candidate["historicalWitness"];let Some(root)=witness["actualHistoricalPassage"]["sourceRoot"].as_str()else{return Err("E_REVISION: historical passage identity absent".into());};
                if !passages.iter().any(|p|p==&witness["actualHistoricalPassage"])||!s.knowledge.bases.iter().any(|f|f.epistemic==Epistemic::Hypothesis&&f.valid.contains(s.time)&&f.id==witness["historicalFactId"].as_str().unwrap_or("")&&f.atom==prior&&json!(f.sources)==witness["priorSources"]&&f.sources.iter().any(|r|r==root)){return Err("E_REVISION: exact currently reviewed historical claim changed".into());}
                ids.push(witness["historicalFactId"].clone());roots.insert(root.to_owned());
            }
            if ids.is_empty(){return Err("E_REVISION: historical prior proposition lacks source".into());}
            priors.push(json!({"factId":ids[0],"historicalFactIds":ids,"priorAtom":prior,"priorSources":roots,"replacementAtom":replacement,"historicalStatementRetainedAsConditional":true}));
        }
        let replacement_atoms=add.iter().map(|f|f.atom.clone()).collect::<Vec<_>>();
        s.knowledge.revise(&BTreeSet::new(),&BTreeSet::new(),add,vec![])?;
        s.revision_receipt=json!({"historicalOwnerCorrection":true,"historicalCorrectionTargets":priors,"atomicCorrectionTargets":priors,"priorAtoms":priors.iter().map(|r|r["priorAtom"].clone()).collect::<Vec<_>>(),"replacementAtoms":replacement_atoms,"replacementSource":s.source,"allOriginalTargetsRevalidated":true,"historicalConditionalFactsNotRetracted":true,"currentAssertionAuthorityOnlyFromCurrentOwner":true});
        if let [row]=priors.as_slice(){s.revision_receipt["priorAtom"]=row["priorAtom"].clone();s.revision_receipt["priorSources"]=row["priorSources"].clone();s.revision_receipt["historicalFactId"]=row["factId"].clone();}
    }else if let Some(targets)=s.meaning["supersedesFacts"].as_array(){
        let ids=targets.iter().filter_map(|r|r["priorFactId"].as_str()).collect::<BTreeSet<_>>();
        let independent=&s.meaning["actualJointCorrectionAndAssertion"];let source_program=&s.meaning["crossContextCorrection"]["actualAtomicSourceProgram"];let source_original=&s.meaning["crossContextCorrection"];
        let source_program_valid=s.meaning["actualCorrectionSourceProgramDigest"].as_str().is_some_and(|v|digest("control.source-correction-atomic-program",source_program).ok().as_deref()==Some(v))&&source_program["actualOriginalSource"]==source_original["originalSource"]&&source_program["actualOriginalSource"].as_str().is_some_and(registered_utterance)&&source_original["originalText"].as_str().is_some_and(|t|source_program["actualOriginalTextSha256"]==asterion_store::persistence::hash(t.as_bytes()))&&source_program["actualOriginalSourceAtoms"]==source_original["originalMeaning"]["atoms"]&&source_program["actualOriginalCorrectionTargets"]==json!(targets)&&source_program["actualOriginalIndependentAssertionAtoms"]==independent["actualOriginalIndependentAssertionAtoms"]&&source_program["actualOriginalIndependentAssertionAtoms"].as_array().is_some_and(|v|v.iter().all(|a|source_program["actualOriginalSourceAtoms"].as_array().is_some_and(|rows|rows.contains(a))))&&source_program["allOriginalSourceClausesCovered"]==true;
        let extra=if independent["actualAllOriginalSourceClausesCovered"]==true&&independent["actualAtomicRevisionScope"]==true&&independent["actualOriginalCorrectionTargets"]==json!(targets)&&(s.meaning["actualMixedSourceOperationDigest"].is_string()||source_program_valid){decode::<Vec<Atom>>(&independent["actualOriginalIndependentAssertionAtoms"],"independent exact source assertion siblings")?}else{vec![]};
        // A cross-language source correction is one original atomic
        // semantic program. Reopen its grouped target paths at commit,
        // not only the replacement atom inventory. Legacy mixed source
        // programs retain their distinct existing authority path.
        let cross_context=source_original.is_object();
        if cross_context{
            let target_program=&source_original["actualAtomicSourceProgram"];
            if target_program.is_object(){
                let pin=s.meaning["actualCorrectionSourceProgramDigest"].as_str().ok_or("E_REVISION: original atomic source correction program pin absent")?;
                if digest("control.source-correction-atomic-program",target_program)?.as_str()!=pin||target_program["actualOriginalSource"]!=source_original["originalSource"]||
                    source_original["originalText"].as_str().is_none_or(|t|target_program["actualOriginalTextSha256"]!=asterion_store::persistence::hash(t.as_bytes()))||
                    target_program["actualOriginalCorrectionTargets"]!=json!(targets)||target_program["actualOriginalSourceAtoms"]!=source_original["originalMeaning"]["atoms"]||
                    !cross_context_correction::revalidate_committing_program(s,target_program,targets){return Err("E_REVISION: exact original grouped source correction changed".into());}
            }
            if targets.iter().any(|row|!cross_context_correction::revalidate_committing_target(s,row)){return Err("E_REVISION: actual current source correction authority or role proof changed".into());}
        }
        let replacement_atoms=targets.iter().map(|r|decode::<Atom>(&r["replacementAtom"],"exact atomic replacement")).collect::<Result<Vec<_>,_>>()?;let expected=extra.iter().chain(&replacement_atoms).map(Atom::key).collect::<BTreeSet<_>>();let actual=add.iter().map(|f|f.atom.key()).collect::<BTreeSet<_>>();
        if ids.is_empty()||ids.len()!=targets.len()||expected!=actual||actual.len()!=add.len()||extra.iter().any(|a|a.validate(true).is_err()){return Err("E_REVISION: invalid atomic correction and independent sibling scope".into());}
        let mut priors=vec![];let mut replacement_scope=BTreeMap::<String,Interval>::new();
        for target in targets{
            let Some(prior)=s.knowledge.bases.iter().find(|f|Some(f.id.as_str())==target["priorFactId"].as_str()&&json!(f.atom)==target["priorAtom"]&&json!(f.sources)==target["priorSources"]&&f.valid.contains(s.time))else{return Err("E_REVISION: atomic source correction target changed".into());};
            let Some(replacement)=add.iter().find(|f|json!(f.atom)==target["replacementAtom"])else{return Err("E_REVISION: atomic source correction replacement mismatch".into());};
            if cross_context{
                let key=replacement.atom.key();
                if replacement_scope.get(&key).is_some_and(|scope|scope!=&prior.valid){return Err("E_REVISION: distinct original temporal scopes require distinct source correction meanings".into());}
                replacement_scope.insert(key,prior.valid.clone());
            }
            priors.push(json!({"factId":prior.id,"priorAtom":prior.atom,"priorSources":prior.sources,"replacementAtom":target["replacementAtom"],"actualOriginalPriorValidity":prior.valid,"actualReplacementPreservesOriginalTemporalScope":cross_context}));
        }
        if cross_context{
            for fact in &mut add{if let Some(scope)=replacement_scope.get(&fact.atom.key()){if fact.valid!=Interval::default()&&fact.valid!=*scope{return Err("E_REVISION: explicitly different replacement temporal scope requires original source interval authority".into());}fact.valid=scope.clone();}}
        }
        let mut bases=s.knowledge.bases.iter().filter(|f|!ids.contains(f.id.as_str())).cloned().collect::<Vec<_>>();let replacement=add.iter().map(|f|f.atom.clone()).collect::<Vec<_>>();bases.extend(add);
        s.knowledge=ReasonState::new(bases,s.knowledge.rules.clone())?;
        s.revision_receipt=json!({"supersededFacts":ids,"priorAtoms":priors.iter().map(|r|r["priorAtom"].clone()).collect::<Vec<_>>(),"atomicCorrectionTargets":priors,"replacementAtoms":replacement,"actualIndependentNewAssertionAtoms":extra,"replacementSource":s.source,"allOriginalTargetsRevalidated":true,"siblingFactsPreserved":true});
    }else if let Some(event)=s.meaning["eventCorrection"]["event"].as_str(){
        let revision=&s.meaning["eventCorrection"];
        let rows=revision["priorFacts"].as_array().ok_or("E_REVISION: event correction target facts")?;
        let ids=rows.iter().filter_map(|r|r["id"].as_str()).collect::<BTreeSet<_>>();
        let focused=s.discourse["focus"].as_array().is_some_and(|a|a.iter().any(|v|v["predicate"]=="event_relation"&&v["arguments"][0]==event));
        let source_event=revision["actualSourceMultilingualEventTarget"]==true&&s.meaning["actualOriginalEventCorrectionMarker"].is_object()&&revision["actualOriginalEventCorrectionSource"].as_str().is_some_and(registered_utterance)&&(revision["actualOwnerConfirmedEventTarget"]==true||revision["actualExactPredicateAndRoleContinuity"]==true)&&rows.iter().any(|r|r["atom"]["predicate"]=="event_relation"&&r["atom"]["arguments"][0]==event);
        if ids.len()!=rows.len()||ids.is_empty()||!focused&&!source_event{return Err("E_REVISION: event correction requires exact original source event identity".into());}
        for row in rows{if !s.knowledge.bases.iter().any(|f|Some(f.id.as_str())==row["id"].as_str()&&json!(f.atom)==row["atom"]&&json!(f.sources)==row["sources"]&&f.valid.contains(s.time)){return Err("E_REVISION: event correction source changed".into());}}
        let mut bases=s.knowledge.bases.iter().filter(|f|!ids.contains(f.id.as_str())).cloned().collect::<Vec<_>>();bases.extend(add);
        s.knowledge=ReasonState::new(bases,s.knowledge.rules.clone())?;
        s.revision_receipt=json!({"supersededEvent":event,"replacedFacts":ids.len(),"originalSources":revision["originalSources"],"replacementSource":s.source,"siblingFactsPreserved":true});
    }else if let Some(id)=s.meaning["supersedesFact"].as_str(){
        let mut bases=s.knowledge.bases.clone();
        let Some(i)=bases.iter().position(|f|f.id==id)else{return Err("E_REVISION: correction target changed".into());};
        let prior=bases.remove(i);let mut retired_source_event_projection=vec![];
        if s.meaning["crossContextCorrection"].is_object(){
            let target=&s.meaning["crossContextCorrection"]["target"];
            if !cross_context_correction::revalidate_committing_target(s,target)||target["priorFactId"]!=id||!matches!(add.as_slice(),[f] if json!(f.atom)==target["replacementAtom"]){return Err("E_REVISION: exact original single source correction changed".into());}
            // A correction of a specific prior proposition does not
            // silently convert its finite validity to an unbounded fact.
            for fact in &mut add{if fact.valid!=Interval::default()&&fact.valid!=prior.valid{return Err("E_REVISION: explicitly different replacement temporal scope requires original source interval authority".into());}fact.valid=prior.valid.clone();}
        }
        // A scoped predication projected from an incumbent event has one
        // exact source-owned occurrence ID. An actual source repair of that
        // predication also invalidates the older positive event projection,
        // not every related event or independent claim.
        let scoped=&s.meaning["actualSourceScopedPredicationRevision"];
        if prior.atom.predicate=="source_scoped_predication"&&scoped["priorFactId"]==id&&scoped["actualOriginalPriorAtom"]==json!(prior.atom)&&scoped["actualOriginalPriorSources"]==json!(prior.sources)&&add.iter().any(|f|json!(f.atom)==scoped["actualCurrentScopedReplacement"]){
            if let Some(event)=prior.atom.arguments.get(1).and_then(|a|a["actualSourceEventIdentity"].as_str()){
                bases.retain(|f|{let exact=f.sources==prior.sources&&f.atom.arguments.first().and_then(Value::as_str)==Some(event)&&matches!(f.atom.predicate.as_str(),"event_relation"|"event_argument"|"event_grammatical_tense"|"event_source_statement")&&f.sources.first().is_some_and(|source|owner_statement_id(source,&f.atom).ok().as_deref()==Some(f.id.as_str()));
                    if exact{retired_source_event_projection.push(json!({"factId":f.id,"atom":f.atom,"sources":f.sources}));}!exact});
            }
        }
        let replacement_atoms=add.iter().map(|f|f.atom.clone()).collect::<Vec<_>>();bases.extend(add);
        s.knowledge=ReasonState::new(bases,s.knowledge.rules.clone())?;
        s.revision_receipt=json!({"supersededFact":id,"priorAtom":prior.atom,"priorSources":prior.sources,"actualOriginalPriorValidity":prior.valid,"actualReplacementPreservesOriginalTemporalScope":s.meaning["crossContextCorrection"].is_object(),"replacementAtoms":replacement_atoms,"replacementSource":s.source,"actualRetiredExactSourceEventProjections":retired_source_event_projection,"unrelatedSourceEventsPreserved":true});
    }else{s.knowledge.revise(&BTreeSet::new(),&BTreeSet::new(),add,vec![])?;}
    Ok(())
}

pub(super) fn render(s:&Interaction)->Option<Value>{
    let reviewed=s.answers["status"]=="conditional"&&s.answers["reviewedSourceQuery"].is_object();
    if s.language!="en"||(!reviewed&&!matches!(s.answers["status"].as_str(),Some("supported"|"refuted")))||s.answers["closureComplete"]!=true{return None;}
    let meaning=&s.response_meanings[s.response_index];
    let text=sentence(s,&meaning["atoms"][0])?;
    Some(json!({"state":"realized","text":text,"meaning":meaning,"realizer":if reviewed{"reviewed-conditional-relational-clause/1"}else{"verified-relational-clause/1"}}))
}
pub(super) fn realize_scoped_leaf(s:&Interaction,atom:&Value,grant:&Value,cancel:&AtomicBool)->Result<Option<String>,String>{
 if let Some(text)=sentence(s,atom){return Ok(Some(text));}
 if let Some(row)=open_realization::realize(s,atom,grant,cancel)?{return Ok(row["text"].as_str().map(str::to_owned));}
 if let Ok(a)=decode::<Atom>(atom,"verified semantic frame surface"){if let Some(row)=surface_graph::realize_atom(s,&a,grant,cancel)?{return Ok(row["text"].as_str().map(str::to_owned));}}
 Ok(None)
}
/// A document inference may be asked for in a different language from
/// the original source. Only a source-qualified exact semantic replay can
/// realize a translated conclusion; otherwise the caller may show source
/// language evidence as such instead of claiming translation.
/// Reuse the exact semantic identity of the common scoped predication,
/// rather than interpreting two occurrences' display strings as different
/// propositions. Different role/scope/language meanings remain distinct.
pub(super) fn attributed_source_atom_key(atom:&Atom)->String{
 if atom.predicate=="source_scoped_predication"{scoped_predication::canonical_key(atom)}else{atom.key()}
}
pub(super) fn realize_document_conclusion(s:&Interaction,atom:&Value,grant:&Value,cancel:&AtomicBool)->Result<Option<String>,String>{
 let Ok(a)=decode::<Atom>(atom,"attributed source conclusion")else{return Ok(None);};
 if matches!(s.language.as_str(),"fr"|"de"){return Ok(foreign_roles::render_reply_atom(s,&a,grant,cancel)?.and_then(|v|v["text"].as_str().map(str::to_owned)));}
 if s.language=="ja"{return Ok(japanese_roles::render_original_atom(s,&a,grant,cancel)?.and_then(|v|v["text"].as_str().map(str::to_owned)));}
 realize_scoped_leaf(s,atom,grant,cancel)
}
/// Preserve the actual native source/target language of a source-proof
/// leaf. Existing callers retaining only a String keep their prior meaning;
/// source discourse uses this exact receipt rather than assuming output
/// language from the owner's input or visible characters.
pub(super) fn realize_document_conclusion_receipt(s:&Interaction,atom:&Value,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let Ok(a)=decode::<Atom>(atom,"attributed source conclusion with language")else{return Ok(None);};
 let requested=if s.language=="auto"{"en"}else{s.language.as_str()};if !matches!(requested,"en"|"fr"|"de"|"ja"){return Ok(None);}
 // Preserve previously successful target-language realizations, including
 // native source-scoped grammar; broaden only when exact ordinary production
 // could not realize the proposition.
 let legacy=if a.predicate=="source_scoped_predication"{None}else{realize_document_conclusion(s,atom,grant,cancel)?.map(|text|json!({"text":text,"actualSurfaceOutputLanguage":requested,"actualExistingNativeSourceConclusionRealizer":true}))};
 let surface=if legacy.is_some(){legacy}else if a.predicate=="source_scoped_predication"{surface_graph::realize_source_scoped(s,&a,grant,cancel)?}else{
  let mut cursor=Value::Null;match surface_graph::search_flat(s,&a,false,&mut cursor,grant,cancel)?{surface_graph::FlatSurfaceSearch::Realized(v,_)=>Some(v),_=>None}
 };
 let Some(mut out)=surface else{return Ok(None);};let Some(text)=out["text"].as_str().filter(|v|!v.is_empty()).map(str::to_owned)else{return Ok(None);};
 if out["actualSourceLanguageFallback"]==true||out["actualSourceAttributedSurfaceNotGeneratedGrammar"]==true||out["actualSourceAttributedSurfaceNotRequestedGrammar"]==true{
  if !out["actualSpeechUnits"].is_array()&&out["actualSourceAttributedSurfaceNotGeneratedGrammar"]==true&&a.predicate=="source_scoped_predication"{
   let Some(raw)=a.arguments.get(1).and_then(|v|v["actualOriginalSourceClauseDisplay"].as_str()).filter(|v|!v.is_empty())else{return Ok(None);};let Some(locale)=out["actualOriginalSourceLanguage"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")).map(str::to_owned)else{return Ok(None);};
   let hits=text.match_indices(raw).map(|(i,_)|i).collect::<Vec<_>>();let [start]=hits.as_slice()else{return Ok(None);};let end=*start+raw.len();
   let source_pin=asterion_store::persistence::hash(&serde_json::to_vec(&json!({"source":out["actualOriginalSourceRoots"],"fact":out["actualOriginalOwnerStatementFactId"],"exactOriginal":raw})).map_err(|e|e.to_string())?);let mut units=Vec::new();
   if *start>0{units.push(json!({"exactFinalAnswerUtf8Span":[0,start],"text":text.get(..*start),"language":requested}));}
   units.push(json!({"exactFinalAnswerUtf8Span":[start,end],"text":raw,"language":locale,"actualOriginalLanguageVerified":false,"actualSourceSurfacePronunciationContextOnly":true,"actualSourceSurfaceOriginDigest":source_pin}));
   if end<text.len(){units.push(json!({"exactFinalAnswerUtf8Span":[end,text.len()],"text":text.get(end..),"language":requested}));}out["actualSpeechUnits"]=json!(units);
  }
  let Some(rows)=out["actualSpeechUnits"].as_array()else{return Ok(None);};let mut at=0;for row in rows{let(Some(a),Some(b),Some(locale))=(row["exactFinalAnswerUtf8Span"][0].as_u64().and_then(|v|usize::try_from(v).ok()),row["exactFinalAnswerUtf8Span"][1].as_u64().and_then(|v|usize::try_from(v).ok()),row["language"].as_str())else{return Ok(None);};if a!=at||a>=b||!matches!(locale,"en"|"fr"|"de"|"ja")||text.get(a..b)!=row["text"].as_str(){return Ok(None);}at=b;}if at!=text.len(){return Ok(None);}
 }else{
  let locale=out["actualSurfaceOutputLanguage"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")).unwrap_or(requested).to_owned();
  out["actualSpeechUnits"]=json!([{"exactFinalAnswerUtf8Span":[0,text.len()],"text":text,"language":locale,"communicativeFunction":"native-source-qualified-proposition"}]);
 }
 out["actualExactNativeSourceSurfaceAtom"]=json!(a);out["actualExactNativeSourceSurfaceSha256"]=json!(asterion_store::persistence::hash(text.as_bytes()));out["actualExactNativeGeneratedLanguageUnits"]=json!(true);out["physicalWorldTruthEstablished"]=json!(false);Ok(Some(out))
}
pub(super) fn realize_ambiguity_query(s:&Interaction,atom:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{surface_graph::realize_read_only_query(s,atom,grant,cancel)}
pub(super) fn scoped_subject_label(s:&Interaction,name:&str)->String{let label=addressed(s,name);let mut chars=label.chars();chars.next().map(|c|format!("{}{}",c.to_uppercase(),chars.as_str())).unwrap_or_default()}
pub(super) fn render_open(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
    let reviewed=s.answers["status"]=="conditional"&&s.answers["reviewedSourceQuery"].is_object();
    if s.language!="en"||(!reviewed&&!matches!(s.answers["status"].as_str(),Some("supported"|"refuted")))||s.answers["closureComplete"]!=true||!s.answers["conflicts"].as_array().is_some_and(Vec::is_empty){return Ok(None);}
    let meaning=&s.response_meanings[s.response_index];if meaning["act"]!="assert"||meaning["atoms"].as_array().is_none_or(|rows|rows.len()!=1){return Ok(None);}
    if let Some(row)=open_realization::realize(s,&meaning["atoms"][0],grant,cancel)?{return Ok(Some(row));}
    let Ok(a)=decode::<Atom>(&meaning["atoms"][0],"verified semantic frame")else{return Ok(None);};surface_graph::realize_atom(s,&a,grant,cancel)
}
const FLAT_RESPONSE_FIELD:&str="actualRenewableNativeFlatResponse";
pub(super) fn flat_response_active(s:&Interaction)->bool{s.discourse[FLAT_RESPONSE_FIELD].is_object()}
/// Ordinary verified assertion fallback. Exact source semantics precede
/// realization; a resource-suspended native candidate is not a failed answer.
pub(super) fn advance_flat_response(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if s.pending.is_some()||s.answers["closureComplete"]!=true||!matches!(s.answers["status"].as_str(),Some("supported"|"refuted"))||!s.answers["conflicts"].as_array().is_some_and(Vec::is_empty){return Ok(false);}
 let Some(meaning)=s.response_meanings.get(s.response_index)else{return Ok(false);};if meaning["act"]!="assert"||meaning["atoms"].as_array().is_none_or(|v|v.len()!=1){return Ok(false);}let Ok(a)=decode::<Atom>(&meaning["atoms"][0],"verified ordinary semantic frame")else{return Ok(false);};
 let scope=digest("control.ordinary-flat-response-cursor",&json!([s.source,s.response_index,s.language,s.knowledge.revision,s.time,a]))?;
 let mut cursor=if flat_response_active(s){let row=&s.discourse[FLAT_RESPONSE_FIELD];if row["scope"]!=scope{return Err("E_CONTINUATION: ordinary response meaning changed".into());}row["cursor"].clone()}else{Value::Null};
 use surface_graph::FlatSurfaceSearch as R;
 let (used,next)=match surface_graph::search_flat(s,&a,false,&mut cursor,grant,c)?{
  R::Realized(v,w)=>{s.responses.push(v);s.response_index+=1;s.discourse.as_object_mut().map(|d|d.remove(FLAT_RESPONSE_FIELD));s.blocker=Value::Null;experience(s,"language.renewable-native-flat-realization",w.max(1),Some(true),Value::Null);return Ok(true);},
  R::Pending(w)=>(w,json!({"kind":"renewable-work-grant","actualNativeOrdinarySurfaceSearchRetained":true})),
  R::Blocked(detail,w)=>(w,detail),
  R::Incomplete(gap,w)=>{s.answers["actualOrdinaryNativeSurfaceGap"]=gap;s.discourse.as_object_mut().map(|d|d.remove(FLAT_RESPONSE_FIELD));experience(s,"language.renewable-native-flat-realization",w,Some(false),Value::Null);return Ok(false);},
  R::Exhausted(w)=>{s.discourse.as_object_mut().map(|d|d.remove(FLAT_RESPONSE_FIELD));experience(s,"language.renewable-native-flat-realization",w,Some(false),Value::Null);return Ok(false);},
  R::Unsupported=>{s.discourse.as_object_mut().map(|d|d.remove(FLAT_RESPONSE_FIELD));return Ok(false);}
 };
 s.discourse[FLAT_RESPONSE_FIELD]=json!({"scope":scope,"cursor":cursor});s.blocker=next;experience(s,"language.renewable-native-flat-realization",used,None,Value::Null);Ok(true)
}
fn sentence(s:&Interaction,a:&Value)->Option<String>{
    let subject=a["arguments"][0].as_str()?;
    let object=a["arguments"][1].as_str()?;
    let verb=a["predicate"].as_str()?;
    if relation(verb)!=Some(verb)||a["arguments"].as_array()?.len()!=2{return None;}
    let negative=a["negative"].as_bool()?;
    let subject=addressed(s,subject);
    let object=if object=="you"{"me".to_owned()}else{addressed(s,object)};
    let plural=matches!(subject.as_str(),"I"|"i"|"we"|"they"|"you");
    let surface=match verb{
        "be"=>format!("{}{}",match subject.as_str(){"i"|"I"=>"am",_ if plural=>"are",_=>"is"},if negative{" not"}else{""}),
        _ if negative=>format!("{} not {verb}",if plural{"do"}else{"does"}),
        _ if plural=>verb.into(),
        "have"=>"has".into(),
        _=>format!("{verb}s")
    };
    let mut chars=subject.chars();
    Some(format!("{}{} {surface} {object}.",chars.next()?.to_uppercase(),chars.as_str()))
}

// The answer has already gone through independent semantic verification.
// Follow only witnesses actually used by the completed query. Parent indices
// precede children, so one reverse scan closes the proof without recursion.
#[derive(Serialize,Deserialize)]
struct ProofCursor{
    witnesses:BTreeSet<String>,pending:BTreeSet<usize>,position:usize,
    proof:Vec<usize>,numbered:BTreeMap<String,usize>,steps:Vec<Value>,
}
/// Select proof leaves according to the original question operator. A
/// disjunction has independent arms; a conjunction has joined solutions;
/// conflicting bindings and incomplete conjunctions are different outcomes.
fn purpose_witnesses(s:&Interaction)->Vec<&Value>{
    let a=&s.answers;let status=a["status"].as_str().unwrap_or("unknown");
    let mut roots=vec![];
    if let Some(alternatives)=a["alternatives"].as_array(){
        for arm in alternatives{
            let arm_status=arm["status"].as_str().unwrap_or("unknown");
            if matches!(arm_status,"supported"|"inconsistent"){roots.extend(arm["positive"].as_array().into_iter().flatten());}
            if matches!(arm_status,"refuted"|"inconsistent"){roots.extend(arm["negative"].as_array().into_iter().flatten());}
        }
    }else if status=="supported"{
        for row in a["solutions"].as_array().into_iter().flatten(){roots.extend(row["evidence"].as_array().into_iter().flatten());}
    }else if status=="inconsistent"{
        for conflict in a["conflicts"].as_array().into_iter().flatten(){
            if conflict["positive"].is_object(){roots.push(&conflict["positive"]);}
            roots.extend(conflict["negative"].as_array().into_iter().flatten());
        }
    }else{
        // Partial witnesses explain the gap instead of claiming a joined
        // witness. The summary explicitly distinguishes this case.
        for conjunct in a["conjuncts"].as_array().into_iter().flatten(){
            roots.extend(conjunct["positive"].as_array().into_iter().flatten());
            roots.extend(conjunct["negative"].as_array().into_iter().flatten());
        }
    }
    roots
}
pub(super) fn purpose_explanation_finish(s:&mut Interaction)->Result<bool,String>{
    let Some(summary)=discourse_purpose::explanation_summary(s)else{return Ok(false);};
    let context=s.meaning["purposeExplanation"].clone();let roots=purpose_witnesses(s);
    let unique=roots.into_iter().filter_map(|v|v["belief"].as_str()).collect::<BTreeSet<_>>();
    let total=unique.len();let selected=unique.into_iter().take(128).map(str::to_owned).collect::<Vec<_>>();
    s.answers["purposeExplanation"]=json!({"summary":summary,"originalQuestion":context,"queryReplayed":true,"originalProjection":s.meaning["act"],"originalAtoms":s.meaning["atoms"],"originalExclusions":s.meaning["excludedBinding"],"selectedWitnesses":selected,"witnessCount":total,"allWitnessesSelected":total<=128,"actualKnowledgeRevision":s.knowledge.revision,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
    s.blocker=Value::Null;
    if total==0{s.phase="done".into();}else{s.phase="explain".into();}
    Ok(true)
}
fn start_proof(s:&Interaction)->Result<ProofCursor,String>{
    let roots=if s.meaning["purposeExplanation"].is_object(){
        let ids=s.answers["purposeExplanation"]["selectedWitnesses"].as_array().ok_or("E_PROOF: scoped explanation selection")?;
        purpose_witnesses(s).into_iter().filter(|v|ids.iter().any(|id|id==&v["belief"])).collect::<Vec<_>>()
    }else if s.answers["status"]=="supported"{
        s.answers["solutions"].as_array().into_iter().flatten().flat_map(|v|
            v["evidence"].as_array().into_iter().flatten()).collect::<Vec<_>>()
    }else if s.answers["status"]=="conditional"&&s.answers["reviewedSourceQuery"].is_object(){
        s.answers["conditionalSolutions"].as_array().into_iter().flatten().flat_map(|v|
            v["evidence"].as_array().into_iter().flatten()).chain(
            s.answers["conditionalRefutations"].as_array().into_iter().flatten().map(|row|&row["evidence"])).collect::<Vec<_>>()
    }else{
        s.answers["conjuncts"].as_array().into_iter().flatten().filter(|v|v["status"]=="refuted")
            .flat_map(|v|v["negative"].as_array().into_iter().flatten()).collect::<Vec<_>>()
    };
    let mut witnesses=BTreeSet::new();
    for root in roots{
        // Distinct exact belief witnesses can support the same atom using
        // different source or rule provenance. Keep every selected witness.
        witnesses.insert(root["belief"].as_str().ok_or("E_PROOF: witness identity")?.to_owned());
    }
    if witnesses.is_empty(){return Err("E_PROOF: no witnesses".into());}
    Ok(ProofCursor{witnesses,pending:BTreeSet::new(),position:s.knowledge.beliefs.len(),
        proof:vec![],numbered:BTreeMap::new(),steps:vec![]})
}
pub(super) fn explain(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
    let mut state=if let Some(cursor)=&s.pending{decode::<ProofCursor>(cursor,"proof cursor")?}else{start_proof(s)?};
    let mut used=0;
    while used<grant["work"].as_u64().unwrap_or(1){
        if cancel.load(Ordering::Acquire){s.blocker=json!({"kind":"interrupted"});break;}
        if !state.pending.is_empty()||!state.witnesses.is_empty(){
            state.position=state.position.checked_sub(1).ok_or("E_PROOF: missing explanation witness")?;
            used+=1;
            let index=state.position;
            let Some(b)=s.knowledge.beliefs.get(index).and_then(Option::as_ref)else{continue;};
            let root=state.witnesses.remove(b.id.as_str());
            if !state.pending.remove(&index)&&!root{continue;}
            state.pending.extend(b.parents.iter().copied());
            state.proof.push(index);continue;
        }
        let Some(index)=state.proof.pop()else{
            s.responses=state.steps;s.phase="done".into();s.blocker=Value::Null;s.pending=None;
            experience(s,"semantic.explain",used,Some(true),Value::Null);
            return Ok(());
        };
        used+=1;
        let b=s.knowledge.beliefs.get(index).and_then(Option::as_ref).ok_or("E_PROOF: missing support")?;
        let conditional=s.answers["status"]=="conditional"&&s.answers["reviewedSourceQuery"].is_object();
        let mut realization=Value::Null;
        let sentence=if let Some(text)=sentence(s,&json!(b.atom)){text}else{
            if let Some(generated)=open_realization::realize(s,&json!(b.atom),grant,cancel)?{
                let text=generated["text"].as_str().ok_or("E_REALIZATION: missing generated proof clause")?.to_owned();realization=generated;text
            }else if b.atom.arguments.get(1).is_some_and(|v|v.get("proposition").is_some()){
                if let Some(text)=open_dialogue::render_scoped_atom(s,&json!(b.atom),grant,cancel)?{
                    realization=json!({"realizer":"source-recursive-proposition-replay/1","exactScopedSemanticReplay":true,"meaning":{"act":"assert","atoms":[b.atom]},"worldFactsAsserted":false});text
                }else{realization=json!({"realizer":"exact-symbolic-fallback","independentSurfaceGenerationEstablished":false});format!("{}{}({})",if b.atom.negative{"not "}else{""},b.atom.predicate,b.atom.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", "))}
            }else{
                // The proof is always recoverable as exact structured
                // evidence. A lexical gap does not invalidate every other
                // independently verified step or masquerade as fluency.
                realization=json!({"realizer":"exact-symbolic-fallback","independentSurfaceGenerationEstablished":false});
                format!("{}{}({})",if b.atom.negative{"not "}else{""},b.atom.predicate,b.atom.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", "))
            }
        };
        let n=state.steps.len()+1;
        let parents=b.parents.iter().map(|p|state.numbered.get(&p.to_string()).copied().ok_or("E_PROOF: missing parent")).collect::<Result<Vec<usize>,_>>()?;
        let origin=if b.rule.is_some(){
            let refs=parents.iter().map(usize::to_string).collect::<Vec<_>>().join(" and ");
            format!("{}rule applied to {refs}",if conditional&&b.epistemic.conditional(){"Conditional "}else{"By the "})
        }else if conditional&&b.epistemic.conditional(){
            "Source-attributed conditional premise".into()
        }else if b.sources.iter().all(|id|id.starts_with("utterance:")||id.starts_with("transient:")){
            "Your earlier statement".into()
        }else{"Recorded premise".into()};
        state.steps.push(json!({"text":format!("{n}. {origin} — {sentence}"),"belief":b.id,
            "parents":parents,"rule":b.rule,"sources":b.sources,"epistemic":b.epistemic,"meaning":{"act":"assert","atoms":[b.atom]},"surfaceRealization":realization}));
        state.numbered.insert(index.to_string(),n);
    }
    s.pending=Some(encode(&state)?);
    experience(s,"semantic.explain",used,None,Value::Null);
    Ok(())
}

#[path="dialogue/topic_synthesis.rs"] mod topic_synthesis;
#[path="dialogue/argument_discourse.rs"] mod argument_discourse;
pub(super) fn argument_discourse_observe(s:&mut Interaction,grant:&Value,budget:u64,cancel:&AtomicBool){if let Err(detail)=argument_discourse::observe(s,grant,budget,cancel){if s.answers.is_object(){s.answers["argumentDiscourseError"]=json!({"detail":detail,"ordinaryAnswerPreserved":true});}}}
#[path="dialogue/long_form_synthesis.rs"] mod long_form_synthesis;
pub(super) fn long_form_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{long_form_synthesis::begin(s,grant,cancel)}
pub(super) fn long_form_finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{long_form_synthesis::finish(s,grant,cancel)}
pub(super) fn long_form_observe(s:&mut Interaction,budget:u64,cancel:&AtomicBool){if let Err(detail)=long_form_synthesis::observe(s,budget,cancel){if s.answers.is_object(){s.answers["longFormReassessmentError"]=json!({"detail":detail,"ordinaryAnswerPreserved":true});}}}
pub(super) fn topic_reference_sources(meaning:&Value)->BTreeSet<String>{let mut roots=discourse_history::reference_sources(meaning);roots.extend(role_discourse::roots(meaning));roots.extend(multilingual_references::roots(meaning));roots}
pub(super) fn topic_first(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{topic_synthesis::begin(s,grant,c)}
pub(super) fn topic_finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{topic_synthesis::finish(s,grant,cancel)}

/// An independently evaluated unknown/conflict is still a conversational
/// answer even when a further investigation or evidence acquisition is
/// blocked. Preserve the continuation and the blocker; do not pretend
/// absent evidence is a negative observation or silently return no text.
pub(super) fn conversational_gap(s:&mut Interaction){
 if s.phase!="blocked"||!s.responses.is_empty()||s.meaning["act"]!="query"||s.answers["closureComplete"]!=true{return;}
 let text=match s.answers["status"].as_str(){
  Some("unknown")=>"I don't have enough evidence to establish that relationship.",
  Some("inconsistent")=>"The information I have conflicts, so I cannot establish a single answer.",
  Some("conditional")=>"The available information supports this only conditionally; I cannot independently establish it.",
  _=>return,
 };
 s.responses.push(json!({"text":text,"state":"unresolved","verifiedEpistemicStatus":s.answers["status"],"furtherInvestigationPreserved":true}));
}

#[path="dialogue/scenario_reasoning.rs"] mod scenario_reasoning;
#[path="dialogue/world_comparison_surface.rs"] mod world_comparison_surface;
pub(super) fn scenario_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{scenario_reasoning::begin(s,grant,cancel)}
pub(super) fn scenario_complete(s:&mut Interaction,result:&Value,canonical:&Value,grant:&Value,cancel:&AtomicBool)->Result<Option<String>,String>{scenario_reasoning::complete(s,result,canonical,grant,cancel)}

#[path="dialogue/pattern_discovery.rs"] mod pattern_discovery;
pub(super) fn pattern_first(s:&mut Interaction)->Result<bool,String>{pattern_discovery::begin(s)}
pub(super) fn pattern_finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{pattern_discovery::finish(s,grant,cancel)}

#[path="dialogue/discourse_dependencies.rs"] mod discourse_dependencies;
pub(super) fn discourse_roots(s:&Interaction)->BTreeSet<String>{let mut roots=discourse_dependencies::roots(s);roots.extend(elliptical_context::roots(s));roots.extend(elliptical_context::learned_transition_roots(s));roots.extend(composed_scope::declared_rule_roots(s));roots.extend(super::document_question_dialogue::scenario_roots(s));roots.extend(super::document_question_dialogue::retained_clause_roots(s));roots.extend(source_revision_discourse::roots(s));roots.extend(role_equivalence_learning::transfer_cursor_roots(s));roots.extend(conditional_goal::roots(s));roots.extend(scoped_predication::native_surface_order_roots(s));roots.extend(structural_analogy::roots(s));roots.extend(source_lexeme_context::roots(s));roots.extend(existential_context::roots(s));roots.extend(concept_context::roots(s));roots.extend(interlingual_class::supersession_roots(s));roots.extend(modal_context::roots(s));roots.extend(pragmatic_roots(s));roots.extend(concept_induction::roots(s));roots.extend(evidence_dialogue::roots(s));roots.extend(goal_deliberation::roots(s));roots.extend(cross_context_correction::roots(s));roots.extend(task_continuity::roots(s));roots.extend(author_adaptation::roots(s));roots.extend(long_form_synthesis::roots(s));roots.extend(general_hypothesis::roots(s));roots.extend(portfolio_deliberation::roots(s));roots.extend(conversation_graph::roots(s));roots.extend(foreign_roles::pending_reference_roots(s));roots.extend(foreign_roles::event_roots(s));roots.extend(foreign_roles::event_continuation_roots(s));roots.extend(intent_context::source_roots(s));roots.extend(event_reasoning::roots(s));roots}

#[path="dialogue/pattern_feedback.rs"] mod pattern_feedback;
#[path="dialogue/event_reasoning.rs"] mod event_reasoning;
#[path="dialogue/original_scope_coverage.rs"] mod original_scope_coverage;
pub(super) fn source_event_from_cached_request_contract(s:&mut Interaction,plan:&Value,grant:&Value,cancel:&AtomicBool)->Result<Option<(Value,String)>,String>{event_reasoning::from_cached_request_contract(s,plan,grant,cancel)}
pub(super) fn source_event_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{event_reasoning::begin(s,grant,cancel)}
pub(super) fn source_event_perspective_query(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{event_reasoning::perspective_query(s,grant,cancel)}
pub(super) fn source_event_finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{event_reasoning::finish(s,grant,cancel)}
pub(super) fn validated_source_event_result(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{event_reasoning::validated_result(s,grant,cancel)}
pub(super) fn source_event_reply(s:&Interaction)->Option<String>{event_reasoning::reply(s)}
pub(super) fn source_event_observe(s:&mut Interaction){event_reasoning::observe(s);foreign_roles::observe_event(s);foreign_roles::event_continuation_observe(s)}
#[path="dialogue/turn_synthesis.rs"] mod turn_synthesis;
#[path="dialogue/contextual_exchange.rs"] mod contextual_exchange;
pub(super) fn conceptual_turn(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{turn_synthesis::conceptual(s,grant,cancel)}
pub(super) fn turn_synthesis_observe(s:&mut Interaction,grant:&Value,budget:u64,cancel:&AtomicBool){if let Err(detail)=turn_synthesis::finalize(s,grant,budget,cancel){if s.answers.is_object(){s.answers["sourceConversationalTurnPlanError"]=json!({"detail":detail,"ordinaryAnswerPreserved":true});}}}
pub(super) fn turn_synthesis_delivery(s:&Interaction)->Option<String>{turn_synthesis::delivery(s)}
#[path="dialogue/intent_context.rs"] mod intent_context;
pub(super) fn project_intent_projection(v:Option<&Value>)->Result<Value,String>{intent_context::project_projection(v)}
pub(super) fn project_intent_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{intent_context::project_first(s,grant,cancel)}
pub(super) fn context_resume_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{intent_context::resume(s,grant,cancel)}
pub(super) fn document_context_resume_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{intent_context::resume_document_reference(s,grant,cancel)}
pub(super) fn context_resume_choose(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{intent_context::choose_resume(s,grant,cancel)}
pub(super) fn intent_context_choose(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{intent_context::choose_review(s,grant,cancel)}
pub(super) fn intent_context_review(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{intent_context::review(s,grant,cancel)}
pub(super) fn intent_context_observe(s:&mut Interaction,grant:&Value,budget:u64,cancel:&AtomicBool){if let Err(detail)=intent_context::observe(s,grant,budget,cancel){if s.answers.is_object(){s.answers["sharedIntentContextError"]=json!({"detail":detail,"ordinaryAnswerPreserved":true});}}}
#[path="dialogue/multilingual_references.rs"] mod multilingual_references;
#[path="dialogue/conversation_graph.rs"] mod conversation_graph;
#[path="dialogue/discourse_proposition_context.rs"] mod discourse_proposition_context;
#[path="dialogue/source_semantic_identity.rs"] mod source_semantic_identity;
#[path="dialogue/semantic_context.rs"] mod semantic_context;
pub(super) fn native_working_context_scope()->impl Drop{semantic_context::request_scope()}
#[path="dialogue/composed_scope.rs"] mod composed_scope;
pub(super) fn composed_scope_advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{composed_scope::advance(s,grant,cancel)}
pub(super) fn validated_conditional_binding_result(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{composed_scope::validated_binding_result(s,grant,c)}
pub(super) fn composed_scope_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{composed_scope::begin(s,grant,cancel)}
pub(super) fn declared_conditional_query_bridge(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{composed_scope::declared_conditional_query_bridge(s,grant,cancel)}
#[path="dialogue/discourse_hypothetical.rs"] mod discourse_hypothetical;
pub(super) fn proposition_context_choose(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{discourse_proposition_context::choose(s,grant,cancel)}
pub(super) fn contextual_proposition_group_available(s:&Interaction,group:&Value)->bool{let index=semantic_context::reference_propositions(s);group["actualOriginalSource"].as_str().is_some_and(|source|index.iter_source_groups(source).any(|g|g==group))}
pub(super) fn comparison_context_source_group(s:&Interaction,source:&str,span:&Value,claim:&Value)->Option<Value>{semantic_context::reference_propositions(s).iter_source_groups(source).find(|group|&group["actualOriginalSourceSpan"]==span&&group["actualGroundedPropositions"].as_array().is_some_and(|v|v.contains(claim))).cloned()}
pub(super) fn advance_source_revision_impact(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{source_revision_discourse::advance_impact(s,grant,c)}
/// The actual borrowed source slice locates its own occurrence even when
/// identical clause bytes appear elsewhere. Pointer addresses are never
/// retained or interpreted as meaning: validate the bounded UTF-8 bytes
/// and persist only the original source span. An independently allocated
/// copy requires a uniquely located original occurrence instead.
pub(super) fn retained_original_query_context_relevant(s:&Interaction,atoms:&[Atom])->bool{composed_scope::retained_original_query_context_relevant(s,atoms)}
pub(super) fn retained_original_query_proof_context_pin(s:&Interaction)->Result<String,String>{discourse_purpose::proof_context_pin(s)}
pub(super) fn retained_original_query_rule_scope_pin(s:&Interaction)->Result<String,String>{composed_scope::declared_rule_scope_pin(s)}
pub(super) fn advance_retained_original_query_context(s:&Interaction,atoms:&[Atom],act:&str,excluded:Option<&Value>,checkpoint:Option<&Value>,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{composed_scope::advance_retained_original_query_context(s,atoms,act,excluded,checkpoint,grant,c)}
pub(super) fn original_semantic_signature(meaning:&Value)->Value{source_semantic_identity::signature(meaning)}
pub(super) fn coalesce_original_semantic_readings(rows:&mut Vec<Value>){source_semantic_identity::coalesce_readings(rows)}
pub(super) fn exact_source_slice_offset(s:&Interaction,text:&str)->Option<u64>{
 if text.is_empty(){return None;}if text==s.text{return Some(0);}
 let start=(text.as_ptr()as usize).checked_sub(s.text.as_ptr()as usize);
 if let Some(a)=start{if let Some(b)=a.checked_add(text.len()){if s.text.get(a..b)==Some(text){return u64::try_from(a).ok();}}}
 let mut hits=s.text.match_indices(text);let start=hits.next()?.0;if hits.next().is_some(){None}else{u64::try_from(start).ok()}
}
pub(super) fn group_original_pragmatic_demands(s:&Interaction,rows:&[Value])->Option<Vec<Value>>{intent_context::group_original_pragmatic_demands(s,rows)}
pub(super) fn validate_current_pragmatic_review(s:&Interaction,delivered:&str,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{intent_context::validate_current_pragmatic_review(s,delivered,grant,c)}
pub(super) fn advance_contextual_proof(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{discourse_proposition_context::advance_contextual_proof(s,grant,cancel)}
pub(super) fn advance_context_contrast(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{discourse_proposition_context::advance_contrast(s,grant,c)}
pub(super) fn validated_reported_endpoint(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{discourse_proposition_context::validated_reported_endpoint(s,grant,c)}
pub(super) fn proposition_context_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{discourse_proposition_context::begin(s,grant,cancel)}
pub(super) fn conversation_graph_reply(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<String>,String>{conversation_graph::reply(s,grant,cancel)}
pub(super) fn conversation_graph_choose(s:&mut Interaction)->Result<bool,String>{conversation_graph::choose(s)}
pub(super) fn conversation_graph_foreign_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{conversation_graph::begin_foreign(s,grant,cancel)}
pub(super) fn conversation_graph_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{conversation_graph::begin(s,grant,cancel)}
pub(super) fn observe_own_objective_process(s:&mut Interaction,outcome:&Value)->Result<Option<Value>,String>{conversation_graph::observe_own_process(s,outcome)}
pub(super) fn retained_own_objective_processes(s:&Interaction)->Vec<Value>{conversation_graph::own_process_records(s)}
pub(super) fn own_capability_boundary(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<(Value,u64),String>{conversation_graph::own_capability_boundary(s,grant,c)}
pub(super) fn own_capability_boundary_with_current(s:&Interaction,report:&Value,grant:&Value,c:&AtomicBool)->Result<(Value,u64),String>{conversation_graph::own_capability_boundary_with_current(s,report,grant,c)}
pub(super) fn conversation_graph_observe(s:&mut Interaction){if let Err(detail)=conversation_graph::observe(s){if s.answers.is_object(){s.answers["conversationIntentObservationError"]=json!({"detail":detail,"ordinaryAnswerPreserved":true});}}}
#[path="dialogue/portfolio_deliberation.rs"] mod portfolio_deliberation;
pub(super) fn portfolio_observe(s:&mut Interaction,grant:&Value,budget:u64,cancel:&AtomicBool){if let Err(detail)=portfolio_deliberation::observe(s,grant,budget,cancel){if s.answers.is_object(){s.answers["portfolioDeliberationError"]=json!({"detail":detail,"ordinaryAnswerPreserved":true});}}}
#[path="dialogue/general_hypothesis.rs"] mod general_hypothesis;
pub(super) fn general_hypothesis_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{general_hypothesis::begin(s,grant,cancel)}
pub(super) fn general_hypothesis_finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{general_hypothesis::finish(s,grant,cancel)}
pub(super) fn general_hypothesis_observe(s:&mut Interaction,grant:&Value,budget:u64,cancel:&AtomicBool){let observation_budget=if s.meaning["act"]=="assert"{budget}else{0};if let Err(detail)=general_hypothesis::observe(s,grant,observation_budget,cancel).and_then(|_|general_hypothesis::task_suggestions(s,grant,budget.saturating_sub(observation_budget),cancel)){if s.answers.is_object(){s.answers["generalHypothesisObservationError"]=json!({"detail":detail,"ordinaryAnswerPreserved":true});}}}
pub(super) fn pattern_feedback(s:&mut Interaction,budget:usize,cancel:&AtomicBool){
 if let Err(detail)=pattern_feedback::observe(s,budget,cancel){if s.answers.is_object(){s.answers["patternLearningFeedbackError"]=json!({"detail":detail,"ordinaryAnswerPreserved":true});}}
}

#[path="dialogue/interaction_sequence.rs"] mod interaction_sequence;
#[path="dialogue/discourse_plan.rs"] mod discourse_plan;
pub(super) fn planned_sequence_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{interaction_sequence::begin_planned(s,grant,cancel)}
pub(super) fn sequence_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{interaction_sequence::begin(s,grant,cancel)}
pub(super) fn sequence_advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{interaction_sequence::advance(s,grant,cancel)}

#[path="dialogue/role_equivalence_learning.rs"] mod role_equivalence_learning;
pub(super) fn frontier_foreign_original_reading(s:&Interaction,text:&str,language:&str,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{foreign_roles::read(s,text,language,grant,c)}
pub(super) fn retained_source_query_mapping_live(s:&Interaction,row:&Value)->bool{role_equivalence_learning::retained_query_mapping_live(s,row)}
pub(super) fn frontier_confirmed_read_mapping_live(s:&Interaction,original:&Atom,target:&Atom,sense:&str,path:&Value)->Result<bool,String>{role_equivalence_learning::frontier_mapping_live(s,original,target,sense,path)}
pub(super) fn frontier_confirmed_read_mapping(s:&Interaction,atom:&Atom,certificate:&Value,role_source:&Value,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{role_equivalence_learning::frontier_read_mapping(s,atom,certificate,role_source,grant,c)}

pub(super) fn role_equivalence_teach(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{role_equivalence_learning::teach(s,grant,cancel)}
pub(super) fn role_equivalence_apply(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{role_equivalence_learning::apply(s,grant,cancel)}
pub(super) fn role_transfer_choose(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{role_equivalence_learning::choose_transfer(s,grant,cancel)}
pub(super) fn role_equivalence_roots(s:&Interaction)->BTreeSet<String>{role_equivalence_learning::roots(s)}
pub(super) fn synchronize_role_projections(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{role_equivalence_learning::synchronize_projections(s,grant,cancel)}
pub(super) fn clear_role_transfer_cursors(s:&mut Interaction){role_equivalence_learning::clear_transfer_cursors(s);}

#[path="dialogue/foreign_roles.rs"] mod foreign_roles;
pub(super) fn foreign_reference_choose(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{foreign_roles::choose_reference(s,grant,cancel)}
pub(super) fn original_grammar_permitted(s:&Interaction,language:&str)->bool{automatic_language::original_grammar_permitted(s,language)}
pub(super) fn foreign_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{foreign_roles::begin(s,grant,cancel)}
pub(super) fn foreign_reply(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<String>,String>{foreign_roles::reply(s,grant,cancel)}
pub(super) fn role_equivalence_reply(s:&Interaction)->Option<String>{role_equivalence_learning::reply(s)}

#[path="dialogue/taxonomy_learning.rs"] mod taxonomy_learning;
pub(super) fn taxonomy_prepare(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{taxonomy_learning::prepare(s,grant,cancel)}

#[path="dialogue/pattern_refinement.rs"] mod pattern_refinement;

#[path="dialogue/evidence_dialogue.rs"] mod evidence_dialogue;
pub(super) fn evidence_inquiry_needed(s:&Interaction)->bool{evidence_dialogue::should_investigate(s)}
pub(super) fn evidence_inquiry_complete(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{evidence_dialogue::complete(s,grant,cancel)}
pub(super) fn shared_information_observation_plan(s:&Interaction,rows:&Value)->Result<Option<Value>,String>{evidence_dialogue::shared_information_plan(s,rows)}
pub(super) fn evidence_inquiry_feedback(s:&mut Interaction,grant:&Value,budget:usize,cancel:&AtomicBool){if let Err(detail)=evidence_dialogue::observe(s,grant,budget,cancel){if s.answers.is_object(){s.answers["conversationalEvidenceFeedbackError"]=json!({"detail":detail,"ordinaryAnswerPreserved":true});}}}

#[path="dialogue/parallel_dialogue.rs"] mod parallel_dialogue;
pub(super) fn parallel_lexical_translation(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{parallel_dialogue::translation_candidate(s,grant,cancel)}

#[path="dialogue/concept_induction.rs"] mod concept_induction;
pub(super) fn concept_induction_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{concept_induction::begin(s,grant,cancel)}
pub(super) fn concept_induction_predict(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{concept_induction::predict(s,grant,cancel)}
pub(super) fn concept_induction_finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{concept_induction::finish(s,grant,cancel)}

pub(super) fn concept_induction_feedback(s:&mut Interaction,budget:usize,cancel:&AtomicBool){if let Err(detail)=concept_induction::observe(s,budget,cancel){if s.answers.is_object(){s.answers["nativeConceptFeedbackError"]=json!({"detail":detail,"ordinaryAnswerPreserved":true});}}}

#[path="dialogue/pragmatic_dialogue.rs"] mod pragmatic_dialogue;
#[path="dialogue/pragmatic_frame.rs"] mod pragmatic_frame;
#[path="dialogue/pragmatic_continuity.rs"] mod pragmatic_continuity;
pub(super) fn pragmatic_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{pragmatic_dialogue::begin(s,grant,cancel)}
pub(super) fn pragmatic_finalize(s:&mut Interaction,grant:&Value,cancel:&AtomicBool){if let Err(detail)=pragmatic_dialogue::finalize(s,grant,cancel){if s.answers.is_object(){s.answers["nativePragmaticPlanError"]=json!({"detail":detail,"ordinaryAnswerPreserved":true});}}}
pub(super) fn pragmatic_retained(s:&Interaction,removed:&BTreeSet<String>)->Value{pragmatic_dialogue::retained_after_retraction(s,removed)}
pub(super) fn pragmatic_roots(s:&Interaction)->BTreeSet<String>{pragmatic_dialogue::roots(s)}
pub(super) fn pragmatic_prefers_brief(s:&Interaction)->bool{pragmatic_dialogue::prefers_brief(s)}
pub(super) fn pragmatic_speech_preferences(s:&Interaction)->Value{pragmatic_dialogue::speech_preferences(s)}
/// Actual admitted original live question receipts; a different foreground
/// lease or expired context cannot become an autonomous inquiry target.
pub(super) fn live_question_receipts(s:&Interaction)->Vec<Value>{
 if !s.source.starts_with("transient:")||s.evidence.source_packet_lease().is_none(){return vec![];}
 conversation_graph::entries(s).into_iter().filter(|r|r["actualAdmittedAct"]=="query"&&r["originalSource"].as_str().is_some_and(|root|root!=s.source&&root.starts_with("transient:")&&conversation_graph::live_row_current(s,r))).collect()
}

#[path="dialogue/judgment_dialogue.rs"] mod judgment_dialogue;
pub(super) fn retain_priority_question(s:&Interaction,d:&mut Value){judgment_dialogue::retain_priority(s,d)}
pub(super) fn judgment_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{judgment_dialogue::begin(s,grant,cancel)}
pub(super) fn judgment_finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{judgment_dialogue::finish(s,grant,cancel)}

/// Preserve independent acquired reasoning records across unrelated source
/// deletion, while removing dependent definitions/investigations/feedback.
pub(super) fn learned_reasoning_retained(s:&Interaction,removed:&BTreeSet<String>)->Value{let mut out=json!({"pendingNativeContextTemplateChoice":elliptical_context::surviving(s,removed),"sourceQualifiedContextualTransitionExperience":elliptical_context::learned_transition_surviving(s,removed),"sourceComposedConditionalDeclarations":composed_scope::surviving_declared_rules(s,removed),"sourceDocumentScenarioContext":super::document_question_dialogue::scenario_surviving(s,removed),"sourceDocumentCounterfactualContinuity":super::document_question_dialogue::counterfactual_surviving(s,removed),"sourceRetainedClauseInterpretations":super::document_question_dialogue::retained_clause_surviving(s,removed),"sourceVariableFactMemory":variable_fact_memory::surviving(s,removed),"sourceQualifiedRelationalTransferMemory":super::project_relational_knowledge_dialogue::surviving(s,removed),"sourceRoleDiscourse":role_discourse::surviving(s,removed),"sourceModalIntentGraph":modal_context::surviving(s,removed),"sourceConceptConversation":concept_context::surviving(s,removed),"sourceClassRuleSupersessions":interlingual_class::retained_supersessions(s,removed),"sourceExistentialScopes":existential_context::surviving(s,removed),"sourceOwnerLexemes":source_lexeme_context::surviving(s,removed),"sourceStructuralAnalogyFocus":structural_analogy::surviving(s,removed),"sourceKnowledgeRevisionDiscourse":source_revision_discourse::surviving(s,removed),"sourceConditionalGoalContext":conditional_goal::surviving(s,removed),"sourceLiveConditionalGoalContext":conditional_goal::surviving_live(s,removed),"nativeCanonicalSurfaceOrderSolutions":scoped_predication::surviving_native_surface_orders(s,removed),"pendingNativeScopedCorrectionChoice":scoped_predication::surviving_scoped_choice(s,removed)});let concepts=concept_induction::retained_after_retraction(s,removed);if concepts.is_object(){out["nativeConceptHypotheses"]=concepts;}let evolution=concept_induction::evolution_retained(s,removed);if evolution.is_object(){out["sourceNativeConceptEvolution"]=evolution;}let evidence=evidence_dialogue::retained_after_retraction(s,removed);if evidence.is_object(){out["activeSourceInvestigation"]=evidence;}out["sourceSemanticTaskContinuity"]=task_continuity::surviving(s,removed);out["sourceLongFormSyntheses"]=long_form_synthesis::surviving(s,removed);out["sourceGeneralHypotheses"]=general_hypothesis::surviving(s,removed);out["sourceDeliberationPortfolios"]=portfolio_deliberation::surviving(s,removed);out["pendingMultilingualReferenceChoice"]=foreign_roles::surviving_reference(s,removed);let events=foreign_roles::event_surviving(s,removed);out["nativeMultilingualSourceEventFrames"]=events["records"].clone();out["pendingMultilingualSourceEvent"]=events["pending"].clone();out["pendingMultilingualEventContinuation"]=foreign_roles::event_continuation_surviving(s,removed);out["sourceSharedIntentContext"]=intent_context::surviving(s,removed);out["sourceLiveSharedIntentLifecycle"]=intent_context::surviving_live_lifecycle(s,removed);out["sourceEventConversationFocus"]=event_reasoning::surviving(s,removed);out["pendingSharedIntentReview"]=intent_context::surviving_review(s,removed);out["pendingSharedContextContinuation"]=intent_context::surviving_resume(s,removed);out["pendingSourceIntentPropositionalAlignment"]=intent_context::surviving_propositional_alignment(s,removed);let conversations=conversation_graph::surviving(s,removed);if let Some(fields)=conversations.as_object(){for(k,v)in fields{out[k]=v.clone();}}let author=author_adaptation::surviving(s,removed);if let Some(fields)=author.as_object(){for(k,v)in fields{out[k]=v.clone();}}let mapping=role_equivalence_learning::retained_after_retraction(s,removed);if mapping.is_object(){out["roleEquivalenceLearning"]=mapping;}let deliberation=goal_deliberation::retained_after_retraction(s,removed);if let Some(fields)=deliberation.as_object(){for(k,v)in fields{out[k]=v.clone();}}out}

#[path="dialogue/narrative_dialogue.rs"] mod narrative_dialogue;
pub(super) fn narrative_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{narrative_dialogue::begin(s,grant,cancel)}

#[path="dialogue/goal_deliberation.rs"] mod goal_deliberation;
#[path="dialogue/task_continuity.rs"] mod task_continuity;
#[path="dialogue/author_adaptation.rs"] mod author_adaptation;
pub(super) fn author_visual_nominal_orders(s:&Interaction,features:&[String])->Value{author_adaptation::nominal_orders(s,features)}
pub(super) fn author_adaptation_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{author_adaptation::begin(s,grant,cancel)}
pub(super) fn author_adaptation_observe(s:&mut Interaction){if let Err(detail)=author_adaptation::observe_product(s).and_then(|_|author_adaptation::attach_task_context(s)){if s.answers.is_object(){s.answers["authorDecisionObservationError"]=json!({"detail":detail,"ordinaryAnswerPreserved":true});}}}
pub(super) fn task_continuity_observe(s:&mut Interaction,grant:&Value,budget:u64,cancel:&AtomicBool){if let Err(detail)=task_continuity::observe(s,grant,budget,cancel){if s.answers.is_object(){s.answers["semanticTaskContinuityError"]=json!({"detail":detail,"ordinaryAnswerPreserved":true});}}}
#[path="dialogue/cross_context_correction.rs"] mod cross_context_correction;
/// Shared original whole-nominal alignment for source field/property
/// consumers. Structural agreement remains a lexical candidate, not an
/// authorization or physical referent identity.
pub(super) fn measured_source_nominal_alignment(source_language:&str,target_language:&str,source:&str,target:&str,inter:&mut control_language_structure::interlingual_bank::Bank,english:&mut control_language_structure::lexical_knowledge::Bank,work:&mut u64,cancel:&AtomicBool)->Result<Option<Value>,String>{cross_context_correction::nominal_equivalence_between_measured(source_language,target_language,source,target,inter,english,work,cancel)}
pub(super) fn exact_source_nominal_alignment_live(receipt:&Value,source:&str,target:&str,source_language:&str,target_language:&str)->bool{cross_context_correction::exact_nominal_alignment_receipt_live(receipt,source,target,source_language,target_language)}
pub(super) fn cross_context_correction_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{cross_context_correction::begin(s,grant,cancel)}
pub(super) fn scoped_correction_choice_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{scoped_predication::scoped_correction_choice_first(s,grant,cancel)}
pub(super) fn advance_cross_context_correction(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{cross_context_correction::advance(s,grant,cancel)}
/// Resolve an original retained goal-component byte span against the
/// actual owner utterance, not the current reference text.
pub(super) fn exact_retained_owner_source_pin(s:&Interaction,pin:&semantic::meaning_graph::SourcePin)->bool{
 let (Some(sha),Some([lo,hi]))=(pin.sha256.as_deref(),pin.original_byte_span)else{return false;};
 if !registered_utterance(&pin.root)||pin.modality!=semantic::meaning_graph::Modality::OwnerUtterance{return false;}
 let matches=|raw:&str,offset:u64|{let end=offset.saturating_add(raw.len()as u64);lo>=offset&&hi<=end&&sha==asterion_store::persistence::hash(raw.as_bytes())};
 if pin.root==s.source&&matches(&s.text,s.source_text_origin_offset){return true;}
 conversation_graph::entries(s).iter().any(|r|r["originalSource"]==pin.root&&r["originalText"].as_str().zip(r["originalUtteranceByteSpan"][0].as_u64()).is_some_and(|(raw,offset)|matches(raw,offset)))
}
pub(super) fn original_goal_component_source(s:&Interaction,row:&Value)->Option<(String,String,String,[u64;2])>{
 let source=row["source"].as_str().filter(|v|super::meaning_context::contextual_owner_source(s,v)&&!s.evidence.current_scope_revoked_roots().contains(*v))?;let text=row["text"].as_str()?;let span=decode::<[u64;2]>(&row["originalSourceByteSpan"],"original goal component byte span").ok()?;
 let matches=|raw:&str,origin:u64|span[0].checked_sub(origin).zip(span[1].checked_sub(origin)).is_some_and(|(a,b)|raw.get(a as usize..b as usize)==Some(text));
 if source==s.source&&matches(&s.text,s.source_text_origin_offset){return Some((source.into(),s.text.clone(),s.language.clone(),span));}
 for e in conversation_graph::entries(s){if e["originalSource"]!=source||!registered_utterance(source)&&!conversation_graph::live_row_current(s,&e){continue;}let Some(raw)=e["originalText"].as_str()else{continue;};let Some(offset)=e["originalUtteranceByteSpan"][0].as_u64()else{continue;};if (registered_utterance(source)||e["actualOriginalTextSha256"]==asterion_store::persistence::hash(raw.as_bytes()))&&matches(raw,offset){return Some((source.into(),raw.into(),e["originalLanguage"].as_str().unwrap_or("auto").into(),span));}}
 None
}
pub(super) fn goal_deliberation_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{goal_deliberation::begin(s,grant,cancel)}
pub(super) fn live_goal_projection(s:&Interaction)->Vec<Value>{goal_deliberation::live_goal_projection(s)}
pub(super) fn live_conditional_goal_projection(s:&Interaction)->Vec<Value>{conditional_goal::live_projection(s)}
pub(super) fn verified_deliberated_goal_constraint_scope(s:&Interaction,m:&Value)->Result<Option<Value>,String>{goal_deliberation::verified_goal_constraint_scope(s,m)}
pub(super) fn live_intent_lifecycle_blocked(s:&Interaction,kind:&str,id:&str,source:&str,text_sha:Option<&str>)->bool{intent_context::live_intent_lifecycle_blocked(s,kind,id,source,text_sha)}
pub(super) fn live_intent_lifecycle_status(s:&Interaction,kind:&str,id:&str,source:&str,text_sha:Option<&str>)->String{intent_context::live_intent_lifecycle_status(s,kind,id,source,text_sha)}
/// Exact independently retained same-lease owner occurrences may be live
/// references even when their original semantic meaning remains unresolved.
/// No fact or effect authority is established by this source identity set.
pub(super) fn exact_adjacent_prior_source(s:&Interaction,source:&str)->bool{
 if source==s.source||conversation_graph::retained_source_order(s).into_iter().find(|r|r!=&s.source).as_deref()!=Some(source){return false;}let live=super::meaning_context::ephemeral_elysium_context(s).is_some();let revoked=s.evidence.current_scope_revoked_roots();if revoked.contains(source){return false;}
 conversation_graph::validated_entries(s).any(|r|r["originalSource"]==source&&r["actualOriginalProjectIdentity"]==json!(super::meaning_context::project_identity(s))&&r["originalText"].as_str().is_some_and(|text|r["actualOriginalTextSha256"]==asterion_store::persistence::hash(text.as_bytes()))&&if live{conversation_graph::live_row_current(s,r)}else{registered_utterance(source)})
}
pub(super) fn live_context_source_roots(s:&Interaction)->BTreeSet<String>{if super::meaning_context::ephemeral_elysium_context(s).is_none(){return BTreeSet::new();}let revoked=s.evidence.current_scope_revoked_roots();conversation_graph::entries(s).into_iter().filter(|r|conversation_graph::live_row_current(s,r)).filter_map(|r|r["originalSource"].as_str().filter(|v|super::meaning_context::contextual_owner_source(s,v)&&!revoked.contains(*v)).map(str::to_owned)).collect()}
pub(super) fn live_inquiry_episode_lifecycle_blocked(s:&Interaction,source:&str,span:&Value,atoms:&Value)->bool{intent_context::live_inquiry_episode_lifecycle_blocked(s,source,span,atoms)}
pub(super) fn live_source_inquiry_projection(s:&Interaction)->Vec<Value>{discourse_purpose::live_contextual_inquiry_projection(s)}
pub(super) fn adopt_repaired_goal_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{goal_deliberation::adopt_repaired_semantic_goal(s,grant,cancel)}
pub(super) fn goal_deliberation_finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{goal_deliberation::finish(s,grant,cancel)}
pub(super) fn goal_agenda_observe(s:&mut Interaction,budget:u64,cancel:&AtomicBool){goal_deliberation::agenda_observe(s,budget,cancel)}

#[path="dialogue/compositional_response.rs"] mod compositional_response;
#[path="dialogue/semantic_response_plan.rs"] mod semantic_response_plan;
#[path="dialogue/proof_discourse_program.rs"] mod proof_discourse_program;
#[path="dialogue/meaning_response.rs"] mod meaning_response;
pub(super) fn verified_current_native_dialogue_delivery(s:&Interaction,answer:&str)->bool{meaning_response::verified_delivery(s,answer)&&composed_scope::verified_delivery(s,answer)&&long_form_synthesis::verified_delivery(s,answer)}
pub(super) fn verified_current_source_report_evidence(s:&Interaction,answer:&str)->bool{long_form_synthesis::verified_source_evidence(s,answer)}
#[path="dialogue/multilingual_discourse.rs"] mod multilingual_discourse;
pub(super) fn semantic_communication_finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if proof_discourse_program::begin(s,grant,cancel)?{return Ok(true);}
 if meaning_response::finish(s,grant,cancel)?{if s.phase=="done"&&s.meaning["act"]=="assert"{let _=assertion_discourse::begin(s,grant,cancel)?;}return Ok(true);}
 if assertion_discourse::begin(s,grant,cancel)?{return Ok(true);}
 semantic_response_plan::finish(s,grant,cancel)
}

#[path="dialogue/interlingual_dialogue.rs"] mod interlingual_dialogue;
pub(super) fn interlingual_source_query(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{interlingual_dialogue::query(s,grant,cancel)}
pub(super) fn interlingual_lexical_translation(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{interlingual_dialogue::translation(s,grant,cancel)}

#[path="dialogue/interlingual_class.rs"] mod interlingual_class;
#[path="dialogue/class_surface.rs"] mod class_surface;
pub(super) fn interlingual_class_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{if modal_context::predicative_foreign_first(s,grant,cancel)?{return Ok(true);}interlingual_class::begin(s,grant,cancel)}
pub(super) fn interlingual_taxonomy_prepare(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{interlingual_class::prepare(s,grant,cancel)}
pub(super) fn interlingual_class_reply(s:&Interaction)->Option<String>{interlingual_class::reply(s)}
pub(super) fn interlingual_class_conditional_query(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{interlingual_class::conditional_query(s,grant,cancel)}

#[path="dialogue/automatic_language.rs"] mod automatic_language;
#[path="dialogue/japanese_roles.rs"] mod japanese_roles;
pub(super) fn japanese_case_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{japanese_roles::begin(s,grant,cancel)}
pub(super) fn japanese_case_reply(s:&Interaction)->Option<String>{japanese_roles::reply(s)}

#[path="dialogue/contrastive_dialogue.rs"] mod contrastive_dialogue;
pub(super) fn contrastive_pending(s:&Interaction)->bool{contrastive_dialogue::pending(s)}

#[path="dialogue/discourse_question_agenda.rs"] mod discourse_question_agenda;
pub(super) fn prepare_question_agenda(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{discourse_question_agenda::prepare(s,grant,cancel)}
pub(super) fn carry_question_agenda(s:&Interaction,out:&mut Value){discourse_question_agenda::carry(s,out)}
pub(super) fn question_agenda_roots(s:&Interaction)->impl Iterator<Item=&str>{discourse_question_agenda::roots(s)}

#[path="dialogue/discourse_purpose.rs"] mod discourse_purpose;
pub(super) fn explanation_purpose_first(s:&mut Interaction)->Result<bool,String>{discourse_purpose::explanation_first(s)}
pub(super) fn conversation_purpose_observe(s:&mut Interaction,grant:&Value,budget:u64,cancel:&AtomicBool){if let Err(detail)=discourse_purpose::observe(s,grant,budget,cancel){if s.answers.is_object(){s.answers["conversationPurposeReviewError"]=json!({"detail":detail,"ordinaryAnswerPreserved":true});}}}
pub(super) fn retain_conversation_purposes(s:&Interaction,d:&mut Value){discourse_purpose::carry(s,d)}
pub(super) fn conversation_purpose_roots(s:&Interaction)->BTreeSet<String>{discourse_purpose::roots(s)}
pub(super) fn surviving_conversation_purposes(s:&Interaction,removed:&BTreeSet<String>,rules_removed:bool)->Value{discourse_purpose::surviving(s,removed,rules_removed)}

pub(super) fn scenario_language_candidates(s:&Interaction,grant:&Value)->Result<Vec<String>,String>{let mut candidates=automatic_language::candidates(s,grant)?.languages;if candidates.is_empty()&&matches!(s.language.as_str(),"en"|"auto"){candidates.push("en".into());}Ok(candidates)}

pub(super) fn scenario_latest_source(s:&Interaction)->Option<String>{conversation_graph::entries(s).first().and_then(|r|r["originalSource"].as_str()).map(str::to_owned)}
/// Same-project original source occurrences, independently sealed by the
/// common conversation graph. Transient occurrences remain lease-bound.
pub(super) fn scenario_retained_sources(s:&Interaction)->BTreeSet<String>{
 let project=json!(super::meaning_context::project_identity(s));
 conversation_graph::validated_entries(s).filter(|r|r["actualOriginalProjectIdentity"]==project&&r["originalText"].as_str().is_some_and(|text|r["actualOriginalTextSha256"]==asterion_store::persistence::hash(text.as_bytes())))
 .filter_map(|r|r["originalSource"].as_str().filter(|v|registered_utterance(v)||v.starts_with("transient:")&&conversation_graph::live_row_current(s,r))).map(str::to_owned).collect()
}
pub(super) fn scenario_explicit_revision_marker(s:&Interaction,language:&str,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 Ok(cross_context_correction::factorized_marker(s,language,grant,c)?.filter(|r|r["actualOriginalRevisionIntent"]==true&&r["actualExplicitCorrectionConcept"]==true))
}


pub(super) fn joint_foreign_source_rows(s:&Interaction,p:&control_language_structure::multilingual_pack::Pack,g:&Value,i:usize,ask:bool,c:&AtomicBool)->Vec<Value>{foreign_roles::factorized_source_rows(s,p,g,i,ask,c)}
pub(super) fn joint_description_candidates(descriptor:&Value,rows:&[(Atom,Value)],memory:u64,c:&AtomicBool)->Result<BTreeMap<String,Value>,String>{multilingual_references::evaluate_description(descriptor,rows,memory,Some(c))}
pub(super) fn joint_description_witnesses(binding:&Value)->Vec<Value>{multilingual_references::description_witnesses(binding)}
pub(super) fn joint_foreign_lexical_witness(language:&str,lemma:&str,part:&str,explicit:bool,evidence:&Value,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{automatic_language::lexical_witness(&automatic_language::Selection{languages:vec![language.into()],explicit,evidence:evidence.clone()},language,lemma,part,grant,c)}
pub(super) fn joint_foreign_reference_live(s:&Interaction,row:&Value)->bool{if row["participantDeixis"]==true{return row["sourceMorphology"]["sourceObservations"].as_u64().is_some_and(|n|n>0)&&row["sourceMorphology"]["sourceInventoryRevision"].is_string()&&row["actualSourceOccurrenceIdentity"].is_string();}referent_context::receipt_live(s,row.get("evidence").unwrap_or(row))}
pub(super) fn joint_correction_targets(s:&Interaction,a:&Atom,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{cross_context_correction::factorized_targets(s,a,grant,c)}
pub(super) fn joint_correction_automatic(row:&Value)->bool{cross_context_correction::factorized_target_automatic(row)}
pub(super) fn joint_revision_marker(s:&Interaction,language:&str,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{cross_context_correction::factorized_marker(s,language,grant,c)}

pub(super) fn foreign_factorized_first(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{if !registered_utterance(&s.source)||!s.meaning.is_null(){return Ok(false);}let sel=automatic_language::candidates(s,grant)?;super::open_dialogue::begin_foreign_joint_reference(s,&sel.languages,sel.explicit,&sel.evidence,grant,c)}
pub(super) fn joint_answer_surface(s:&Interaction,a:&Atom,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{if s.language=="en"{match surface_graph::realize_atom(s,a,grant,c){Ok(Some(v))=>Ok(Some(v)),Ok(None)=>Ok(sentence(s,&json!(a)).map(|text|json!({"text":text,"actualSourceProposition":a}))),Err(e)=>Err(e)}}else{surface_graph::realize_multilingual(s,a,grant,c)}}

pub(super) fn begin_unified_factorized_proof(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{proof_discourse_program::begin_factorized(s,grant,c)}
pub(super) fn stable_live_proof_prefix(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{proof_discourse_program::stable_live_prefix(s,grant,c)}
pub(super) fn advance_proof_discourse(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{if assertion_discourse::active(s){assertion_discourse::advance(s,grant,c)}else{proof_discourse_program::advance(s,grant,c)}}
pub(super) fn advance_source_morphological_realization(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{class_surface::advance(s,grant,c)}
pub(super) fn clear_proof_discourse(s:&mut Interaction){proof_discourse_program::clear(s);class_surface::clear(s);}
pub(super) fn resolve_original_pronoun_scoped(s:&Interaction,node:&Value,slot:usize,anchors:&Value)->Option<Result<Value,Value>>{role_discourse::resolve_original_occurrence_scoped(s,node,slot,anchors)}
pub(super) fn resolve_original_pronoun_scoped_cancelable(s:&Interaction,node:&Value,slot:usize,anchors:&Value,c:&AtomicBool)->Option<Result<Value,Value>>{role_discourse::resolve_original_occurrence_scoped_cancelable(s,node,slot,anchors,Some(c))}
pub(super) fn qualify_original_pronoun_clause_anchors(s:&Interaction,model:&control_language_structure::StructureModel,nodes:&[Value],target:u64,text:&str,anchors:&Value,memory:u64,c:&AtomicBool)->Value{referent_context::role_context::qualify(s,model,nodes,target,text,anchors,memory,Some(c))}
pub(super) fn mixed_source_language_candidates(s:&Interaction,grant:&Value)->Result<(Vec<String>,bool,Value),String>{let selected=automatic_language::candidates(s,grant)?;let mut langs=selected.languages;if !selected.explicit&&matches!(s.language.as_str(),"en"|"auto")&&(langs.is_empty()||selected.evidence["bestCandidate"]=="en"||selected.evidence["actualCompetingCurrentSourceLanguageProposals"].as_array().into_iter().flatten().any(|r|r["language"]=="en"))&&!langs.iter().any(|v|v=="en"){langs.push("en".into());}Ok((langs,selected.explicit,selected.evidence))}

pub(super) fn retain_mixed_operation_history(s:&mut Interaction){let mut delta=json!({});retain_history(s,&mut delta);if let Some(rows)=delta.as_object(){for(k,v)in rows{s.discourse[k]=v.clone();}}}

pub(super) fn joint_japanese_source_rows(s:&Interaction,g:&Value,i:usize,ask:bool,memory:u64)->Result<Vec<Value>,String>{japanese_roles::factorized_source_rows(s,g,i,ask,memory)}
pub(super) fn mixed_source_reference_candidate(s:&Interaction,language:&str,grant:&Value)->Result<bool,String>{
 let words=s.text.split(|c:char|!c.is_alphabetic()&&c!='\'').filter(|w|!w.is_empty()).map(str::to_lowercase).collect::<Vec<_>>();if language=="en"{return Ok(words.iter().any(|w|role_discourse::source_pronoun_profile_candidate(w)));}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if let Some(pack)=control_language_structure::multilingual_pack::get(language,memory)?{return Ok(words.iter().any(|w|pack.surface["pronounProfiles"].get(w.as_str()).and_then(Value::as_object).is_some_and(|r|r.keys().any(|k|k.starts_with("3:")))));}Ok(false)
}
pub(super) fn joint_source_local_correction_projections(s:&Interaction,original:&Atom,prior:&Atom,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{cross_context_correction::factorized_local_projections(s,original,prior,grant,c)}

pub(super) fn foreign_event_choose(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{foreign_roles::choose_event(s,grant,c)}
pub(super) fn foreign_event_reply(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<Option<String>,String>{foreign_roles::event_reply(s,grant,c)}
pub(super) fn foreign_event_response_first(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{foreign_roles::begin_event_response(s,grant,c)}
pub(super) fn advance_foreign_event_response(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{foreign_roles::advance_event_response(s,grant,c)}
pub(super) fn foreign_event_continuation_first(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{foreign_roles::event_continuation_begin(s,grant,c)}
pub(super) fn foreign_event_continuation_choose(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{foreign_roles::event_continuation_choose(s,grant,c)}
pub(super) fn foreign_event_continuation_reply(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<Option<String>,String>{foreign_roles::event_continuation_reply(s,grant,c)}

pub(super) fn compose_evaluated_scopes(s:&mut Interaction,rows:&[Value],grant:&Value,c:&AtomicBool)->Result<(String,Value),String>{interaction_sequence::compose_evaluated_scopes(s,rows,grant,c)}

/// Exact retained original inquiry record for source-dependent read-only
/// continuation admission. The semantic graph revalidates its own operands.
pub(super) fn prior_inquiry_for_continuation(s:&Interaction,id:&str)->Option<Value>{discourse_purpose::query_identity(s,id)}

/// Shared source-qualified quantifier logic; the ordinary standalone
/// interpreter and composed scopes consume the same native branch.
pub(super) fn quantified_role_context_relevant(s:&Interaction,readings:&Value)->bool{composed_scope::quantified_role_context_relevant(s,readings)}
pub(super) fn evaluate_contextual_quantifier_readings(s:&Interaction,readings:&Value,checkpoint:Option<&Value>,grant:&Value,c:&AtomicBool)->Result<Value,String>{composed_scope::evaluate_contextual_quantifier_readings(s,readings,checkpoint,grant,c)}

// The learned sequence reads the exact common retained conversation graph.
pub(super) fn native_mechanism_associations(s:&Interaction)->Value{conversation_graph::native_mechanism_associations(s)}
/// All native learned source contexts use the exact same model-bound
/// numerical representation validation and comparison as retained dialogue.
pub(super) fn exact_native_language_vector(row:&Value,text:&str,pin:&str)->Option<Vec<f64>>{conversation_graph::exact_learned_vector(row,text,pin)}
pub(super) fn native_language_association(current:&[f64],prior:&[f64])->Option<f64>{conversation_graph::learned_association(current,prior)}

pub(super) fn refresh_historical_native_context(s:&mut Interaction,pin:&str,memory:u64,work:u64,c:&AtomicBool)->Result<u64,String>{conversation_graph::refresh_historical_native_context(s,pin,memory,work,c)}
pub(super) fn native_dialogue_generation_packer(s:&Interaction)->impl Fn(u64,u64,bool)->Result<(String,Value),String>+'_ {conversation_graph::native_language_prefix_packer(s)}
pub(super) fn retain_exact_native_dialogue_reply(s:&mut Interaction,answer:&str)->Result<(),String>{conversation_graph::retain_native_prepared_reply(s,answer)}
