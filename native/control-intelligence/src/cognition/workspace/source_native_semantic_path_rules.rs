//! Productive native semantic path composition, inside the existing source
//! context-rule experience. Edges are actual selected original attributed
//! propositions or independently observed directed topology, never a
//! generated object relationship or an inferred label feeding itself.
use super::*;

#[derive(Clone,Debug,Serialize,Deserialize,PartialEq,Eq,PartialOrd,Ord)]
#[serde(tag="kind",rename_all="camelCase")]
pub(super) enum Step{
    Structure{relation:String},
    Semantic{predicate:String,negative:bool,reverse:bool,concept:Option<String>},
}
impl Step{
    fn semantic(&self)->bool{matches!(self,Self::Semantic{..})}
    fn conceptual(&self)->bool{matches!(self,Self::Semantic{concept:Some(_),..})}
}
#[derive(Clone)]
struct Edge{other:String,step:Step,refs:Vec<SourceRef>,witness:Value}
#[derive(Clone,Default)]
pub(super) struct Graph{
    edges:BTreeMap<String,Vec<Edge>>,
    exact_complete:bool,
    concept_complete:bool,
}
fn structural_arc(a:&Arc)->bool{
    a.relation.starts_with("part:")||a.relation.starts_with("connection:")||
    a.relation.starts_with("containment:")||a.relation.starts_with("event-participation:")||
    a.relation.starts_with("source-clock-order:")
}
fn lexical_key(lex:&mut Lex,predicate:&str,work:&mut u64,c:&AtomicBool)->Result<Option<(String,Value)>,String>{
    let n=norm(predicate);
    if n.is_empty()||*work==0{return Ok(None);}
    if let Some(value)=lex.relations.get(&n){return Ok(value.clone());}
    *work-=1;
    let domain=match lex.bank.original_verb_frame_domains(&n,c){
        Ok(x)=>x,Err(e) if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)
    };
    // Only one independently attested native verb concept with a directed
    // transitive grammar frame can supply an alternative cross-word
    // relation key. Exact native predicates always remain available.
    let result=if domain.len()==1{
        let (id,source)=domain.iter().next().unwrap();
        let frames=source["originalFrameCodes"].as_array().into_iter().flatten().filter_map(Value::as_str)
            .filter(|f|f.starts_with("vt")).collect::<BTreeSet<_>>();
        (!frames.is_empty()).then(||(fingerprint(&(id,&frames)),json!({"actualOriginalVerbConcept":id,
            "actualOriginalDirectedVerbFrameCodes":frames,"actualOriginalVerbDomainWitness":source,
            "actualOriginalLexicalArchiveSha256":control_language_structure::lexical_knowledge::ORIGINAL_SHA256,
            "actualOriginalLexicalGrammarNotPhysicalRelationIdentity":true})))
    }else{None};
    lex.relations.insert(n,result.clone());Ok(result)
}

