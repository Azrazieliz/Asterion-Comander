//! Continuous source-grounded native objective assessment. A desired goal
//! remains a goal, a route prerequisite remains a proposed condition, and
//! conditional source proof never becomes an asserted world fact. Actual
//! native goal atoms can nevertheless be jointly evaluated against current
//! reviewed multimodal source meaning instead of isolated lexical matches.
use super::*;
use super::source_native_presence_goal_continuity::{Candidate,Docs,SharedProofInventory,inventory,reference_valid};
use crate::cognition::semantic::{Atom,variable};
#[path="source_native_goal_evidence_context/inquiry_scene.rs"] mod inquiry_scene;
#[path="source_native_goal_evidence_context/observation_delta.rs"] mod observation_delta;
#[path="source_native_goal_evidence_context/conditional_applicability.rs"] mod conditional_applicability;
pub(in crate::cognition::workspace) fn conditional_knowledge_applicability(reading:&Value,guards:&[Value],targets:&[Value],relations:&[Value])->Option<Value>{conditional_applicability::knowledge(reading,guards,targets,relations)}
pub(in crate::cognition::workspace) fn describe_conditional_applicability(v:&Value,language:&str)->Option<String>{conditional_applicability::describe(v,language)}
const FIELD:&str="nativeSharedIntentSourceConditionalEvidence";
const SCHEMA:&str="asterion.control.native-shared-intent-source-conditional-evidence/1";
fn norm(v:&str)->String{v.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")}
fn intent_records(s:&Interaction)->Vec<Value>{
    let state=&s.discourse["sourceSharedIntentContext"];
    let active=strings(&state["currentIntentIdentities"]);
    let mut records=state["nodes"].as_array().into_iter().flatten().filter(|row|{
        if state["schema"]!="asterion.control.source-shared-intent-context/1"{return false;}
        if !matches!(row["kind"].as_str(),Some("goal"|"task"|"conditional-goal"))||
            row["schema"]!="asterion.control.source-shared-intent-context/1"||row["externalEffectsAuthorized"]!=false||
            row["originalSource"].as_str().is_none_or(|v|!registered_utterance(v))||
            row["identity"].as_str().is_none_or(str::is_empty){return false;}
        let mut body=(**row).clone();body.as_object_mut().map(|o|o.remove("digest"));
        digest("control.shared-intent-row",&body).ok().is_some_and(|pin|row["digest"]==pin)
    }).map(|row|json!({"kind":row["kind"],"identity":row["identity"],"originalSource":row["originalSource"],"originalText":row["originalText"],"originalTextSha256":row["originalTextSha256"],"conditions":row["conditions"],"actualOriginalGoalPurposeCoverage":row["actualOrigin"]["actualOriginalGoalPurposeCoverage"],"actualSourceGoalPurposeClarificationProposals":row["actualOrigin"]["actualSourceGoalPurposeClarificationProposals"],"actualOrigin":{"originalConditionalGoal":row["actualOrigin"]["originalConditionalGoal"]}})).collect::<Vec<_>>();
    // Live voice goals enter the same joint proof engine from the exact
    // lease-bound native agenda, not from a guessed lexical reference or
    // a fabricated durable intent node. Their component roots stay live.
    let live=super::dialogue::live_goal_projection(s);records.extend(live);records.extend(super::dialogue::live_conditional_goal_projection(s));
    records.sort_by_key(|r|(r["originalSource"]!=s.source,!r["identity"].as_str().is_some_and(|id|active.contains(id))));
    records
}
#[derive(Clone)]
struct Condition{atom:Atom,kind:String,identity:String}
fn conditions(row:&Value)->Vec<Condition>{
    if row["kind"]=="conditional-goal"{return conditional_applicability::conditions(&row["actualOrigin"]["originalConditionalGoal"]).unwrap_or_default();}
    row["conditions"].as_array().into_iter().flatten().filter_map(|r|{
        let atom:Atom=serde_json::from_value(r["atom"].clone()).ok()?;
        if atom.validate(false).is_err(){return None;}
        let kind=r["kind"].as_str()?.to_owned();
        if kind=="question-content"||kind=="explicit-hypothetical-assumption"||kind=="reported-modal-content"{return None;}
        Some(Condition{identity:hash(&json!([atom,kind])),atom,kind})
    }).collect()
}
fn valid_purpose_proof(proof:&Value)->bool{
 if proof["schema"]!="asterion.control.native-original-goal-purpose-coverage/1"||proof["actualPurposeCoverageMechanismRevision"]!="original-scope-token-gaps/2"||proof["externalEffectsAuthorized"]!=false{return false;}
 let mut body=proof.clone();let Some(pin)=body.as_object_mut().and_then(|v|v.remove("digest"))else{return false;};digest("control.native-original-owner-goal-purpose-coverage",&body).ok().is_some_and(|v|pin==v)
}
/// One unresolved *original* decision scope, not an invented alternative
/// or a generic statement of incapacity. Both direct goal discussion and
/// continuous source-grounded initiative use the same evidence-bound
/// prioritization; source quote is never claimed to be a translation.
pub(super) fn goal_purpose_refinement(proof:&Value,language:&str)->Option<(String,Value)>{
 if !valid_purpose_proof(proof)||proof["actualCompleteOriginalOwnerGoalPurposeCoverage"]==true{return None;}
 let gaps=proof["actualIndependentOriginalComponentCoverage"].as_array()?.iter().flat_map(|r|r["actualOrderedOriginalPurposeMeaningGaps"].as_array().into_iter().flatten().filter(move |g|g["actualOriginalGapSource"]==r["actualOriginalComponentSource"]&&g["actualGapMeaningNotInferred"]==true&&g["externalEffectsAuthorized"]==false));
 let gap=gaps.min_by_key(|g|(g["actualPotentialDecisionImpactRank"].as_u64().unwrap_or(u64::MAX),g["actualOriginalGapAbsoluteSpan"][0].as_u64().unwrap_or(u64::MAX)))?;
 let quoted=gap["actualOriginalGapExactText"].as_str().filter(|v|!v.trim().is_empty()&&v.chars().count()<=180)?;let kind=gap["actualOriginalGapKind"].as_str()?;
 let specific=match(language,kind){
  ("fr","competing-original-quantity-scope")=>format!("Le nombre ou la limite visé par « {quoted} » reste ambigu. Quel est le nombre ou la limite à respecter ?"),
  ("de","competing-original-quantity-scope")=>format!("Die mit „{quoted}“ gemeinte Anzahl oder Grenze ist mehrdeutig. Welche Anzahl oder Grenze gilt?"),
  ("ja","competing-original-quantity-scope")=>format!("「{quoted}」が示す数量または上限・下限は曖昧です。どの数量または範囲が条件ですか？"),
  (_,"competing-original-quantity-scope")=>format!("The intended count or bound in '{quoted}' remains ambiguous. What count or bound should apply?"),
  ("fr","original-inter-clause-relation")=>format!("Le lien voulu entre les conditions autour de « {quoted} » reste à établir."),
  ("de","original-inter-clause-relation")=>format!("Die beabsichtigte Beziehung zwischen den Bedingungen bei „{quoted}“ bleibt ungeklärt."),
  ("ja","original-inter-clause-relation")=>format!("「{quoted}」を含む条件間の関係はまだ確認できていません。"),
  (_,"original-inter-clause-relation")=>format!("The intended relationship between the conditions around '{quoted}' remains unresolved."),
  ("fr",_)=>format!("Je n’ai pas encore relié « {quoted} » à sa condition exacte dans l’objectif original."),
  ("de",_)=>format!("Ich habe „{quoted}“ noch nicht seiner genauen Bedingung im ursprünglichen Ziel zugeordnet."),
  ("ja",_)=>format!("元の目標の「{quoted}」がどの条件を表すかはまだ確認できていません。"),
  (_,_)=>format!("I have not yet grounded '{quoted}' in its exact condition within the original objective."),
 };
 let strategy=if kind=="competing-original-quantity-scope"{"resolve-competing-original-scope-by-owner-clarification"}else{"independently-reconsider-original-scope-with-retained-owner-context"};
 Some((specific,json!({"schema":"asterion.control.native-original-goal-purpose-refinement/1","actualOriginalGoalPurposeCoverageDigest":proof["digest"],"actualOriginalGoalIdentity":proof["actualOriginalGoalIdentity"],"actualOriginalGoalSource":proof["actualOriginalGoalSource"],"actualSelectedUnresolvedOriginalMeaningGap":gap,"actualNextMeaningResolutionStrategy":strategy,"actualOwnerChoiceNotAssumed":true,"actualOriginalQuoteLanguageNotReplaced":true,"actualGoalExecutionAuthorized":false,"externalEffectsAuthorized":false})))
}
fn condition_signature(row:&Value)->String{let represented=json!(conditions(row).iter().map(|c|json!([c.atom,c.kind,c.identity])).collect::<Vec<_>>());if row["kind"]=="conditional-goal"{return hash(&json!([represented,row["actualOrigin"]["originalConditionalGoal"]]));}let purpose=&row["actualOriginalGoalPurposeCoverage"];let clarifications=row["actualSourceGoalPurposeClarificationProposals"].as_array().into_iter().flatten().filter_map(|r|r["digest"].as_str()).collect::<BTreeSet<_>>();if purpose.is_object()||!clarifications.is_empty(){hash(&json!([represented,purpose,clarifications]))}else{hash(&represented)}}
fn required(c:&Condition)->bool{c.kind!="provisional-route-prerequisite"}
#[derive(Default)]
struct Names{
    witnesses:BTreeMap<(String,String,String),String>,
    proof_refs:BTreeMap<String,Vec<Value>>,
}
impl Names{
    fn new(scene:&Value,live:&Live,docs:&Docs,relevant:&BTreeSet<String>)->Self{
        let mut out=Self::default();
        for(id,o)in scene["occurrences"].as_object().into_iter().flatten(){
            if !relevant.contains(id){continue;}
            if o["sourceFacts"].as_array().is_none_or(|v|v.is_empty()||!v.iter().all(|r|reference_valid(live,r,docs))){continue;}
            for cue in o["sourceCues"].as_array().into_iter().flatten(){
                let Some(t)=cue["text"].as_str()else{continue;};
                if crate::cognition::workspace::visual_context_graph::source_identity_cue_can_name(o,cue)&&cue["sourceFacts"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|r|reference_valid(live,r,docs)))&&cue["authority"].as_str().is_some_and(|a|!a.contains("hypothesis")&&!a.contains("conditional")&&!a.contains("candidate")&&!a.contains("model")){
                    let label=norm(t);
                    let refs=cue["sourceFacts"].as_array().cloned().unwrap_or_default();
                    let key=hash(&json!([id,label,refs]));out.witnesses.insert((String::new(),id.clone(),label),key.clone());out.proof_refs.insert(key,refs);
                }
            }
        }
        let concepts=scene["conceptCandidates"].as_array().into_iter().flatten().filter_map(|c|c["id"].as_str().map(|id|(id,c))).collect::<BTreeMap<_,_>>();
        let mut class_targets=BTreeMap::<&str,Vec<(String,Vec<Value>)>>::new();
        for r in scene["actualSourceConditionedHigherOrderReasoning"]["actualNativeRoleConceptGrounding"]["actualNativeRoleConceptAlignments"].as_array().into_iter().flatten(){
            if r["conditionalNativeSceneClassSeedQualified"]!=true{continue;}
            if let(Some(id),Some(label))=(r["actualSourceRoleCandidateId"].as_str(),r["actualRetainedNativeRuleClass"].as_str()){
                let Some(refs)=r["actualIndependentOriginalStructuralContextFactReferences"].as_array().filter(|v|!v.is_empty()&&v.iter().all(|r|reference_valid(live,r,docs)))else{continue;};
                class_targets.entry(id).or_default().push((norm(label),refs.clone()));
            }
        }
        for world in scene["actualJointSceneInference"]["actualCompetingWholeSceneInterpretations"].as_array().into_iter().flatten(){
            let Some(wid)=world["conditionalSceneInterpretationId"].as_str()else{continue;};
            for r in world["actualRoleAssignments"].as_array().into_iter().flatten(){
                let(Some(id),Some(cid))=(r["actualSourceOccurrenceId"].as_str(),r["conditionalChosenSourceRoleCandidateId"].as_str())else{continue;};
                if !relevant.contains(id){continue;}
                let Some(c)=concepts.get(cid)else{continue;};
                if c["occurrence"]!=id||c["sourceFacts"].as_array().is_none_or(|v|v.is_empty()||!v.iter().all(|r|reference_valid(live,r,docs))){continue;}
                let Some(name)=c["phrase"].as_str()else{continue;};
                let base=c["sourceFacts"].as_array().cloned().unwrap_or_default();
                let mut candidates=vec![(norm(name),base.clone())];
                candidates.extend(class_targets.get(cid).into_iter().flatten().map(|(label,extra)|{let mut refs=base.clone();refs.extend(extra.iter().cloned());(label.clone(),refs)}));
                for(label,mut refs)in candidates{
                    refs.sort_by_key(hash);refs.dedup();
                    let key=hash(&json!([wid,id,cid,label,refs]));out.witnesses.insert((wid.into(),id.into(),label),key.clone());out.proof_refs.insert(key,refs);
                }
            }
        }
        out
    }
    fn matches(&self,id:&str,label:&str,world:&str)->Option<&String>{
        let n=norm(label);
        self.witnesses.get(&(String::new(),id.into(),n.clone())).or_else(||self.witnesses.get(&(world.into(),id.into(),n)))
    }
}
#[derive(Clone,Default)]
struct Binding{variables:BTreeMap<String,Value>,references:BTreeMap<String,Value>,role_witnesses:BTreeSet<String>}
#[derive(Clone,Default)]
struct Check{support:Vec<String>,oppose:Vec<String>,contested:bool}
impl Check{
    fn state(&self)->&'static str{
        match(!self.support.is_empty(),!self.oppose.is_empty()||self.contested){
            (true,true)=>"conditional-source-conflict",(true,false)=>"conditionally-source-supported",
            (false,true)=>"conditionally-source-opposed",_=>"source-evidence-unresolved"
        }
    }
}
#[derive(Clone,Default)]
struct State{binding:Binding,checks:Vec<Check>}
fn bind(mapping:&mut BTreeMap<String,Value>,name:&str,v:&Value)->bool{
    if let Some(old)=mapping.get(name){old==v}else{mapping.insert(name.into(),v.clone());true}
}
fn unify_value(scene:&Value,names:&Names,q:&Value,v:&Value,world:&str,predicate:&str,b:&mut Binding)->bool{
    if let Some(name)=variable(q){return bind(&mut b.variables,name,v);}
    if q==v{if let Some(id)=v.as_str().filter(|x|scene["occurrences"][*x].is_object()){return bind(&mut b.references,id,v);}return true;}
    if let(Some(a),Some(y))=(q.as_str(),v.as_str()){
        if scene["occurrences"][y].is_object(){if let Some(witness)=names.matches(y,a,world){if !bind(&mut b.references,a,v){return false;}b.role_witnesses.insert(witness.clone());return true;}}
        if predicate.starts_with("event_")&&a.starts_with("event:")&&y.starts_with("source-semantic-event:"){return bind(&mut b.references,a,v);}
        return false;
    }
    if let(Some(a),Some(y))=(q.as_array(),v.as_array()){return a.len()==y.len()&&a.iter().zip(y).all(|(x,y)|unify_value(scene,names,x,y,world,predicate,b));}
    if let(Some(a),Some(y))=(q.as_object(),v.as_object()){return a.len()==y.len()&&a.iter().all(|(k,x)|y.get(k).is_some_and(|y|unify_value(scene,names,x,y,world,predicate,b)));}
    false
}
fn binding_pin(b:&Binding)->String{hash(&json!([b.variables,b.references,b.role_witnesses]))}
fn witness_pin(c:&Candidate)->String{hash(&json!([c.witness,c.atom,c.world,c.roots]))}
fn compatible(scene:&Value,names:&Names,goal:&Atom,c:&Candidate,world:&str,b:&Binding)->Option<Binding>{
    if c.world.as_deref().is_some_and(|x|x!=world)||goal.predicate!=c.atom.predicate||goal.arguments.len()!=c.atom.arguments.len(){return None;}
    let mut b=b.clone();
    if goal.arguments.iter().zip(c.atom.arguments.iter()).all(|(x,y)|unify_value(scene,names,x,y,world,&goal.predicate,&mut b)){Some(b)}else{None}
}
/// Compose condition evidence under exact common variable and named-role
/// bindings in one retained source interpretation. Independent successful
/// checks of two different source entities cannot satisfy a conjunction.
fn analyze_world(scene:&Value,names:&Names,conditions:&[Condition],world:&str,inventory:&BTreeMap<(String,usize),Vec<Candidate>>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<State>,bool),String>{
    let mut states=vec![State::default()];let mut complete=true;
    for condition in conditions{
        stop(c)?;
        let choices=inventory.get(&(condition.atom.predicate.clone(),condition.atom.arguments.len())).map(Vec::as_slice).unwrap_or(&[]);
        let mut next=Vec::<State>::new();let mut bytes=0u64;
        for previous in &states{
            let mut matching=BTreeMap::<String,(Binding,Check)>::new();
            for candidate in choices{
                if *work==0{complete=false;break;}*work-=1;
                let Some(binding)=compatible(scene,names,&condition.atom,candidate,world,&previous.binding)else{continue;};
                let pin=binding_pin(&binding);
                let check=&mut matching.entry(pin).or_insert((binding,Check::default())).1;
                let id=witness_pin(candidate);
                let set=if condition.atom.negative==candidate.atom.negative{&mut check.support}else{&mut check.oppose};
                if !set.contains(&id){set.push(id);}
                check.contested|=candidate.contested;
            }
            if matching.is_empty(){let mut row=previous.clone();row.checks.push(Check::default());next.push(row);}
            else{
                for(_, (binding,check))in matching{
                    let mut row=previous.clone();row.binding=binding;row.checks.push(check);
                    let need=crate::cognition::engineering::resident_bytes(&json!([row.binding.variables,row.binding.references,row.binding.role_witnesses,row.checks.iter().map(|c|json!([c.support,c.oppose,c.contested])).collect::<Vec<_>>()]))?.saturating_mul(2);
                    if bytes.saturating_add(need)>memory{complete=false;continue;}
                    bytes+=need;next.push(row);
                }
            }
            if *work==0{complete=false;break;}
        }
        if next.is_empty(){complete=false;break;}
        states=next;
        if !complete&&*work==0{break;}
    }
    // A branch whose conditions have not all been considered is not a
    // complete answer, even when every evaluated subcondition holds.
    Ok((states,complete))
}
fn summarize(conditions:&[Condition],worlds:&[Value],complete:bool)->&'static str{
    if !complete{return "source-goal-assessment-incomplete";}
    let mut joint=false;let mut opposing=false;let mut support=false;
    for w in worlds{
        for state in w["actualCompatibleSourceBindingAssessments"].as_array().into_iter().flatten(){
            let checks=state["actualSourceGoalConditionAssessments"].as_array().map(Vec::as_slice).unwrap_or(&[]);
            if checks.len()!=conditions.len(){continue;}
            let relevant=checks.iter().zip(conditions).filter(|(_,c)|required(c)&&conditional_applicability::desired(c)).map(|(r,_)|r["actualSourceScopedConditionState"].as_str().unwrap_or("")).collect::<Vec<_>>();
            if !relevant.is_empty()&&relevant.iter().all(|x|*x=="conditionally-source-supported"){joint=true;}
            support|=relevant.iter().any(|x|*x=="conditionally-source-supported"||*x=="conditional-source-conflict");
            opposing|=relevant.iter().any(|x|*x=="conditionally-source-opposed"||*x=="conditional-source-conflict");
        }
    }
    if joint&&opposing{"competing-source-goal-interpretations"}
    else if joint{"joint-conditional-source-goal-support"}
    else if opposing&&support{"partial-and-opposing-conditional-source-goal-evidence"}
    else if opposing{"opposing-conditional-source-goal-evidence"}
    else if support{"partial-conditional-source-goal-evidence"}
    else{"source-goal-evidence-unresolved"}
}
fn retained(s:&Interaction,live:&Live,docs:&Docs)->Vec<Value>{
    let state=&s.discourse[FIELD];if state["schema"]!=SCHEMA||state["digest"]!=hash(&state["records"]){return vec![];}
    let intents=intent_records(s);
    state["records"].as_array().into_iter().flatten().filter(|r|intents.iter().any(|i|i["identity"]==r["actualNativeIntentIdentity"]&&i["originalSource"]==r["actualOriginalGoalSource"]&&i["originalTextSha256"]==r["actualOriginalIntentTextSha256"]&&condition_signature(i)==r["actualOriginalIntentConditionDigest"]&&(i["actualVolatileSourceGoalProjectionOnly"]==true)==(r["actualVolatileSourceGoalProjectionOnly"]==true))&&
        strings(&r["actualOriginalSourceRoots"]).iter().all(|root|r["actualOriginalGoalSource"]==root.as_str()||live.roots.contains(root))&&
        r["actualOriginalSourceFactReferences"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|r|reference_valid(live,r,docs)))).cloned().map(|mut r|{if !r["actualMostRecentMeaningfulSourceGoalAssessmentChange"].is_null()&&!observation_delta::valid(&r["actualMostRecentMeaningfulSourceGoalAssessmentChange"],&r,live,docs){r["actualMostRecentMeaningfulSourceGoalAssessmentChange"]=Value::Null;r["actualInitiativeOriginalConditionChangeExplanation"]=Value::Null;r["actualCurrentObservationChangedNativeConditions"]=json!(false);r["actualGoalAssessmentInitiativeIdentity"]=Value::Null;r["actualNativeGoalAssessmentInitiativeOrigin"]=Value::Null;}if !r["actualMostRecentSourceGoalAssessmentComparison"].is_null()&&!observation_delta::valid(&r["actualMostRecentSourceGoalAssessmentComparison"],&r,live,docs){r["actualMostRecentSourceGoalAssessmentComparison"]=Value::Null;}if r["actualNativeGoalAssessmentInitiativeOrigin"]["actualOriginalAssessmentInputSource"].as_str().is_some_and(|v|!live.roots.contains(v)){r["actualGoalAssessmentInitiativeIdentity"]=Value::Null;r["actualNativeGoalAssessmentInitiativeOrigin"]=Value::Null;}r}).collect()
}
pub(super) fn roots(s:&Interaction,live:&Live)->BTreeSet<String>{
    if s.discourse[FIELD]["schema"]!=SCHEMA{return BTreeSet::new();}
    let docs=s.evidence.explanatory_document_refs().unwrap_or_default();
    let mut roots=retained(s,live,&docs).iter().flat_map(|r|strings(&r["actualOriginalSourceRoots"]).into_iter().chain(strings(&r["actualMostRecentMeaningfulSourceGoalAssessmentChange"]["actualOriginalAssessmentComparisonRoots"])).chain(strings(&r["actualMostRecentSourceGoalAssessmentComparison"]["actualOriginalAssessmentComparisonRoots"])).chain(r["actualNativeGoalAssessmentInitiativeOrigin"]["actualOriginalAssessmentInputSource"].as_str().map(str::to_owned))).collect::<BTreeSet<_>>();roots.extend(inquiry_scene::roots(s,live,&docs));roots
}
pub(super) fn context(s:&Interaction,live:&Live,identity:&str)->Value{
    let docs=s.evidence.explanatory_document_refs().unwrap_or_default();
    retained(s,live,&docs).into_iter().find(|r|r["actualNativeIntentIdentity"]==identity).unwrap_or(Value::Null)
}
pub(super) fn advance(s:&Interaction,live:&Live,scene:&Value,answer:&str,displayed:&BTreeSet<String>,grant:&Value,cache:&mut SharedProofInventory,c:&AtomicBool)->Result<(Vec<Need>,Value),String>{
    let intentions=intent_records(s).into_iter().filter(|r|!super::dialogue::live_intent_lifecycle_blocked(s,r["kind"].as_str().unwrap_or(""),r["identity"].as_str().unwrap_or(""),r["originalSource"].as_str().unwrap_or(""),r["originalTextSha256"].as_str())).collect::<Vec<_>>();let inquiries=inquiry_scene::inquiries(s);
    if intentions.is_empty()&&inquiries.is_empty()&&s.discourse[FIELD].is_null(){return Ok((vec![],Value::Null));}
    let docs=s.evidence.explanatory_document_refs().unwrap_or_default();
    let mut records=retained(s,live,&docs);let mut inquiry_records=inquiry_scene::retained(s,live,&docs,&inquiries);
    let mut needs=vec![];let mut deferred=0usize;let mut deferred_inquiries=0usize;let mut source_inventory_complete=true;
    if scene["schema"]=="asterion.control.native-unified-perceptual-scene/1"&&scene["candidateProjectionOnly"]!=true&&(!intentions.is_empty()||!inquiries.is_empty()){
        let mut wanted=intentions.iter().flat_map(|r|conditions(r)).map(|c|(c.atom.predicate,c.atom.arguments.len())).collect::<BTreeSet<_>>();wanted.extend(inquiry_scene::signatures(&inquiries));
        let mut work=grant["work"].as_u64().unwrap_or(4096)/6;
        let mut inventory_work=work/2;let first=inventory_work;
        let read=inventory(s,scene,live,&docs,&wanted,cache,&mut inventory_work,c)?;source_inventory_complete=read.complete;if !read.complete{deferred+=1;}let candidates=read.candidates;
        work=work.saturating_sub(first.saturating_sub(inventory_work));
        let relevant=candidates.values().flatten().flat_map(|p|p.atom.arguments.iter().filter_map(Value::as_str)).filter(|id|scene["occurrences"][*id].is_object()).map(str::to_owned).collect::<BTreeSet<_>>();
        let names=Names::new(scene,live,&docs,&relevant);
        let mut worlds=scene["actualJointSceneInference"]["actualCompetingWholeSceneInterpretations"].as_array().into_iter().flatten().filter_map(|w|w["conditionalSceneInterpretationId"].as_str().map(str::to_owned)).collect::<Vec<_>>();
        if worlds.is_empty(){worlds.push("measured-source-only".into());}
        let mut proof_index=BTreeMap::new();for candidate in candidates.values().flatten(){proof_index.insert(witness_pin(candidate),candidate);}
        let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/12;
        let intentions=intentions.into_iter().filter(|row|conditions(row).iter().any(|c|candidates.contains_key(&(c.atom.predicate.clone(),c.atom.arguments.len())))).collect::<Vec<_>>();
        // The same exact source inventory and competing interpretations are
        // used for read-only inquiries and desired goals. Separate the work
        // shares and outputs: an answered question cannot authorize a goal.
        if !inquiries.is_empty(){let mut inquiry_work=work.saturating_mul(inquiries.len()as u64)/(intentions.len().saturating_add(inquiries.len()).max(1)as u64);let before=inquiry_work;let(add,rows,pending)=inquiry_scene::evaluate(s,live,&docs,scene,inquiries,inquiry_records,&names,&worlds,&candidates,&proof_index,source_inventory_complete,displayed,&mut inquiry_work,memory,grant,c,answer)?;work=work.saturating_sub(before.saturating_sub(inquiry_work));needs.extend(add);inquiry_records=rows;deferred_inquiries=pending;}
        let mut remaining_goals=intentions.len().max(1)as u64;
        for intent in intentions{
            stop(c)?;
            let id=intent["identity"].as_str().unwrap_or("");
            let Some(source)=intent["originalSource"].as_str()else{continue;};
            let all_conditions=conditions(&intent);
            let conditions=all_conditions.iter().filter(|c|required(c)).cloned().collect::<Vec<_>>();
            let prerequisites=all_conditions.iter().filter(|c|!required(c)).cloned().collect::<Vec<_>>();
            let share=work/remaining_goals;remaining_goals=remaining_goals.saturating_sub(1).max(1);let delta_reserve=if records.iter().any(|r|r["actualNativeIntentIdentity"]==id&&r["actualRepresentedNativeConditionAssessmentComplete"]==true){share/5}else{0};let mut goal_work=share.saturating_sub(delta_reserve);
            let before=goal_work;
            if conditions.is_empty()||goal_work==0{deferred+=1;continue;}
            let mut assessments=vec![];let mut route_context=vec![];let mut used_proofs=BTreeSet::<String>::new();let mut used_role_proofs=BTreeSet::<String>::new();let mut exact_refs=vec![];let mut roots=BTreeSet::from([source.to_owned()]);roots.extend(strings(&intent["liveOriginalGoalComponentSources"]));
            let mut all_complete=source_inventory_complete;
            let mut world_count=worlds.len()as u64;
            for world in &worlds{
                let mut local=goal_work/world_count.max(1);world_count=world_count.saturating_sub(1);
                let start=local;let(states,complete)=analyze_world(scene,&names,&conditions,world,&candidates,&mut local,memory/(worlds.len().max(1)as u64),c)?;
                goal_work=goal_work.saturating_sub(start.saturating_sub(local));all_complete&=complete;
                let mut rows=vec![];
                for state in states{
                    let checks=state.checks.iter().zip(&conditions).map(|(check,condition)|json!({
                        "actualOriginalNativeCondition":condition.atom,"actualOriginalConditionKind":condition.kind,
                        "actualNativeConditionIdentity":condition.identity,
                        "actualSourceScopedConditionState":check.state(),"actualConditionalSupportingSourceProofs":check.support,
                        "actualConditionalOpposingSourceProofs":check.oppose,
                        "actualDesiredConditionNotWorldFact":true
                    })).collect::<Vec<_>>();
                    for check in &state.checks{for key in check.support.iter().chain(&check.oppose){if let Some(p)=proof_index.get(key){used_proofs.insert(key.clone());roots.extend(p.roots.iter().cloned());exact_refs.extend(p.refs.iter().cloned());}}}
                    for key in &state.binding.role_witnesses{if let Some(refs)=names.proof_refs.get(key){used_role_proofs.insert(key.clone());for r in refs{if let Some(root)=r["sourceRoot"].as_str(){roots.insert(root.into());}}exact_refs.extend(refs.iter().cloned());}}
                    rows.push(json!({"actualCommonNativeVariableBindings":state.binding.variables,"actualCommonConditionalSourceRoleBindings":state.binding.references,"actualConditionalNativeRoleReferenceEvidenceIds":state.binding.role_witnesses,"actualSourceGoalConditionAssessments":checks}));
                }
                assessments.push(json!({"actualConditionalSceneInterpretationId":world,"actualCompatibleSourceBindingAssessments":rows,"actualAllConditionsEvaluatedInThisSourceWorld":complete}));
                for prerequisite in &prerequisites{
                    let mut matches=Vec::new();
                    for candidate in candidates.get(&(prerequisite.atom.predicate.clone(),prerequisite.atom.arguments.len())).into_iter().flatten(){
                        if goal_work==0{break;}goal_work-=1;
                        if let Some(binding)=compatible(scene,&names,&prerequisite.atom,candidate,world,&Binding::default()){
                            let pin=witness_pin(candidate);used_proofs.insert(pin.clone());
                            roots.extend(candidate.roots.iter().cloned());exact_refs.extend(candidate.refs.iter().cloned());
                            for key in &binding.role_witnesses{if let Some(refs)=names.proof_refs.get(key){used_role_proofs.insert(key.clone());for r in refs{if let Some(root)=r["sourceRoot"].as_str(){roots.insert(root.into());}}exact_refs.extend(refs.iter().cloned());}}
                            matches.push(json!({"actualSourceConditionalProof":pin,"actualSourcePremisePolarityCompatible":candidate.atom.negative==prerequisite.atom.negative,
                                "actualConditionalRouteVariableBindings":binding.variables,"actualConditionalRouteSourceRoleBindings":binding.references,"actualConditionalNativeRoleReferenceEvidenceIds":binding.role_witnesses}));
                        }
                    }
                    route_context.push(json!({"actualConditionalSceneInterpretationId":world,"actualOriginalRoutePrerequisite":prerequisite.atom,"actualConditionalIndividualRouteSourceEvidence":matches,"alternativeRoutePrerequisitesNotCombinedAsGoal":true}));
                }
            }
            work=work.saturating_sub(before.saturating_sub(goal_work));
            exact_refs.sort_by_key(hash);exact_refs.dedup();if exact_refs.is_empty(){continue;}
            let typed_applicability=if intent["kind"]=="conditional-goal"{conditional_applicability::worlds(&intent["actualOrigin"]["originalConditionalGoal"],&assessments,all_complete)}else{None};let represented_disposition=summarize(&conditions,&assessments,all_complete);let purpose=&intent["actualOriginalGoalPurposeCoverage"];
            // Legacy registered projections do not carry the new complete
            // original-component scope receipt. Their represented-condition
            // search is still useful; the original goal purpose stays a
            // separate, unestablished quantity rather than being inferred.
            let proof_valid=valid_purpose_proof(purpose);
            let purpose_complete=proof_valid&&purpose["schema"]=="asterion.control.native-original-goal-purpose-coverage/1"&&purpose["actualOriginalGoalIdentity"]==intent["identity"]&&purpose["actualOriginalGoalSource"]==intent["originalSource"]&&purpose["actualOriginalGoalTextSha256"]==intent["originalTextSha256"]&&purpose["actualCompleteOriginalOwnerGoalPurposeCoverage"]==true&&purpose["actualOriginalGoalPurposeCoverageNotFulfillment"]==true&&purpose["externalEffectsAuthorized"]==false;
            let whole_assessment_complete=all_complete&&purpose_complete;
            let disposition=if represented_disposition=="joint-conditional-source-goal-support"&&!purpose_complete{"partial-conditional-source-goal-evidence-original-purpose-unresolved"}else{represented_disposition};
            let previous_record=records.iter().find(|r|r["actualNativeIntentIdentity"]==id);let previous=previous_record.map(|r|r["actualConditionalSourceGoalDisposition"].as_str().unwrap_or("").to_owned());
            let proof_rows=used_proofs.iter().filter_map(|key|proof_index.get(key).map(|p|json!({"actualOriginalSourceObjectiveProofId":key,"actualConditionalNativeSourceAtom":p.atom,"actualConditionalSceneInterpretationId":p.world,"actualSourceProofQualification":p.qualification,"actualOriginalSourceFactReferences":p.refs,"actualOriginalSourceProofRoots":p.roots,"actualRetainedOpposingSourceEvidence":p.contested}))).collect::<Vec<_>>();
            let mut refinement=goal_purpose_refinement(purpose,&s.language);let mut clarification_rows=Vec::new();for reply in intent["actualSourceGoalPurposeClarificationProposals"].as_array().into_iter().flatten(){let Some(reply_source)=reply["source"].as_str()else{continue;};let Some(pin)=reply["digest"].as_str()else{continue;};if !live.roots.contains(reply_source)||reply["actualOriginalGoalIdentity"]!=intent["identity"]||reply["actualOriginalGoalSource"]!=intent["originalSource"]||reply["externalEffectsAuthorized"]!=false{continue;}let mut body=reply.clone();body.as_object_mut().map(|m|m.remove("digest"));if digest("control.native-original-purpose-owner-clarification",&body).ok().as_deref()!=Some(pin){continue;}roots.insert(reply_source.to_owned());let assessment=&reply["actualNativePreparedProposalConditionAssessment"];let current_assessment=assessment["actualNativeKnowledgeRevision"]==s.knowledge.revision&&assessment["actualOriginalNativeTime"]==json!(s.time)&&assessment["actualIndependentConditionEvidenceEstablished"]==true;
                clarification_rows.push(json!({"actualOriginalOwnerClarificationSource":reply_source,"actualOriginalOwnerClarificationDigest":pin,"actualOriginalGoalPurposeResolutionTarget":reply["actualOriginalGoalPurposeResolutionTarget"],"actualIndependentlyReplayedDesiredRoleProposals":reply["actualIndependentlyReplayedDesiredRoleProposals"],"actualPriorNativeProposalConditionAssessmentCurrent":current_assessment,"actualPriorNativeProposalConditionAssessment":if current_assessment{assessment.clone()}else{Value::Null},"actualGoalInterpretationNotReplaced":true,"externalEffectsAuthorized":false}));}
            if let Some((_,target))=&refinement{if clarification_rows.iter().any(|r|r["actualOriginalGoalPurposeResolutionTarget"]["actualSelectedUnresolvedOriginalMeaningGap"]==target["actualSelectedUnresolvedOriginalMeaningGap"]){refinement=None;}}
            roots.insert(s.source.clone());let mut record=json!({"actualNativeIntentIdentity":id,"actualOriginalGoalSource":source,"actualNativeAssessmentInputSource":s.source,"actualNativeAssessmentInputSourceSha256":asterion_store::persistence::hash(s.text.as_bytes()),
                 "actualOriginalIntentTextSha256":intent["originalTextSha256"],"actualOriginalIntentConditionDigest":condition_signature(&intent),"actualOriginalIntentKind":intent["kind"],"actualVolatileSourceGoalProjectionOnly":intent["actualVolatileSourceGoalProjectionOnly"]==true,
                "actualConditionalSourceGoalDisposition":disposition,"actualExactSourceConditionalGoalApplicability":typed_applicability,"actualOriginalGuardApplicabilityNotDesiredOutcome":intent["kind"]=="conditional-goal","actualSourceGoalConditionWorlds":assessments, "actualAlternativeRoutePrerequisiteSourceContexts":route_context,"actualOriginalSourceObjectiveProofs":proof_rows, "actualOriginalSourceRoleBindingEvidence":used_role_proofs.iter().filter_map(|key|names.proof_refs.get(key).map(|refs|json!({"actualConditionalNativeRoleReferenceEvidenceId":key,"actualOriginalSourceFactReferences":refs}))).collect::<Vec<_>>(),
                "actualOriginalSourceFactReferences":exact_refs,"actualOriginalSourceRoots":roots,
                "actualNextOriginalGoalPurposeResolution":refinement.as_ref().map(|(_,r)|r),"actualExistingOriginalOwnerGoalClarificationContext":clarification_rows,"actualRepresentedNativeConditionAssessmentComplete":all_complete,"actualRepresentedNativeConditionDisposition":represented_disposition,"actualOriginalGoalPurposeCoverage":purpose,"actualCompleteOriginalOwnerGoalPurposeCoverage":purpose_complete,"actualSourceGoalAssessmentComplete":whole_assessment_complete,
                "actualSourceEvidenceNotWorldProofOrVerifiedTaskCompletion":true,"externalEffectsAuthorized":false});
            let mut delta_budget=delta_reserve.min(work);let delta_before=delta_budget;let delta=if let Some(prior)=previous_record{observation_delta::compare(prior,&record,scene,live,&docs,&mut delta_budget,memory/8,c)?}else{None};work=work.saturating_sub(delta_before.saturating_sub(delta_budget));let new_change=delta.as_ref().is_some_and(|v|v["actualOriginalConditionalGoalConditionEvidenceChanges"].as_array().is_some_and(|a|!a.is_empty()));
            let retained_delta=delta.as_ref().filter(|_|new_change).cloned().or_else(||previous_record.map(|r|r["actualMostRecentMeaningfulSourceGoalAssessmentChange"].clone()).filter(|v|observation_delta::valid(v,&record,live,&docs)));let latest_comparison=delta.or_else(||previous_record.map(|r|r["actualMostRecentSourceGoalAssessmentComparison"].clone()).filter(|v|observation_delta::valid(v,&record,live,&docs)));let change_description=if new_change{retained_delta.as_ref().and_then(|v|observation_delta::describe(v,&s.language))}else{None};record["actualCurrentObservationChangedNativeConditions"]=json!(new_change);record["actualMostRecentMeaningfulSourceGoalAssessmentChange"]=json!(retained_delta);record["actualMostRecentSourceGoalAssessmentComparison"]=json!(latest_comparison);
            let initiative_detail=if new_change&&work>0{let local=json!({"work":work/8,"memoryBytes":memory/4});let value=observation_delta::explain(s,&record["actualMostRecentMeaningfulSourceGoalAssessmentChange"],&s.language,&local,c,true)?;work=work.saturating_sub(value["actualConditionEvidenceExplanationReservedWork"].as_u64().unwrap_or(0));value}else{Value::Null};record["actualInitiativeOriginalConditionChangeExplanation"]=initiative_detail.clone();
            if crate::cognition::engineering::resident_bytes(&record)?.saturating_mul(2)>memory{deferred+=1;continue;}
            // New evidence can draw attention to an earlier objective, but
            // not automatically authorize execution or establish completion.
            let conditional_status=record["actualExactSourceConditionalGoalApplicability"]["actualConditionalGoalApplicabilityDisposition"].as_str().map(str::to_owned);let guard_change=conditional_status.as_deref().is_some_and(|status|previous_record.and_then(|r|r["actualExactSourceConditionalGoalApplicability"]["actualConditionalGoalApplicabilityDisposition"].as_str())!=Some(status)&&!matches!(status,"scope-or-trigger-unresolved"|"no-original-direct-guard-scope"|"original-volitional-force-does-not-establish-positive-intent"));
            if source!=s.source&&(guard_change||new_change||previous.as_deref()!=Some(disposition)&&matches!(disposition,"joint-conditional-source-goal-support"|"partial-conditional-source-goal-evidence-original-purpose-unresolved"|"competing-source-goal-interpretations"|"opposing-conditional-source-goal-evidence")){
                let label=intent["originalText"].as_str().unwrap_or("").chars().take(180).collect::<String>();
                let mut text=match(s.language.as_str(),disposition){
                    ("fr","partial-conditional-source-goal-evidence-original-purpose-unresolved")=>format!("Pour « {label} », les conditions déjà représentées sont étayées sous une même interprétation des sources, mais la portée ou les contraintes de l'objectif original restent incomplètement comprises. Je n'en déduis pas sa réalisation."),
                    ("de","partial-conditional-source-goal-evidence-original-purpose-unresolved")=>format!("Bei „{label}“ sind die bereits dargestellten Bedingungen unter einer gemeinsamen Quellendeutung gestützt. Der vollständige ursprüngliche Zweck oder seine Einschränkungen sind noch nicht geklärt; daraus folgt keine Erfüllung."),
                    ("ja","partial-conditional-source-goal-evidence-original-purpose-unresolved")=>format!("「{label}」について、表現済みの条件は同一の資料解釈で支持されていますが、元の目的や制約の全体は未解決です。達成したとは判断しません。"),
                    (_,"partial-conditional-source-goal-evidence-original-purpose-unresolved")=>format!("For '{label}', one coherent source interpretation supports the conditions I have represented, but some original purpose or constraint scope remains unresolved. I cannot infer that the full objective is understood or fulfilled."),
                    ("fr","joint-conditional-source-goal-support")=>format!("Pour l’objectif précédent « {label} », une même interprétation des sources étaye maintenant toutes les conditions. La réalisation effective reste à vérifier."),
                    ("de","joint-conditional-source-goal-support")=>format!("Für das frühere Ziel „{label}“ stützt jetzt eine gemeinsame Quellendeutung alle Bedingungen; die tatsächliche Erfüllung bleibt zu prüfen."),
                    ("ja","joint-conditional-source-goal-support")=>format!("以前の目標「{label}」について、同一の資料解釈が全条件を支持しています。実際の達成は未確認です。"),
                    (_,"joint-conditional-source-goal-support")=>format!("For the earlier objective '{label}', one coherent interpretation of the reviewed sources now supports all of its native conditions. Actual completion still needs to be established."),
                    ("fr",_)=>format!("Les nouvelles sources mettent en question certaines conditions de l’objectif précédent « {label} ». Il faut revoir les preuves avant de conclure."),
                    ("de",_)=>format!("Neue Quellen stellen Bedingungen des früheren Ziels „{label}“ in Frage. Die Belege müssen vor einer Schlussfolgerung geprüft werden."),
                    ("ja",_)=>format!("以前の目標「{label}」の条件に対し、新たな資料が反対の根拠を示しています。結論の前に再確認が必要です。"),
                    _=>format!("The new reviewed source evidence challenges conditions of the earlier objective '{label}'. Its source interpretation needs reconsideration before drawing a conclusion."),
                };
                if let Some(guard)=conditional_applicability::describe(&record["actualExactSourceConditionalGoalApplicability"],&s.language){let caveat=match s.language.as_str(){"fr"=>"Cela ne démontre ni l'issue souhaitée ni l'exécution.","de"=>"Damit sind weder das gewünschte Ergebnis noch die Ausführung nachgewiesen.","ja"=>"希望する結果や実行が確認されたわけではありません。",_=>"This does not establish the desired outcome or execution."};text=format!("{label}: {guard} {caveat}");}
                if let Some(change)=change_description{if conditional_status.is_some(){text.push_str("\n\n");text.push_str(&change);}else{text=format!("{label}: {change}");}if let Some(detail)=initiative_detail["actualNativeGoalConditionEvidenceChangeExplanation"].as_str().filter(|v|!v.is_empty()){text.push_str("\n\n");text.push_str(detail);}}
                if disposition=="partial-conditional-source-goal-evidence-original-purpose-unresolved"{if let Some((specific,_))=&refinement{text.push(' ');text.push_str(specific);}else if !clarification_rows.is_empty(){text.push_str(match s.language.as_str(){"fr"=>" Votre précision reste liée à la portée originale, sans supposer que la condition révisée est accomplie.","de"=>" Deine Klarstellung bleibt dem ursprünglichen Umfang zugeordnet; daraus folgt keine Erfüllung der revidierten Bedingung.","ja"=>" 補足は元の範囲に関連づけられていますが、修正条件の達成は推定しません。",_=>" Your clarification remains linked to the original scope without assuming the revised condition has been fulfilled."});}}
                if !answer.contains(&text){let delta_pin=if new_change{record["actualMostRecentMeaningfulSourceGoalAssessmentChange"]["digest"].clone()}else{Value::Null};let key=need_key("native-continuing-objective-source-evidence",id,&json!([disposition,conditional_status,exact_refs,refinement.as_ref().map(|(_,r)|r),delta_pin]));record["actualGoalAssessmentInitiativeIdentity"]=json!(key);record["actualNativeGoalAssessmentInitiativeOrigin"]=json!({"actualProducer":"common-native-source-objective-assessment","actualOriginalAssessmentInputSource":s.source,"actualOriginalGoalIdentity":id,"actualOriginalGoalSource":source,"actualOriginalGoalConditionDigest":record["actualOriginalIntentConditionDigest"],"actualConditionalSourceGoalDisposition":disposition,"actualOriginalConditionalApplicabilityDisposition":conditional_status,"actualOriginalSourceFactReferences":exact_refs,"actualSourceGoalAssessmentChangeDigest":delta_pin,"actualSelectedNativeConditionEvidenceExplanation":initiative_detail,"actualOriginalGoalPurposeResolution":record["actualNextOriginalGoalPurposeResolution"],"actualAllOriginalGoalConditionsSourceAssessmentComplete":record["actualSourceGoalAssessmentComplete"],"actualRepresentedNativeConditionAssessmentComplete":record["actualRepresentedNativeConditionAssessmentComplete"],"actualGeneratedProposalNotDeliveryOrExecution":true,"externalEffectsAuthorized":false});let mut roots=roots.clone();roots.insert(s.source.clone());let mut refs=exact_refs.clone();if new_change{let d=&record["actualMostRecentMeaningfulSourceGoalAssessmentChange"];roots.extend(strings(&d["actualOriginalAssessmentComparisonRoots"]));refs.extend(d["actualOriginalAssessmentComparisonSourceFactReferences"].as_array().into_iter().flatten().cloned());}refs.sort_by_key(hash);refs.dedup();needs.push(Need{key,source:source.into(),text,kind:"native-continuing-objective-source-evidence".into(),roots,refs:refs.into_iter().filter(|r|live.valid_ref(r)).collect(),score:if new_change{14}else{12}});}
            }
            // The previously generated initiative may still await actual
            // presentation. Retain its exact producing source and decision
            // evidence only when the reviewed condition inventory is unchanged.
            if record["actualGoalAssessmentInitiativeIdentity"].is_null(){if let Some(prior)=previous_record.filter(|r|r["actualOriginalIntentConditionDigest"]==record["actualOriginalIntentConditionDigest"]&&r["actualConditionalSourceGoalDisposition"]==record["actualConditionalSourceGoalDisposition"]&&r["actualExactSourceConditionalGoalApplicability"]==record["actualExactSourceConditionalGoalApplicability"]&&r["actualOriginalSourceFactReferences"]==record["actualOriginalSourceFactReferences"]&&r["actualNextOriginalGoalPurposeResolution"]==record["actualNextOriginalGoalPurposeResolution"]&&r["actualMostRecentMeaningfulSourceGoalAssessmentChange"]["digest"]==record["actualMostRecentMeaningfulSourceGoalAssessmentChange"]["digest"]&&r["actualNativeGoalAssessmentInitiativeOrigin"]["actualOriginalAssessmentInputSource"].as_str().is_some_and(|v|live.roots.contains(v))){record["actualGoalAssessmentInitiativeIdentity"]=prior["actualGoalAssessmentInitiativeIdentity"].clone();record["actualNativeGoalAssessmentInitiativeOrigin"]=prior["actualNativeGoalAssessmentInitiativeOrigin"].clone();}}
            if !all_complete&&records.iter().any(|r|r["actualNativeIntentIdentity"]==id&&(r["actualRepresentedNativeConditionAssessmentComplete"]==true||r["actualSourceGoalAssessmentComplete"]==true)){deferred+=1;continue;}
            records.retain(|r|r["actualNativeIntentIdentity"]!=id);records.push(record);
        }
    }
    let reserve=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/24;
    while !records.is_empty()&&crate::cognition::engineering::resident_bytes(&json!(records))?.saturating_mul(2)>reserve{records.remove(0);deferred+=1;}
    let records=json!(records);
    let mut state=json!({"schema":SCHEMA,"records":records,"digest":hash(&records),"actualDeferredSourceObjectiveAssessments":deferred,"actualDeferredConditionalSourceInquiryAssessments":deferred_inquiries,"actualCurrentSourceProofInventoryComplete":source_inventory_complete,
        "conditionalSourceMeaningNotWorldFactsOrExecutionAuthority":true});inquiry_scene::attach(&mut state,inquiry_records);Ok((needs,state))
}
/// Preserve independently surviving current and historical assessments
/// after unrelated source retirement within the existing live lease.
/// No prior reviewed source or clarification is resurrected.
pub(super) fn surviving(s:&Interaction,live:&Live,removed:&BTreeSet<String>)->Value{
 let docs=s.evidence.explanatory_document_refs().unwrap_or_default();let mut records=retained(s,live,&docs);records.retain_mut(|r|{
  if !super::value_disjoint(&r["actualMostRecentMeaningfulSourceGoalAssessmentChange"],removed){r["actualMostRecentMeaningfulSourceGoalAssessmentChange"]=Value::Null;r["actualInitiativeOriginalConditionChangeExplanation"]=Value::Null;r["actualCurrentObservationChangedNativeConditions"]=json!(false);r["actualGoalAssessmentInitiativeIdentity"]=Value::Null;r["actualNativeGoalAssessmentInitiativeOrigin"]=Value::Null;}
  if !super::value_disjoint(&r["actualMostRecentSourceGoalAssessmentComparison"],removed){r["actualMostRecentSourceGoalAssessmentComparison"]=Value::Null;}super::value_disjoint(r,removed)
 });let inquiries=inquiry_scene::inquiries(s);let inquiry_records=inquiry_scene::retained(s,live,&docs,&inquiries).into_iter().filter(|r|super::value_disjoint(r,removed)).collect::<Vec<_>>();if records.is_empty()&&inquiry_records.is_empty(){return Value::Null;}
 let records=json!(records);let mut state=json!({"schema":SCHEMA,"records":records,"digest":hash(&records),"actualSourceObjectiveHistoryRetainedAfterUnrelatedRetirement":true,"conditionalSourceMeaningNotWorldFactsOrExecutionAuthority":true});inquiry_scene::attach(&mut state,inquiry_records);state
}
pub(super) fn describe_evidence_change(record:&Value,language:&str)->Option<String>{observation_delta::describe(&record["actualMostRecentMeaningfulSourceGoalAssessmentChange"],language)}
pub(super) fn explain_comparison(s:&Interaction,comparison:&Value,language:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{observation_delta::explain(s,comparison,language,grant,c,false)}
pub(super) fn latest_comparison(record:&Value,language:&str)->Option<(String,Value)>{let comparison=&record["actualMostRecentSourceGoalAssessmentComparison"];if comparison["actualSubsequentNativeAssessmentInputSource"]!=record["actualNativeAssessmentInputSource"]{return None;}observation_delta::describe(comparison,language).map(|text|(text,comparison.clone()))}
pub(super) fn field()->&'static str{FIELD}