pub(super) fn graph(
    arcs:&BTreeMap<String,Vec<Arc>>,relations:&BTreeMap<(String,String),Vec<RelationTarget>>,
    lex:&mut Lex,work:&mut u64,memory:u64,c:&AtomicBool
)->Result<Graph,String>{
    let mut out=Graph{edges:BTreeMap::new(),exact_complete:true,concept_complete:true};let mut bytes=0u64;
    let mut add=|from:&str,edge:Edge,conceptual:bool,g:&mut Graph|->Result<bool,String>{
        let row=json!([from,edge.other,edge.step,edge.refs,edge.witness]);
        let cost=crate::cognition::engineering::resident_bytes(&row)?.saturating_mul(2);
        // Keep the exact original proposition/topology inventory separate
        // from the optional lexical concept alternatives.
        let limit=if conceptual{memory.saturating_mul(3)/4}else{memory/2};
        if bytes.saturating_add(cost)>limit{if conceptual{g.concept_complete=false;}else{g.exact_complete=false;g.concept_complete=false;}return Ok(false);}
        bytes+=cost;g.edges.entry(from.into()).or_default().push(edge);Ok(true)
    };
    let mut pending_lex=Vec::new();
    for ((a,b),rows) in relations{
        stop(c)?;
        for r in rows{
            if *work==0{out.exact_complete=false;out.concept_complete=false;break;}*work-=1;
            // Do not promote an explicitly contradicted semantic statement
            // to a context premise. Neither absence nor generated scores
            // supply its opposite.
            if rows.iter().any(|o|o.predicate==r.predicate&&o.negative!=r.negative){continue;}
            if r.refs.is_empty(){continue;}
            for (from,to,reverse) in [(a,b,false),(b,a,true)]{
                let step=Step::Semantic{predicate:r.predicate.clone(),negative:r.negative,reverse,concept:None};
                let witness=json!({"actualIndependentlyAttributedOriginalNativeRelation":r.witness,"actualOriginalSignedNativePredicate":r.predicate,"actualOriginalNativePredicateNegative":r.negative,"actualOriginalDirectedSourceParticipantRoles":[a,b],"actualPathTraversalAgainstOriginalRelationDirection":reverse});
                if add(from,Edge{other:to.clone(),step,refs:r.refs.clone(),witness:witness.clone()},false,&mut out)?{
                    pending_lex.push((from.clone(),to.clone(),reverse,r.predicate.clone(),r.negative,r.refs.clone(),witness));
                }
            }
        }
        if *work==0{break;}
    }
    for (from,edges) in arcs{
        stop(c)?;
        for r in edges.iter().filter(|r|structural_arc(r)){
            if *work==0{out.exact_complete=false;out.concept_complete=false;break;}*work-=1;
            let step=Step::Structure{relation:r.relation.clone()};
            let witness=json!({"actualIndependentDirectedOriginalSourceRelationId":r.id,"actualIndependentDirectedOriginalSourceRelationKind":r.relation,"actualOriginalSourcePathParticipants":[from,r.other]});
            add(from,Edge{other:r.other.clone(),step,refs:r.refs.clone(),witness},false,&mut out)?;
        }
        if *work==0{break;}
    }
    // A missing lexical resource only defers concept-based matching; exact
    // native predicate path matching remains possible if fully acquired.
    for (from,to,reverse,predicate,negative,refs,mut witness) in pending_lex{
        stop(c)?;
        if *work==0{out.concept_complete=false;break;}
        let result=lexical_key(lex,&predicate,work,c)?;
        if !lex.relations.contains_key(&norm(&predicate)){out.concept_complete=false;}
        let Some((concept,domain))=result else{continue;};
        witness["actualOriginalConceptualPathPredicateWitness"]=domain;
        add(&from,Edge{other:to,step:Step::Semantic{predicate:String::new(),negative,reverse,concept:Some(concept)},refs,witness},true,&mut out)?;
    }
    // Opposed exact lexical concepts may use two different original words.
    // They remain competing source meanings, not positive premise choices.
    for edges in out.edges.values_mut(){
        let mut polarity=BTreeMap::<(String,String,bool,Option<String>),BTreeSet<bool>>::new();
        for a in edges.iter(){if let Step::Semantic{predicate,negative,reverse,concept}=&a.step{
            polarity.entry((a.other.clone(),predicate.clone(),*reverse,concept.clone())).or_default().insert(*negative);
        }}
        edges.retain(|a|match &a.step{Step::Semantic{predicate,reverse,concept,..}=>polarity.get(&(a.other.clone(),predicate.clone(),*reverse,concept.clone())).is_some_and(|s|s.len()==1),_=>true});
    }
    Ok(out)
}

#[derive(Clone)]
struct Path<'a>{nodes:Vec<String>,edges:Vec<&'a Edge>}
fn identity_path_size(path:&Path)->u64{
    // Paths reference the immutable actual source graph. Retain the graph
    // proof once, not one serialized copy in each exploration frontier.
    path.nodes.iter().map(|id|(id.len() as u64).saturating_add(64)).fold(128u64,u64::saturating_add)
        .saturating_add((path.edges.len() as u64).saturating_mul(16))
}
fn role_choices(roles:&BTreeMap<String,Vec<Role>>,id:&str)->Vec<Role>{unopposed(roles,id)}
fn selected_typing(path:&Path,roles:&BTreeMap<String,Vec<Role>>,head:PathHead)->Vec<Option<String>>{
    path.nodes.iter().enumerate().map(|(i,id)|{
        if head==PathHead::Role&&i==0{return None;}
        let rows=role_choices(roles,id);if rows.len()==1{Some(rows[0].key.clone())}else{None}
    }).collect()
}
fn pattern_for(path:&Path,roles:&BTreeMap<String,Vec<Role>>,targets:&BTreeMap<(String,String),Vec<RelationTarget>>)->Vec<Pattern>{
    if path.edges.len()<2||!path.edges.iter().any(|e|e.step.semantic()){return vec![];}
    let steps=path.edges.iter().map(|e|e.step.clone()).collect::<Vec<_>>();
    let semantic_only=steps.iter().all(Step::semantic);
    let mut out=BTreeSet::new();
    for head in [PathHead::Role,PathHead::Relation]{
        // During acquisition require actual original independent target
        // supervision. Only a retained exact pattern is later matched
        // against source paths with an unknown endpoint meaning.
        let first=&path.nodes[0];let last=path.nodes.last().unwrap();
        if head==PathHead::Role&&!roles.get(first).is_some_and(|r|!r.is_empty())||head==PathHead::Relation&&!targets.contains_key(&(first.clone(),last.clone())){continue;}
        let typed=selected_typing(path,roles,head);
        if typed.iter().any(Option::is_some){out.insert(Pattern::ComposedPath{head,roles:typed,steps:steps.clone()});}
        // Functional composition with only independently attributed native
        // semantic predicates can transfer across unfamiliar object classes.
        // A mixed geometric/semantic path needs actual role context;
        // it cannot turn generic layouts into a learned function.
        if semantic_only{out.insert(Pattern::ComposedPath{head,roles:vec![None;path.nodes.len()],steps:steps.clone()});}
    }
    out.into_iter().collect()
}
fn frame(path:&Path,pattern:&Pattern,roles:&BTreeMap<String,Vec<Role>>)->Option<Frame>{
    let Pattern::ComposedPath{head,roles:required,steps}=pattern else{return None;};
    if required.len()!=path.nodes.len()||steps.len()!=path.edges.len()||steps.iter().zip(&path.edges).any(|(s,e)|s!=&e.step){return None;}
    if *head==PathHead::Role&&required.first().is_some_and(Option::is_some){return None;}
    let mut refs=path.edges.iter().flat_map(|e|e.refs.iter().cloned()).collect::<Vec<_>>();
    let mut owners=BTreeMap::new();let mut source_roles=Vec::new();
    for (pos,(id,required)) in path.nodes.iter().zip(required).enumerate(){
        let Some(key)=required else{continue;};
        let r=role_choices(roles,id).into_iter().find(|r|&r.key==key)?;
        if r.owners.iter().any(|(id,src)|owners.get(id).is_some_and(|p|p!=src)){return None;}
        owners.extend(r.owners);refs.extend(r.refs);source_roles.push(json!({"actualPathVariableOrdinal":pos,"actualOriginalSourceOccurrence":id,"actualIndependentlyAttributedOriginalSemanticRole":r.witness}));
    }
    let refs=proof(refs);if refs.is_empty(){return None;}
    Some(Frame{pattern:pattern.clone(),subjects:path.nodes.clone(),refs,owners,witness:json!({"actualOriginalOrderedSourcePathParticipants":path.nodes,
        "actualOriginalDirectedAndSignedSourcePathPremises":path.edges.iter().map(|e|&e.witness).collect::<Vec<_>>(),
        "actualIndependentlyAttributedSourcePathRoleConditions":source_roles,"actualAntecedentPathUsesOriginalSemanticFactsNotSelfGeneratedLabels":true,
        "actualDistinctOriginalParticipantVariablesNotPhysicalIdentity":true})})
}

fn search(graph:&Graph,pattern:Option<&Pattern>,roles:&BTreeMap<String,Vec<Role>>,targets:Option<&BTreeMap<(String,String),Vec<RelationTarget>>>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<Frame>,bool),String>{
    let exact=pattern.and_then(|p|if let Pattern::ComposedPath{steps,roles,..}=p{Some((steps,roles))}else{None});
    if exact.is_some_and(|(steps,roles)|steps.len()<2||roles.len()!=steps.len()+1||!steps.iter().any(Step::semantic)){return Ok((vec![],true));}
    let mut complete=graph.exact_complete&&exact.is_none_or(|(steps,_)|!steps.iter().any(Step::conceptual)||graph.concept_complete);
    let mut agenda=std::collections::VecDeque::new();let mut frontier=0u64;
    let actual_supervised_roots=targets.map(|t|t.keys().map(|(a,_)|a).chain(roles.iter().filter(|(_,r)|!r.is_empty()).map(|(id,_)|id)).collect::<BTreeSet<_>>());
    for id in graph.edges.keys(){
        stop(c)?;
        if actual_supervised_roots.as_ref().is_some_and(|r|!r.contains(id)){continue;}
        if exact.is_some_and(|(steps,conditions)|!graph.edges[id].iter().any(|edge|Some(&edge.step)==steps.first())||conditions[0].as_ref().is_some_and(|key|!role_choices(roles,id).iter().any(|r|&r.key==key))){continue;}
        let root=Path{nodes:vec![id.clone()],edges:vec![]};let size=identity_path_size(&root);
        if frontier.saturating_add(size)>memory/2{complete=false;continue;}frontier+=size;agenda.push_back(root);
    }
    let mut result=Vec::new();let mut seen=BTreeSet::new();let mut bytes=0u64;
    while let Some(path)=agenda.pop_front(){
        stop(c)?;frontier=frontier.saturating_sub(identity_path_size(&path));
        if *work==0{return Ok((result,false));}*work-=1;
        let targeted_complete=exact.is_some_and(|(steps,_)|path.edges.len()==steps.len());
        let patterns=if let Some(p)=pattern{if targeted_complete{vec![p.clone()]}else{vec![]}}else{targets.map(|t|pattern_for(&path,roles,t)).unwrap_or_default()};
        for p in patterns{
            let Some(frame)=frame(&path,&p,roles)else{continue;};
            let key=fingerprint(&(&frame.pattern,&frame.subjects,&frame.refs,&frame.owners,&frame.witness));
            if !seen.insert(key){continue;}
            let cost=crate::cognition::engineering::resident_bytes(&json!([frame.pattern,frame.subjects,frame.refs,frame.owners,frame.witness]))?.saturating_mul(2);
            if bytes.saturating_add(cost)>memory/2{complete=false;continue;}bytes+=cost;result.push(frame);
        }
        if targeted_complete{continue;}
        let Some(at)=path.nodes.last()else{continue;};
        for edge in graph.edges.get(at).into_iter().flatten(){
            if *work==0{return Ok((result,false));}*work-=1;
            if path.nodes.contains(&edge.other){continue;} // original variable distinctness: no arbitrary cycles.
            if let Some((steps,conditions))=exact{
                if steps.get(path.edges.len())!=Some(&edge.step){continue;}
                if conditions[path.nodes.len()].as_ref().is_some_and(|key|!role_choices(roles,&edge.other).iter().any(|r|&r.key==key)){continue;}
            }
            let mut next=path.clone();next.nodes.push(edge.other.clone());next.edges.push(edge);let cost=identity_path_size(&next);
            if frontier.saturating_add(cost)>memory/2{complete=false;continue;}frontier+=cost;agenda.push_back(next);
        }
    }
    Ok((result,complete))
}
pub(super) fn discover(graph:&Graph,roles:&BTreeMap<String,Vec<Role>>,targets:&BTreeMap<(String,String),Vec<RelationTarget>>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<Frame>,bool),String>{search(graph,None,roles,Some(targets),work,memory,c)}
pub(super) fn exact_matches(graph:&Graph,pattern:&Pattern,roles:&BTreeMap<String,Vec<Role>>,work:&mut u64,memory:u64,c:&AtomicBool)->Result<(Vec<Frame>,bool),String>{search(graph,Some(pattern),roles,None,work,memory,c)}

// Retain the exact currently consumed signed original antecedent atoms
// alongside the proof. A learner may not model them as independent new
// observations: isolated hypothetical retraction must invalidate the
// conclusion's particular source proof, not another independent route.
fn relation_dependencies(scene:&Scene,id:&str)->Vec<Atom>{
    let Some(r)=scene.relations.get(id)else{return vec![];};
    let mut forms=super::super::relation_predicates(r);
    match r.relation{
        RelationKind::SourcePart=>forms.push(("source_scene_hierarchical_edge",false)),
        RelationKind::SourceConnection=>forms.push(("source_scene_connection_edge",false)),
        RelationKind::EventParticipation=>forms.push(("source_scene_event_participant",false)),
        _=>{}
    }
    forms.into_iter().filter_map(|(p,rev)|{
        let (a,b)=if rev{(&r.to,&r.from)}else{(&r.from,&r.to)};
        let atom=atom(p,vec![json!(a),json!(b)],false);
        atom.validate(true).is_ok().then_some(atom)
    }).collect()
}
fn role_dependencies(id:&str,w:&Value)->Vec<Atom>{
    let owner=&w["actualOriginalOwnerRoleRevision"];
    let role=&w["actualIndependentlyAttributedSourceRoleCandidate"];
    let prop=&w["actualSourceAttributedNativeRoleStatement"];
    let (label,predicates,negative)=if owner["actualOriginalSourceOccurrenceId"]==id{
        (owner["actualOwnerAttributedRolePhrase"].as_str(),vec!["instance_of","type"],owner["actualOwnerAttributedRoleNegativePolarity"]==true)
    }else if role["occurrence"]==id{
        (role["phrase"].as_str(),vec!["source_role_label","source_label"],false)
    }else if prop["actualCurrentSourcePropertyRoleOccurrenceId"]==id{
        let Some(p)=prop["actualSourceAttributedNativePredicate"].as_str()else{return vec![];};
        let aliases=if matches!(p,"instance_of"|"type"){vec!["instance_of","type"]}else{vec![p]};
        (prop["actualSourceAttributedNativeClassOrRoleLiteral"].as_str(),aliases,prop["actualSourceAttributedNativeNegativePolarity"]==true)
    }else{return vec![];};
    let Some(label)=label else{return vec![];};
    predicates.into_iter().filter_map(|p|{let a=atom(p,vec![json!(id),json!(label)],negative);a.validate(true).is_ok().then_some(a)}).collect()
}
pub(super) fn current_dependencies(scene:&Scene,f:&Frame)->(Vec<Atom>,BTreeSet<String>){
    let mut deps=Vec::new();let mut hypotheses=BTreeSet::new();
    if f.pattern.composed(){
        for e in f.witness["actualOriginalDirectedAndSignedSourcePathPremises"].as_array().into_iter().flatten(){
            if let Some(id)=e["actualIndependentDirectedOriginalSourceRelationId"].as_str(){deps.extend(relation_dependencies(scene,id));}
            let h=&e["actualIndependentlyAttributedOriginalNativeRelation"];
            if let Some(id)=h["id"].as_str(){
                if let Some(original)=scene.hypotheses.iter().find(|r|r.id==id&&r.status==Status::Attributed&&r.prior_transfer_id.is_none()&&h["predicate"]==r.predicate&&h["subjects"]==json!(r.subjects)&&h["negative"]==r.negative){
                    let a=atom(&original.predicate,original.subjects.iter().map(|id|json!(id)).collect(),original.negative);
                    if a.validate(true).is_ok(){deps.push(a);hypotheses.insert(id.into());}
                }
            }
        }
        for r in f.witness["actualIndependentlyAttributedSourcePathRoleConditions"].as_array().into_iter().flatten(){
            if let Some(id)=r["actualOriginalSourceOccurrence"].as_str(){deps.extend(role_dependencies(id,&r["actualIndependentlyAttributedOriginalSemanticRole"]));}
        }
    }else if f.pattern.is_role(){
        for id in f.witness["actualIndependentCurrentSourceRelationArcs"].as_array().into_iter().flatten().filter_map(Value::as_str){deps.extend(relation_dependencies(scene,id));}
        for (id,w) in f.subjects.iter().skip(1).zip(f.witness["actualOriginalNamedNeighborRoleAntecedents"].as_array().into_iter().flatten()){deps.extend(role_dependencies(id,w));}
    }else{
        if let Some(id)=f.witness["actualOriginalSourceRelationArc"].as_str(){deps.extend(relation_dependencies(scene,id));}
        for (id,w) in f.subjects.iter().zip(f.witness["actualIndependentlyNamedSourceRoleAntecedents"].as_array().into_iter().flatten()){deps.extend(role_dependencies(id,w));}
    }
    deps.sort_by_key(Atom::key);deps.dedup();(deps,hypotheses)
}
